// Dialogs and long-running actions: settings, download, extract from MKV / MKS, sync, export, prompts
use crate::app::{After, App, Bus, Msg};
use crate::core::{self, Track};
use crate::services::{self, Cfg, SiteClient};
use crate::theme::{self as th, LogBox};
use crate::win;
use egui::{Align, Align2, Color32, Context, CornerRadius, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, ViewportBuilder, ViewportId};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

// ------------------------------------------------------------------ dialog states
pub struct SettingsDlg {
    pos: Pos2,
    tab: String,
    fields: Vec<(&'static str, &'static str, &'static str, String, Option<bool>)>,   // label, key, kind, value, tool found
    tags: Vec<(String, String)>,
    tags_dir: String,
    cur: Option<usize>,
    edit: Option<TagEdit>,
    theme: String,        // chosen in the Themes tab (applied live)
    theme_orig: String,   // restored on Cancel
}
pub struct TagEdit { orig: Option<String>, code: String, xml: String }

pub struct TrackItem { id: String, lang: String, title: String, info: String, flags: Vec<(&'static str, Color32)>, ext: Option<&'static str>, on: bool, sdh: bool, forced: bool }
pub struct ExtractDlg { pos: Pos2, mkv: String, stem: String, new_dir: String, dest: String, items: Vec<TrackItem>, extract: String }

pub struct TaskDlg { pos: Pos2, title: String, pub prog: f64, pub log: LogBox, pub done: bool }
pub struct ProgDlg { pos: Pos2, title: String, pub text: String }

pub struct SyncDlg {
    pos: Pos2,
    ts: Vec<Track>,
    targets: Vec<Track>,
    n_pgs: usize,
    ref_mode: String,
    ref_path: String,
    ref_idx: usize,
    method: String,
    tool: String,
    out_dir: String,
    pub prog: f64,
    pub prog_busy: bool,
    pub log: LogBox,
    pub running: bool,
    pub count: Option<(usize, usize)>,
    total: usize,
}

pub enum PromptKind { SourceText(Vec<String>), Delay(Vec<String>) }
pub struct Prompt { title: String, label: String, value: String, kind: PromptKind, focus: bool }

const SUB_CODEC_EXT: &[(&str, &str)] = &[("S_TEXT/UTF8", ".srt"), ("S_TEXT/ASCII", ".srt"), ("S_TEXT/ASS", ".ass"),
    ("S_TEXT/SSA", ".ssa"), ("S_TEXT/WEBVTT", ".vtt"), ("S_HDMV/PGS", ".sup")];
fn codec_ext(c: &str) -> Option<&'static str> { SUB_CODEC_EXT.iter().find(|(k, _)| *k == c).map(|(_, e)| *e) }

/// Folder the subtitle tracks of an .mks are extracted to: "<name>" next to the file.
pub fn mks_out_dir(mk: &str) -> String {
    let out = core::join(&core::dir_of(mk), &core::stem(mk));
    if core::exists_file(&out) { format!("{out} Subs") } else { out }
}

fn jstr(v: Option<&Value>) -> String {
    match v { Some(Value::String(s)) => s.clone(), Some(Value::Null) | None => String::new(), Some(x) => x.to_string() }
}
fn jbool(pr: &serde_json::Map<String, Value>, k: &str) -> bool { pr.get(k).and_then(|v| v.as_bool()).unwrap_or(false) }

// ------------------------------------------------------------------ dialog window helpers
/// Dialogs are their own windows. Test hook: SUBPICKER_EMBED_DIALOGS=1 draws them inside the main window
/// instead (so the screenshot hook can capture them).
static EMBED: LazyLock<bool> = LazyLock::new(|| std::env::var("SUBPICKER_EMBED_DIALOGS").map(|v| v == "1").unwrap_or(false));

fn viewport(ctx: &Context, id: &str, title: &str, pos: Pos2, w: f32, h: f32, icon: &Arc<egui::IconData>, modal: bool, body: impl FnMut(&mut Ui)) -> bool {
    let mut body = body;
    if *EMBED {
        egui::Window::new(title).id(egui::Id::new(("embed", id))).order(egui::Order::Foreground).collapsible(false).resizable(false)
            .fixed_size([w, h]).fixed_pos(Pos2::new(40.0, 20.0)).title_bar(false)
            .frame(egui::Frame::NONE.fill(th::BG()).stroke(Stroke::new(1.0, th::BORDER())).corner_radius(th::R_CARD))
            .show(ctx, |ui| { ui.set_min_size(Vec2::new(w, h)); ui.set_max_size(Vec2::new(w, h)); body(ui) });
        return false;
    }
    let b = ViewportBuilder::default().with_title(title).with_inner_size([w, h]).with_min_inner_size([w.min(420.0), h.min(280.0)])
        .with_position(pos).with_icon(icon.clone()).with_taskbar(!modal).with_minimize_button(false);
    ctx.show_viewport_immediate(ViewportId::from_hash_of(id), b, |ctx, _class| {
        win::own_window(title, if id == "tagedit" { "Settings" } else { "SubPicker" });
        crate::shot::save(ctx);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(th::BG())).show(ctx, |ui| body(ui));
        ctx.input(|i| i.viewport().close_requested())
    })
}

/// Bring the window that blocks the main one back (also when something minimized it)
pub fn raise_modal(ctx: &Context) {
    for id in ["settings", "tagedit", "progress"] {
        let v = ViewportId::from_hash_of(id);
        if !ctx.input(|i| i.raw.viewports.contains_key(&v)) { continue; }
        ctx.send_viewport_cmd_to(v, egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd_to(v, egui::ViewportCommand::Focus);
    }
}

/// Dialog layout inside the window: 14 margin, title (40 high), card body, footer (buttons never scroll away)
fn dlg_title(ui: &mut Ui, _id: &str, title: &str) {
    let r = ui.max_rect();
    ui.painter().text(Pos2::new(r.left() + 14.0, r.top() + 14.0 + 18.0), Align2::LEFT_CENTER, title, th::title(), th::FG());
}

fn dlg_footer(ui: &mut Ui, _id: &str, h: f32, f: impl FnOnce(&mut Ui)) {
    let r = ui.max_rect();
    ui.data_mut(|d| d.insert_temp(egui::Id::new("dlg_foot_h"), h));
    let fr = Rect::from_min_max(Pos2::new(r.left() + 14.0, r.bottom() - 14.0 - (h - 24.0)), Pos2::new(r.right() - 14.0, r.bottom() - 14.0));
    let mut c = ui.new_child(UiBuilder::new().max_rect(fr).layout(Layout::top_down(Align::Min)));
    f(&mut c);
}

fn dlg_body(ui: &mut Ui, id: &str, scroll: bool, f: impl FnOnce(&mut Ui)) {
    let full = ui.max_rect();
    let h: f32 = ui.data(|d| d.get_temp(egui::Id::new("dlg_foot_h"))).unwrap_or(56.0);
    let r = Rect::from_min_max(Pos2::new(full.left() + 14.0, full.top() + 54.0), Pos2::new(full.right() - 14.0, full.bottom() - h));
    let mut c = th::card(ui, r);
    if scroll {
        egui::ScrollArea::vertical().id_salt(format!("{id}_s")).auto_shrink([false, false]).show(&mut c, |ui| {
            egui::Frame::NONE.inner_margin(egui::Margin::same(14)).show(ui, |ui| { ui.set_width(ui.available_width()); f(ui) });
        });
    } else {
        let mut cc = c.new_child(UiBuilder::new().max_rect(c.max_rect().shrink(14.0)).layout(Layout::top_down(Align::Min)));
        f(&mut cc);
    }
    ui.allocate_rect(full, Sense::hover());
}

fn row_label(ui: &mut Ui, text: &str, w: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::hover());
    ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, text, th::base(), th::FG());
}

impl App {
    fn dlg_pos(&self, ctx: &Context) -> Pos2 {
        let r = ctx.input(|i| i.viewport().outer_rect).unwrap_or(Rect::from_min_size(Pos2::new(100.0, 100.0), Vec2::ZERO));
        r.min + Vec2::new(80.0, 60.0)
    }

    pub fn show_dialogs(&mut self, ctx: &Context) {
        if self.settings.is_some() { self.settings_window(ctx); }
        if self.extract.is_some() { self.extract_window(ctx); }
        if self.task.is_some() { self.task_window(ctx); }
        if self.sync.is_some() { self.sync_window(ctx); }
        if self.progress.is_some() { self.progress_window(ctx); }
        if self.prompt.is_some() { self.prompt_window(ctx); }
    }

    // ================================================================ settings
    pub fn open_settings(&mut self) {
        let rows: [(&str, &str, &str); 15] = [
            ("TOOLS", "", ""),
            ("mkvextract (MKVToolNix)", "mkvextract", "file"), ("batchsync.py", "batchsync", "file"),
            ("alass", "alass", "file"), ("ffsubsync", "ffsubsync", "file"),
            ("7-Zip (7z.exe)", "sevenzip", "file"), ("WinRAR (WinRAR.exe)", "winrar", "file"),
            ("SYNC", "", ""), ("Default sync tool", "sync_tool", "tool"),
            ("SUBTITLE SITE", "", ""),
            ("Site URL", "site_url", ""), ("Username", "site_user", ""), ("Password", "site_pass", "pw"),
            ("FOLDERS", "", ""), ("Default download folder", "download_dir", "dir"),
        ];
        let fields = rows.iter().map(|(l, k, kind)| {
            let v = if k.is_empty() { String::new() } else if *kind == "pw" { Cfg::unprotect(&self.cfg.get(k)) } else { self.cfg.get(k) };
            let ok = if *kind == "file" { Some(!services::resolve(&v).is_empty()) } else { None };
            (*l, *k, *kind, v, ok)
        }).collect();
        let pos = self.dlg_pos(&self.bus_ctx());
        self.settings = Some(SettingsDlg { pos, tab: "general".into(), fields, tags: self.cfg.map("source_tags"), tags_dir: self.cfg.get("tags_dir"), cur: None, edit: None, theme: th::theme_key().to_string(), theme_orig: th::theme_key().to_string() });
    }

