// Settings, tools, processes, subtitle site, archives - port of the C# Services.cs
use crate::core::{self, join};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, Read, Write};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc, LazyLock};

// ------------------------------------------------------------------ Win32 (declared here, no extra crates)
#[repr(C)]
struct Blob { cb: u32, pb: *mut u8 }

#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(inp: *const Blob, descr: *const u16, ent: *const Blob, res: *const u8, prompt: *const u8, flags: u32, out: *mut Blob) -> i32;
    fn CryptUnprotectData(inp: *const Blob, descr: *mut *mut u16, ent: *const Blob, res: *const u8, prompt: *const u8, flags: u32, out: *mut Blob) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(h: *mut u8) -> *mut u8;
    fn GetShortPathNameW(p: *const u16, out: *mut u16, n: u32) -> u32;
    fn GetLongPathNameW(p: *const u16, out: *mut u16, n: u32) -> u32;
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(hwnd: isize, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
}

pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

// ------------------------------------------------------------------ settings
pub const TOOL_KEYS: &[&str] = &["mkvmerge", "mkvextract", "batchsync", "alass", "ffsubsync", "sevenzip", "winrar"];

pub fn app_dir() -> String {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_string_lossy().to_string())).unwrap_or_else(|| ".".into())
}

pub struct Cfg { pub d: Map<String, Value> }

impl Cfg {
    pub fn path() -> String { join(&app_dir(), "settings.json") }

