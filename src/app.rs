// Main window state, data logic (load, groups, auto-select, tracks) and the frame layout
use crate::core::{self, eq_ic, Sub, Track};
use crate::dialogs::{ExtractDlg, ProgDlg, Prompt, SettingsDlg, SyncDlg, TaskDlg};
use crate::services::{Cfg, Group};
use crate::theme::{self as th, LogBox};
use crate::win;
use egui::{Align, Layout, Pos2, Rect, Sense, Vec2};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// Messages from background work to the window
pub enum Msg {
    DlInfo(String),
    DlProg(f64),
    DlLog(String, Option<&'static str>),
    DlSearch(Result<(BTreeMap<String, Group>, bool, String), String>),
    DlFinished { added: usize, target: String, open_after: bool, learned: Vec<(String, String)>, ok: bool },
    TaskLog(String, Option<&'static str>),
    TaskProg(f64),
    TaskDone { ok: bool, outs: Vec<String>, into_open: bool, out_dir: String },
    ProgText(String),
    ProgDone(Vec<String>),
    SyncLog(String, Option<&'static str>),
    SyncShift(String, Option<&'static str>),
    SyncProg(f64, bool),
    SyncCount(usize, usize),
    SyncDone(Vec<(String, String)>),
}

#[derive(Clone)]
pub struct Bus { tx: Sender<Msg>, pub ctx: egui::Context }
impl Bus {
    pub fn send(&self, m: Msg) { let _ = self.tx.send(m); self.ctx.request_repaint(); }
}

/// Track edits made on the Track order page
#[derive(Clone, Default, PartialEq)]
pub struct Ov {
    pub lang: Option<String>,
    pub name: Option<String>,
    pub sdh: Option<bool>,
    pub forced: Option<bool>,
    pub default: Option<bool>,
    pub delay: Option<i64>,
    pub tags: Option<String>,
    pub synced: Option<String>,
}
impl Ov {
    pub fn count(&self) -> usize {
        [self.lang.is_some(), self.name.is_some(), self.sdh.is_some(), self.forced.is_some(), self.default.is_some(),
         self.delay.is_some(), self.tags.is_some(), self.synced.is_some()].iter().filter(|b| **b).count()
    }
    pub fn has(&self, key: &str) -> bool {
        match key {
            "lang" => self.lang.is_some(), "name" => self.name.is_some(), "sdh" => self.sdh.is_some(),
            "forced" => self.forced.is_some(), "default" => self.default.is_some(), "delay" => self.delay.is_some(),
            "tags" => self.tags.is_some(), "synced" => self.synced.is_some(), _ => false,
        }
    }
}

/// Download list row: level 0 = site folder (tick box), 1 = provider sub-folder, 2 = subtitle file
pub struct DlRow { pub level: u8, pub root: String, pub sub: String, pub text: String, pub files: String, pub size: String, pub wher: String, pub sdh: bool, pub forced: bool }

pub struct PickRow { pub group: bool, pub base: String, pub s: Option<usize>, pub has_prim: bool, pub provs: Vec<String> }

/// Everything Undo / Redo brings back: track edits, order, SYNC ticks and which subtitles are selected
#[derive(Clone, Default, PartialEq)]
pub struct Snap { overrides: HashMap<String, Ov>, order: Option<Vec<String>>, no_sync: HashSet<String>, sel: HashMap<String, bool> }

/// A row being dragged to a new place (provider list: press & hold first; track list: press and move)
#[derive(Clone)]
pub struct Hold { pub row: usize, pub time: f64, pub pos: Pos2, pub armed: bool, pub drop: Option<usize>, pub set: Vec<String>, pub cancelled: bool }

pub struct CellEdit { pub path: String, pub key: &'static str, pub text: String, pub focus: bool, pub offset: f32 }

pub enum After { OpenMks(String) }

pub struct App {
    pub cfg: Cfg,
    pub bus: Bus,
    rx: Receiver<Msg>,
    pub icon: Arc<egui::IconData>,
    pub page: String,
    pub folder: String,
    pub title: String,
    pub loaded_from_download: bool,
    pub subs: Vec<Sub>,
    pub sel: HashMap<String, bool>,
    pub prov_order: Vec<String>,
    pub prov_on: HashMap<String, bool>,
    pub overrides: HashMap<String, Ov>,
    pub no_sync: HashSet<String>,
    pub manual_order: Option<Vec<String>>,
    pub prov_filter: Option<String>,
    pub group_open: HashMap<String, bool>,
    pub status: String,
    pub status_note: Option<String>,
    // export bar
    pub fmt: String,
    pub out_path: String,
    pub num_chk: bool,
    // download page
    pub dl_query: String,
    pub dl_dir: String,
    pub dl_info: String,
    pub dl_searching: bool,
    pub dl_running: bool,
    pub dl_open: bool,
    pub dl_prog: f64,
    pub dl_log: LogBox,
    pub dl_groups: BTreeMap<String, Group>,
    pub dl_sel: HashMap<String, bool>,
    pub dl_closed: HashSet<String>,
    pub dl_opened: HashSet<String>,
    pub dl_rows: Vec<DlRow>,
    pub dl_cur: Option<usize>,
    // pick page
    pub view: String,
    pub sort_mode: String,
    pub pick_rows: Vec<PickRow>,
    pub pick_selected: HashSet<usize>,
    pub pick_anchor: Option<usize>,
    pub prov_hold: Option<Hold>,
    // track order page
    pub track_rows: Vec<Track>,
    pub track_sel: HashSet<String>,
    pub track_anchor: Option<usize>,
    pub track_cur_col: usize,
    pub track_hold: Option<Hold>,
    pub track_scroll: Option<f32>,
    pub menu_col: usize,
    pub editing: Option<CellEdit>,
    // dialogs
    pub settings: Option<SettingsDlg>,
    pub extract: Option<ExtractDlg>,
    pub sync: Option<SyncDlg>,
    pub task: Option<TaskDlg>,
    pub progress: Option<ProgDlg>,
    pub prompt: Option<Prompt>,
    pub after: Option<After>,
    pub drop_cache: HashMap<String, Vec<u8>>,
    pub pending_pick_sel: Option<(HashSet<usize>, usize)>,
    pub undo_list: Vec<Snap>,
    pub redo_list: Vec<Snap>,
    last_snap: Snap,
    snap_rebase: bool,      // the next refresh is not an edit (undo, redo, files loaded / added / deleted)
    dirty: bool,
    was_focused: bool,
    start_arg: Option<String>,
}

pub fn load_icon() -> egui::IconData {
    let png = include_bytes!("../res/subpicker.png");
    match image::load_from_memory(png) {
        Ok(img) => { let r = img.to_rgba8(); let (w, h) = r.dimensions(); egui::IconData { rgba: r.into_raw(), width: w, height: h } }
        Err(_) => egui::IconData::default(),
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext, start: Option<String>) -> App {
        th::setup(&cc.egui_ctx);
        let cfg = Cfg::load();
        th::set_theme(&cc.egui_ctx, &cfg.get("theme"));
        for (k, v) in cfg.map("provider_names") { core::provider_set(&k.to_lowercase(), &v); }
        let (tx, rx) = channel();
        let dl_dir = { let l = cfg.get("download_last"); if !l.is_empty() { l } else { cfg.get("download_dir") } };
        App {
            bus: Bus { tx, ctx: cc.egui_ctx.clone() }, rx, cfg, icon: Arc::new(load_icon()),
            page: "download".into(), folder: String::new(), title: String::new(), loaded_from_download: false,
            subs: vec![], sel: HashMap::new(), prov_order: vec![], prov_on: HashMap::new(), overrides: HashMap::new(),
            no_sync: HashSet::new(), manual_order: None, prov_filter: None, group_open: HashMap::new(),
            status: String::new(), status_note: None,
            fmt: "mks".into(), out_path: String::new(), num_chk: false,
            dl_query: String::new(), dl_dir, dl_info: String::new(),
            dl_searching: false, dl_running: false, dl_open: true, dl_prog: 0.0, dl_log: LogBox::default(),
            dl_groups: BTreeMap::new(), dl_sel: HashMap::new(), dl_closed: HashSet::new(), dl_opened: HashSet::new(), dl_rows: vec![], dl_cur: None,
            view: "all".into(), sort_mode: "missing".into(), pick_rows: vec![], pick_selected: HashSet::new(), pick_anchor: None, prov_hold: None,
            track_rows: vec![], track_sel: HashSet::new(), track_anchor: None, track_cur_col: 0, track_hold: None, track_scroll: None, menu_col: 0, editing: None,
            settings: None, extract: None, sync: None, task: None, progress: None, prompt: None, after: None,
            drop_cache: HashMap::new(), pending_pick_sel: None, undo_list: vec![], redo_list: vec![], last_snap: Snap::default(), snap_rebase: true, dirty: false, was_focused: true, start_arg: start,
        }
    }

    // ================================================================ data
    pub fn enabled_provs(&self) -> Vec<String> {
        self.prov_order.iter().filter(|p| self.prov_on.get(*p).copied().unwrap_or(false)).cloned().collect()
    }
    pub fn primary(&self) -> String { self.enabled_provs().first().cloned().unwrap_or_default() }
    pub fn prov_enabled(&self, p: &str) -> bool { self.prov_on.get(p).copied().unwrap_or(false) }
    pub fn prov_count(&self, p: &str) -> usize { self.subs.iter().filter(|s| s.provider == p).count() }
    pub fn is_sel(&self, path: &str) -> bool { self.sel.get(path).copied().unwrap_or(false) }

    /// base language -> subs (indices), each list in provider-priority order
    pub fn groups(&self) -> BTreeMap<String, Vec<usize>> {
        let en = self.enabled_provs();
        let rank: HashMap<&str, usize> = en.iter().enumerate().map(|(i, p)| (p.as_str(), i)).collect();
        let mut g: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, s) in self.subs.iter().enumerate() {
            if rank.contains_key(s.provider.as_str()) { g.entry(s.base.clone()).or_default().push(i); }
        }
        for items in g.values_mut() {
            items.sort_by(|&a, &b| {
                let (sa, sb) = (&self.subs[a], &self.subs[b]);
                (rank[sa.provider.as_str()], core::region_info(sa).0, sa.is_sdh(), sa.is_forced(), &sa.name)
                    .cmp(&(rank[sb.provider.as_str()], core::region_info(sb).0, sb.is_sdh(), sb.is_forced(), &sb.name))
            });
        }
        g
    }

    pub fn auto_select(&mut self) {
        for v in self.sel.values_mut() { *v = false; }
        for items in self.groups().values() {
            // items are in provider-priority order: each variant (region + SDH + forced) is taken from the
            // first provider that has it, so e.g. zh-Hant-HK or es-ES SDH missing from the primary still get ticked
            let best = self.subs[items[0]].provider.clone();
            let mut seen: HashSet<(String, bool, bool)> = HashSet::new();
            for &i in items {
                let s = &self.subs[i];
                if s.is_forced() && s.base != "en" { continue; }            // forced subs: only English is ticked by default
                let key = (s.tag.to_lowercase(), s.is_sdh(), s.is_forced());
                if seen.contains(&key) { continue; }
                if s.provider != best {
                    // a plain "es" and a regional "es-ES" are probably the same track: don't add one next to the other
                    let generic = s.region.is_empty();
                    let skip = if generic { seen.iter().any(|k| k.1 == s.is_sdh() && k.2 == s.is_forced()) }
                               else { seen.contains(&(s.base.clone(), s.is_sdh(), s.is_forced())) };
                    if skip { continue; }
                }
                seen.insert(key);
                let p = s.path.clone();
                self.sel.insert(p, true);
            }
        }
        self.dirty = true;
    }

    pub fn select_none(&mut self) { for v in self.sel.values_mut() { *v = false; } self.dirty = true; }

    pub fn chosen(&self) -> Vec<usize> {
        let en: HashSet<String> = self.enabled_provs().into_iter().collect();
        (0..self.subs.len()).filter(|&i| self.is_sel(&self.subs[i].path) && en.contains(&self.subs[i].provider)).collect()
    }

    pub fn is_open(&self, r: &PickRow) -> bool {
        self.prov_filter.is_some() || self.group_open.get(&r.base).copied().unwrap_or(!r.has_prim)
    }

    pub fn kids_of(&self, gi: usize) -> Vec<usize> {
        let g = &self.pick_rows[gi];
        let groups = self.groups();
        let items = groups.get(&g.base).cloned().unwrap_or_default();
        match &self.prov_filter { Some(f) => items.into_iter().filter(|&i| &self.subs[i].provider == f).collect(), None => items }
    }

    pub fn rebuild_pick(&mut self) {
        let prim = self.primary();
        let groups = self.groups();
        let has_prim = |b: &str| groups[b].iter().any(|&i| self.subs[i].provider == prim);
        let mkv_key = |b: &str| (b != "en", core::family(b).to_lowercase(), b == "yue", b.to_string());
        let mut order: Vec<String> = groups.keys().cloned().collect();
        if self.sort_mode == "missing" { order.sort_by(|a, b| (has_prim(a), mkv_key(a)).cmp(&(has_prim(b), mkv_key(b)))); }
        else { order.sort_by(|a, b| mkv_key(a).cmp(&mkv_key(b))); }
        let mut rows = vec![];
        for b in order {
            let items = &groups[&b];
            let hp = has_prim(&b);
            if (self.view == "missing" && hp) || (self.view == "primary" && !hp) { continue; }
            let shown: Vec<usize> = match &self.prov_filter { Some(f) => items.iter().copied().filter(|&i| &self.subs[i].provider == f).collect(), None => items.clone() };
            if shown.is_empty() { continue; }
            let mut provs: Vec<String> = vec![];
            for &i in items { if !provs.contains(&self.subs[i].provider) { provs.push(self.subs[i].provider.clone()); } }
            let gr = PickRow { group: true, base: b.clone(), s: None, has_prim: hp, provs };
            let open = self.is_open(&gr);
            rows.push(gr);
            if open { for i in shown { rows.push(PickRow { group: false, base: b.clone(), s: Some(i), has_prim: hp, provs: vec![] }); } }
        }
        self.pick_rows = rows;
        self.pick_selected.clear();
    }

    pub fn update_status(&mut self) {
        if self.subs.is_empty() { return; }
        let prim = self.primary();
        let g = self.groups();
        let missing: Vec<String> = g.iter().filter(|(_, v)| !v.iter().any(|&i| self.subs[i].provider == prim)).map(|(k, _)| k.clone()).collect();
        let chosen = self.chosen();
        let auto = self.subs.iter().filter(|s| !s.auto.is_empty()).count();
        let langs: HashSet<&str> = chosen.iter().map(|&i| self.subs[i].base.as_str()).collect();
        let _ = (missing, auto, langs, chosen);
        self.status = format!("{} files  ·  {} languages", self.subs.len(), g.len());
    }

    pub fn export_label(&self) -> String {
        if self.subs.is_empty() { return "Export".into(); }
        let n = self.chosen().len();
        if self.fmt == "srt" { format!("Copy {n} files") } else { format!("Create {}  ·  {n} tracks", self.fmt.to_uppercase()) }
    }

    // ---------------------------------------------------------------- tracks
    pub fn tracks(&self) -> Vec<Track> {
        let prank: HashMap<&str, usize> = self.prov_order.iter().enumerate().map(|(i, p)| (p.as_str(), i)).collect();
        let key = |s: &Sub| {
            let (vr, _, rk) = core::region_info(s);
            (s.base != "en", core::family(&s.base).to_lowercase(), if s.base == "yue" { 100 } else { 0 } + vr, rk,
             (s.is_sdh() as i32) + 2 * (s.is_forced() as i32), prank.get(s.provider.as_str()).copied().unwrap_or(99), s.name.to_lowercase())
        };
        let mut chosen = self.chosen();
        chosen.sort_by(|&a, &b| key(&self.subs[a]).cmp(&key(&self.subs[b])));
        let mut seen: HashMap<String, usize> = HashMap::new();
        let mut out = vec![];
        let tag_table = self.tag_table();
        for (i, &si) in chosen.iter().enumerate() {
            let s = &self.subs[si];
            let (vr, rtitle, rk) = core::region_info(s);
            let gk = format!("{}|{}|{}|{}|{}", s.base, vr, rk, s.is_sdh(), s.is_forced());
            let n = *seen.get(&gk).unwrap_or(&0);
            seen.insert(gk, n + 1);
            let mut parts: Vec<String> = vec![];
            if s.is_forced() { parts.push("Forced".into()); }
            if s.is_sdh() { parts.push("SDH".into()); }
            if !rtitle.is_empty() { parts.push(rtitle); }
            if n > 0 { parts.push(if n == 1 { "Alternate".into() } else { format!("Alternate {n}") }); }
            let mut t = Track {
                path_key: s.path.clone(), sub: s.clone(), lang: s.tag.clone(), name: parts.join(" / "), sdh: s.is_sdh(), forced: s.is_forced(),
                default: false, delay: 0, tags: core::provider_keys(s).iter().find_map(|k| tag_table.get(k)).cloned().unwrap_or_default(), synced: String::new(), src: String::new(), i,
            };
            if let Some(ov) = self.overrides.get(&s.path) {
                if let Some(v) = &ov.lang { t.lang = v.clone(); }
                if let Some(v) = &ov.name { t.name = v.clone(); }
                if let Some(v) = ov.sdh { t.sdh = v; }
                if let Some(v) = ov.forced { t.forced = v; }
                if let Some(v) = ov.default { t.default = v; }
                if let Some(v) = ov.delay { t.delay = v; }
                if let Some(v) = &ov.tags { t.tags = v.clone(); }
                if let Some(v) = &ov.synced { t.synced = v.clone(); }
            }
            if !t.synced.is_empty() && !core::exists_file(&t.synced) { t.synced.clear(); }
            t.src = if !t.synced.is_empty() { t.synced.clone() } else { s.path.clone() };
            out.push(t);
        }
        if let Some(mo) = &self.manual_order {
            let idx: HashMap<&str, usize> = mo.iter().enumerate().map(|(k, p)| (p.as_str(), k)).collect();
            let n = idx.len();
            out.sort_by_key(|t| idx.get(t.path_key.as_str()).copied().unwrap_or(n + t.i));
        }
        out
    }

    pub fn track_of(&self, path: &str) -> Option<Track> { self.tracks().into_iter().find(|t| t.path_key == path) }

    /// Source tag XMLs that exist: compare key of the provider code -> path
    fn tag_table(&self) -> HashMap<String, String> {
        let mut table: HashMap<String, String> = HashMap::new();
        for (k, v) in self.cfg.map("source_tags") { if core::exists_file(&v) { table.entry(core::tag_key(&k)).or_insert(v); } }
        table
    }

    /// Pick up new or renamed '<code> Source Tag.xml' files from the tags folder. true = something changed.
    pub fn merge_tags_dir(&mut self) -> bool {
        let dir = self.cfg.get("tags_dir");
        if dir.is_empty() || !core::exists_dir(&dir) { return false; }
        let mut table = self.cfg.map("source_tags");
        let add = core::merge_tag_files(&mut table, &dir);
        if add.is_empty() { return false; }
        self.cfg.set_map("source_tags", &table);
        let _ = self.cfg.save();
        self.status_note = Some(format!("New source tag files found in the tags folder: {}{}", add.iter().take(8).cloned().collect::<Vec<_>>().join(", "), if add.len() > 8 { format!(" and {} more", add.len() - 8) } else { String::new() }));
        true
    }

    pub fn refresh(&mut self) { self.dirty = true; }

    // ---------------------------------------------------------------- undo / redo
    fn snap(&self) -> Snap {
        Snap { overrides: self.overrides.iter().filter(|(_, o)| o.count() > 0).map(|(k, v)| (k.clone(), v.clone())).collect(),
               order: self.manual_order.clone(), no_sync: self.no_sync.clone(), sel: self.sel.clone() }
    }

    /// Every edit ends in a refresh: if the state differs from the last one, the last one becomes an undo step
    fn record_undo(&mut self) {
        let now = self.snap();
        if std::mem::take(&mut self.snap_rebase) { self.last_snap = now; return; }
        if now == self.last_snap { return; }
        self.undo_list.push(std::mem::replace(&mut self.last_snap, now));
        if self.undo_list.len() > 200 { self.undo_list.remove(0); }
        self.redo_list.clear();
    }

    fn restore(&mut self, s: Snap) {
        self.overrides = s.overrides;
        self.manual_order = s.order;
        self.no_sync = s.no_sync;
        for (k, v) in s.sel { if let Some(x) = self.sel.get_mut(&k) { *x = v; } }       // files added since then keep their tick
        self.snap_rebase = true;
        self.refresh();
    }
    pub fn undo(&mut self) { if let Some(s) = self.undo_list.pop() { let now = self.snap(); self.redo_list.push(now); self.restore(s); } }
    pub fn redo(&mut self) { if let Some(s) = self.redo_list.pop() { let now = self.snap(); self.undo_list.push(now); self.restore(s); } }

    /// Take tracks out of the list (same as unticking them on Pick subtitles)
    pub fn remove_rows(&mut self, paths: &[String]) {
        if paths.is_empty() { return; }
        for p in paths { self.sel.insert(p.clone(), false); }
        self.refresh();
        self.status_note = Some(format!("Removed {} from the list. The files are still on disk, and Undo brings them back.", if paths.len() == 1 { "1 track".into() } else { format!("{} tracks", paths.len()) }));
    }

    /// Move subtitle files to the Recycle Bin, after asking
    pub fn delete_files(&mut self, paths: &[String]) {
        if paths.is_empty() { return; }
        if self.sync.as_ref().map(|s| s.running).unwrap_or(false) { win::info("Wait until the sync has finished."); return; }
        let names: Vec<String> = paths.iter().take(10).map(|p| core::file_name(p)).collect();
        let more = if paths.len() > 10 { format!("\n… and {} more", paths.len() - 10) } else { String::new() };
        if !win::yes_no(&format!("Move {} to the Recycle Bin?\n\n{}{more}", if paths.len() == 1 { "this subtitle file".into() } else { format!("these {} subtitle files", paths.len()) }, names.join("\n"))) { return; }
        win::recycle(paths);
        let (gone, left): (Vec<String>, Vec<String>) = paths.iter().cloned().partition(|p| !core::exists_file(p));
        let set: HashSet<String> = gone.iter().cloned().collect();
        self.subs.retain(|s| !set.contains(&s.path));
        for p in &gone { self.sel.remove(p); self.overrides.remove(p); self.no_sync.remove(p); }
        if let Some(o) = &mut self.manual_order { o.retain(|p| !set.contains(p)); }
        let here: HashSet<String> = self.subs.iter().map(|s| s.provider.clone()).collect();
        self.prov_order.retain(|p| here.contains(p));
        if self.prov_filter.as_ref().map(|f| !here.contains(f)).unwrap_or(false) { self.prov_filter = None; }
        self.snap_rebase = true;
        self.refresh();
        if !gone.is_empty() { self.status_note = Some(format!("{} moved to the Recycle Bin.", if gone.len() == 1 { "1 file".into() } else { format!("{} files", gone.len()) })); }
        if !left.is_empty() { win::warn(&format!("Could not delete:\n\n{}", left.iter().take(8).map(|p| core::file_name(p)).collect::<Vec<_>>().join("\n"))); }
    }

    fn do_refresh(&mut self) {
        self.record_undo();
        self.rebuild_pick();
        if let Some((keep, n)) = self.pending_pick_sel.take() { if self.pick_rows.len() == n { self.pick_selected = keep; } }
        self.track_rows = self.tracks();
        let keys: HashSet<String> = self.track_rows.iter().map(|t| t.path_key.clone()).collect();
        self.track_sel.retain(|k| keys.contains(k));
        self.update_status();
        if let Some(n) = self.status_note.take() { self.status = n; }
    }

    pub fn order_info(&self) -> String {
        let edited = self.overrides.values().filter(|o| o.count() > 0).count();
        let synced = self.track_rows.iter().filter(|t| !t.synced.is_empty()).count();
        format!("{} tracks", self.track_rows.len())
            + &(if edited > 0 { format!("  ·  {edited} edited") } else { String::new() })
            + &(if synced > 0 { format!("  ·  {synced} synced") } else { String::new() })
    }

    pub fn set_override(&mut self, paths: &[String], f: impl Fn(&mut Ov)) {
        for p in paths { f(self.overrides.entry(p.clone()).or_default()); }
        self.refresh();
    }

    pub fn selected_track_paths(&self) -> Vec<String> {
        self.track_rows.iter().filter(|t| self.track_sel.contains(&t.path_key)).map(|t| t.path_key.clone()).collect()
    }

    pub fn toggle_flag(&mut self, row: usize, key: &str) {
        let t = self.track_rows[row].clone();
        let targets = if self.track_sel.contains(&t.path_key) { self.selected_track_paths() } else { vec![t.path_key.clone()] };
        if key == "sync" {
            if t.sub.pgs { self.status = "PGS (.sup) tracks are never synced - use the DELAY column to shift them.".into(); return; }
            if self.no_sync.contains(&t.path_key) { for p in &targets { self.no_sync.remove(p); } } else { for p in targets { self.no_sync.insert(p); } }
            self.refresh();
            return;
        }
        let cur = match key { "sdh" => t.sdh, "forced" => t.forced, _ => t.default };
        let k = key.to_string();
        self.set_override(&targets, move |o| match k.as_str() { "sdh" => o.sdh = Some(!cur), "forced" => o.forced = Some(!cur), _ => o.default = Some(!cur) });
    }

    pub fn set_sync(&mut self, paths: Option<Vec<String>>) {
        let all: Vec<String> = self.tracks().into_iter().map(|t| t.path_key).collect();
        self.no_sync = match paths { None => HashSet::new(), Some(p) => all.into_iter().filter(|x| !p.contains(x)).collect() };
        self.refresh();
    }

    pub fn on_sync_header(&mut self) {
        let ts: Vec<Track> = self.tracks().into_iter().filter(|t| !t.sub.pgs).collect();
        let all_on = ts.iter().all(|t| !self.no_sync.contains(&t.path_key));
        self.set_sync(if all_on { Some(vec![]) } else { None });
    }

    pub fn auto_sort(&mut self) { self.manual_order = None; self.refresh(); }

    pub fn reset_overrides(&mut self) {
        if self.overrides.values().any(|o| o.synced.is_some()) && !win::yes_no("This also forgets the synced copies (the files stay on disk). Continue?") { return; }
        self.overrides.clear();
        self.manual_order = None;           // the order too
        self.refresh();
    }

    pub fn reset_rows(&mut self, paths: &[String]) { for p in paths { self.overrides.remove(p); } self.refresh(); }

    /// Move the given tracks (kept in their current order) so they start at row `drop`.
    pub fn move_tracks_to(&mut self, moving: &[String], drop: usize) {
        let order: Vec<String> = self.tracks().into_iter().map(|t| t.path_key).collect();
        let set: HashSet<&String> = moving.iter().collect();
        let block: Vec<String> = order.iter().filter(|p| set.contains(p)).cloned().collect();
        if block.is_empty() { return; }
        let before = order.iter().take(drop.min(order.len())).filter(|p| set.contains(p)).count();
        let mut rest: Vec<String> = order.iter().filter(|p| !set.contains(p)).cloned().collect();
        let insert = (drop as i64 - before as i64).clamp(0, rest.len() as i64) as usize;
        for (k, p) in block.into_iter().enumerate() { rest.insert(insert + k, p); }
        if rest == order { return; }                       // dropped where it already was
        self.manual_order = Some(rest);
        self.track_sel = moving.iter().cloned().collect();
        self.refresh();
    }

    pub fn commit_edit(&mut self, path: &str, key: &str, v: &str) {
        let v = v.trim().to_string();
        if let Some(t) = self.track_of(path) {          // nothing changed: not an edit
            let cur = match key { "lang" => t.lang, "tags" => t.tags, "delay" => if t.delay == 0 { String::new() } else { t.delay.to_string() }, _ => t.name };
            if cur == v { return; }
        }
        let p = vec![path.to_string()];
        match key {
            "delay" => {
                let mut x = v.replace("ms", "").replace('+', "").trim().to_string();
                if x.is_empty() { x = "0".into(); }
                match x.parse::<i64>() {
                    Ok(ms) => self.set_override(&p, |o| o.delay = Some(ms)),
                    Err(_) => win::error("Delay must be a whole number of milliseconds."),
                }
            }
            "lang" => {
                if !core::LANG_TAG_RE.is_match(&v) { win::error(&format!("\"{v}\" is not a valid language tag (e.g. en, en-GB, zh-Hans).")); return; }
                self.set_override(&p, |o| o.lang = Some(v.clone()));
            }
            "tags" => {
                let v = v.trim_matches('"').to_string();
                if v.to_lowercase().ends_with(".xml") && !core::exists_file(&v) { win::error(&format!("Tags file not found:\n{v}")); return; }
                self.set_override(&p, |o| o.tags = Some(v.clone()));          // '' = no tag (also hides the provider XML)
            }
            _ => self.set_override(&p, |o| o.name = Some(v.clone())),
        }
    }

    pub fn choose_tags(&mut self, paths: Vec<String>) {
        if paths.is_empty() { return; }
        if let Some(f) = win::file("Tags XML for the selected track(s)", &[("Matroska tags XML", &["xml"]), ("All files", &[])], &self.folder) {
            self.set_override(&paths, |o| o.tags = Some(f.clone()));
        }
    }
    pub fn clear_tags(&mut self, paths: Vec<String>) { self.set_override(&paths, |o| o.tags = Some(String::new())); }

    pub fn source_from_provider(&mut self, paths: Vec<String>) {
        for p in paths {
            let prov = self.subs.iter().find(|s| s.path == p).map(|s| s.provider.clone()).unwrap_or_default();
            if prov.is_empty() { continue; }
            self.overrides.entry(p).or_default().tags = Some(if prov == "Blu-ray" { prov } else { format!("{prov} WEB-DL") });
        }
        self.refresh();
    }

    pub fn undo_sync(&mut self, paths: Vec<String>) {
        for p in paths { if let Some(o) = self.overrides.get_mut(&p) { o.synced = None; } }
        self.refresh();
    }

    // ---------------------------------------------------------------- folders
    pub fn show_page(&mut self, p: &str) {
        self.page = p.to_string();
        if p == "order" && !self.subs.is_empty() && self.merge_tags_dir() { self.refresh(); }     // tag files added meanwhile
    }

    pub fn load_folder(&mut self, dir: &str, keep: bool, newly: &[String], downloaded: bool) {
        if !keep { self.loaded_from_download = downloaded; }
        let mut dir = crate::services::long_name(dir);
        if let Ok(p) = std::path::absolute(&dir) { dir = p.to_string_lossy().to_string(); }
        let dir = { let t = dir.trim_end_matches('\\'); if t.ends_with(':') { format!("{t}\\") } else { t.to_string() } };
        self.merge_tags_dir();
        let paths = core::list_subs(&dir);
        if paths.is_empty() { win::warn(&format!("No subtitle files found in:\n{dir}")); return; }
        let new_set: HashSet<String> = newly.iter().map(|s| s.to_lowercase()).collect();
        let old_sel = if keep { self.sel.clone() } else { HashMap::new() };
        self.folder = dir.clone();
        self.subs = paths.iter().map(|p| Sub::new(p)).collect();
        let text_cues: Vec<i64> = self.subs.iter().filter(|s| s.cues > 0).map(|s| s.cues).collect();
        let med = core::median(&text_cues);
        for s in self.subs.iter_mut() {
            if s.cues > 0 && !s.is_forced() && !s.is_sdh() && (s.cues as f64) < core::FORCED_RATIO * med { s.auto.insert("forced".into()); }
        }
        let names: Vec<String> = paths.iter().map(|p| core::file_name(p)).collect();
        self.title = core::common_title(&names, &core::file_name(&dir));
        let mut present: Vec<String> = vec![];
        for s in &self.subs { if !present.contains(&s.provider) { present.push(s.provider.clone()); } }
        present.sort();
        self.snap_rebase = true;
        if keep {
            for p in &present { if !self.prov_order.contains(p) { self.prov_order.push(p.clone()); } }
            for p in &present { self.prov_on.entry(p.clone()).or_insert(true); }
            self.sel = self.subs.iter().map(|s| (s.path.clone(), old_sel.get(&s.path).copied().unwrap_or_else(|| new_set.contains(&s.path.to_lowercase())))).collect();
            self.refresh();
            return;
        }
        self.undo_list.clear();
        self.redo_list.clear();
        self.overrides.clear();
        self.no_sync.clear();
        self.manual_order = None;
        self.prov_filter = None;
        self.group_open.clear();
        self.track_sel.clear();
        let mut order: Vec<String> = core::DEFAULT_PRIORITY.iter().filter(|p| present.iter().any(|x| x == *p)).map(|s| s.to_string()).collect();
        order.extend(present.iter().filter(|p| !core::DEFAULT_PRIORITY.contains(&p.as_str())).cloned());
        self.prov_on = order.iter().map(|p| (p.clone(), true)).collect();
        self.prov_order = order;
        self.sel = self.subs.iter().map(|s| (s.path.clone(), false)).collect();
        self.out_path.clear();
        self.on_fmt();
        self.auto_select();
    }

    /// Export path: a folder opened by you -> export into that folder; a downloaded folder -> the folder exported to last time.
    pub fn default_out(&self, fmt: &str) -> String {
        let last = self.cfg.get("export_dir");
        let use_last = self.loaded_from_download && core::exists_dir(&last);
        if fmt == "srt" { return if use_last { last } else { core::join(&self.folder, "Selected") }; }
        core::join(if use_last { &last } else { &self.folder }, &format!("{}.{fmt}", self.title))
    }

    pub fn on_fmt(&mut self) {
        let fmt = self.fmt.clone();
        let cur = self.out_path.trim().to_string();
        let defaults: Vec<String> = if !self.folder.is_empty() { ["srt", "mks", "mkv"].iter().map(|f| self.default_out(f)).collect() } else { vec![] };
        if cur.is_empty() || defaults.contains(&cur) { self.out_path = if !self.folder.is_empty() { self.default_out(&fmt) } else { String::new() }; }
        else if fmt != "srt" {
            if core::has_ext(&cur, &[".mks", ".mkv"]) { self.out_path = core::join(&core::dir_of(&cur), &format!("{}.{fmt}", core::stem(&cur))); }
            else { self.out_path = core::join(&cur, &format!("{}.{fmt}", self.title)); }
        } else if core::has_ext(&cur, &[".mks", ".mkv"]) { self.out_path = core::dir_of(&cur); }
    }

    pub fn pick_out(&mut self) {
        let cur = self.out_path.trim().to_string();
        if self.fmt == "srt" {
            if let Some(d) = win::folder("Export SRT files to", if cur.is_empty() { &self.folder } else { &cur }) { self.out_path = d; }
        } else {
            let dir = if !cur.is_empty() { core::dir_of(&cur) } else { self.folder.clone() };
            if let Some(f) = win::save("Save as", &[("Matroska subtitles (MKS)", &["mks"])], &dir, &core::file_name(&cur)) {
                self.out_path = if core::has_ext(&f, &[".mks", ".mkv"]) { f } else { format!("{f}.mks") };
            }
        }
    }

    pub fn remember_export_dir(&mut self, dir: &str) {
        if dir.is_empty() || self.cfg.get("export_dir") == dir { return; }
        self.cfg.set("export_dir", dir);
        let _ = self.cfg.save();
    }

    pub fn open_folder_or_mks(&mut self) {
        let start = if !self.folder.is_empty() && core::exists_dir(&self.folder) { self.folder.clone() } else { String::new() };
        let Some(p) = win::open_folder_or_file("Open a subtitle folder or an MKS file", &start) else { return };
        if core::exists_file(&p) && core::has_ext(&p, &[".mks"]) { self.open_mks(&p); return; }
        if core::exists_file(&p) && core::has_ext(&p, core::MKV_EXTS) { self.extract_from_mkv(Some(p)); return; }
        if core::exists_file(&p) && core::has_ext(&p, core::SUB_EXTS) { self.load_folder(&core::dir_of(&p), false, &[p.clone()], false); self.show_page("pick"); return; }
        let d = if core::exists_dir(&p) { p.clone() } else { core::dir_of(&p) };
        if core::exists_dir(&d) { self.load_folder(&d, false, &[], false); self.show_page("pick"); }
    }

    // ---------------------------------------------------------------- drag & drop / add files
    pub fn on_drop(&mut self, paths: Vec<String>) {
        let (mut subs_in, mut mkvs, mut dirs) = (vec![], vec![], vec![]);
        for p in paths {
            if core::exists_dir(&p) { dirs.push(p); }
            else if core::has_ext(&p, core::SUB_EXTS) { subs_in.push(p); }
            else if core::has_ext(&p, core::MKV_EXTS) { mkvs.push(p); }
        }
        if self.folder.is_empty() {
            if let Some(d) = dirs.first() { let d = d.clone(); self.load_folder(&d, false, &[], false); self.show_page("pick"); return; }
            if let Some(mks) = mkvs.iter().find(|m| core::has_ext(m, &[".mks"])) { if subs_in.is_empty() { let m = mks.clone(); self.open_mks(&m); return; } }
            if !subs_in.is_empty() { let d = core::dir_of(&subs_in[0]); self.load_folder(&d, false, &subs_in, false); self.show_page("pick"); return; }
        }
        for d in &dirs { subs_in.extend(core::all_files(d).into_iter().filter(|f| core::has_ext(f, core::SUB_EXTS))); }
        let any = !subs_in.is_empty() || !mkvs.is_empty();
        if !subs_in.is_empty() {
            self.add_files(Some(subs_in));
            if self.page == "download" { self.show_page("pick"); }
        }
        for m in mkvs { self.extract_from_mkv(Some(m)); }
        if !any { self.status = "Nothing to add - drop .srt / .ass / .ssa / .vtt / .sup files, a folder or an MKV.".into(); }
    }

    pub fn add_files(&mut self, files: Option<Vec<String>>) {
        if self.folder.is_empty() { win::info("Open or download a subtitle folder first."); return; }
        let files = match files {
            Some(f) => f,
            None => {
                let mut f = win::files("Add subtitle files", &[("Subtitles and Matroska", &["srt", "ass", "ssa", "vtt", "sup", "mks", "mkv"]), ("All files", &[])], &self.folder);
                if f.is_empty() { return; }
                let mk: Vec<String> = f.iter().filter(|x| core::has_ext(x, core::MKV_EXTS)).cloned().collect();
                f.retain(|x| !core::has_ext(x, core::MKV_EXTS));
                for m in mk { self.extract_from_mkv(Some(m)); }
                if f.is_empty() { return; }
                f
            }
        };
        let mut added = vec![];
        let mut missing = vec![];
        for f in files {
            let mut dst = core::join(&self.folder, &core::file_name(&f));
            let full = std::path::absolute(&f).map(|p| p.to_string_lossy().to_string()).unwrap_or(f.clone());
            if !eq_ic(&full, &dst) {
                dst = core::unique_path(&dst);
                let r = if core::exists_file(&f) { std::fs::copy(&f, &dst).map(|_| ()) }
                        else if let Some(bytes) = self.drop_cache.get(&f.to_lowercase()) { std::fs::write(&dst, bytes) }
                        else { missing.push(f); continue; };
                if let Err(e) = r { missing.push(format!("{f}\n    {e}")); continue; }
            }
            added.push(dst);
        }
        if !missing.is_empty() { win::warn(&format!("These files could not be added (no longer there):\n\n{}", missing.iter().take(8).cloned().collect::<Vec<_>>().join("\n"))); }
        if !added.is_empty() { let f = self.folder.clone(); self.load_folder(&f, true, &added, false); }
    }

    // ================================================================ messages from background work
    fn pump(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::DlInfo(t) => self.dl_info = t,
                Msg::DlProg(v) => self.dl_prog = v,
                Msg::DlLog(t, g) => self.dl_log.write(&t, g),
                Msg::DlSearch(r) => {
                    self.dl_searching = false;
                    match r { Ok((groups, trunc, needle)) => self.dl_show(groups, trunc, &needle), Err(e) => self.dl_info = format!("Search failed: {e}") }
                }
                Msg::DlFinished { added, target, open_after, learned, ok } => {
                    self.dl_running = false;
                    if !learned.is_empty() {
                        let mut pn = self.cfg.map("provider_names");
                        for (k, v) in learned { match pn.iter_mut().find(|(a, _)| *a == k) { Some(e) => e.1 = v, None => pn.push((k, v)) } }
                        self.cfg.set_map("provider_names", &pn);
                        let _ = self.cfg.save();
                    }
                    if ok {
                        self.dl_info = format!("Downloaded {added} file(s)");
                        self.dl_prog = 100.0;
                        if added > 0 && open_after { self.load_folder(&target, false, &[], true); self.show_page("pick"); }
                    } else { self.dl_info = "Download failed".into(); }
                }
                Msg::TaskLog(t, g) => if let Some(d) = &mut self.task { d.log.write(&t, g) },
                Msg::TaskProg(v) => if let Some(d) = &mut self.task { d.prog = v },
                Msg::TaskDone { ok, outs, into_open, out_dir } => {
                    if let Some(d) = &mut self.task { d.done = true; d.prog = if ok { 100.0 } else { 0.0 }; }
                    let got: Vec<String> = outs.into_iter().filter(|f| core::exists_file(f)).collect();
                    if !got.is_empty() {
                        // a folder is already open: the new tracks join it (copied there when they were saved somewhere else)
                        if into_open { let f = self.folder.clone(); self.load_folder(&f, true, &got, false); }
                        else if !self.folder.is_empty() { self.add_files(Some(got)); }
                        else { self.load_folder(&out_dir, false, &got, false); }
                        self.show_page("pick");
                    }
                }
                Msg::ProgText(t) => if let Some(d) = &mut self.progress { d.text = t },
                Msg::ProgDone(problems) => {
                    self.progress = None;
                    if !problems.is_empty() { win::warn(&problems.iter().take(6).cloned().collect::<Vec<_>>().join("\n\n")); }
                    if let Some(After::OpenMks(mk)) = self.after.take() {
                        let out = crate::dialogs::mks_out_dir(&mk);
                        if core::exists_dir(&out) && !core::list_subs(&out).is_empty() { self.load_folder(&out, false, &[], false); self.show_page("pick"); }
                    }
                }
                Msg::SyncLog(t, g) => if let Some(d) = &mut self.sync { d.log.write(&t, g) },
                Msg::SyncShift(t, g) => if let Some(d) = &mut self.sync { d.log.write_shift(&t, g) },
                Msg::SyncProg(v, busy) => if let Some(d) = &mut self.sync { d.prog = v; d.prog_busy = busy },
                Msg::SyncCount(ok, bad) => if let Some(d) = &mut self.sync { d.count = Some((ok, bad)) },
                Msg::SyncDone(results) => {
                    for (k, v) in results { self.overrides.entry(k).or_default().synced = Some(v); }
                    if let Some(d) = &mut self.sync { d.running = false; }
                    self.refresh();
                }
            }
        }
    }

    pub fn dl_show(&mut self, groups: BTreeMap<String, Group>, trunc: bool, needle: &str) {
        self.dl_sel = groups.keys().map(|k| (k.clone(), true)).collect();
        self.dl_closed.clear();
        self.dl_opened.clear();
        let nfiles: i64 = groups.values().map(|g| g.files).sum();
        self.dl_info = if groups.is_empty() { format!("No folder with {needle} found.") }
            else { format!("{} folder(s), {nfiles} files", groups.len()) + if trunc { "  (results truncated)" } else { "" } };
        if !groups.is_empty() && self.dl_dir.is_empty() {
            let last = self.cfg.get("download_last");
            let dd = self.cfg.get("download_dir");
            self.dl_dir = if !last.is_empty() { last } else if !dd.is_empty() { dd }
                else { core::join(&std::env::var("USERPROFILE").unwrap_or_default(), "Downloads") };
        }
        self.dl_groups = groups;
        self.dl_rebuild_rows();
    }

    pub fn dl_rebuild_rows(&mut self) {
        let mut rows = vec![];
        for (root, g) in &self.dl_groups {
            let kb = |b: u64| format!("{:.0} KB", b as f64 / 1024.0);
            rows.push(DlRow { level: 0, root: root.clone(), sub: String::new(), text: root.rsplit('/').next().unwrap_or(root).to_string(),
                              files: g.files.to_string(), size: kb(g.size), wher: root.clone(), sdh: false, forced: false });
            if self.dl_closed.contains(root) { continue; }
            for (sub, n) in &g.sub {
                let l = g.list.get(sub);
                let sz: u64 = l.map(|l| l.iter().map(|x| x.1).sum()).unwrap_or(0);
                rows.push(DlRow { level: 1, root: root.clone(), sub: sub.clone(), text: if sub == "·" { "(in this folder)".into() } else { sub.clone() },
                                  files: n.to_string(), size: kb(sz), wher: String::new(), sdh: false, forced: false });
                let Some(l) = l else { continue };
                if !self.dl_opened.contains(&format!("{root}|{sub}")) { continue; }
                let mut l = l.clone();
                l.sort_by_key(|x| x.0.to_lowercase());
                for (name, size) in l {
                    let (tag, fl) = core::parse_lang(&core::stem(&name));
                    let mut wher = if tag == "und" { String::new() } else { format!("{}  ·  {tag}", core::lang_display(&tag)) };
                    if name.to_lowercase().ends_with(".sup") { wher += "  ·  PGS"; }
                    rows.push(DlRow { level: 2, root: root.clone(), sub: sub.clone(), text: name, files: String::new(), size: kb(size), wher,
                                      sdh: core::SDH_FLAGS.iter().any(|f| fl.contains(*f)), forced: fl.contains("forced") });
                }
            }
        }
        self.dl_rows = rows;
        self.dl_cur = None;
    }

    fn modal_open(&self) -> bool { self.settings.is_some() || self.progress.is_some() || self.prompt.is_some() }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) { crate::shot::inject(ctx, raw); }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        crate::shot::save(ctx);
        self.pump();
        if let Some(start) = self.start_arg.take() {
            let start = crate::services::long_name(&start);
            if core::exists_dir(&start) { self.load_folder(&start, false, &[], false); self.show_page("pick"); }
            else if core::exists_file(&start) && core::has_ext(&start, &[".mks"]) { self.open_mks(&start); }
            else if core::exists_file(&start) && core::has_ext(&start, core::MKV_EXTS) { self.extract_from_mkv(Some(start)); }
            else if core::exists_file(&start) && core::has_ext(&start, core::SUB_EXTS) { let d = core::dir_of(&start); self.load_folder(&d, false, &[start.clone()], false); self.show_page("pick"); }
        }
        // coming back to the window (e.g. after copying a new "... Source Tag.xml" into the tags folder)
        let focused = ctx.input(|i| i.focused);
        if focused && !self.was_focused && !self.subs.is_empty() && !self.modal_open() && self.merge_tags_dir() { self.refresh(); }
        self.was_focused = focused;
        // files dropped on the window: keep a copy of dropped subtitles now (files dragged out of an archive window are deleted right after the drop)
        let dropped: Vec<String> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.as_ref().map(|p| crate::services::long_name(&p.to_string_lossy()))).collect());
        if !dropped.is_empty() && !self.modal_open() {
            self.drop_cache.clear();
            for f in &dropped {
                if core::has_ext(f, core::SUB_EXTS) {
                    if let Ok(m) = std::fs::metadata(f) { if m.len() < 50_000_000 { if let Ok(b) = std::fs::read(f) { self.drop_cache.insert(f.to_lowercase(), b); } } }
                }
            }
            self.on_drop(dropped);
        }
        // Ctrl+Z / Ctrl+Y (Ctrl+Shift+Z), unless a text field has the keyboard
        if matches!(self.page.as_str(), "pick" | "order") && !self.modal_open() && self.editing.is_none() && ctx.memory(|m| m.focused().is_none()) {
            let cmd = egui::Modifiers::COMMAND;
            let (redo, undo) = ctx.input_mut(|i| (i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::Z) || i.consume_key(cmd, egui::Key::Y), i.consume_key(cmd, egui::Key::Z)));
            if redo { self.redo(); } else if undo { self.undo(); }
        }
        if self.dirty { self.dirty = false; self.do_refresh(); }

        self.header(ctx);
        egui::TopBottomPanel::bottom("status").show_separator_line(false).exact_height(28.0).frame(egui::Frame::NONE.fill(th::BG()).inner_margin(egui::Margin { left: 22, right: 18, top: 4, bottom: 6 }))
            .show(ctx, |ui| {
                let r = ui.available_rect_before_wrap();
                th::cell_text(ui, r, &self.status, th::base(), th::MUTED(), false);
            });
        self.export_bar(ctx);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(th::BG()).inner_margin(egui::Margin { left: 18, right: 18, top: 14, bottom: 0 })).show(ctx, |ui| {
            match self.page.as_str() {
                "pick" => self.page_pick(ui),
                "order" => self.page_order(ui),
                _ => self.page_download(ui),
            }
        });
        if self.dirty { self.dirty = false; self.do_refresh(); ctx.request_repaint(); }

        // dialogs (own windows)
        if self.modal_open() {
            let screen = ctx.screen_rect();
            egui::Area::new(egui::Id::new("modal_block")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
                ui.painter().rect_filled(screen, 0.0, egui::Color32::from_black_alpha(70));
                // clicking the blocked window brings the dialog back to the front
                if ui.allocate_rect(screen, Sense::click_and_drag()).clicked() { crate::dialogs::raise_modal(ctx); }
            });
        }
        self.show_dialogs(ctx);
        if self.dirty { self.dirty = false; self.do_refresh(); ctx.request_repaint(); }
    }
}