    fn bus_ctx(&self) -> Context { self.bus.ctx.clone() }

    fn settings_window(&mut self, ctx: &Context) {
        let pos = self.settings.as_ref().unwrap().pos;
        let icon = self.icon.clone();
        let mut close = false;
        let mut save = false;
        let closed = viewport(ctx, "settings", "Settings", pos, 800.0, 680.0, &icon, true, |dui| {
            let d = self.settings.as_mut().unwrap();
            dlg_title(dui, "set", "Settings");
            dlg_footer(dui, "set", 56.0, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if th::button(ui, "Auto-detect tools").clicked() {
                        let det = Cfg::defaults();
                        for f in d.fields.iter_mut() {
                            if let Some(Value::String(v)) = det.get(f.1) { if !v.is_empty() && f.2 == "file" { f.3 = v.clone(); f.4 = Some(true); } }
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if th::button(ui, "Cancel").clicked() { close = true; }
                        if th::accent_button(ui, "Save").clicked() { save = true; }
                    });
                });
            });
            dlg_body(dui, "set", d.tab == "general", |ui| {
                let mut tab = d.tab.clone();
                if th::seg(ui, &mut tab, &[("general", "General".into()), ("tags", "Source tags".into()), ("themes", "Themes".into())]) { d.tab = tab; }
                ui.add_space(12.0);
                match d.tab.as_str() { "general" => settings_general(ui, d), "themes" => settings_themes(ui, d), _ => settings_tags(ui, d) }
            });
        });
        // the add / change sub-dialog
        if self.settings.as_ref().map(|d| d.edit.is_some()).unwrap_or(false) { self.tag_edit_window(ctx); }
        if save { self.settings_save(); return; }
        if close || closed {
            // Cancel: put back the theme that was active before
            if let Some(d) = self.settings.take() { if d.theme != d.theme_orig { th::set_theme(ctx, &d.theme_orig); } }
        }
    }

    fn settings_save(&mut self) {
        let d = self.settings.take().unwrap();
        for (_, k, kind, v, _) in &d.fields {
            if k.is_empty() { continue; }
            let v = v.trim();
            self.cfg.set(k, &if *kind == "pw" { Cfg::protect(v) } else { v.to_string() });
        }
        let ext = services::resolve(&self.cfg.get("mkvextract"));
        if !ext.is_empty() { let m = services::find_mkv_tool("mkvmerge", &ext); if !m.is_empty() { self.cfg.set("mkvmerge", &m); } }
        self.cfg.set("tags_dir", d.tags_dir.trim());
        self.cfg.set("theme", &d.theme);
        self.cfg.set_map("source_tags", &d.tags);
        if let Err(e) = self.cfg.save() { win::error(&e); }
        if self.dl_dir.is_empty() { self.dl_dir = self.cfg.get("download_dir"); }
        self.refresh();
    }

    fn tag_edit_window(&mut self, ctx: &Context) {
        let pos = self.settings.as_ref().unwrap().pos + Vec2::new(60.0, 80.0);
        let icon = self.icon.clone();
        let title = if self.settings.as_ref().unwrap().edit.as_ref().unwrap().orig.is_none() { "Add source tag" } else { "Change source tag" };
        let mut ok = false;
        let mut cancel = false;
        let closed = viewport(ctx, "tagedit", title, pos, 640.0, 340.0, &icon, true, |dui| {
            let d = self.settings.as_mut().unwrap();
            let tags_dir = d.tags_dir.clone();
            let e = d.edit.as_mut().unwrap();
            dlg_title(dui, "te", title);
            dlg_footer(dui, "te", 56.0, |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if th::button(ui, "Cancel").clicked() { cancel = true; }
                    if th::accent_button(ui, "OK").clicked() { ok = true; }
                });
            });
            dlg_body(dui, "te", false, |ui| {
                ui.horizontal(|ui| {
                    row_label(ui, "Provider code", 120.0);
                    th::field(ui, &mut e.code, 260.0, "", false, th::base());
                    ui.add_space(8.0);
                    if !e.code.trim().is_empty() { th::label(ui, &format!("→ {}", core::provider_label(&e.code)), th::ACCENT(), th::base()); }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    row_label(ui, "Source tag XML", 120.0);
                    let w = ui.available_width() - th::btn_w(ui, "Browse…", false) - 6.0;
                    th::field(ui, &mut e.xml, w, "", false, th::base());
                    ui.add_space(6.0);
                    if th::browse(ui).clicked() {
                        if let Some(f) = win::file("Source tag XML", &[("Matroska tags XML", &["xml"]), ("All files", &[])], &tags_dir) {
                            if let Some(c) = core::TAG_FILE_RE.captures(&core::file_name(&f)) { if e.code.trim().is_empty() { e.code = c[1].trim().to_string(); } }
                            e.xml = f;
                        }
                    }
                });
                ui.add_space(10.0);
                th::wrap_muted(ui, "The code is the provider tag as it appears in subtitle names, e.g. FLMN in Movie.FLMN.WEB.es.srt.", th::small());
            });
        });
        let d = self.settings.as_mut().unwrap();
        if ok {
            let e = d.edit.as_ref().unwrap();
            let c = e.code.trim().to_string();
            let x = e.xml.trim().trim_matches('"').to_string();
            if c.is_empty() || x.is_empty() { win::warn("Enter the provider code and choose the XML file."); return; }
            if !core::exists_file(&x) { win::warn(&format!("File not found:\n{x}")); return; }
            if let Some(o) = &e.orig { d.tags.retain(|(k, _)| k != o); }
            d.tags.retain(|(k, _)| k.to_lowercase() != c.to_lowercase());
            d.tags.push((c, x));
            d.edit = None;
        } else if cancel || closed { d.edit = None; }
    }

    // ================================================================ download
    pub fn dl_search(&mut self) {
        let text = self.dl_query.trim().to_string();
        if text.is_empty() { return; }
        let (query, needle) = SiteClient::build_query(&text);
        let url = self.cfg.get("site_url").trim().to_string();
        let user = self.cfg.get("site_user");
        let pass = Cfg::unprotect(&self.cfg.get("site_pass"));
        self.dl_searching = true;
        self.dl_info = "Searching…".into();
        let bus = self.bus.clone();
        std::thread::spawn(move || {
            let r = (|| -> Result<_, String> {
                if url.is_empty() { return Err("Set the site URL in Settings.".into()); }
                let res = SiteClient::new(&url, &user, &pass)?.search(&query, 5000)?;
                let hits = res.get("hits").and_then(|h| h.as_array()).cloned().unwrap_or_default();
                let groups = SiteClient::group_hits(&hits, &needle);
                let trunc = res.get("trunc").and_then(|t| t.as_bool()).unwrap_or(false);
                Ok((groups, trunc, needle))
            })();
            bus.send(Msg::DlSearch(r));
        });
    }

    pub fn dl_start(&mut self) {
        let roots: Vec<String> = self.dl_groups.keys().filter(|k| self.dl_sel.get(*k).copied().unwrap_or(false)).cloned().collect();
        if roots.is_empty() { win::info("Search first and tick at least one folder."); return; }
        let base_dir = self.dl_dir.trim().to_string();
        if base_dir.is_empty() { win::warn("Choose where to download."); return; }
        if self.cfg.get("download_last") != base_dir { self.cfg.set("download_last", &base_dir); let _ = self.cfg.save(); }   // remembered for next time
        static BAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"[<>:"/\\|?*]"#).unwrap());
        let mut name = BAD.replace_all(roots[0].rsplit('/').next().unwrap_or(""), "_").trim().to_string();
        if name.is_empty() { name = "subtitles".into(); }
        let target = core::join(&base_dir, &name);
        self.dl_running = true;
        self.dl_prog = 0.0;
        self.dl_log.clear();
        let open_after = self.dl_open;
        let bus = self.bus.clone();
        let site = (self.cfg.get("site_url").trim().to_string(), self.cfg.get("site_user"), Cfg::unprotect(&self.cfg.get("site_pass")));
        let tools = (self.cfg.get("sevenzip"), self.cfg.get("winrar"));
        std::thread::spawn(move || dl_run(bus, roots, target, open_after, site, tools));
    }

    // ================================================================ extract from MKV
    fn mkv_tools(&mut self) -> Option<(String, String)> {
        let mut extract = services::resolve(&self.cfg.get("mkvextract"));
        if extract.is_empty() { extract = services::find_mkv_tool("mkvextract", ""); }
        if extract.is_empty() {
            win::info("MKVToolNix was not found.\n\nPlease locate mkvextract.exe (usually in C:\\Program Files\\MKVToolNix). You can also set it in Settings.");
            extract = win::file("Locate mkvextract.exe", &[("mkvextract", &["exe"]), ("All files", &[])], "").unwrap_or_default();
        }
        let mut merge = services::resolve(&self.cfg.get("mkvmerge"));
        if merge.is_empty() && !extract.is_empty() { merge = services::find_mkv_tool("mkvmerge", &extract); }
        if extract.is_empty() || merge.is_empty() {
            if !extract.is_empty() { win::warn("mkvmerge.exe was not found next to mkvextract.exe."); }
            return None;
        }
        if self.cfg.get("mkvextract") != extract || self.cfg.get("mkvmerge") != merge {
            self.cfg.set("mkvextract", &extract);
            self.cfg.set("mkvmerge", &merge);
            let _ = self.cfg.save();
        }
        Some((merge, extract))
    }

    /// Extract subtitle tracks from any MKV - into a folder you choose (default: next to the MKV)
    pub fn extract_from_mkv(&mut self, mkv: Option<String>) {
        let mkv = match mkv { Some(m) => m, None => match win::file("Video with subtitle tracks", &[("Matroska", &["mkv", "mks", "mka"]), ("All files", &[])], "") { Some(m) => m, None => return } };
        let Some((merge, extract)) = self.mkv_tools() else { return };
        let info: Value = match services::run(&merge, &["-J".into(), mkv.clone()]).ok().and_then(|(_, out, _)| serde_json::from_str(&out).ok()) {
            Some(v @ Value::Object(_)) => v,
            _ => { win::error("mkvmerge could not read the file."); return; }
        };
        let tracks: Vec<&serde_json::Map<String, Value>> = info.get("tracks").and_then(|t| t.as_array()).map(|a| a.iter().filter_map(|t| t.as_object())
            .filter(|t| jstr(t.get("type")) == "subtitles").collect()).unwrap_or_default();
        if tracks.is_empty() { win::info("This file has no subtitle tracks."); return; }
        let empty = serde_json::Map::new();
        let items = tracks.iter().map(|t| {
            let pr = t.get("properties").and_then(|p| p.as_object()).unwrap_or(&empty);
            let p = |k: &str| jstr(pr.get(k));
            let ext = codec_ext(&p("codec_id"));
            let lang = if !p("language_ietf").is_empty() { p("language_ietf") } else if !p("language").is_empty() { p("language") } else { "und".into() };
            let mut info2 = vec![if t.contains_key("codec") { jstr(t.get("codec")) } else { p("codec_id") }];
            let lines = if !p("tag_number_of_frames").is_empty() { p("tag_number_of_frames") } else { p("num_index_entries") };
            if let Ok(ln) = lines.parse::<i64>() { if ln > 0 { info2.push(if ext == Some(".sup") { format!("{} images", core::fmt_n0(ln)) } else { format!("{} lines", core::fmt_n0(ln)) }); } }
            if let Ok(nb) = p("tag_number_of_bytes").parse::<i64>() { info2.push(format!("{} KB", core::fmt_n0((nb as f64 / 1024.0).round() as i64))); }
            if ext.is_none() { info2.push("not supported - cannot be extracted".into()); }
            let mut flags = vec![];
            if jbool(pr, "default_track") { flags.push(("DEFAULT", th::OK())); }
            if jbool(pr, "forced_track") { flags.push(("FORCED", th::EDIT())); }
            if jbool(pr, "flag_hearing_impaired") { flags.push(("SDH", th::ACCENT())); }
            let title = core::lang_display(&lang) + &(if !p("track_name").is_empty() { format!("  —  {}", p("track_name")) } else { String::new() });
            TrackItem { id: jstr(t.get("id")), lang, title, info: info2.join("  ·  "), flags, ext, on: ext.is_some(),
                        sdh: jbool(pr, "flag_hearing_impaired"), forced: jbool(pr, "forced_track") }
        }).collect();
        let stem = core::stem(&mkv);
        let full = std::path::absolute(&mkv).map(|p| p.to_string_lossy().to_string()).unwrap_or(mkv.clone());
        let mut new_dir = core::join(&core::dir_of(&full), &stem);
        if core::exists_file(&new_dir) { new_dir += " Subs"; }
        let pos = self.dlg_pos(&self.bus_ctx());
        // with a folder open the tracks are added to it
        let dest = if self.folder.is_empty() { new_dir.clone() } else { self.folder.clone() };
        self.extract = Some(ExtractDlg { pos, mkv, stem, dest, new_dir, items, extract });
    }

    fn extract_window(&mut self, ctx: &Context) {
        let pos = self.extract.as_ref().unwrap().pos;
        let icon = self.icon.clone();
        let folder = self.folder.clone();
        let mut close = false;
        let mut go = false;
        let closed = viewport(ctx, "extract", "Extract subtitle tracks", pos, 860.0, 680.0, &icon, false, |dui| {
            let d = self.extract.as_mut().unwrap();
            let n = d.items.iter().filter(|i| i.ext.is_some() && i.on).count();
            dlg_title(dui, "ex", "Extract subtitle tracks");
            dlg_footer(dui, "ex", 102.0, |ui| {
                // save to: editable path
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.add_space(2.0);
                    th::head(ui, "Save to");
                    ui.add_space(4.0);
                    let right = 6.0 + th::btn_w(ui, "Browse…", false) + 6.0 + th::btn_w(ui, "Next to MKV", false) + if folder.is_empty() { 0.0 } else { 6.0 + th::btn_w(ui, "Open folder", false) };
                    let w = (ui.available_width() - right).max(150.0);
                    th::field(ui, &mut d.dest, w, "", false, th::base());
                    if th::browse(ui).clicked() {
                        let cur = d.dest.trim().to_string();
                        if let Some(x) = win::folder("Save extracted subtitles to", if core::exists_dir(&cur) { &cur } else { &d.mkv }) { d.dest = x; }
                    }
                    if th::button(ui, "Next to MKV").clicked() { d.dest = d.new_dir.clone(); }
                    if !folder.is_empty() && th::button(ui, "Open folder").clicked() { d.dest = folder.clone(); }
                });
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if th::button(ui, "Cancel").clicked() { close = true; }
                    let label = if n > 0 { format!("Extract {n} track{}", if n != 1 { "s" } else { "" }) } else { "Extract".into() };
                    if th::button_ex(ui, &label, true, n > 0, 80.0).clicked() { go = true; }
                });
            });
            dlg_body(dui, "ex", true, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    th::label(ui, &format!("{} subtitle track{}", d.items.len(), if d.items.len() != 1 { "s" } else { "" }), th::FG(), th::bold());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if th::button(ui, "None").clicked() { for i in d.items.iter_mut() { if i.ext.is_some() { i.on = false; } } }
                        if th::button(ui, "All").clicked() { for i in d.items.iter_mut() { if i.ext.is_some() { i.on = true; } } }
                        let w = ui.available_width() - 8.0;
                        let (r, _) = ui.allocate_exact_size(Vec2::new(w.max(10.0), 32.0), Sense::hover());
                        th::cell_text(ui, r, &format!("  ·  {}", core::file_name(&d.mkv)), th::base(), th::MUTED(), false);
                    });
                });
                ui.add_space(8.0);
                ui.spacing_mut().item_spacing.y = 3.0;
                let w = ui.available_width().max(500.0);
                for it in d.items.iter_mut() { track_card(ui, it, w); }
            });
        });
        if go { self.extract_go(); return; }
        if close || closed { self.extract = None; }
    }

    fn extract_go(&mut self) {
        let d = self.extract.take().unwrap();
        let todo: Vec<&TrackItem> = d.items.iter().filter(|i| i.ext.is_some() && i.on).collect();
        let raw = d.dest.trim().trim_matches('"').to_string();
        if raw.is_empty() { win::info("Choose a folder to save to."); self.extract = Some(d); return; }
        // %VAR% in the path
        let mut out_dir = raw.clone();
        for (k, v) in std::env::vars() { out_dir = out_dir.replace(&format!("%{k}%"), &v); }
        let mkv_dir = core::dir_of(&std::path::absolute(&d.mkv).map(|p| p.to_string_lossy().to_string()).unwrap_or(d.mkv.clone()));
        if !std::path::Path::new(&out_dir).is_absolute() { out_dir = core::join(&mkv_dir, &out_dir); }
        out_dir = std::path::absolute(&out_dir).map(|p| p.to_string_lossy().to_string()).unwrap_or(out_dir);
        let out_dir = { let t = out_dir.trim_end_matches('\\'); if t.ends_with(':') { format!("{t}\\") } else { t.to_string() } };
        let into_open = !self.folder.is_empty() && core::eq_ic(&out_dir, &self.folder);
        if todo.is_empty() { return; }
        if let Err(e) = std::fs::create_dir_all(&out_dir) { win::error(&format!("Could not create the folder:\n{out_dir}\n\n{e}")); return; }
        let mut specs = vec![];
        let mut outs = vec![];
        for it in todo {
            let fl = format!("{}{}", if it.sdh { "[sdh]" } else { "" }, if it.forced { "[forced]" } else { "" });
            let o = core::unique_path(&core::join(&out_dir, &format!("{}_track{}_[{}]{fl}{}", d.stem, it.id, it.lang, it.ext.unwrap())));
            specs.push(format!("{}:{o}", it.id));
            outs.push(o);
        }
        let mut args = vec!["--gui-mode".to_string(), d.mkv.clone(), "tracks".into()];
        args.extend(specs);
        self.run_task("Extracting subtitle tracks", d.extract.clone(), args, outs, into_open, out_dir);
    }

    /// Run a command in the background with a progress window.
    fn run_task(&mut self, title: &str, exe: String, args: Vec<String>, outs: Vec<String>, into_open: bool, out_dir: String) {
        let pos = self.dlg_pos(&self.bus_ctx());
        self.task = Some(TaskDlg { pos, title: title.into(), prog: 0.0, log: LogBox::default(), done: false });
        let bus = self.bus.clone();
        std::thread::spawn(move || {
            static PROG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"#GUI#progress (\d+)%").unwrap());
            let rc = services::run_lines(&exe, &args, None, |line| {
                if let Some(c) = PROG.captures(line) { bus.send(Msg::TaskProg(c[1].parse().unwrap_or(0.0))); }
                else if !line.trim().is_empty() && !line.starts_with("#GUI#") { bus.send(Msg::TaskLog(line.to_string(), None)); }
            });
            let rc = match rc { Ok(c) => c, Err(e) => { bus.send(Msg::TaskLog(e, Some("err"))); -1 } };
            let ok = rc == 0 || rc == 1;
            bus.send(Msg::TaskLog(if ok { "Done.".into() } else { format!("Failed (exit code {rc}).") }, Some(if ok { "ok" } else { "err" })));
            bus.send(Msg::TaskDone { ok, outs, into_open, out_dir });
        });
    }

    fn task_window(&mut self, ctx: &Context) {
        let d = self.task.as_ref().unwrap();
        let (pos, title) = (d.pos, d.title.clone());
        let icon = self.icon.clone();
        let mut close = false;
        let closed = viewport(ctx, "task", &title, pos, 720.0, 400.0, &icon, false, |dui| {
            let d = self.task.as_mut().unwrap();
            dlg_title(dui, "tk", &title);
            dlg_footer(dui, "tk", 56.0, |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { if th::button_ex(ui, "Close", false, d.done, 80.0).clicked() { close = true; } });
            });
            dlg_body(dui, "tk", false, |ui| {
                let w = ui.available_width();
                th::progress(ui, d.prog, false, w);
                ui.add_space(10.0);
                d.log.show(ui, "tklog");
            });
        });
        if close || closed { self.task = None; }
    }

    // ================================================================ MKS
    /// Open one .mks: its subtitle tracks are extracted (once) and only those are opened.
    pub fn open_mks(&mut self, mk: &str) {
        let mk = std::path::absolute(services::long_name(mk)).map(|p| p.to_string_lossy().to_string()).unwrap_or(mk.to_string());
        if self.extract_mks(vec![mk.clone()]) { self.after = Some(After::OpenMks(mk)); return; }
        let out = mks_out_dir(&mk);
        if core::exists_dir(&out) && !core::list_subs(&out).is_empty() { self.load_folder(&out, false, &[], false); self.show_page("pick"); }
    }

    /// Extract the .mks files not done before, with a small progress window. true = work started.
    fn extract_mks(&mut self, all: Vec<String>) -> bool {
        let mks: Vec<String> = all.into_iter().filter(|mk| { let o = mks_out_dir(mk); !(core::exists_dir(&o) && !core::list_subs(&o).is_empty()) }).collect();
        if mks.is_empty() { return false; }
        let Some((merge, extract)) = self.mkv_tools() else { return false };
        let pos = self.dlg_pos(&self.bus_ctx());
        self.progress = Some(ProgDlg { pos, title: "Extracting subtitle tracks".into(), text: String::new() });
        let bus = self.bus.clone();
        std::thread::spawn(move || {
            let mut problems = vec![];
            for (i, mk) in mks.iter().enumerate() {
                bus.send(Msg::ProgText(format!("{}{}", if mks.len() > 1 { format!("{} / {}   ", i + 1, mks.len()) } else { String::new() }, core::file_name(mk))));
                let stem = core::stem(mk);
                let out_dir = mks_out_dir(mk);
                let r = (|| -> Result<Option<String>, String> {
                    let (_, out, _) = services::run(&merge, &["-J".into(), mk.clone()])?;
                    let info: Value = serde_json::from_str(&out).unwrap_or(Value::Null);
                    let empty = serde_json::Map::new();
                    let mut specs = vec![];
                    for t in info.get("tracks").and_then(|t| t.as_array()).cloned().unwrap_or_default() {
                        let Some(t) = t.as_object() else { continue };
                        if jstr(t.get("type")) != "subtitles" { continue; }
                        let pr = t.get("properties").and_then(|p| p.as_object()).unwrap_or(&empty);
                        let Some(ext) = codec_ext(&jstr(pr.get("codec_id"))) else { continue };
                        let p = |k: &str| jstr(pr.get(k));
                        let lang = if !p("language_ietf").is_empty() { p("language_ietf") } else if !p("language").is_empty() { p("language") } else { "und".into() };
                        let fl = format!("{}{}", if jbool(pr, "flag_hearing_impaired") { "[sdh]" } else { "" }, if jbool(pr, "forced_track") { "[forced]" } else { "" });
                        let id = jstr(t.get("id"));
                        specs.push(format!("{id}:{}", core::unique_path(&core::join(&out_dir, &format!("{stem}_track{id}_[{lang}]{fl}{ext}")))));
                    }
                    if specs.is_empty() { return Ok(Some(format!("{}: no subtitle tracks", core::file_name(mk)))); }
                    std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
                    let mut args = vec![mk.clone(), "tracks".into()];
                    args.extend(specs);
                    let (code, o, e) = services::run(&extract, &args)?;
                    if code > 1 { return Ok(Some(format!("{}: mkvextract failed\n{}", core::file_name(mk), (o + &e).trim()))); }
                    Ok(None)
                })();
                match r { Ok(Some(p)) => problems.push(p), Err(e) => problems.push(format!("{}: {e}", core::file_name(mk))), _ => {} }
            }
            bus.send(Msg::ProgDone(problems));
        });
        true
    }

    fn progress_window(&mut self, ctx: &Context) {
        let d = self.progress.as_ref().unwrap();
        let (pos, title, text) = (d.pos, d.title.clone(), d.text.clone());
        let icon = self.icon.clone();
        viewport(ctx, "progress", &title, pos, 620.0, 240.0, &icon, true, |dui| {
            dlg_title(dui, "pg", &title);
            dlg_footer(dui, "pg", 20.0, |_| {});
            dlg_body(dui, "pg", false, |ui| {
                let w = ui.available_width();
                let (r, _) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::hover());
                th::cell_text(ui, r, &text, th::base(), th::FG(), false);
                th::progress(ui, 0.0, true, w);
            });
        });
    }

    // ================================================================ sync
    pub fn sync_dialog(&mut self) {
        let all = self.tracks();
        if all.is_empty() { win::info("No tracks selected on the Pick subtitles page."); return; }
        let ts: Vec<Track> = all.iter().filter(|t| !t.sub.pgs).cloned().collect();              // PGS (image) subs are never synced
        let targets: Vec<Track> = ts.iter().filter(|t| !self.no_sync.contains(&t.path_key)).cloned().collect();
        let n_pgs = all.len() - ts.len();
        if ts.is_empty() { win::info("All tracks are PGS (.sup) - those are not synced.\nUse the DELAY column to shift them instead."); return; }
        if targets.is_empty() { win::info("No track is ticked in the SYNC column.\nTick the tracks to sync (click the SYNC header to tick all)."); return; }
        if self.sync.as_ref().map(|s| s.running).unwrap_or(false) { return; }
        let ref_idx = ts.iter().position(|t| t.sub.base == "en").unwrap_or(0);
        let pos = self.dlg_pos(&self.bus_ctx());
        self.sync = Some(SyncDlg {
            pos, ts, targets, n_pgs, ref_mode: "file".into(), ref_path: String::new(), ref_idx,
            method: if self.cfg.get("sync_method") == "direct" { "direct".into() } else { "batch".into() },
            tool: if self.cfg.get("sync_tool") == "ffsubsync" { "ffsubsync".into() } else { "alass".into() },
            out_dir: core::join(&self.folder, "Synced"), prog: 0.0, prog_busy: false, log: LogBox::default(), running: false, count: None, total: 0,
        });
    }

    fn browse_ref(&self, cur: &str) -> Option<String> {
        let start = if !cur.trim().is_empty() { core::dir_of(cur.trim()) } else { self.cfg.get("ref_dir") };
        const EXTS: &[&str] = &["mkv", "mp4", "m2ts", "ts", "avi", "mov", "webm", "mka", "ac3", "eac3", "ec3", "ac4", "dts", "dtsma", "dtshd", "dtshr", "dtse", "cpt", "thd", "truehd", "mlp", "flac", "aac", "adts", "m4a", "m4b", "alac", "wav", "w64", "rf64", "bwf", "pcm", "lpcm", "aiff", "aif", "aifc", "caf", "au", "snd", "mp3", "mp2", "mp1", "mpa", "opus", "ogg", "oga", "spx", "wma", "ape", "wv", "tta", "tak", "mpc", "ofr", "amr", "awb", "3ga", "ra", "rm", "dsf", "dff", "voc", "gsm", "srt", "ass", "ssa", "vtt"];
        win::file("Reference (video, audio or a synced subtitle)", &[("Video / audio / subtitle", EXTS), ("All files", &[])], &start)
    }

    fn sync_window(&mut self, ctx: &Context) {
        let pos = self.sync.as_ref().unwrap().pos;
        let icon = self.icon.clone();
        let mut close = false;
        let mut start = false;
        let mut browse = false;
        let closed = viewport(ctx, "sync", "Sync subtitles", pos, 840.0, 640.0, &icon, false, |dui| {
            let d = self.sync.as_mut().unwrap();
            dlg_title(dui, "sy", "Sync subtitles");
            dlg_footer(dui, "sy", 56.0, |ui| {
                ui.horizontal(|ui| {
                    // "Synced 12 / 43" on the left of the button bar, updated as each subtitle finishes
                    if let Some((ok, bad)) = d.count {
                        let col = if bad > 0 { th::ERR() } else if ok == d.total { th::OK() } else { th::PILL_FG() };
                        ui.add_space(4.0);
                        th::label(ui, &(format!("Synced {ok} / {}", d.total) + &(if bad > 0 { format!("   ·   {bad} failed") } else { String::new() })), col, th::bold());
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if th::button(ui, "Close").clicked() { close = true; }
                        // while a sync runs the button stays a muted blue "Syncing…"
                        let r = th::button_ex(ui, if d.running { "Syncing…" } else { "Start sync" }, true, !d.running, 80.0);
                        if d.running { r.on_hover_cursor(egui::CursorIcon::Wait); } else if r.clicked() { start = true; }
                    });
                });
            });
            dlg_body(dui, "sy", false, |ui| {
                let lw = 120.0;
                let n_t = d.targets.len();
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(lw, 24.0), Sense::hover());
                    ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, "TRACKS", th::small_bold(), th::MUTED());
                    th::label(ui, &((if n_t == d.ts.len() { format!("All {n_t} tracks") } else { format!("{n_t} of {} tracks (SYNC ticked)", d.ts.len()) })
                        + &(if d.n_pgs > 0 { format!("   ·   {} PGS excluded", d.n_pgs) } else { String::new() })), th::FG(), th::base());
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(lw, 32.0), Sense::hover());
                    ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, "REFERENCE", th::small_bold(), th::MUTED());
                    let mut m = d.ref_mode.clone();
                    if th::seg(ui, &mut m, &[("file", "From PC".into()), ("track", "A track in this list".into())]) { d.ref_mode = m; }
                });
                ui.add_space(6.0);
                if d.ref_mode == "file" {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let w = ui.available_width() - th::btn_w(ui, "Browse…", false) - 6.0;
                        th::field(ui, &mut d.ref_path, w, "", false, th::base());
                        if th::browse(ui).clicked() { browse = true; }
                    });
                } else {
                    let choices: Vec<String> = d.ts.iter().enumerate().map(|(n, t)| format!("#{}  {}  ·  {}  ·  {}  ·  {}", n + 1, t.lang, t.sub.provider, if t.name.is_empty() { "no name" } else { &t.name }, t.sub.name)).collect();
                    let w = ui.available_width();
                    egui::ComboBox::from_id_salt("refcb").width(w - 10.0).selected_text(choices.get(d.ref_idx).cloned().unwrap_or_default())
                        .show_ui(ui, |ui| { for (i, c) in choices.iter().enumerate() { ui.selectable_value(&mut d.ref_idx, i, c); } });
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(lw, 32.0), Sense::hover());
                    ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, "RUN", th::small_bold(), th::MUTED());
                    th::seg(ui, &mut d.method, &[("batch", "Batch sync".into()), ("direct", "Single file".into())]);
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(lw, 32.0), Sense::hover());
                    ui.painter().text(Pos2::new(r.left(), r.center().y), Align2::LEFT_CENTER, "TOOL", th::small_bold(), th::MUTED());
                    th::seg(ui, &mut d.tool, &[("alass", "alass".into()), ("ffsubsync", "ffsubsync".into())]);
                });
                ui.add_space(12.0);
                th::wrap_muted(ui, &format!("Synced copies are written to {} and used for export. Originals are not changed. batchsync.py only handles .srt.", d.out_dir), th::small());
                ui.add_space(8.0);
                let w = ui.available_width();
                th::progress(ui, d.prog, d.prog_busy, w);
                ui.add_space(10.0);
                d.log.show(ui, "sylog");
            });
        });
        if browse { let cur = self.sync.as_ref().unwrap().ref_path.clone(); if let Some(f) = self.browse_ref(&cur) { self.sync.as_mut().unwrap().ref_path = f; } }
        if start { self.sync_start(); }
        if close || closed { self.sync = None; }
    }

    fn sync_start(&mut self) {
        let d = self.sync.as_mut().unwrap();
        if d.running { return; }
        let mut reff;
        if d.ref_mode == "file" {
            reff = d.ref_path.trim().trim_matches('"').to_string();
            if reff.is_empty() {
                let cur = d.ref_path.clone();
                let f = self.browse_ref(&cur);
                let d = self.sync.as_mut().unwrap();
                if let Some(f) = f { d.ref_path = f.clone(); reff = f; } else { return; }
            }
        } else { reff = d.ts[d.ref_idx].src.clone(); }
        if !core::exists_file(&reff) { win::error("Reference file not found."); return; }
        let d = self.sync.as_mut().unwrap();
        if d.ref_mode == "file" { self.cfg.set("ref_dir", &core::dir_of(&std::path::absolute(&reff).map(|p| p.to_string_lossy().to_string()).unwrap_or(reff.clone()))); }
        self.cfg.set("sync_method", &d.method);
        let _ = self.cfg.save();
        let jobs: Vec<Track> = d.targets.iter().filter(|t| !core::eq_ic(&t.src, &reff)).cloned().collect();
        d.running = true;
        d.total = jobs.len();
        d.count = Some((0, 0));
        let bus = self.bus.clone();
        let (tool, method, out_dir) = (d.tool.clone(), d.method.clone(), d.out_dir.clone());
        let paths = (self.cfg.get("alass"), self.cfg.get("ffsubsync"), self.cfg.get("batchsync"));
        std::thread::spawn(move || sync_run(bus, jobs, reff, tool, method, out_dir, paths));
    }

    // ================================================================ prompts (text input)
    pub fn ask_source_text(&mut self, paths: Vec<String>) {
        if paths.is_empty() { return; }
        let cur = self.track_of(&paths[0]).map(|t| t.tags).unwrap_or_default();
        self.prompt = Some(Prompt { title: "Source tag".into(), label: format!("Source text for {} track(s):", paths.len()),
            value: if core::is_xml_path(&cur) { String::new() } else { cur }, kind: PromptKind::SourceText(paths), focus: true });
    }

    pub fn ask_delay(&mut self, paths: Vec<String>) {
        if paths.is_empty() { return; }
        let cur = self.track_of(&paths[0]).map(|t| t.delay).unwrap_or(0);
        self.prompt = Some(Prompt { title: "Delay".into(), label: format!("Delay in ms for {} track(s) (negative = earlier):", paths.len()),
            value: cur.to_string(), kind: PromptKind::Delay(paths), focus: true });
    }

    fn prompt_window(&mut self, ctx: &Context) {
        let mut ok = false;
        let mut cancel = false;
        let p = self.prompt.as_mut().unwrap();
        egui::Window::new(p.title.clone()).id(egui::Id::new("prompt")).order(egui::Order::Foreground).collapsible(false).resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0]).fixed_size([460.0, 120.0])
            .frame(egui::Frame::NONE.fill(th::PANEL()).stroke(Stroke::new(1.0, th::BORDER())).corner_radius(th::R_CARD).inner_margin(egui::Margin::same(16)))
            .show(ctx, |ui| {
                th::label(ui, &p.title, th::FG(), th::bold());
                ui.add_space(8.0);
                th::label(ui, &p.label, th::FG(), th::base());
                ui.add_space(6.0);
                let r = th::field(ui, &mut p.value, 428.0, "", false, th::base());
                if p.focus { r.request_focus(); p.focus = false; }
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) { ok = true; }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) { cancel = true; }
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if th::button(ui, "Cancel").clicked() { cancel = true; }
                    if th::accent_button(ui, "OK").clicked() { ok = true; }
                });
            });
        if cancel { self.prompt = None; return; }
        if !ok { return; }
        let p = self.prompt.take().unwrap();
        match p.kind {
            PromptKind::SourceText(paths) => {
                let v = p.value.trim().to_string();
                if !v.is_empty() { self.set_override(&paths, |o| o.tags = Some(v.clone())); } else { self.clear_tags(paths); }
            }
            PromptKind::Delay(paths) => match p.value.trim().parse::<i64>() {
                Ok(ms) => self.set_override(&paths, |o| o.delay = Some(ms)),
                Err(_) => win::error("Delay must be a whole number of milliseconds."),
            },
        }
    }

    // ================================================================ export
    pub fn export(&mut self) {
        let tracks = self.tracks();
        if tracks.is_empty() { win::info("Nothing selected."); return; }
        let outp = self.out_path.trim().to_string();
        if outp.is_empty() { win::warn("Choose where to export first."); return; }
        if self.fmt == "srt" { self.export_srt(tracks, &outp); } else { self.export_mkv(tracks, outp); }
    }

    fn export_srt(&mut self, tracks: Vec<Track>, outp: &str) {
        let full = std::path::absolute(outp).map(|p| p.to_string_lossy().trim_end_matches('\\').to_string()).unwrap_or(outp.to_string());
        if core::eq_ic(&full, &self.folder) { win::warn("The export folder must differ from the source folder."); return; }
        let plan: Vec<(&Track, String)> = tracks.iter().enumerate().map(|(i, t)| (t, if self.num_chk { format!("{:02}.{}", i + 1, t.sub.name) } else { t.sub.name.clone() })).collect();
        if let Err(e) = std::fs::create_dir_all(outp) { win::error(&format!("Could not create the folder:\n{outp}\n\n{e}")); return; }
        let existing = plan.iter().filter(|(_, n)| core::exists_file(&core::join(outp, n))).count();
        if existing > 0 && !win::yes_no(&format!("{existing} file(s) already exist in the export folder.\nOverwrite them?")) { return; }
        let mut shifted = 0;
        for (t, name) in &plan {
            let dst = core::join(outp, name);
            let r = if t.delay != 0 && t.src.to_lowercase().ends_with(".sup") { shifted += 1; core::shift_pgs(&t.src, &dst, t.delay) }
                    else if t.delay != 0 { shifted += 1; core::shift_file(&t.src, &dst, t.delay) }
                    else { std::fs::copy(&t.src, &dst).map(|_| ()) };
            if let Err(e) = r { win::error(&format!("Could not write:\n{dst}\n\n{e}")); return; }
        }
        self.remember_export_dir(outp);
        let msg = format!("Copied {} file(s) to:\n{outp}", plan.len()) + &(if shifted > 0 { format!("\n\nDelay applied to {shifted} file(s).") } else { String::new() });
        if win::yes_no(&format!("{msg}\n\nOpen the folder?")) { let _ = services::open_path(outp); }
    }

    fn get_mkvmerge(&mut self) -> Option<String> {
        let exe = services::resolve(&self.cfg.get("mkvmerge"));
        if !exe.is_empty() { return Some(exe); }
        win::info("mkvmerge.exe (MKVToolNix) was not found. Please locate it.");
        let f = win::file("Locate mkvmerge.exe", &[("mkvmerge", &["exe"]), ("All files", &[])], "")?;
        self.cfg.set("mkvmerge", &f);
        let _ = self.cfg.save();
        Some(f)
    }

    fn export_mkv(&mut self, tracks: Vec<Track>, mut outp: String) {
        let fmt = self.fmt.clone();
        if !core::has_ext(&outp, &[".mks", ".mkv"]) { outp = format!("{outp}.{fmt}"); self.out_path = outp.clone(); }
        let mut missing: Vec<String> = tracks.iter().map(|t| t.tags.clone()).filter(|v| v.to_lowercase().ends_with(".xml") && !core::exists_file(v)).collect();
        missing.dedup();
        if !missing.is_empty() { win::error(&format!("Tags file not found:\n{}", missing.join("\n"))); return; }
        let Some(exe) = self.get_mkvmerge() else { return };
        if core::exists_file(&outp) && !win::yes_no(&format!("{outp}\nalready exists. Overwrite it?")) { return; }
        let full = std::path::absolute(&outp).map(|p| p.to_string_lossy().to_string()).unwrap_or(outp.clone());
        let _ = std::fs::create_dir_all(core::dir_of(&full));
        let tmp = services::temp_dir("subpicker_");
        let r = (|| -> Result<(i32, String, String), String> {
            let mut tag_files: HashMap<String, String> = HashMap::new();
            let mut made: HashMap<String, String> = HashMap::new();
            for t in &tracks {
                let v = &t.tags;
                if v.is_empty() { continue; }
                if core::is_xml_path(v) { tag_files.insert(t.path_key.clone(), v.clone()); }
                else {                                                      // raw text -> generated Source tags XML
                    if !made.contains_key(v) {
                        let f = core::join(&tmp, &format!("source_{}.xml", made.len() + 1));
                        std::fs::write(&f, core::source_xml(v)).map_err(|e| e.to_string())?;
                        made.insert(v.clone(), f);
                    }
                    tag_files.insert(t.path_key.clone(), made[v].clone());
                }
            }
            let opt = core::join(&tmp, "options.json");
            let args = mkv_args(&tracks, &outp, &tag_files);
            let json = format!("[{}]", args.iter().map(|a| services::json_quote(&services::short_arg(a))).collect::<Vec<_>>().join(", "));
            std::fs::write(&opt, json).map_err(|e| e.to_string())?;
            services::run(&exe, &["--output-charset".into(), "UTF-8".into(), format!("@{opt}")])
        })();
        services::rm_tree(&tmp);
        let (code, stdout, _) = match r { Ok(x) => x, Err(e) => { win::error(&format!("Could not run mkvmerge:\n{e}")); return; } };
        let lines: Vec<&str> = stdout.split('\n').map(|l| l.trim_end_matches('\r')).filter(|l| !l.trim().is_empty() && !l.starts_with("Progress")).collect();
        if code == 0 || code == 1 {
            self.remember_export_dir(&core::dir_of(&full));
            let mut msg = format!("Created {}\n{} subtitle tracks", core::file_name(&outp), tracks.len());
            let warns: Vec<&str> = lines.iter().filter(|l| l.contains("arning")).take(6).copied().collect();
            if !warns.is_empty() { msg += &format!("\n\nWarnings:\n{}", warns.join("\n")); }
            if win::yes_no(&format!("{msg}\n\nOpen the folder?")) { let _ = services::open_path(&core::dir_of(&full)); }
        } else {
            win::error(&format!("mkvmerge failed:\n\n{}", lines[lines.len().saturating_sub(8)..].join("\n")));
        }
    }
}