    pub fn get(&self, k: &str) -> String {
        match self.d.get(k) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) | None => String::new(),
            Some(Value::Bool(b)) => if *b { "True".into() } else { "False".into() },
            Some(v) => v.to_string(),
        }
    }
    pub fn set(&mut self, k: &str, v: &str) { self.d.insert(k.to_string(), Value::String(v.to_string())); }

    pub fn map(&self, k: &str) -> Vec<(String, String)> {
        match self.d.get(k) {
            Some(Value::Object(m)) => m.iter().map(|(a, b)| (a.clone(), match b { Value::String(s) => s.clone(), Value::Null => String::new(), x => x.to_string() })).collect(),
            _ => vec![],
        }
    }
    pub fn set_map(&mut self, k: &str, m: &[(String, String)]) {
        let mut o = Map::new();
        for (a, b) in m { o.insert(a.clone(), Value::String(b.clone())); }
        self.d.insert(k.to_string(), Value::Object(o));
    }

    pub fn defaults() -> Map<String, Value> {
        let here = app_dir();
        let pf = pf();
        let pf86 = pf86();
        let sz = { let z = which(&["7z"]); if !z.is_empty() { z } else { first_file(&[&join(&pf, "7-Zip\\7z.exe"), &join(&pf86, "7-Zip\\7z.exe")]) } };
        let mut m = Map::new();
        let mut s = |k: &str, v: String| { m.insert(k.to_string(), Value::String(v)); };
        s("mkvmerge", find_mkv_tool("mkvmerge", ""));
        s("mkvextract", find_mkv_tool("mkvextract", ""));
        s("batchsync", first_file(&[&join(&here, "batchSync.py"), &join(&here, "batchsync.py")]));
        s("alass", which(&["alass", "alass-cli"]));
        s("ffsubsync", which(&["ffsubsync"]));
        s("sevenzip", sz);
        s("winrar", first_file(&[&join(&pf, "WinRAR\\WinRAR.exe"), &join(&pf86, "WinRAR\\WinRAR.exe")]));
        for k in ["site_url", "site_user", "site_pass", "download_dir"] { s(k, String::new()); }
        s("sync_tool", "alass".into());
        s("sync_method", "batch".into());
        s("ref_dir", String::new());
        s("tags_dir", String::new());
        m.insert("source_tags".into(), Value::Object(Map::new()));
        m
    }

    pub fn load() -> Cfg {
        let mut c = Cfg { d: Cfg::defaults() };
        // only the settings.json next to the exe - a fresh copy always starts empty (safe to share)
        if let Ok(raw) = std::fs::read(Cfg::path()) {
            let text = String::from_utf8_lossy(raw.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(&raw)).to_string();
            if let Ok(Value::Object(saved)) = serde_json::from_str::<Value>(&text) {
                for (k, v) in saved {
                    let keep = match &v { Value::Null => false, Value::String(s) => !s.is_empty() || k.starts_with("site"), _ => true };
                    if keep { c.d.insert(k, v); }
                }
            }
        }
        let detected = Cfg::defaults();
        for k in TOOL_KEYS {                                  // saved path gone / never set -> detect
            let det = detected.get(*k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            if resolve(&c.get(k)).is_empty() && !det.is_empty() { c.set(k, &det); }
        }
        c.d.remove("python");
        c
    }

    pub fn save(&self) -> Result<(), String> {
        let text = json_write(&Value::Object(self.d.clone()), 0);
        std::fs::write(Cfg::path(), text.as_bytes()).map_err(|e| format!("Could not save settings:\n{e}"))
    }

    // ---- DPAPI (current user), same format as the C# and Python versions
    pub fn protect(text: &str) -> String {
        if text.is_empty() { return String::new(); }
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD;
        let mut data = text.as_bytes().to_vec();
        let inp = Blob { cb: data.len() as u32, pb: data.as_mut_ptr() };
        let mut out = Blob { cb: 0, pb: std::ptr::null_mut() };
        let descr = wide("");
        unsafe {
            if CryptProtectData(&inp, descr.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 1, &mut out) != 0 && !out.pb.is_null() {
                let bytes = std::slice::from_raw_parts(out.pb, out.cb as usize).to_vec();
                LocalFree(out.pb);
                return format!("dpapi:{}", b64.encode(bytes));
            }
        }
        format!("b64:{}", b64.encode(text.as_bytes()))
    }

    pub fn unprotect(v: &str) -> String {
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD;
        if let Some(rest) = v.strip_prefix("dpapi:") {
            let Ok(mut raw) = b64.decode(rest) else { return String::new() };
            let inp = Blob { cb: raw.len() as u32, pb: raw.as_mut_ptr() };
            let mut out = Blob { cb: 0, pb: std::ptr::null_mut() };
            unsafe {
                if CryptUnprotectData(&inp, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), 1, &mut out) != 0 && !out.pb.is_null() {
                    let bytes = std::slice::from_raw_parts(out.pb, out.cb as usize).to_vec();
                    LocalFree(out.pb);
                    return String::from_utf8_lossy(&bytes).to_string();
                }
            }
            return String::new();
        }
        if let Some(rest) = v.strip_prefix("b64:") {
            return b64.decode(rest).map(|b| String::from_utf8_lossy(&b).to_string()).unwrap_or_default();
        }
        v.to_string()
    }
}

// ------------------------------------------------------------------ JSON (same layout as the C# writer)
pub fn json_quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.encode_utf16() {
        match c {
            0x22 => o.push_str("\\\""), 0x5C => o.push_str("\\\\"), 0x0A => o.push_str("\\n"),
            0x0D => o.push_str("\\r"), 0x09 => o.push_str("\\t"),
            c if !(0x20..=0x7e).contains(&c) => o.push_str(&format!("\\u{:04x}", c)),
            c => o.push(c as u8 as char),
        }
    }
    o.push('"');
    o
}

pub fn json_write(v: &Value, ind: usize) -> String {
    let pad = " ".repeat(ind + 1);
    let end = " ".repeat(ind);
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => if *b { "true".into() } else { "false".into() },
        Value::Number(n) => n.to_string(),
        Value::String(s) => json_quote(s),
        Value::Object(m) => {
            if m.is_empty() { return "{}".into(); }
            let items: Vec<String> = m.iter().map(|(k, x)| format!("{pad}{}: {}", json_quote(k), json_write(x, ind + 1))).collect();
            format!("{{\n{}\n{end}}}", items.join(",\n"))
        }
        Value::Array(a) => {
            if a.is_empty() { return "[]".into(); }
            let items: Vec<String> = a.iter().map(|x| format!("{pad}{}", json_write(x, ind + 1))).collect();
            format!("[\n{}\n{end}]", items.join(",\n"))
        }
    }
}

