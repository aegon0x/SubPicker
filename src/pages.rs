// The three pages: Download, Pick subtitles, Track order
use crate::app::{App, CellEdit, Hold};
use crate::core;
use crate::services;
use crate::theme::{self as th, col, colc, colf, Col};
use egui::{Align, Align2, Color32, CornerRadius, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2};
use std::collections::HashSet;

fn card(ui: &mut Ui, rect: Rect) -> Ui { th::card(ui, rect) }

fn badge(ui: &Ui, x: f32, cy: f32, h: f32, text: &str, color: Color32) -> f32 {
    let bw = th::text_width(ui, text, &th::small_bold()) + 8.0;
    let r = Rect::from_min_size(Pos2::new(x, cy - h / 2.0), Vec2::new(bw, h));
    ui.painter().rect_filled(r, 4.0, th::PILL_BG());
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, th::small_bold(), color);
    bw
}

const DL_COLS: [Col; 4] = [col("FOLDER ON THE SITE", 420.0), colc("FILES", 80.0), colc("SIZE", 90.0), colf("LIBRARY / PATH", 300.0, 400.0)];
const PICK_COLS: [Col; 6] = [col("LANGUAGE", 250.0), col("PROVIDER", 150.0), col("VARIANT", 180.0), colc("CUES", 70.0), colc("SIZE", 80.0), colf("FILE / AVAILABLE FROM", 300.0, 460.0)];

/// Track order columns: key, title, width, kind, editable, placeholder
pub const T2: [(&str, &str, f32, &str, bool, &str); 12] = [
    ("n", "#", 38.0, "num", false, ""), ("sync", "SYNC", 54.0, "check", false, ""),
    ("lang", "LANG CODE", 100.0, "pill", true, ""), ("lname", "LANGUAGE", 150.0, "muted", false, ""),
    ("name", "TRACK NAME", 180.0, "field", true, "no name"), ("sdh", "SDH", 52.0, "check", false, ""),
    ("forced", "FORCED", 64.0, "check", false, ""), ("default", "DEFAULT", 68.0, "check", false, ""),
    ("delay", "DELAY", 90.0, "field", true, "0 ms"), ("tags", "SOURCE TAG", 250.0, "field", true, "+ add source"),
    ("provider", "PROVIDER", 92.0, "muted", false, ""), ("file", "FILE", 140.0, "muted", false, ""),
];

fn t2_cols() -> Vec<Col> {
    T2.iter().map(|c| Col {
        title: c.1, w: c.2, fill: c.0 == "file", min: if c.0 == "file" { 300.0 } else { c.2.min(60.0) },
        center: c.3 == "check" || c.3 == "num" || c.0 == "delay",
    }).collect()
}