fn mkv_args(tracks: &[Track], outp: &str, tag_files: &HashMap<String, String>) -> Vec<String> {
    let mut a = vec!["--output".to_string(), outp.to_string()];
    let yn = |b: bool| if b { "yes" } else { "no" };
    for t in tracks {
        if let Some(tf) = tag_files.get(&t.path_key) { a.push("--tags".into()); a.push(format!("0:{tf}")); }
        a.push("--language".into()); a.push(format!("0:{}", t.lang));
        if !t.name.is_empty() { a.push("--track-name".into()); a.push(format!("0:{}", t.name)); }
        for (k, v) in [("--default-track-flag", t.default), ("--forced-display-flag", t.forced), ("--hearing-impaired-flag", t.sdh)] { a.push(k.into()); a.push(format!("0:{}", yn(v))); }
        if t.delay != 0 { a.push("--sync".into()); a.push(format!("0:{}", t.delay)); }
        if t.src.to_lowercase().ends_with(".srt") { a.push("--sub-charset".into()); a.push("0:UTF-8".into()); }
        a.push(t.src.clone());
    }
    a
}

// ------------------------------------------------------------------ settings pages
fn settings_general(ui: &mut Ui, d: &mut SettingsDlg) {
    let lw = 190.0;
    let mut first = true;
    for f in d.fields.iter_mut() {
        if f.1.is_empty() {
            ui.add_space(if first { 0.0 } else { 14.0 });
            th::head(ui, f.0);
            ui.add_space(6.0);
            first = false;
            continue;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            row_label(ui, f.0, lw);
            if f.2 == "tool" {
                if f.3 != "ffsubsync" { f.3 = "alass".into(); }
                th::seg(ui, &mut f.3, &[("alass", "alass".into()), ("ffsubsync", "ffsubsync".into())]);
                return;
            }
            let extra = match f.2 { "file" | "dir" => 6.0 + th::btn_w(ui, "Browse…", false) + 28.0, _ => 28.0 };
            let w = (ui.available_width() - extra).max(150.0);
            th::field(ui, &mut f.3, w, "", f.2 == "pw", th::base());
            if f.2 == "file" || f.2 == "dir" {
                ui.add_space(6.0);
                if th::browse(ui).clicked() {
                    let p = if f.2 == "dir" { win::folder(f.0, &f.3) } else { win::file(f.0, &[("All files", &[])], &f.3) };
                    if let Some(p) = p { f.3 = p; if f.2 == "file" { f.4 = Some(true); } }
                }
            }
            if let Some(ok) = f.4 {
                ui.add_space(8.0);
                th::label(ui, if ok { "✔" } else { "✘" }, if ok { th::OK() } else { th::ERR() }, th::bold());
            }
        });
        ui.add_space(6.0);
    }
    ui.add_space(8.0);
    th::wrap_muted(ui, &format!("Tools found on PATH or installed (MKVToolNix) are filled in automatically; mkvmerge is taken from the same folder as mkvextract, and Python is found on its own. The password is stored encrypted for your Windows account in {}", Cfg::path()), th::small());
}