impl App {
    fn header(&mut self, ctx: &egui::Context) {
        // ---------------- top bar: logo, tabs, folder chip, actions
        let bar_h = 58.0;
        egui::TopBottomPanel::top("topbar").show_separator_line(false).exact_height(bar_h)
            .frame(egui::Frame::NONE.fill(th::SIDEBAR()).inner_margin(egui::Margin { left: 16, right: 16, top: 0, bottom: 0 }))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                ui.painter().hline(full.left() - 16.0..=full.right() + 16.0, full.bottom() - 0.5, egui::Stroke::new(1.0, th::BORDER()));
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    // brand
                    let (r, _) = ui.allocate_exact_size(Vec2::new(150.0, bar_h), Sense::hover());
                    th::logo(ui, Rect::from_center_size(Pos2::new(r.left() + 16.0, r.center().y), Vec2::splat(32.0)));
                    ui.painter().text(Pos2::new(r.left() + 42.0, r.center().y), egui::Align2::LEFT_CENTER, "SubPicker", th::title(), th::FG());
                    ui.add_space(14.0);
                    // tabs
                    let n_order = if self.subs.is_empty() { None } else { Some(self.track_rows.len()) };
                    let n_pick = if self.subs.is_empty() { None } else { Some(self.subs.len()) };
                    for (key, icon, label, count) in [("download", "download", "Download", None), ("pick", "pick", "Pick subtitles", n_pick), ("order", "order", "Track order", n_order)] {
                        if th::top_tab(ui, icon, label, count, self.page == key, bar_h).clicked() && self.page != key { self.show_page(key); }
                    }
                    // right side (right-to-left): settings, From MKV, Open folder, folder chip
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if th::icon_button(ui, "settings", "Settings").clicked() { self.open_settings(); }
                        // quick theme menu
                        let tr = th::icon_button(ui, "palette", "Theme");
                        let pid = egui::Id::new("theme_menu");
                        if tr.clicked() { ui.memory_mut(|m| m.toggle_popup(pid)); }
                        egui::popup::popup_below_widget(ui, pid, &tr, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                            ui.set_min_width(210.0);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            let cur = th::theme_key();
                            for t in th::THEMES.iter() {
                                if th::theme_row(ui, t, cur == t.key, 210.0).clicked() && cur != t.key {
                                    th::set_theme(ui.ctx(), t.key);
                                    self.cfg.set("theme", t.key);
                                    let _ = self.cfg.save();
                                }
                            }
                        });
                        if th::button(ui, "From MKV…").clicked() { self.extract_from_mkv(None); }
                        if th::accent_button(ui, "Open folder / MKS…").clicked() { self.open_folder_or_mks(); }
                        let avail = ui.available_width() - 16.0;
                        if avail > 90.0 && !self.folder.is_empty() {
                            let name = self.folder.trim_end_matches('\\').rsplit('\\').next().unwrap_or(&self.folder).to_string();
                            let txt = th::fit(ui, &name, &th::base(), (avail - 40.0).min(320.0));
                            let w = th::text_width(ui, &txt, &th::base()) + 40.0;
                            let (cr, cresp) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::hover());
                            ui.painter().rect_filled(cr, 16.0, th::PANEL());
                            th::icon(ui, "folder", Pos2::new(cr.left() + 17.0, cr.center().y), th::ACCENT());
                            ui.painter().text(Pos2::new(cr.left() + 31.0, cr.center().y), egui::Align2::LEFT_CENTER, &txt, th::base(), th::FG());
                            cresp.on_hover_text(&self.folder);
                        }
                    });
                });
            });
    }

    fn export_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("export").show_separator_line(false).exact_height(72.0).frame(egui::Frame::NONE.fill(th::BG()).inner_margin(egui::Margin { left: 18, right: 18, top: 10, bottom: 6 }))
            .show(ctx, |ui| {
                let rect = ui.available_rect_before_wrap();
                ui.painter().rect_filled(rect, th::R_CARD as f32, th::PANEL());
                let inner = Rect::from_min_max(rect.min + Vec2::new(12.0, 10.0), rect.max - Vec2::new(12.0, 8.0));
                let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
                ui.spacing_mut().item_spacing.x = 0.0;
                th::head(&mut ui, "Export");
                ui.add_space(12.0);
                let mut fmt = self.fmt.clone();
                if th::seg(&mut ui, &mut fmt, &[("mks", "MKS".into()), ("srt", "SRT files".into())]) { self.fmt = fmt; self.on_fmt(); }
                ui.add_space(12.0);
                let label = self.export_label();
                // right-hand controls first (right to left), then the path field takes exactly the space that is left
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if th::accent_button(ui, &label).clicked() { self.export(); }
                    ui.add_space(12.0);
                    let mut n = self.num_chk;
                    th::check(ui, &mut n, "Number in track order", self.fmt == "srt");
                    self.num_chk = n;
                    ui.add_space(12.0);
                    if th::button(ui, "Browse…").clicked() { self.pick_out(); }
                    ui.add_space(6.0);
                    let w = ui.available_width().max(120.0);
                    th::field(ui, &mut self.out_path, w, "", false, th::base());
                });
            });
    }
}