// ------------------------------------------------------------------ tools / processes
pub fn pf() -> String { std::env::var("ProgramW6432").or_else(|_| std::env::var("ProgramFiles")).unwrap_or_else(|_| r"C:\Program Files".into()) }
pub fn pf86() -> String { std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into()) }

pub fn first_file(paths: &[&str]) -> String {
    paths.iter().find(|p| core::exists_file(p)).map(|p| p.to_string()).unwrap_or_default()
}

pub fn which(names: &[&str]) -> String {
    let path = std::env::var("PATH").unwrap_or_default();
    let dirs: Vec<&str> = path.split(';').filter(|d| !d.trim().is_empty()).collect();
    let pathext = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
    let exts: Vec<&str> = pathext.split(';').filter(|e| !e.is_empty()).collect();
    for n in names {
        for d in &dirs {
            let b = join(d.trim().trim_matches('"'), n);
            if n.contains('.') && core::exists_file(&b) { return b; }
            for e in &exts { let c = format!("{b}{e}"); if core::exists_file(&c) { return c; } }
        }
    }
    String::new()
}

/// Path or command name -> runnable path ('' if not found)
pub fn resolve(v: &str) -> String {
    if v.is_empty() { return String::new(); }
    if core::exists_file(v) { return v.to_string(); }
    which(&[v])
}

fn mkvtoolnix_dirs() -> Vec<String> {
    let mut dirs = vec![];
    for p in [which(&["mkvextract"]), which(&["mkvmerge"])] { if !p.is_empty() { dirs.push(core::dir_of(&p)); } }
    dirs.push(join(&pf(), "MKVToolNix"));
    dirs.push(join(&pf86(), "MKVToolNix"));
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        for sub in [r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\MKVToolNix", r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\MKVToolNix"] {
            let Ok(k) = winreg::RegKey::predef(hive).open_subkey(sub) else { continue };
            let mut loc: String = k.get_value("InstallLocation").unwrap_or_default();
            if loc.is_empty() {
                let icon: String = k.get_value("DisplayIcon").unwrap_or_default();
                let icon = icon.split(',').next().unwrap_or("").trim_matches('"').to_string();
                if !icon.is_empty() { loc = core::dir_of(&icon); }
            }
            if !loc.is_empty() { dirs.push(loc); }
        }
    }
    dirs
}

/// mkvmerge / mkvextract: next to `near` (the other tool) first, then the usual install places
pub fn find_mkv_tool(name: &str, near: &str) -> String {
    let mut dirs = vec![];
    if !near.is_empty() { dirs.push(core::dir_of(near)); }
    dirs.extend(mkvtoolnix_dirs());
    for d in dirs { let p = join(&d, &format!("{name}.exe")); if core::exists_file(&p) { return p; } }
    String::new()
}

pub fn python_cmd() -> String { let e = which(&["py", "python"]); if e.is_empty() { "py".into() } else { e } }