fn settings_tags(ui: &mut Ui, d: &mut SettingsDlg) {
    let scan = |d: &mut SettingsDlg, quiet: bool| {
        let dir = d.tags_dir.trim().to_string();
        if !core::exists_dir(&dir) { if !quiet { win::warn("Choose an existing tags folder first."); } return; }
        let added = core::merge_tag_files(&mut d.tags, &dir);
        d.cur = None;
        if !quiet { win::info(&if added.is_empty() { "No new source tag files.".to_string() } else { format!("{} source tag file(s) added:\n{}", added.len(), added.join(", ")) }); }
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        row_label(ui, "Tags folder", 100.0);
        let w = ui.available_width() - 6.0 - th::btn_w(ui, "Browse…", false) - 6.0 - th::btn_w(ui, "Scan", false);
        th::field(ui, &mut d.tags_dir, w, "", false, th::base());
        ui.add_space(6.0);
        if th::browse(ui).clicked() { if let Some(x) = win::folder("Tags folder", &d.tags_dir) { d.tags_dir = x; scan(d, true); } }
        ui.add_space(6.0);
        if th::button(ui, "Scan").clicked() { scan(d, false); }
    });
    ui.add_space(6.0);
    th::wrap_muted(ui, "Files named \"<code> Source Tag.xml\" (e.g. \"iT Source Tag.xml\", \"MEGOGO Source Tag.xml\") are matched to subtitles automatically. The code is the one in subtitle names (FLMN, iT, NF…) or the provider's name.", th::small());
    ui.add_space(8.0);
    // table
    d.tags.sort_by_key(|(k, _)| k.to_lowercase());
    let avail = ui.available_rect_before_wrap();
    let gr = Rect::from_min_size(avail.min, Vec2::new(avail.width(), (avail.height() - 44.0).max(200.0)));
    ui.painter().rect(gr, th::R_CARD as f32, th::PANEL(), Stroke::new(1.0, th::BORDER()), StrokeKind::Inside);
    let mut g = ui.new_child(UiBuilder::new().max_rect(gr.shrink(1.0)).layout(Layout::top_down(Align::Min)));
    let cols = [th::col("CODE", 150.0), th::col("PROVIDER", 160.0), th::colf("SOURCE TAG XML", 300.0, 200.0)];
    let mut clicked: Option<usize> = None;
    let mut dbl: Option<usize> = None;
    let cur = d.cur;
    let tags = d.tags.clone();
    th::grid(&mut g, "tagsgrid", &cols, tags.len(), 30.0, None, |ui, i, cells, rr, resp| {
        th::row_bg(ui, rr, th::PANEL(), cur == Some(i), None);
        let (k, v) = &tags[i];
        let pad = |c: Rect| c.shrink2(Vec2::new(6.0, 0.0));
        th::cell_text(ui, pad(cells[0]), k, th::base(), th::FG(), false);
        th::cell_text(ui, pad(cells[1]), &core::provider_label(k), th::base(), th::FG(), false);
        th::cell_text(ui, pad(cells[2]), v, th::base(), if core::exists_file(v) { th::FG() } else { th::ERR() }, false);
        if resp.clicked() { clicked = Some(i); }
        if resp.double_clicked() { dbl = Some(i); }
    }, |_| {});
    ui.allocate_rect(gr, Sense::hover());
    if let Some(i) = clicked { d.cur = Some(i); }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if th::accent_button(ui, "+ Add new…").clicked() { d.edit = Some(TagEdit { orig: None, code: String::new(), xml: String::new() }); }
        if th::button(ui, "Change…").clicked() { if let Some(i) = d.cur { dbl = Some(i); } }
        if th::button(ui, "Remove").clicked() { if let Some(i) = d.cur { if i < d.tags.len() { d.tags.remove(i); d.cur = None; } } }
    });
    if let Some(i) = dbl { if i < d.tags.len() { let (k, v) = d.tags[i].clone(); d.edit = Some(TagEdit { orig: Some(k.clone()), code: k, xml: v }); } }
}

