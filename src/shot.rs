// Test hook, only active when the SUBPICKER_SHOT_DIR environment variable is set (never in normal use).
// Commands are written one per line into <dir>\req.txt:
//   shot NAME            screenshot of the main window -> <dir>\NAME.png
//   click X Y | dbl X Y | rclick X Y | hold X Y X2 Y2 | key NAME | text STRING | wait MS
use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, ViewportCommand};
use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

static DIR: LazyLock<Option<String>> = LazyLock::new(|| std::env::var("SUBPICKER_SHOT_DIR").ok().filter(|d| !d.is_empty()));

enum Step { Ev(Vec<Event>), Wait(u64), Ctrl(bool), Shot(String), Drop(String) }
static PENDING: Mutex<Vec<String>> = Mutex::new(Vec::new());
static QUEUE: LazyLock<Mutex<(VecDeque<Step>, Option<Instant>)>> = LazyLock::new(|| Mutex::new((VecDeque::new(), None)));

fn btn(p: Pos2, b: PointerButton, down: bool) -> Event { Event::PointerButton { pos: p, button: b, pressed: down, modifiers: Modifiers::NONE } }

static CTRL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn parse(line: &str, q: &mut VecDeque<Step>) {
    let a: Vec<&str> = line.split_whitespace().collect();
    let f = |i: usize| a.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    match a.first().copied() {
        Some("shot") => q.push_back(Step::Shot(a.get(1).unwrap_or(&"shot").to_string())),
        Some("ctrl") => q.push_back(Step::Ctrl(a.get(1) == Some(&"on"))),
        Some("wait") => q.push_back(Step::Wait(f(1) as u64)),
        Some("drop") => q.push_back(Step::Drop(line[4..].trim().to_string())),
        Some(c @ ("click" | "rclick" | "dbl")) => {
            let p = Pos2::new(f(1), f(2));
            let b = if c == "rclick" { PointerButton::Secondary } else { PointerButton::Primary };
            q.push_back(Step::Ev(vec![Event::PointerMoved(p)])); q.push_back(Step::Wait(60));
            for _ in 0..(if c == "dbl" { 2 } else { 1 }) {
                q.push_back(Step::Ev(vec![btn(p, b, true)])); q.push_back(Step::Wait(40));
                q.push_back(Step::Ev(vec![btn(p, b, false)])); q.push_back(Step::Wait(60));
            }
        }
        Some(c @ ("down" | "move" | "up")) => {
            let p = Pos2::new(f(1), f(2));
            let mut ev = vec![Event::PointerMoved(p)];
            if c != "move" { ev.push(btn(p, PointerButton::Primary, c == "down")); }
            q.push_back(Step::Ev(ev)); q.push_back(Step::Wait(40));
        }
        Some("hold") => {
            let (p, p2) = (Pos2::new(f(1), f(2)), Pos2::new(f(3), f(4)));
            q.push_back(Step::Ev(vec![Event::PointerMoved(p)])); q.push_back(Step::Wait(60));
            q.push_back(Step::Ev(vec![btn(p, PointerButton::Primary, true)])); q.push_back(Step::Wait(400));
            for k in 1..=12 { q.push_back(Step::Ev(vec![Event::PointerMoved(p + (p2 - p) * (k as f32 / 12.0))])); q.push_back(Step::Wait(40)); }
            q.push_back(Step::Wait(200));
            q.push_back(Step::Ev(vec![btn(p2, PointerButton::Primary, false)])); q.push_back(Step::Wait(100));
        }
        Some(c @ ("key" | "ctrlkey")) => if let Some(k) = a.get(1).and_then(|n| egui::Key::from_name(n)) {
            let m = if c == "ctrlkey" { Modifiers::COMMAND } else { Modifiers::NONE };
            let ev = |d| Event::Key { key: k, physical_key: None, pressed: d, repeat: false, modifiers: m };
            q.push_back(Step::Ev(vec![ev(true)])); q.push_back(Step::Wait(40)); q.push_back(Step::Ev(vec![ev(false)])); q.push_back(Step::Wait(60));
        },
        Some("text") => { q.push_back(Step::Ev(vec![Event::Text(line[5..].to_string())])); q.push_back(Step::Wait(60)); }
        _ => {}
    }
}

/// Before each main-window frame: read new commands and feed the next queued input
pub fn inject(ctx: &Context, raw: &mut RawInput) {
    let Some(dir) = DIR.as_ref() else { return };
    ctx.request_repaint_after(Duration::from_millis(30));
    let mut g = QUEUE.lock().unwrap();
    if CTRL.load(std::sync::atomic::Ordering::Relaxed) { raw.modifiers = Modifiers::CTRL | Modifiers::COMMAND; }
    let req = format!("{dir}\\req.txt");
    if let Ok(text) = std::fs::read_to_string(&req) {
        let _ = std::fs::remove_file(&req);
        for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) { parse(l, &mut g.0); }
    }
    if let Some(t) = g.1 { if Instant::now() < t { return; } g.1 = None; }
    while let Some(s) = g.0.pop_front() {
        match s {
            Step::Wait(ms) => { g.1 = Some(Instant::now() + Duration::from_millis(ms)); return; }
            Step::Ctrl(on) => { CTRL.store(on, std::sync::atomic::Ordering::Relaxed); return; }
            Step::Ev(evs) => { log(&format!("ev {:?}", evs)); raw.events.extend(evs) }
            Step::Drop(p) => { raw.dropped_files.push(egui::DroppedFile { path: Some(p.into()), ..Default::default() }); return; }
            Step::Shot(name) => { PENDING.lock().unwrap().push(name); g.1 = Some(Instant::now() + Duration::from_millis(150)); return; }
        }
    }
}

/// Every frame: save screenshots that arrived
pub fn save(ctx: &Context) {
    let Some(dir) = DIR.as_ref() else { return };
    ctx.request_repaint_after(Duration::from_millis(30));
    if ctx.viewport_id() == egui::ViewportId::ROOT {
        for name in PENDING.lock().unwrap().drain(..) { log(&format!("send {name}")); ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::new(name))); }
    }
    let shots: Vec<(String, std::sync::Arc<egui::ColorImage>)> = ctx.input(|i| i.raw.events.iter().filter_map(|e| match e {
        Event::Screenshot { user_data, image, .. } => user_data.data.as_ref().and_then(|d| d.downcast_ref::<String>()).map(|n| (n.clone(), image.clone())),
        _ => None,
    }).collect());
    for (name, img) in shots {
        log(&format!("got {name}"));
        let [w, h] = img.size;
        let mut buf = Vec::with_capacity(w * h * 4);
        for p in &img.pixels { buf.extend_from_slice(&p.to_array()); }
        let tmp = format!("{dir}\\{name}.tmp.png");
        if let Some(im) = image::RgbaImage::from_raw(w as u32, h as u32, buf) {
            if im.save(&tmp).is_ok() { let _ = std::fs::rename(&tmp, format!("{dir}\\{name}.png")); }
        }
    }
}


fn log(s: &str) {
    if let Some(d) = DIR.as_ref() { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(format!(r"{d}\hook.log")) { let _ = writeln!(f, "{:?} {s}", std::time::SystemTime::now()); } }
}