/// "C:\COMPRE~1\HOUSEO~1.SRT" -> the real long name (Windows hands out 8.3 names for very long paths).
pub fn long_name(p: &str) -> String {
    if p.is_empty() || !p.contains('~') { return p.to_string(); }
    let w = wide(p);
    let mut buf = vec![0u16; 32768];
    let n = unsafe { GetLongPathNameW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n > 0 && n < buf.len() { String::from_utf16_lossy(&buf[..n]) } else { p.to_string() }
}

fn short_of(p: &str) -> Option<String> {
    let w = wide(p);
    let mut buf = vec![0u16; 32768];
    let n = unsafe { GetShortPathNameW(w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n > 0 && n < buf.len() { Some(String::from_utf16_lossy(&buf[..n])) } else { None }
}

/// A path too long for other programs -> its 8.3 short form (for files that do not exist yet: the folder is shortened).
pub fn short_path(p: &str) -> String {
    if p.chars().count() < 240 || p.starts_with(r"\\?\") { return p.to_string(); }
    let trail = p.ends_with('\\');
    let q = p.trim_end_matches('\\');
    let mut s = if std::path::Path::new(q).exists() { short_of(q) } else { None };
    if s.is_none() {
        let dir = core::dir_of(q);
        if core::exists_dir(&dir) { if let Some(sd) = short_of(&dir) { s = Some(join(&sd, &core::file_name(q))); } }
    }
    match s { Some(s) => s + if trail { "\\" } else { "" }, None => p.to_string() }
}

static PATH_ARG_RE: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"^(@|-o|\d+:)?([A-Za-z]:\\.*)$").unwrap());
/// A command-line argument that is (or ends in) a long path -> the same argument with a short path.
pub fn short_arg(a: &str) -> String {
    if a.chars().count() < 240 { return a.to_string(); }
    match PATH_ARG_RE.captures(a) {
        Some(c) => format!("{}{}", c.get(1).map(|m| m.as_str()).unwrap_or(""), short_path(&c[2])),
        None => a.to_string(),
    }
}

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn command(exe: &str, args: &[String], path_env: Option<&str>) -> Command {
    let mut c = Command::new(short_path(exe));
    c.args(args.iter().map(|a| short_arg(a)));
    c.creation_flags(CREATE_NO_WINDOW);
    c.stdin(Stdio::null());
    if let Some(p) = path_env { c.env("PATH", p); }
    c
}

/// Run and wait: (exit code, stdout, stderr)
pub fn run(exe: &str, args: &[String]) -> Result<(i32, String, String), String> {
    let out = command(exe, args, None).output().map_err(|e| format!("{}: {e}", core::file_name(exe)))?;
    Ok((out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).to_string(), String::from_utf8_lossy(&out.stderr).to_string()))
}

/// Run and hand every output line (stdout + stderr, split on \r and \n) to on_line, as it arrives.
pub fn run_lines(exe: &str, args: &[String], path_env: Option<&str>, mut on_line: impl FnMut(&str)) -> Result<i32, String> {
    let mut child = command(exe, args, path_env).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| format!("{}: {e}", core::file_name(exe)))?;
    let (tx, rx) = mpsc::channel::<String>();
    let mut readers = vec![];
    let outs: Vec<Box<dyn Read + Send>> = vec![Box::new(child.stdout.take().unwrap()), Box::new(child.stderr.take().unwrap())];
    for r in outs {
        let tx = tx.clone();
        readers.push(std::thread::spawn(move || {
            let mut r = std::io::BufReader::new(r);
            let mut line = Vec::new();
            let mut byte = [0u8; 4096];
            loop {
                let n = match r.read(&mut byte) { Ok(0) | Err(_) => break, Ok(n) => n };
                for &b in &byte[..n] {
                    if b == b'\n' || b == b'\r' {
                        if !line.is_empty() { let _ = tx.send(String::from_utf8_lossy(&line).to_string()); line.clear(); }
                    } else { line.push(b); }
                }
            }
            if !line.is_empty() { let _ = tx.send(String::from_utf8_lossy(&line).to_string()); }
        }));
    }
    drop(tx);
    for l in rx { on_line(&l); }
    for h in readers { let _ = h.join(); }
    let st = child.wait().map_err(|e| e.to_string())?;
    Ok(st.code().unwrap_or(-1))
}