/// One subtitle track in the Extract dialog: tick box, #id, language badge, name, info, flag badges
fn track_card(ui: &mut Ui, it: &mut TrackItem, w: f32) {
    let supported = it.ext.is_some();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 36.0), if supported { Sense::click() } else { Sense::hover() });
    if supported && resp.clicked() { it.on = !it.on; }
    let ticked = it.on && supported;
    let p = ui.painter();
    p.rect(rect, CornerRadius::same(4), th::FIELD(), Stroke::new(1.0, if ticked { th::ACCENT() } else { th::BORDER() }), StrokeKind::Inside);
    let cy = rect.center().y;
    let mut x = rect.left() + 10.0;
    th::paint_box(ui, Pos2::new(x + 8.0, cy), if ticked { "on" } else { "off" });
    x += 26.0;
    p.text(Pos2::new(x, cy), Align2::LEFT_CENTER, format!("#{}", it.id), th::mono(), th::FAINT());
    x += 40.0;
    let pw = th::text_width(ui, &it.lang, &th::small_bold()) + 10.0;
    let pr = Rect::from_min_size(Pos2::new(x, rect.top() + 8.0), Vec2::new(pw, 20.0));
    p.rect_filled(pr, CornerRadius::same(3), th::PILL_BG());
    p.text(pr.center(), Align2::CENTER_CENTER, &it.lang, th::small_bold(), th::PILL_FG());
    x += pw + 12.0;
    // flag badges on the right
    let mut rx = rect.right() - 10.0;
    for (txt, col) in it.flags.iter().rev() {
        let bw = th::text_width(ui, txt, &th::small_bold()) + 8.0;
        let br = Rect::from_min_size(Pos2::new(rx - bw, rect.top() + 8.0), Vec2::new(bw, 20.0));
        p.rect_filled(br, 0.0, th::PILL_BG());
        p.text(br.center(), Align2::CENTER_CENTER, *txt, th::small_bold(), *col);
        rx -= bw + 4.0;
    }
    let tw = th::text_width(ui, &it.title, &th::bold());
    let avail = rx - x - 8.0;
    th::cell_text(ui, Rect::from_min_max(Pos2::new(x, rect.top()), Pos2::new(x + tw.min(avail), rect.bottom())), &it.title, th::bold(), if supported { th::FG() } else { th::FAINT() }, false);
    x += tw.min(avail) + 14.0;
    if rx - x > 20.0 { th::cell_text(ui, Rect::from_min_max(Pos2::new(x, rect.top()), Pos2::new(rx - 8.0, rect.bottom())), &it.info, th::small(), if supported { th::MUTED() } else { th::ERR() }, false); }
    if supported { resp.on_hover_cursor(egui::CursorIcon::PointingHand); }
}