impl App {
    // ================================================================ page 0: download
    pub fn page_download(&mut self, ui: &mut Ui) {
        let full = ui.available_rect_before_wrap();
        let top = Rect::from_min_size(full.min, Vec2::new(full.width(), 86.0));
        let bottom = Rect::from_min_max(Pos2::new(full.left(), full.bottom() - 190.0), full.max);
        let mid = Rect::from_min_max(Pos2::new(full.left(), top.bottom() + 10.0), Pos2::new(full.right(), bottom.top() - 10.0));

        // search card
        let mut c = card(ui, top);
        let r = c.max_rect();
        c.painter().text(r.min + Vec2::new(14.0, 12.0), Align2::LEFT_TOP, "SEARCH SUBTITLE SITE", th::small_bold(), th::MUTED());
        let mut row = c.new_child(UiBuilder::new().max_rect(Rect::from_min_size(r.min + Vec2::new(14.0, 37.0), Vec2::new(r.width() - 28.0, 32.0))).layout(Layout::left_to_right(Align::Center)));
        row.spacing_mut().item_spacing.x = 8.0;
        let q = th::field(&mut row, &mut self.dl_query, 360.0, "TMDB / IMDb id or title", false, th::bold());
        let enter = q.lost_focus() && row.input(|i| i.key_pressed(egui::Key::Enter));
        row.add_space(6.0);
        if th::button_ex(&mut row, "Search", true, !self.dl_searching, 80.0).clicked() || (enter && !self.dl_searching) { self.dl_search(); }
        row.add_space(6.0);
        let info = self.dl_info.clone();
        let w = row.available_width();
        th::cell_text(&row, Rect::from_min_size(row.cursor().min, Vec2::new(w, 32.0)), &info, th::base(), th::MUTED(), false);

        // results
        let mut c = card(ui, mid);
        let mut toggle_root: Option<String> = None;
        let mut flip_closed: Option<String> = None;
        let mut flip_opened: Option<String> = None;
        let mut cur = self.dl_cur;
        {
            let rows = &self.dl_rows;
            let closed = &self.dl_closed;
            let opened = &self.dl_opened;
            let dsel = &self.dl_sel;
            th::grid(&mut c, "dl", &DL_COLS, rows.len(), 30.0, None, |ui, i, cells, rr, resp| {
                let r = &rows[i];
                let selected = cur == Some(i);
                th::row_bg(ui, rr, th::PANEL(), selected, None);
                // column 0
                let cb = cells[0];
                let mut x = cb.left() + 4.0;
                let cy = cb.center().y;
                if r.level == 0 {
                    ui.painter().text(Pos2::new(x + 10.0, cy), Align2::CENTER_CENTER, if closed.contains(&r.root) { "▶" } else { "▼" }, th::small(), th::MUTED());
                    x += 22.0;
                    th::paint_box(ui, Pos2::new(x + 8.0, cy), if dsel.get(&r.root).copied().unwrap_or(false) { "on" } else { "off" });
                    x += 24.0;
                } else if r.level == 1 {
                    x += 30.0;
                    ui.painter().text(Pos2::new(x + 9.0, cy), Align2::CENTER_CENTER, if opened.contains(&format!("{}|{}", r.root, r.sub)) { "▼" } else { "▶" }, th::small(), th::ACCENT());
                    x += 22.0;
                } else { x += 76.0; }
                let tr = Rect::from_min_max(Pos2::new(x, cb.top()), cb.max);
                th::cell_text(ui, tr, &r.text, if r.level < 2 { th::bold() } else { th::base() }, match r.level { 1 => th::PILL_FG(), 0 => th::FG(), _ => th::MUTED() }, false);
                // other columns
                let fg = if r.level == 0 { th::FG() } else { th::MUTED() };
                th::cell_text(ui, cells[1].shrink2(Vec2::new(6.0, 0.0)), &r.files, th::base(), fg, true);
                th::cell_text(ui, cells[2].shrink2(Vec2::new(6.0, 0.0)), &r.size, th::base(), fg, true);
                if r.level == 2 {
                    let cb = cells[3];
                    let x0 = cb.left() + 8.0;
                    th::cell_text(ui, Rect::from_min_max(Pos2::new(x0, cb.top()), cb.max), &r.wher, th::base(), th::FG(), false);
                    let mut x = x0 + th::text_width(ui, &r.wher, &th::base()) + 6.0;
                    if r.sdh { x += badge(ui, x, cy, 16.0, "SDH", th::ACCENT()) + 4.0; }
                    if r.forced { badge(ui, x, cy, 16.0, "FORCED", th::EDIT()); }
                } else {
                    th::cell_text(ui, Rect::from_min_max(Pos2::new(cells[3].left() + 6.0, cells[3].top()), cells[3].max - Vec2::new(4.0, 0.0)), &r.wher, th::base(), fg, false);
                }
                // clicks (on press, like the C# grid)
                if resp.is_pointer_button_down_on() && ui.input(|inp| inp.pointer.primary_pressed()) {
                    cur = Some(i);
                    let px = ui.input(|inp| inp.pointer.interact_pos()).map(|p| p.x).unwrap_or(0.0);
                    if r.level == 0 {
                        if px < cells[0].left() + 26.0 { flip_closed = Some(r.root.clone()); } else { toggle_root = Some(r.root.clone()); }
                    } else if r.level == 1 { flip_opened = Some(format!("{}|{}", r.root, r.sub)); }
                }
            }, |_| {});
        }
        self.dl_cur = cur;
        if let Some(root) = toggle_root { let v = self.dl_sel.get(&root).copied().unwrap_or(false); self.dl_sel.insert(root, !v); }
        if let Some(root) = flip_closed { if !self.dl_closed.remove(&root) { self.dl_closed.insert(root); } self.dl_rebuild_rows(); }
        if let Some(k) = flip_opened { if !self.dl_opened.remove(&k) { self.dl_opened.insert(k); } self.dl_rebuild_rows(); }

        // download card
        let mut c = card(ui, bottom);
        let r = c.max_rect();
        let mut bar = c.new_child(UiBuilder::new().max_rect(Rect::from_min_size(r.min + Vec2::new(14.0, 10.0), Vec2::new(r.width() - 28.0, 32.0))).layout(Layout::left_to_right(Align::Center)));
        bar.spacing_mut().item_spacing.x = 0.0;
        th::head(&mut bar, "Download to");
        bar.add_space(10.0);
        // right-hand controls first (right to left), then the folder field takes the space that is left
        bar.with_layout(Layout::right_to_left(Align::Center), |bar| {
            if th::button_ex(bar, "Download & extract", true, !self.dl_running, 80.0).clicked() { self.dl_start(); }
            bar.add_space(12.0);
            th::check(bar, &mut self.dl_open, "Open in Pick subtitles when done", true);
            bar.add_space(12.0);
            if th::browse(bar).clicked() { if let Some(d) = crate::win::folder("Download to", &self.dl_dir) { self.dl_dir = d; } }
            bar.add_space(6.0);
            let w = bar.available_width().max(100.0);
            th::field(bar, &mut self.dl_dir, w, "", false, th::base());
        });
        let mut pr = c.new_child(UiBuilder::new().max_rect(Rect::from_min_size(Pos2::new(r.left() + 14.0, r.top() + 52.0 + 6.0), Vec2::new(r.width() - 28.0, 8.0))));
        th::progress(&mut pr, self.dl_prog, false, r.width() - 28.0);
        let mut lg = c.new_child(UiBuilder::new().max_rect(Rect::from_min_max(Pos2::new(r.left() + 14.0, r.top() + 72.0), r.max - Vec2::new(14.0, 14.0))));
        self.dl_log.show(&mut lg, "dllog");
    }