pub fn open_path(path: &str) -> Result<(), String> {
    let r = unsafe { ShellExecuteW(0, wide("open").as_ptr(), wide(path).as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
    if r > 32 { Ok(()) } else { Err(format!("Could not open:\n{path}")) }
}

pub fn temp_dir(prefix: &str) -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let tag = format!("{:08x}", (nanos as u64 ^ (std::process::id() as u64).rotate_left(17)) as u32);
    let d = join(&std::env::temp_dir().to_string_lossy(), &format!("{prefix}{tag}"));
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn rm_tree(d: &str) { if core::exists_dir(d) { let _ = std::fs::remove_dir_all(d); } }

/// 7-Zip, then WinRAR, then the built-in .zip reader
pub fn extract_archive(arc: &str, dest: &str, sevenzip: &str, winrar: &str, log: &mut dyn FnMut(&str, Option<&str>)) -> bool {
    let _ = std::fs::create_dir_all(dest);
    let sz = resolve(sevenzip);
    if !sz.is_empty() {
        if let Ok((code, out, _)) = run(&sz, &["x".into(), "-y".into(), format!("-o{dest}"), arc.into()]) {
            if code == 0 { return true; }
            let o = out.trim();
            let tail: String = { let c: Vec<char> = o.chars().collect(); c[c.len().saturating_sub(200)..].iter().collect() };
            log(&format!("7-Zip failed on {}: {tail}", core::file_name(arc)), Some("err"));
        }
    }
    let wr = resolve(winrar);
    if !wr.is_empty() {
        if let Ok((code, _, _)) = run(&wr, &["x".into(), "-ibck".into(), "-y".into(), "-o+".into(), arc.into(), format!("{dest}\\")]) {
            if code == 0 { return true; }
            log(&format!("WinRAR failed on {} (code {code})", core::file_name(arc)), Some("err"));
        }
    }
    if core::has_ext(arc, &[".zip"]) {
        let Ok(f) = std::fs::File::open(arc) else { return false };
        let Ok(mut z) = zip::ZipArchive::new(f) else { return false };
        for i in 0..z.len() {
            let Ok(mut e) = z.by_index(i) else { continue };
            let Some(rel) = e.enclosed_name() else { continue };
            let target = std::path::Path::new(dest).join(rel);
            if e.is_dir() { let _ = std::fs::create_dir_all(&target); continue; }
            if let Some(p) = target.parent() { let _ = std::fs::create_dir_all(p); }
            if let Ok(mut out) = std::fs::File::create(&target) { let _ = std::io::copy(&mut e, &mut out); }
        }
        return true;
    }
    false
}

// ------------------------------------------------------------------ subtitle site (copyparty)
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) SubPicker/3.0";

pub struct SiteClient { base: String, pw: String, agent: ureq::Agent }

#[derive(Default, Clone)]
pub struct Group {
    pub files: i64,
    pub size: u64,
    pub sub: BTreeMap<String, i64>,
    /// every file per sub-folder: (file name, size) - shown when a sub-folder is expanded
    pub list: HashMap<String, Vec<(String, u64)>>,
}

const URL_SET: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~');

impl SiteClient {
    pub fn new(url: &str, user: &str, password: &str) -> Result<SiteClient, String> {
        let tls = native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
        let agent = ureq::AgentBuilder::new().tls_connector(Arc::new(tls)).user_agent(UA)
            .timeout_connect(std::time::Duration::from_secs(30)).build();
        let pw = if !user.is_empty() { format!("{user}:{password}") } else { password.to_string() };
        Ok(SiteClient { base: url.trim_end_matches('/').to_string(), pw, agent })
    }

    fn err(e: ureq::Error) -> String {
        match e {
            ureq::Error::Status(code, resp) => {
                let reason = resp.status_text().to_string();
                let body = resp.into_string().unwrap_or_default();
                let body = regex::Regex::new("<[^>]+>").unwrap().replace_all(&body, " ").trim().to_string();
                let body: String = body.chars().take(200).collect();
                format!("HTTP {code}: {}", if body.is_empty() { reason } else { body })
            }
            ureq::Error::Transport(t) => t.to_string(),
        }
    }

    pub fn search(&self, query: &str, n: i64) -> Result<Value, String> {
        let payload = format!("{{\"q\": {}, \"n\": {n}}}", json_quote(query));
        let mut attempt = 0;
        loop {
            let mut r = self.agent.post(&format!("{}/?srch", self.base)).timeout(std::time::Duration::from_secs(60)).set("Content-Type", "text/plain");
            if !self.pw.is_empty() { r = r.set("PW", &self.pw); }
            match r.send_string(&payload) {
                Ok(resp) => {
                    let text = resp.into_string().map_err(|e| e.to_string())?;
                    return Ok(serde_json::from_str(&text).unwrap_or(Value::Object(Map::new())));
                }
                Err(ureq::Error::Status(429, _)) if attempt < 5 => { attempt += 1; std::thread::sleep(std::time::Duration::from_millis(1200)); }   // rate limit
                Err(ureq::Error::Status(401 | 403, _)) => return Err("Login failed - check the username / password in Settings.".into()),
                Err(e) => return Err(SiteClient::err(e)),
            }
        }
    }

    pub fn download(&self, url_path: &str, dst: &str, mut progress: impl FnMut(u64, u64)) -> Result<(), String> {
        let mut r = self.agent.get(&format!("{}{url_path}", self.base)).timeout(std::time::Duration::from_secs(3600));
        if !self.pw.is_empty() { r = r.set("PW", &self.pw); }
        let resp = r.call().map_err(SiteClient::err)?;
        let total: u64 = resp.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(0);
        let mut rd = resp.into_reader();
        let mut fh = std::fs::File::create(dst).map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; 256 * 1024];
        let mut got = 0u64;
        loop {
            let n = rd.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 { break; }
            fh.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            got += n as u64;
            progress(got, total);
        }
        Ok(())
    }

    /// '1698863', '[1698863]', 'tt1234567' -> id search; anything else -> path contains text
    pub fn build_query(text: &str) -> (String, String) {
        let t = text.trim();
        let re = regex::Regex::new(r"(?i)^\[?\s*(tt\d+|\d+)\s*\]?$").unwrap();
        if let Some(c) = re.captures(t) { return (format!("path like *[{}]*", &c[1]), format!("[{}]", &c[1])); }
        let t = t.replace('"', "");
        (format!("path like \"*{t}*\""), t)
    }

    /// Group search hits by the folder whose name contains the needle (the [id] folder)
    pub fn group_hits(hits: &[Value], needle: &str) -> BTreeMap<String, Group> {
        let mut groups: BTreeMap<String, Group> = BTreeMap::new();
        let nl = needle.to_lowercase();
        for h in hits {
            let Some(o) = h.as_object() else { continue };
            let rp_raw = o.get("rp").and_then(|v| v.as_str()).unwrap_or("");
            let rp = percent_encoding::percent_decode_str(rp_raw.split('?').next().unwrap_or("")).decode_utf8_lossy().to_string();
            let parts: Vec<&str> = rp.split('/').collect();
            let mut idx = parts.len() as i64 - 2;
            for i in 0..parts.len().saturating_sub(1) { if parts[i].to_lowercase().contains(&nl) { idx = i as i64; break; } }
            if idx < 0 { idx = 0; }
            let idx = idx as usize;
            let root = parts[..(idx + 1).min(parts.len())].join("/");
            let g = groups.entry(root).or_default();
            g.files += 1;
            let size = o.get("sz").and_then(|v| v.as_u64().or_else(|| v.as_f64().map(|f| f as u64))).unwrap_or(0);
            g.size += size;
            let take = parts.len().saturating_sub(idx + 2);
            let mut subdir = parts.iter().skip(idx + 1).take(take).cloned().collect::<Vec<_>>().join("/");
            if subdir.is_empty() { subdir = "·".into(); }
            *g.sub.entry(subdir.clone()).or_insert(0) += 1;
            g.list.entry(subdir).or_default().push((parts[parts.len() - 1].to_string(), size));
        }
        groups
    }

    pub fn quote(root: &str) -> String {
        root.split('/').map(|s| percent_encoding::utf8_percent_encode(s, URL_SET).to_string()).collect::<Vec<_>>().join("/")
    }
}

#[allow(dead_code)]
pub fn read_lines(p: &str) -> Vec<String> {
    std::fs::File::open(p).map(|f| std::io::BufReader::new(f).lines().map_while(Result::ok).collect()).unwrap_or_default()
}