// ------------------------------------------------------------------ background work
fn dl_run(bus: Bus, roots: Vec<String>, target: String, open_after: bool, site: (String, String, String), tools: (String, String)) {
    let log = |t: &str, g: Option<&'static str>| bus.send(Msg::DlLog(t.to_string(), g));
    let mut added = 0usize;
    let mut learned: Vec<(String, String)> = vec![];
    let r = (|| -> Result<(), String> {
        if site.0.is_empty() { return Err("Set the site URL in Settings.".into()); }
        let client = SiteClient::new(&site.0, &site.1, &site.2)?;
        std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        let tmp = services::temp_dir("subpicker_dl_");
        let res = (|| -> Result<(), String> {
            for (n0, root) in roots.iter().enumerate() {
                let n = n0 + 1;
                let name = root.rsplit('/').next().unwrap_or(root).to_string();
                log(&format!("[{n}/{}] Downloading {root}", roots.len()), Some("head"));
                let zpath = core::join(&tmp, &format!("{n}.zip"));
                let url = format!("/{}/?zip", SiteClient::quote(root));
                let total_roots = roots.len();
                let b2 = bus.clone();
                let mut last = std::time::Instant::now() - std::time::Duration::from_secs(1);
                client.download(&url, &zpath, |got, total| {
                    if last.elapsed().as_millis() < 80 { return; }
                    last = std::time::Instant::now();
                    let frac = if total > 0 { got as f64 / total as f64 } else { 0.5 };
                    b2.send(Msg::DlProg(((n - 1) as f64 + frac) / total_roots as f64 * 100.0));
                    b2.send(Msg::DlInfo(format!("Downloading {name}: {:.1} MB", got as f64 / 1048576.0)));
                })?;
                let zl = std::fs::metadata(&zpath).map(|m| m.len()).unwrap_or(0);
                log(&format!("    zip {:.0} KB, extracting…", zl as f64 / 1024.0), None);
                let xdir = core::join(&tmp, &format!("x{n}"));
                let mut lg = |t: &str, g: Option<&str>| bus.send(Msg::DlLog(t.to_string(), if g == Some("err") { Some("err") } else { None }));
                if !services::extract_archive(&zpath, &xdir, &tools.0, &tools.1, &mut lg) { log("    could not extract the archive", Some("err")); continue; }
                for _ in 0..3 {                                                     // nested archives
                    let nested: Vec<String> = core::all_files(&xdir).into_iter().filter(|f| core::has_ext(f, core::ARCHIVE_EXTS)).collect();
                    if nested.is_empty() { break; }
                    for arc in nested {
                        services::extract_archive(&arc, &core::join(&core::dir_of(&arc), &core::stem(&arc)), &tools.0, &tools.1, &mut lg);
                        let _ = std::fs::remove_file(&arc);
                    }
                }
                added += flatten(&xdir, &target, &mut learned, &log);
            }
            Ok(())
        })();
        services::rm_tree(&tmp);
        res?;
        if !learned.is_empty() {
            log(&format!("Learned provider names: {}", learned.iter().map(|(k, v)| format!("{} = {v}", k.to_uppercase())).collect::<Vec<_>>().join(", ")), None);
        }
        log(&format!("Done: {added} subtitle file(s) in {target}"), Some("ok"));
        Ok(())
    })();
    if let Err(e) = &r { log(&format!("Failed: {e}"), Some("err")); }
    bus.send(Msg::DlFinished { added, target, open_after, learned, ok: r.is_ok() });
}