    // ================================================================ page 1: pick
    pub fn page_pick(&mut self, ui: &mut Ui) {
        let full = ui.available_rect_before_wrap();
        let side = Rect::from_min_size(full.min, Vec2::new(280.0, full.height()));
        let main = Rect::from_min_max(Pos2::new(side.right() + 10.0, full.top()), full.max);
        let mut c = card(ui, side);
        egui::ScrollArea::vertical().id_salt("pickside").auto_shrink([false, false]).show(&mut c, |ui| {
            egui::Frame::NONE.inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                ui.set_width(240.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                let h = |ui: &mut Ui, s: &str, top: f32| { ui.add_space(top); th::head(ui, s); ui.add_space(4.0); };
                th::head(ui, "Providers").on_hover_text("Priority order. Drag to reorder, double-click a provider to show only its files.");
                ui.add_space(4.0);
                ui.add_space(6.0);
                self.provider_list(ui);
                h(ui, "Show", 12.0);
                let mut v = self.view.clone();
                let mut ch = false;
                for (k, t) in [("all", "All languages"), ("missing", "Missing from primary"), ("primary", "Only in primary")] { ch |= th::radio(ui, &mut v, k, t); }
                if ch { self.view = v; self.refresh(); }
                h(ui, "List order", 12.0);
                let mut v = self.sort_mode.clone();
                let mut ch = false;
                for (k, t) in [("missing", "Missing first"), ("mkv", "MKV order (English, then A–Z)")] { ch |= th::radio(ui, &mut v, k, t); }
                if ch { self.sort_mode = v; self.refresh(); }
                h(ui, "Selection", 12.0);
                ui.add_space(2.0);
                if th::wide_button(ui, "Auto-select by priority", 240.0, 30.0).clicked() { self.auto_select(); }
                ui.add_space(4.0);
                if th::wide_button(ui, "Select none", 240.0, 30.0).clicked() { self.select_none(); }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if th::wide_button(ui, "Expand", 118.0, 30.0).clicked() { self.expand(true); }
                    if th::wide_button(ui, "Collapse", 118.0, 30.0).clicked() { self.expand(false); }
                });
                h(ui, "Add subtitles", 12.0);
                ui.add_space(2.0);
                if th::wide_button(ui, "Add subtitle files…", 240.0, 30.0).clicked() { self.add_files(None); }
                ui.add_space(4.0);
                if th::wide_button(ui, "From MKV…", 240.0, 30.0).clicked() { self.extract_from_mkv(None); }
                ui.add_space(8.0);
                th::wrap_muted(ui, "or drag & drop subtitle files, folders or an MKV onto the window.\n\nClick a file to tick it · click the box on a language row to tick all.\nDouble-click a file to open it. Orange = missing from the primary.\n\"auto\" = detected from the subtitle text.", th::small());
            });
        });

        let mut c = card(ui, main);
        let prim = self.primary();
        let folder = self.folder.clone();
        let mut toggles: Vec<usize> = vec![];       // pick rows to toggle (file: its tick, group: all kids)
        let mut flip_open: Option<String> = None;
        let mut open_file: Option<(usize, String)> = None;
        let mut press: Option<(usize, egui::Modifiers)> = None;
        // group kid counts
        let groups = self.groups();
        let kid_info: Vec<(usize, usize)> = self.pick_rows.iter().map(|r| {
            if !r.group { return (0, 0); }
            let kids: Vec<usize> = groups.get(&r.base).cloned().unwrap_or_default().into_iter()
                .filter(|&i| self.prov_filter.as_ref().map(|f| &self.subs[i].provider == f).unwrap_or(true)).collect();
            (kids.len(), kids.iter().filter(|&&i| self.is_sel(&self.subs[i].path)).count())
        }).collect();
        {
            let rows = &self.pick_rows;
            let subs = &self.subs;
            let sel = &self.sel;
            let psel = &self.pick_selected;
            let open: Vec<bool> = rows.iter().map(|r| self.is_open(r)).collect();
            th::grid(&mut c, "pick", &PICK_COLS, rows.len(), 30.0, None, |ui, i, cells, rr, resp| {
                let r = &rows[i];
                let selected = psel.contains(&i);
                let bg = if r.group { if r.has_prim { th::HAVE_BG() } else { th::MISS_BG() } } else { th::PANEL() };
                th::row_bg(ui, rr, bg, selected, if r.group { Some(if r.has_prim { th::HAVE_FG() } else { th::MISS_FG() }) } else { None });
                let cy = rr.center().y;
                let tr = |c: Rect| Rect::from_min_max(Pos2::new(c.left() + 8.0, c.top()), Pos2::new(c.right() - 4.0, c.bottom()));
                if r.group {
                    let fg = if r.has_prim { th::HAVE_FG() } else { th::MISS_FG() };
                    let (nk, n) = kid_info[i];
                    let c0 = cells[0];
                    ui.painter().text(Pos2::new(c0.left() + 14.0, cy), Align2::CENTER_CENTER, if open[i] { "▾" } else { "▸" }, th::base(), th::MUTED());
                    th::paint_box(ui, Pos2::new(c0.left() + 32.0, cy), if nk > 0 && n == nk { "on" } else if n > 0 { "part" } else { "off" });
                    th::cell_text(ui, Rect::from_min_max(Pos2::new(c0.left() + 48.0, c0.top()), c0.max), &format!("{}  ·  {}", core::lang_name(&r.base), r.base), th::bold(), fg, false);
                    th::cell_text(ui, tr(cells[1]), &format!("{}{prim}", if r.has_prim { "●  In " } else { "●  Not in " }), th::bold(), fg, false);
                    if n > 0 { th::cell_text(ui, tr(cells[2]), &format!("{n} selected"), th::bold(), fg, false); }
                    th::cell_text(ui, tr(cells[5]), &format!("Available from  {}", r.provs.join(", ")), th::bold(), fg, false);
                } else {
                    let s = &subs[r.s.unwrap()];
                    let on = sel.get(&s.path).copied().unwrap_or(false);
                    let fg = if on { th::FG() } else { th::OFF_FG() };
                    th::paint_box(ui, Pos2::new(cells[0].left() + 54.0, cy), if on { "on" } else { "off" });
                    th::cell_text(ui, tr(cells[1]), &s.provider, th::base(), fg, false);
                    th::cell_text(ui, tr(cells[2]), &s.variant(), th::base(), if s.lang_auto && on { th::AUTO() } else { fg }, false);
                    if s.lang_auto && resp.hovered() { egui::show_tooltip_at_pointer(ui.ctx(), ui.layer_id(), egui::Id::new("auto_lang"), |ui| { ui.label("Language detected from the subtitle text"); }); }
                    th::cell_text(ui, tr(cells[3]), &if s.cues > 0 { s.cues.to_string() } else { "—".into() }, th::base(), fg, true);
                    th::cell_text(ui, tr(cells[4]), &core::kb(s.size), th::base(), fg, true);
                    let rel = if s.path.to_lowercase().starts_with(&folder.to_lowercase()) { s.path[folder.len()..].trim_start_matches('\\').to_string() } else { s.path.clone() };
                    th::cell_text(ui, tr(cells[5]), &rel, th::base(), fg, false);
                }
                if resp.is_pointer_button_down_on() && ui.input(|inp| inp.pointer.primary_pressed()) {
                    let (px, mods) = ui.input(|inp| (inp.pointer.interact_pos().map(|p| p.x).unwrap_or(0.0), inp.modifiers));
                    press = Some((i, mods));
                    if !r.group { toggles.push(i); }
                    else if px < cells[0].left() + 24.0 { flip_open = Some(r.base.clone()); }
                    else if px < cells[0].left() + 46.0 { toggles.push(i); }
                }
                if resp.double_clicked() && !r.group {
                    open_file = Some((i, subs[r.s.unwrap()].path.clone()));
                }
            }, |_| {});
        }
        if let Some((i, mods)) = press { self.select_row_pick(i, mods); }
        let any = !toggles.is_empty();
        for i in toggles { self.toggle_pick_row(i); }
        if let Some((i, path)) = open_file {
            self.toggle_pick_row(i);                    // undo the toggle from the second click
            let _ = services::open_path(&path);
        }
        if any { self.refresh_marks(); }
        if let Some(b) = flip_open {
            let r = self.pick_rows.iter().find(|r| r.group && r.base == b).map(|r| self.is_open(r)).unwrap_or(false);
            self.group_open.insert(b, !r);
            self.refresh();
        }
        // space: tick / untick the selected rows
        if ui.input(|i| i.key_pressed(egui::Key::Space)) && ui.ctx().memory(|m| m.focused().is_none()) && !self.pick_selected.is_empty() {
            let mut rows: Vec<usize> = self.pick_selected.iter().copied().collect();
            rows.sort();
            for i in rows { self.toggle_pick_row(i); }
            self.refresh_marks();
        }
    }

    fn select_row_pick(&mut self, i: usize, mods: egui::Modifiers) {
        if mods.command {
            if !self.pick_selected.remove(&i) { self.pick_selected.insert(i); }
            self.pick_anchor = Some(i);
        } else if mods.shift && self.pick_anchor.is_some() {
            let a = self.pick_anchor.unwrap();
            self.pick_selected = (a.min(i)..=a.max(i)).collect();
        } else {
            self.pick_selected = [i].into_iter().collect();
            self.pick_anchor = Some(i);
        }
    }

    /// Ticks changed: keep the rows (and their selection), refresh the counts and the track list.
    pub fn refresh_marks(&mut self) {
        let keep = self.pick_selected.clone();
        let rows = self.pick_rows.len();
        self.refresh();
        self.pending_pick_sel = Some((keep, rows));
    }

    pub fn toggle_pick_row(&mut self, i: usize) {
        if i >= self.pick_rows.len() { return; }
        if !self.pick_rows[i].group {
            let p = self.subs[self.pick_rows[i].s.unwrap()].path.clone();
            let v = self.is_sel(&p);
            self.sel.insert(p, !v);
            return;
        }
        let kids = self.kids_of(i);
        let target = !kids.iter().all(|&k| self.is_sel(&self.subs[k].path));
        for k in kids { let p = self.subs[k].path.clone(); self.sel.insert(p, target); }
    }

    fn expand(&mut self, state: bool) {
        let bases: Vec<String> = self.pick_rows.iter().filter(|r| r.group).map(|r| r.base.clone()).collect();
        for b in bases { self.group_open.insert(b, state); }
        self.refresh();
    }

    /// Provider priority list: tick = enabled, press-and-hold then drag = reorder, double-click = filter
    fn provider_list(&mut self, ui: &mut Ui) {
        let rh = 30.0;
        let n = self.prov_order.len();
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(240.0, rh * (n + 1) as f32 + 4.0), Sense::click_and_drag());
        let p = ui.painter().clone();
        let now = ui.input(|i| i.time);
        let pointer = ui.input(|i| i.pointer.interact_pos());
        // "All files" row
        let all_active = self.prov_filter.is_none();
        if all_active { p.rect_filled(Rect::from_min_size(rect.min + Vec2::new(0.0, 4.0), Vec2::new(3.0, rh - 8.0)), 0.0, th::ACCENT()); }
        p.text(Pos2::new(rect.left() + 12.0, rect.top() + rh / 2.0), Align2::LEFT_CENTER, "All files", if all_active { th::bold() } else { th::base() }, if all_active { th::PILL_FG() } else { th::FG() });
        p.text(Pos2::new(rect.left() + 80.0, rect.top() + rh / 2.0), Align2::LEFT_CENTER, self.subs.len().to_string(), th::small(), th::MUTED());
        let prim = self.primary();
        let hold = self.prov_hold.clone();
        for (i, pv) in self.prov_order.iter().enumerate() {
            let y = rect.top() + rh * (i + 1) as f32;
            let cy = y + rh / 2.0;
            let active = self.prov_filter.as_deref() == Some(pv.as_str());
            if active { p.rect_filled(Rect::from_min_size(Pos2::new(rect.left(), y + 4.0), Vec2::new(3.0, rh - 8.0)), 0.0, th::ACCENT()); }
            th::paint_box(ui, Pos2::new(rect.left() + 20.0, cy), if self.prov_enabled(pv) { "on" } else { "off" });
            let x = rect.left() + 12.0 + 16.0 + 10.0;
            let font = if active { th::bold() } else { th::base() };
            let maxw = rect.right() - x - 110.0;
            let name = th::fit(ui, pv, &font, maxw);
            let nw = th::text_width(ui, &name, &font);
            p.text(Pos2::new(x, cy), Align2::LEFT_CENTER, &name, font, if active { th::PILL_FG() } else { th::FG() });
            p.text(Pos2::new(x + nw + 4.0, cy), Align2::LEFT_CENTER, self.prov_count(pv).to_string(), th::small(), th::MUTED());
            if *pv == prim { p.text(Pos2::new(rect.right() - 100.0, cy), Align2::LEFT_CENTER, "PRIMARY", th::small_bold(), th::ACCENT()); }
            let grip = hold.as_ref().map(|h| h.armed && h.row == i).unwrap_or(false);
            p.text(Pos2::new(rect.right() - 12.0, cy), Align2::CENTER_CENTER, "≡", th::bold(), if grip { th::ACCENT() } else { th::MUTED() });
        }
        if let Some(h) = &hold { if let (true, Some(d)) = (h.armed, h.drop) {
            p.rect_filled(Rect::from_min_size(Pos2::new(rect.left() + 8.0, rect.top() + rh * (d + 1) as f32 - 1.0), Vec2::new(rect.width() - 16.0, 2.0)), 0.0, th::ACCENT());
        } }
        let row_at = |y: f32| ((y - rect.top()) / rh).floor() as i64 - 1;      // -1 = "All files"
        // press
        if resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
            if let Some(pos) = pointer {
                let i = row_at(pos.y);
                if pos.y < rect.top() + rh { self.prov_filter = None; self.refresh(); }
                else if i >= 0 && (i as usize) < n {
                    if pos.x < rect.left() + 34.0 { let pv = self.prov_order[i as usize].clone(); let v = self.prov_enabled(&pv); self.prov_on.insert(pv, !v); self.refresh(); }
                    else { self.prov_hold = Some(Hold { row: i as usize, time: now, pos, armed: false, drop: None, set: vec![], cancelled: false }); }
                }
            }
        }
        // hold / drag
        if let Some(h) = &mut self.prov_hold {
            if ui.input(|i| i.pointer.primary_down()) {
                if !h.armed && now - h.time >= 0.25 { h.armed = true; }
                if h.armed {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                    if let Some(pos) = pointer { h.drop = Some((((pos.y - rect.top() - rh) / rh).round().max(0.0) as usize).min(n)); }
                } else { ui.ctx().request_repaint_after(std::time::Duration::from_millis(260)); }
            } else {
                let h = self.prov_hold.take().unwrap();
                if let (true, Some(to)) = (h.armed, h.drop) {
                    let from = h.row;
                    if to != from && to != from + 1 {
                        let pv = self.prov_order.remove(from);
                        self.prov_order.insert(if to > from { to - 1 } else { to }, pv);
                        self.refresh();
                    }
                }
            }
        }
        if resp.double_clicked() {
            if let Some(pos) = pointer {
                let i = row_at(pos.y);
                if i >= 0 && (i as usize) < n && pos.x >= rect.left() + 34.0 { self.prov_filter = Some(self.prov_order[i as usize].clone()); self.prov_hold = None; self.refresh(); }
            }
        }
    }

    // ================================================================ page 2: track order
    pub fn page_order(&mut self, ui: &mut Ui) {
        let full = ui.available_rect_before_wrap();
        let tb = Rect::from_min_size(full.min, Vec2::new(full.width(), 34.0));
        let grid_r = Rect::from_min_max(Pos2::new(full.left(), tb.bottom() + 8.0), Pos2::new(full.right(), full.bottom() - 10.0));
        let mut bar = ui.new_child(UiBuilder::new().max_rect(tb).layout(Layout::left_to_right(Align::Center)));
        bar.spacing_mut().item_spacing.x = 6.0;
        if th::button(&mut bar, "Auto sort").clicked() { self.auto_sort(); }
        if th::button(&mut bar, "Reset edits").clicked() { self.reset_overrides(); }
        bar.add_space(8.0);
        if th::button_ex(&mut bar, "Undo", false, !self.undo_list.is_empty(), 64.0).on_hover_text("Ctrl+Z").clicked() { self.undo(); }
        if th::button_ex(&mut bar, "Redo", false, !self.redo_list.is_empty(), 64.0).on_hover_text("Ctrl+Y").clicked() { self.redo(); }
        bar.add_space(8.0);
        if th::accent_button(&mut bar, "Sync…").clicked() { self.sync_dialog(); }
        bar.add_space(8.0);
        let info = self.order_info();
        th::muted(&mut bar, &info);

        let mut c = card(ui, grid_r);
        let cols = t2_cols();
        let now = c.input(|i| i.time);
        let pointer = c.input(|i| i.pointer.interact_pos());
        let mods = c.input(|i| i.modifiers);
        let mut ev_press: Option<(usize, usize, f32, Rect)> = None;      // row, col, x, cell
        let mut ev_double: Option<(usize, usize)> = None;
        let mut ev_menu: Option<(usize, usize)> = None;
        let mut menu_action: Option<&'static str> = None;
        let mut edit_done: Option<(bool, String)> = None;
        let mut header_sync = false;
        let rows = self.track_rows.clone();
        let tsel = self.track_sel.clone();
        let mut editing = self.editing.take();
        let hold = self.track_hold.clone();
        let scroll = self.track_scroll.take();
        // the menu only lists what applies to the selected rows
        let picked: Vec<&core::Track> = rows.iter().filter(|t| tsel.contains(&t.path_key)).collect();
        let m_synced = picked.iter().any(|t| !t.synced.is_empty());
        let m_tagged = picked.iter().any(|t| !t.tags.is_empty());
        let m_edited = picked.iter().any(|t| self.overrides.get(&t.path_key).map(|o| o.count() > 0).unwrap_or(false));
        // source tag: files of the tags folder are suggested while typing
        let mut picked_file: Option<String> = None;
        let mut edit_rect: Option<Rect> = None;
        let typed = editing.as_ref().map(|e| e.text.clone()).unwrap_or_default();
        if let Some(e) = &mut editing { if !e.focus { picked_file = e.suggest.keys(c.ctx(), &typed); } }
        let info = th::grid(&mut c, "tracks", &cols, rows.len(), 34.0, scroll, |ui, i, cells, rr, resp| {
            let t = &rows[i];
            let selected = tsel.contains(&t.path_key) || hold.as_ref().map(|h| h.armed && h.set.contains(&t.path_key)).unwrap_or(false);
            th::row_bg(ui, rr, if i % 2 == 1 { th::STRIPE() } else { th::PANEL() }, selected, None);
            let ov = self.overrides.get(&t.path_key);
            for (ci, c) in T2.iter().enumerate() {
                let cb = cells[ci];
                let ch = ov.map(|o| o.has(c.0)).unwrap_or(false);
                let val = cell_text(t, i, c.0);
                let p = ui.painter();
                match c.3 {
                    "num" => th::cell_text(ui, cb, &val, th::base(), th::FAINT(), true),
                    "check" => {
                        let on = match c.0 { "sync" => !self.no_sync.contains(&t.path_key) && !t.sub.pgs, "sdh" => t.sdh, "forced" => t.forced, _ => t.default };
                        th::paint_box(ui, cb.center(), if on { "on" } else { "off" });
                    }
                    "pill" => {
                        let txt = th::fit(ui, &val, &th::small_bold(), cb.width() - 30.0);
                        let tw = th::text_width(ui, &txt, &th::small_bold()) + 16.0;
                        let pr = Rect::from_min_size(Pos2::new(cb.left() + 10.0, cb.top() + 7.0), Vec2::new(tw, cb.height() - 14.0));
                        let auto = !ch && t.sub.lang_auto;          // detected from the text: own colour until the user sets it
                        p.rect(pr, CornerRadius::same(9), th::PILL_BG(), if ch { Stroke::new(1.0, th::EDIT()) } else if auto { Stroke::new(1.0, th::AUTO()) } else { Stroke::NONE }, StrokeKind::Inside);
                        p.text(pr.center(), Align2::CENTER_CENTER, txt, th::small_bold(), if ch { th::EDIT() } else if auto { th::AUTO() } else { th::PILL_FG() });
                        if auto && resp.hovered() && pointer.map(|q| cb.contains(q)).unwrap_or(false) {
                            egui::show_tooltip_at_pointer(ui.ctx(), ui.layer_id(), egui::Id::new("auto_lang"), |ui| { ui.label("Language detected from the subtitle text"); });
                        }
                    }
                    "field" => {
                        let x1 = cb.left() + 5.0;
                        let mut x2 = cb.right() - 5.0;
                        let fr = Rect::from_min_max(Pos2::new(x1, cb.top() + 5.0), Pos2::new(x2, cb.bottom() - 5.0));
                        let is_editing = editing.as_ref().map(|e| e.path == t.path_key && e.key == c.0).unwrap_or(false);
                        p.rect(fr, CornerRadius::same(6), th::FIELD(), Stroke::new(1.0, if is_editing { th::ACCENT() } else if ch { th::EDIT() } else { th::BORDER() }), StrokeKind::Inside);
                        if c.0 == "tags" && !is_editing {
                            let br = Rect::from_min_max(Pos2::new(x2 - 28.0, cb.top() + 8.0), Pos2::new(x2 - 3.0, cb.bottom() - 8.0));
                            p.rect_filled(br, CornerRadius::same(4), th::HOVER());
                            p.text(br.center(), Align2::CENTER_CENTER, "…", th::base(), th::FG());
                            x2 = br.left();
                        }
                        if is_editing {
                            let e = editing.as_mut().unwrap();
                            edit_rect = Some(fr);
                            let er = Rect::from_min_max(Pos2::new(x1 + 8.0, fr.top() + 1.0), Pos2::new(x2 - 6.0, fr.bottom() - 1.0));
                            let te = egui::TextEdit::singleline(&mut e.text).frame(false).font(th::base()).margin(egui::Margin::ZERO)
                                .vertical_align(Align::Center).horizontal_align(if c.0 == "delay" { Align::Center } else { Align::Min }).desired_width(er.width());
                            // own child area: the editor must not move the row layout (rows below would shift up and cover it)
                            let mut cu = ui.new_child(UiBuilder::new().id_salt(("cell_edit", i, ci)).max_rect(er).layout(Layout::left_to_right(Align::Center)));
                            cu.set_clip_rect(er.intersect(ui.clip_rect()));
                            let r = cu.add_sized(er.size(), te);
                            if e.focus { r.request_focus(); e.focus = false;
                                if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), r.id) {
                                    st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(e.text.chars().count()))));
                                    st.store(ui.ctx(), r.id);
                                }
                            } else if r.lost_focus() {
                                let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
                                edit_done = Some((!esc, e.text.clone()));
                            }
                        } else {
                            let empty = val.is_empty();
                            let txt = if empty { c.5.to_string() } else { val.clone() };
                            let col = if empty { th::FAINT() } else if ch { th::EDIT() } else { th::FG() };
                            th::cell_text(ui, Rect::from_min_max(Pos2::new(x1 + 8.0, cb.top()), Pos2::new(x2 - 4.0, cb.bottom())), &txt, th::base(), col, c.0 == "delay");
                        }
                    }
                    _ => {
                        let col = if c.0 == "file" && !t.synced.is_empty() { th::SYNC() } else if c.0 == "lname" && t.sub.lang_auto && !ov.map(|o| o.has("lang")).unwrap_or(false) { th::AUTO() } else if c.3 == "muted" { th::MUTED() } else { th::FG() };
                        th::cell_text(ui, cb.shrink2(Vec2::new(10.0, 0.0)), &val, th::base(), col, false);
                    }
                }
            }
            if resp.is_pointer_button_down_on() && ui.input(|inp| inp.pointer.primary_pressed()) {
                if let Some(pos) = pointer { if let Some(ci) = th::col_at(cells, pos.x) { ev_press = Some((i, ci, pos.x, cells[ci])); } }
            }
            if resp.double_clicked() { if let Some(pos) = pointer { if let Some(ci) = th::col_at(cells, pos.x) { ev_double = Some((i, ci)); } } }
            if resp.secondary_clicked() { if let Some(pos) = pointer { ev_menu = Some((i, th::col_at(cells, pos.x).unwrap_or(0))); } }
            resp.context_menu(|ui| {
                ui.set_min_width(230.0);
                let mut item = |ui: &mut Ui, text: &str, key: &'static str| { if ui.add(egui::Button::new(text).frame(false)).clicked() { menu_action = Some(key); ui.close_menu(); } };
                item(ui, "Copy  (Ctrl+C)", "copy");
                ui.separator();
                item(ui, "Tick SYNC only for these", "sync_sel");
                if m_synced { item(ui, "Undo sync", "undo_sync"); }
                item(ui, "Set delay…", "delay");
                ui.separator();
                item(ui, "Source text", "src_text");
                item(ui, "Use provider as Source", "src_prov");
                if m_tagged { item(ui, "Clear Source tag", "src_clear"); }
                if m_edited { item(ui, "Reset edits", "reset"); }
                ui.separator();
                item(ui, "Remove from list  (Del)", "remove");
            });
        }, |ci| { if T2[ci].0 == "sync" { header_sync = true; } });

        // the inline editor
        if let (Some(e), Some(r)) = (&mut editing, edit_rect) {
            if e.text != typed { e.suggest.sel = None; }
            if picked_file.is_none() { picked_file = e.suggest.popup(c.ctx(), r, &e.text); }
        }
        if let Some(f) = picked_file { edit_done = Some((true, f)); }
        if let Some((commit, text)) = edit_done {
            let e = editing.take().unwrap();
            if commit { self.commit_edit(&e.path, &e.also, e.key, &text); }
        }
        if let (Some(e), Some((_, off))) = (&editing, info) { if (e.offset - off).abs() > 0.5 {         // scrolled: end the edit
            let e = editing.take().unwrap();
            let t = e.text.clone();
            self.commit_edit(&e.path, &e.also, e.key, &t);
        } }
        if let (Some(e), Some((_, off))) = (&mut editing, info) { e.offset = off; }
        if self.editing.is_none() { self.editing = editing; }
        if header_sync { self.on_sync_header(); }

        // press: tick columns, tags browse button, selection + hold to drag
        if let Some((row, ci, x, cell)) = ev_press {
            if self.editing.is_some() { let e = self.editing.take().unwrap(); let t = e.text.clone(); self.commit_edit(&e.path, &e.also, e.key, &t); }
            let c = T2[ci];
            self.track_cur_col = ci;
            if c.3 == "check" { self.toggle_flag(row, c.0); }
            else if c.0 == "tags" && x >= cell.right() - 5.0 - 28.0 {
                let p = &self.track_rows[row].path_key;
                let rows = if self.track_sel.contains(p) { self.selected_track_paths() } else { vec![p.clone()] };
                self.choose_tags(rows);
            } else {
                let key = self.track_rows[row].path_key.clone();
                let set = if self.track_sel.contains(&key) && self.track_sel.len() > 1 && !mods.command && !mods.shift { self.selected_track_paths() } else { vec![key.clone()] };
                if !(self.track_sel.contains(&key) && self.track_sel.len() > 1 && !mods.command && !mods.shift) { self.select_row_track(row, mods); }
                if !mods.command && !mods.shift { self.track_hold = Some(Hold { row, time: now, pos: pointer.unwrap_or_default(), armed: false, drop: None, set, cancelled: false }); }
            }
        }
        // press and move = drag the row(s) to a new place
        if let (Some(h), Some((inner, off))) = (&mut self.track_hold, info) {
            let n = self.track_rows.len();
            if c.input(|i| i.pointer.primary_down()) {
                let pos = pointer.unwrap_or(h.pos);
                if !h.armed && (pos - h.pos).length() > 6.0 { h.armed = true; }       // a click with a slightly moving hand is not a drag
                if h.armed {
                    c.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                    // near the top / bottom edge: scroll, faster the further out the pointer is
                    let dt = c.input(|i| i.stable_dt).min(0.05);
                    let max_off = (n as f32 * 34.0 - inner.height()).max(0.0);
                    let up = ((inner.top() + 34.0 - pos.y) / 34.0).clamp(0.0, 3.0);
                    let down = ((pos.y - inner.bottom() + 34.0) / 34.0).clamp(0.0, 3.0);
                    if (up > 0.0 && off > 0.0) || (down > 0.0 && off < max_off) { self.track_scroll = Some((off + (down - up) * 420.0 * dt).clamp(0.0, max_off)); }
                    let fy = (pos.y - inner.top() + off) / 34.0;
                    let d = if pos.y <= inner.top() { (off / 34.0) as usize } else { (fy.floor() as usize + if fy.fract() > 0.5 { 1 } else { 0 }).min(n) };
                    h.drop = Some(d.min(n));
                    c.ctx().request_repaint();
                }
            } else {
                let h = self.track_hold.take().unwrap();
                if let (true, Some(d)) = (h.armed, h.drop) { self.move_tracks_to(&h.set, d); }
            }
        }
        // drop line
        if let (Some(h), Some((inner, off))) = (&self.track_hold, info) {
            if let (true, Some(d)) = (h.armed, h.drop) {
                let y = inner.top() + d as f32 * 34.0 - off;
                if y >= inner.top() - 2.0 && y <= inner.bottom() + 2.0 {
                    c.painter().with_clip_rect(grid_r).rect_filled(Rect::from_min_max(Pos2::new(inner.left(), y - 1.0), Pos2::new(inner.right(), y + 2.0)), 0.0, th::ACCENT());
                }
                // what is being dragged, next to the pointer
                if let (Some(pos), Some(t)) = (pointer, self.track_rows.get(h.row)) {
                    let txt = if h.set.len() > 1 { format!("{} tracks", h.set.len()) } else if t.name.is_empty() { t.lang.clone() } else { format!("{}  ·  {}", t.lang, t.name) };
                    let r = Rect::from_min_size(pos + Vec2::new(14.0, 10.0), Vec2::new(th::text_width(&c, &txt, &th::bold()) + 20.0, 26.0));
                    let p = c.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("track_drag")));
                    p.rect_filled(r, CornerRadius::same(8), th::ACCENT());
                    p.text(r.center(), Align2::CENTER_CENTER, txt, th::bold(), th::ON_ACCENT());
                }
            }
        }
        // double-click: edit / open
        if let Some((row, ci)) = ev_double {
            self.track_hold = None;
            let c = T2[ci];
            let t = &self.track_rows[row];
            if c.4 {
                let value = match c.0 { "delay" => if t.delay != 0 { t.delay.to_string() } else { String::new() }, "lang" => t.lang.clone(), "name" => t.name.clone(), _ => t.tags.clone() };
                let suggest = if c.0 == "tags" { self.tag_suggest() } else { th::Suggest::default() };
                self.editing = Some(CellEdit { path: t.path_key.clone(), also: vec![], key: c.0, text: value, focus: true, offset: info.map(|x| x.1).unwrap_or(0.0), suggest });
            } else if matches!(c.0, "lname" | "provider" | "file") { let _ = services::open_path(&t.src); }
        }
        // right-click: select the row if it isn't
        if let Some((row, ci)) = ev_menu {
            self.menu_col = ci;
            self.menu_row = row;
            let k = self.track_rows[row].path_key.clone();
            if !self.track_sel.contains(&k) { self.track_sel = [k].into_iter().collect(); self.track_anchor = Some(row); }
        }
        if let Some(a) = menu_action { self.track_menu(c.ctx(), a); }
        if c.input(|i| i.key_pressed(egui::Key::Delete)) && c.ctx().memory(|m| m.focused().is_none()) && self.editing.is_none() && self.prompt.is_none() && self.settings.is_none() {
            let sel = self.selected_track_paths();
            self.remove_rows(&sel);
        }
        // Ctrl+C on the list: the current column of the selected rows
        if c.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) && c.ctx().memory(|m| m.focused().is_none()) && self.editing.is_none() {
            let col = self.track_cur_col;
            self.copy_column(c.ctx(), col);
        }
    }

    fn select_row_track(&mut self, i: usize, mods: egui::Modifiers) {
        let key = self.track_rows[i].path_key.clone();
        if mods.command {
            if !self.track_sel.remove(&key) { self.track_sel.insert(key); }
            self.track_anchor = Some(i);
        } else if mods.shift && self.track_anchor.is_some() {
            let a = self.track_anchor.unwrap().min(self.track_rows.len() - 1);
            self.track_sel = (a.min(i)..=a.max(i)).map(|k| self.track_rows[k].path_key.clone()).collect();
        } else {
            self.track_sel = [key].into_iter().collect();
            self.track_anchor = Some(i);
        }
    }

    pub fn copy_column(&mut self, ctx: &egui::Context, col: usize) {
        let mut rows: Vec<usize> = (0..self.track_rows.len()).filter(|&i| self.track_sel.contains(&self.track_rows[i].path_key)).collect();
        if rows.is_empty() { if let Some(a) = self.track_anchor { if a < self.track_rows.len() { rows.push(a); } } }
        let text = rows.iter().map(|&r| {
            let t = &self.track_rows[r];
            match T2[col].3 { "check" => String::new(), _ => match T2[col].0 { "tags" => t.tags.clone(), "file" => t.sub.name.clone(), k => cell_text(t, r, k) } }
        }).collect::<Vec<_>>().join("\r\n");
        if !text.trim().is_empty() { ctx.copy_text(text); }
    }

    fn track_menu(&mut self, ctx: &egui::Context, a: &str) {
        let sel = self.selected_track_paths();
        match a {
            "copy" => { let c = self.menu_col; self.copy_column(ctx, c); }
            "sync_sel" => self.set_sync(Some(sel)),
            "undo_sync" => self.undo_sync(sel),
            // typed in the cell of the clicked row, for all selected rows (offset NAN: taken from the list on the next frame)
            "src_text" => if let Some(t) = self.track_rows.get(self.menu_row).cloned() {
                self.editing = Some(CellEdit { path: t.path_key, also: sel, key: "tags", text: t.tags, focus: true, offset: f32::NAN, suggest: self.tag_suggest() });
            },
            "src_prov" => self.source_from_provider(sel),
            "src_clear" => self.clear_tags(sel),
            "delay" => self.ask_delay(sel),
            "reset" => self.reset_rows(&sel),
            "remove" => self.remove_rows(&sel),
            _ => {}
        }
    }
}

pub fn cell_text(t: &core::Track, i: usize, key: &str) -> String {
    match key {
        "n" => (i + 1).to_string(),
        "lang" => t.lang.clone(),
        "lname" => core::lang_display(&t.lang),
        "name" => t.name.clone(),
        "delay" => if t.delay != 0 { format!("{}{} ms", if t.delay > 0 { "+" } else { "" }, t.delay) } else { String::new() },
        "tags" => if core::is_xml_path(&t.tags) { format!("XML · {}", core::file_name(&t.tags)) } else { t.tags.clone() },
        "provider" => t.sub.provider.clone(),
        "file" => (if !t.synced.is_empty() { "⟳ synced · " } else { "" }).to_string() + &t.sub.name,
        _ => String::new(),
    }
}

#[allow(dead_code)]
fn unused(_: HashSet<String>) {}