/// Move subtitle files into target; provider sub-folder names go into the file name if needed
fn flatten(xdir: &str, target: &str, learned: &mut Vec<(String, String)>, log: &dyn Fn(&str, Option<&'static str>)) -> usize {
    static SEASON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(S\d+|E\d+)$").unwrap());
    let mut n = 0;
    let mut files = core::all_files(xdir);
    files.sort();
    for src in files {
        if !core::has_ext(&src, core::SUB_EXTS) { continue; }
        let f = core::file_name(&src);
        let mut stem = core::stem(&f);
        let ext = core::ext_of(&f);
        let rel: Vec<String> = core::dir_of(&src)[xdir.len()..].trim_matches('\\').split('\\').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
        let fold = if rel.len() > 1 { rel[rel.len() - 1].clone() } else { String::new() };
        if let Some(code) = core::provider_code(&stem) {
            if !fold.is_empty() && core::provider_get(&code.to_lowercase()).is_none() && !SEASON.is_match(&fold) {
                core::provider_set(&code.to_lowercase(), &fold);                 // learn "BB" -> "Blockbuster"
                learned.retain(|(k, _)| *k != code.to_lowercase());
                learned.push((code.to_lowercase(), fold.clone()));
            }
        }
        if !fold.is_empty() && core::detect_provider(&stem) == "Unknown" {
            let mut toks: Vec<String> = stem.split('.').map(|s| s.to_string()).collect();
            let at = if toks.len() > 1 { toks.len() - 1 } else { 1 };
            toks.insert(at.min(toks.len()), format!("{}.WEB", fold.replace(' ', "")));
            stem = toks.join(".");
        }
        let dst = core::unique_path(&core::join(target, &format!("{stem}{ext}")));
        if std::fs::rename(&src, &dst).is_err() { if std::fs::copy(&src, &dst).is_ok() { let _ = std::fs::remove_file(&src); } else { continue; } }
        n += 1;
    }
    log(&format!("    {n} subtitle file(s) added"), None);
    n
}

const ALASS_SUB_EXTS: &[&str] = &[".srt", ".ass", ".ssa", ".idx", ".sub"];
const OTHER_SUB_EXTS: &[&str] = &[".vtt", ".webvtt", ".sup", ".ttml", ".dfxp", ".xml", ".smi", ".sami", ".lrc", ".sbv", ".scc", ".stl", ".usf", ".txt"];
const RAW_NO_DURATION: &[&str] = &[".dts", ".dtsma", ".dtshd", ".dtshr", ".dtse", ".cpt", ".thd", ".truehd", ".mlp", ".pcm", ".lpcm"];

/// Why alass can't use this reference (None = it can). alass reads .srt/.ass/.ssa/.idx/.sub subtitles,
/// and video/audio only when ffprobe reports a duration and an audio stream.
fn alass_ref_problem(reff: &str, alass_exe: &str) -> Option<String> {
    let ext = core::ext_of(reff).to_lowercase();
    if ALASS_SUB_EXTS.contains(&ext.as_str()) { return None; }
    if OTHER_SUB_EXTS.contains(&ext.as_str()) { return Some(format!("alass doesn't read {ext} subtitles")); }
    if RAW_NO_DURATION.contains(&ext.as_str()) { return Some(format!("raw {ext} audio has no duration information")); }
    let mut dirs = vec![];
    if !alass_exe.is_empty() {
        let ad = core::dir_of(alass_exe);
        dirs.push(core::join(&ad, "ffmpeg\\bin"));
        dirs.push(core::join(&ad, "..\\ffmpeg\\bin"));
        dirs.push(ad);
    }
    let cands: Vec<String> = dirs.iter().map(|d| core::join(d, "ffprobe.exe")).collect();
    let mut probe = services::first_file(&cands.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    if probe.is_empty() { probe = services::which(&["ffprobe"]); }
    if probe.is_empty() { return None; }
    let Ok((code, out, _)) = services::run(&probe, &["-v".into(), "error".into(), "-show_entries".into(), "format=duration:stream=codec_type".into(), "-of".into(), "default=nw=1".into(), reff.into()]) else { return None };
    if code != 0 { return Some("ffprobe can't read it".into()); }
    if !out.contains("codec_type=audio") { return Some("no audio stream in it".into()); }
    static DUR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"duration=([\d.]+)").unwrap());
    match DUR.captures(&out).and_then(|c| c[1].parse::<f64>().ok()) { Some(d) if d > 0.0 => None, _ => Some("no duration information in it".into()) }
}

static PROGRESS_LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\d+\s*/\s*\d+\s*\[|^\s*\d+%\|").unwrap());
static PY_SUFFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+\S+\.py:\d+\s*$").unwrap());
static WIN_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"[A-Za-z]:\\[^'"]+"#).unwrap());
static ERR_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\berror\b|failed|Traceback").unwrap());

/// One output line of alass / ffsubsync / batchsync.py, shown in the log as it arrives
/// (progress bars skipped, full paths cut to file names). Returns the shown text.
fn live_line(bus: &Bus, line: &str, indent: &str) -> Option<String> {
    let l = line.trim_end();
    if l.trim().is_empty() || PROGRESS_LINE.is_match(l) { return None; }
    let l = PY_SUFFIX.replace(l, "").to_string();
    let l = WIN_PATH.replace_all(&l, |c: &regex::Captures| core::file_name(c[0].trim_end())).trim().to_string();
    if l.is_empty() { return None; }
    let err = ERR_WORD.is_match(&l);
    let good = l.starts_with("shifted block") || l.contains("offset seconds") || l.starts_with("Processed");
    bus.send(Msg::SyncShift(format!("{indent}{l}"), if err { Some("err") } else if good { Some("ok") } else { None }));
    Some(l)
}

fn sync_run(bus: Bus, jobs: Vec<Track>, reff: String, mut tool: String, method: String, out_dir: String, paths: (String, String, String)) {
    let log = |t: &str, g: Option<&'static str>| bus.send(Msg::SyncLog(t.to_string(), g));
    let count = |ok: usize, bad: usize| bus.send(Msg::SyncCount(ok, bad));
    let mut results: Vec<(String, String)> = vec![];
    let r = (|| -> Result<(), String> {
        std::fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
        log(&format!("Reference: {reff}"), Some("head"));
        if tool == "alass" {
            if let Some(why) = alass_ref_problem(&reff, &services::resolve(&paths.0)) {
                tool = "ffsubsync".into();
                log(&format!("alass can't use this reference ({why}) - using ffsubsync instead."), None);
            }
        }
        let exe = services::resolve(if tool == "alass" { &paths.0 } else { &paths.1 });
        if method == "batch" {
            let bs = paths.2.clone();
            if !core::exists_file(&bs) { return Err("Set the batchsync.py path in Settings.".into()); }
            let srt: Vec<&Track> = jobs.iter().filter(|t| t.src.to_lowercase().ends_with(".srt")).collect();
            for t in jobs.iter().filter(|t| !t.src.to_lowercase().ends_with(".srt")) { log(&format!("skip (not .srt): {}", t.sub.name), Some("err")); }
            let tin = services::temp_dir("sp_in_");
            let tout = services::temp_dir("sp_out_");
            let res = (|| -> Result<(), String> {
                let mut names: Vec<(String, &Track)> = vec![];
                for t in &srt {
                    let nm = core::file_name(&core::unique_path(&core::join(&tin, &t.sub.name)));
                    std::fs::copy(&t.src, core::join(&tin, &nm)).map_err(|e| e.to_string())?;
                    names.push((nm, *t));
                }
                log(&format!("Running batchsync.py ({tool}) on {} file(s)…", names.len()), None);
                bus.send(Msg::SyncProg(0.0, true));
                // batchsync.py calls the tool by name - make the one set in Settings findable
                let mut path_env = std::env::var("PATH").unwrap_or_default();
                if !exe.is_empty() {
                    let td = core::dir_of(&std::path::absolute(&exe).map(|p| p.to_string_lossy().to_string()).unwrap_or(exe.clone()));
                    if !path_env.split(';').any(|x| core::eq_ic(x.trim().trim_end_matches('\\'), td.trim_end_matches('\\'))) { path_env = format!("{td};{path_env}"); }
                }
                // -u: Python prints each line as it happens (otherwise everything arrives at the end)
                let mut done = 0;
                let mut bad = jobs.len() - srt.len();
                if bad > 0 { count(0, bad); }
                services::run_lines(&services::python_cmd(), &["-u".into(), bs.clone(), "--use".into(), tool.clone(), reff.clone(), tin.clone(), tout.clone()], Some(&path_env), |line| {
                    let Some(l) = live_line(&bus, line, "  ") else { return };   // batchsync prints "Processed: …" / "Error processing …" once per file
                    if l.starts_with("Processed") { done += 1; count(done, bad); }
                    else if l.starts_with("Error processing") || l.starts_with("Unexpected error") { bad += 1; count(done, bad); }
                })?;
                for (nm, t) in names {
                    let o = core::join(&tout, &nm);
                    if std::fs::metadata(&o).map(|m| m.len() > 0).unwrap_or(false) {
                        let dst = core::join(&out_dir, &t.sub.name);
                        let _ = std::fs::remove_file(&dst);
                        if std::fs::rename(&o, &dst).is_err() { std::fs::copy(&o, &dst).map_err(|e| e.to_string())?; }
                        results.push((t.path_key.clone(), dst));
                    }
                }
                Ok(())
            })();
            services::rm_tree(&tin);
            services::rm_tree(&tout);
            bus.send(Msg::SyncProg(100.0, false));
            res?;
        } else {
            if exe.is_empty() { return Err(format!("{tool} not found - set its path in Settings.")); }
            for (n0, t) in jobs.iter().enumerate() {
                let n = n0 + 1;
                let dst = core::join(&out_dir, &t.sub.name);
                let args: Vec<String> = if tool == "alass" { vec![reff.clone(), t.src.clone(), dst.clone()] } else { vec![reff.clone(), "-i".into(), t.src.clone(), "-o".into(), dst.clone()] };
                log(&format!("[{n}/{}] {}", jobs.len(), t.sub.name), Some("head"));
                let mut last = String::new();
                let code = services::run_lines(&exe, &args, None, |line| { if let Some(l) = live_line(&bus, line, "    ") { last = l; } }).unwrap_or_else(|e| { last = e; -1 });
                if code == 0 && std::fs::metadata(&dst).map(|m| m.len() > 0).unwrap_or(false) {
                    results.push((t.path_key.clone(), dst.clone()));
                    bus.send(Msg::SyncShift(format!("    ok  ·  {}", core::shift_summary(&t.src, &dst)), Some("ok")));
                } else { log(&format!("    failed: {}", if !last.is_empty() { last } else { format!("exit code {code}") }), Some("err")); }
                count(results.len(), n - results.len());
                bus.send(Msg::SyncProg(n as f64 * 100.0 / jobs.len() as f64, false));
            }
        }
        log(&format!("Synced {} of {} track(s).", results.len(), jobs.len()), Some(if !results.is_empty() { "ok" } else { "err" }));
        if !results.is_empty() {
            log("", None);
            log("How much each subtitle was moved:", Some("head"));
            let res: HashMap<&String, &String> = results.iter().map(|(a, b)| (a, b)).collect();
            for t in &jobs { if let Some(dst) = res.get(&t.path_key) { bus.send(Msg::SyncShift(format!("  {:<10} {}   ·  {}", t.lang, core::shift_summary(&t.src, dst), t.sub.name), None)); } }
            for t in jobs.iter().filter(|t| !res.contains_key(&t.path_key)) { log(&format!("  {:<10} not synced   ·  {}", t.lang, t.sub.name), Some("err")); }
        }
        Ok(())
    })();
    if let Err(e) = r { log(&format!("Failed: {e}"), Some("err")); }
    count(results.len(), jobs.len() - results.len());          // final count from the files actually written
    bus.send(Msg::SyncDone(results));
}

/// Settings > Themes: a card per theme; clicking one applies it right away (Save keeps it, Cancel goes back)
fn settings_themes(ui: &mut Ui, d: &mut SettingsDlg) {
    th::head(ui, "Colour theme");
    ui.add_space(10.0);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let gap = 10.0;
        let cols = 4usize;
        let w = ((ui.available_width() - 12.0 - gap * (cols as f32 - 1.0)) / cols as f32).floor();
        let size = Vec2::new(w, 100.0);
        for chunk in th::THEMES.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for t in chunk {
                    if th::theme_card(ui, t, d.theme == t.key, size).clicked() && d.theme != t.key {
                        d.theme = t.key.to_string();
                        th::set_theme(ui.ctx(), t.key);
                    }
                }
            });
            ui.add_space(gap);
        }
    });
}
