// Dark theme, fonts and the custom widgets (button, tick box, radio, segmented control, field, card, grid)
use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

pub const fn rgb(c: u32) -> Color32 { Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8) }

/// One colour theme. Switch with set_theme; the colour functions below always return the active theme's colours.
pub struct Palette { pub key: &'static str, pub name: &'static str, pub light: bool, pub bg: Color32, pub sidebar: Color32, pub panel: Color32, pub head_bg: Color32, pub stripe: Color32, pub field: Color32, pub hover: Color32, pub border: Color32, pub box_border: Color32, pub fg: Color32, pub muted: Color32, pub faint: Color32, pub off_fg: Color32, pub accent: Color32, pub accent_hi: Color32, pub accent_dn: Color32, pub on_accent: Color32, pub sel: Color32, pub pill_bg: Color32, pub pill_fg: Color32, pub miss_bg: Color32, pub miss_fg: Color32, pub have_bg: Color32, pub have_fg: Color32, pub ok: Color32, pub err: Color32, pub sync: Color32, pub shift: Color32, pub edit: Color32, pub logo: &'static [u8] }

pub static THEMES: [Palette; 14] = [
    Palette { key: "midnight", name: "Midnight teal", light: false, bg: rgb(0x0a0f17), sidebar: rgb(0x0d141f), panel: rgb(0x101824), head_bg: rgb(0x142030), stripe: rgb(0x131c29), field: rgb(0x17212e), hover: rgb(0x1f2b3a), border: rgb(0x1d2836), box_border: rgb(0x4f6176), fg: rgb(0xe8eef5), muted: rgb(0x9aabbf), faint: rgb(0x62738a), off_fg: rgb(0x7a889a), accent: rgb(0x2dd4bf), accent_hi: rgb(0x5eead4), accent_dn: rgb(0x14b8a6), on_accent: rgb(0x042a26), sel: rgb(0x113a3e), pill_bg: rgb(0x0f3338), pill_fg: rgb(0x8ff0e0), miss_bg: rgb(0x1f1c17), miss_fg: rgb(0xf5b971), have_bg: rgb(0x10231f), have_fg: rgb(0x86e3b0), ok: rgb(0x86e0a6), err: rgb(0xff7b7b), sync: rgb(0x7cc4ff), shift: rgb(0xffc46b), edit: rgb(0xffd479), logo: include_bytes!("../res/logo_midnight.png") },
    Palette { key: "charcoal", name: "Charcoal", light: false, bg: rgb(0x121212), sidebar: rgb(0x0e0e0e), panel: rgb(0x191919), head_bg: rgb(0x1e1e1e), stripe: rgb(0x1c1c1c), field: rgb(0x232323), hover: rgb(0x2d2d2d), border: rgb(0x272727), box_border: rgb(0x5c5c5c), fg: rgb(0xededed), muted: rgb(0xa3a3a3), faint: rgb(0x676767), off_fg: rgb(0x808080), accent: rgb(0xe4e4e7), accent_hi: rgb(0xffffff), accent_dn: rgb(0xc4c4c8), on_accent: rgb(0x141414), sel: rgb(0x2b2b2e), pill_bg: rgb(0x2a2a2a), pill_fg: rgb(0xe0e0e0), miss_bg: rgb(0x221d17), miss_fg: rgb(0xf2b56b), have_bg: rgb(0x15211a), have_fg: rgb(0x8ad9a8), ok: rgb(0x8ad9a8), err: rgb(0xff8080), sync: rgb(0x82b8ff), shift: rgb(0xffc46b), edit: rgb(0xf5d77e), logo: include_bytes!("../res/logo_charcoal.png") },
    Palette { key: "catppuccin", name: "Catppuccin Mocha", light: false, bg: rgb(0x181825), sidebar: rgb(0x11111b), panel: rgb(0x1e1e2e), head_bg: rgb(0x252536), stripe: rgb(0x222233), field: rgb(0x313244), hover: rgb(0x45475a), border: rgb(0x2b2c3e), box_border: rgb(0x6c7086), fg: rgb(0xcdd6f4), muted: rgb(0xa6adc8), faint: rgb(0x6c7086), off_fg: rgb(0x7f849c), accent: rgb(0xcba6f7), accent_hi: rgb(0xdcc3fb), accent_dn: rgb(0xb48ef0), on_accent: rgb(0x1e1e2e), sel: rgb(0x3a3250), pill_bg: rgb(0x352f4a), pill_fg: rgb(0xdcc3fb), miss_bg: rgb(0x2a2424), miss_fg: rgb(0xfab387), have_bg: rgb(0x1f2b28), have_fg: rgb(0xa6e3a1), ok: rgb(0xa6e3a1), err: rgb(0xf38ba8), sync: rgb(0x89b4fa), shift: rgb(0xf9e2af), edit: rgb(0xf9e2af), logo: include_bytes!("../res/logo_catppuccin.png") },
    Palette { key: "cappuccino", name: "Cappuccino", light: false, bg: rgb(0x1a1411), sidebar: rgb(0x15100d), panel: rgb(0x221a16), head_bg: rgb(0x2a201a), stripe: rgb(0x261d18), field: rgb(0x2e241e), hover: rgb(0x3b2f27), border: rgb(0x33281f), box_border: rgb(0x7a6555), fg: rgb(0xf3e9dc), muted: rgb(0xc2ae98), faint: rgb(0x85705f), off_fg: rgb(0x957f6d), accent: rgb(0xd4a373), accent_hi: rgb(0xe2bb91), accent_dn: rgb(0xbf8b59), on_accent: rgb(0x2a1a0e), sel: rgb(0x3e2d20), pill_bg: rgb(0x3b2a1d), pill_fg: rgb(0xebc7a1), miss_bg: rgb(0x2e2116), miss_fg: rgb(0xf0b06a), have_bg: rgb(0x1f2a1c), have_fg: rgb(0xa8d5a2), ok: rgb(0xa8d5a2), err: rgb(0xf08a7e), sync: rgb(0x9cc7e6), shift: rgb(0xf4c56b), edit: rgb(0xf4d58d), logo: include_bytes!("../res/logo_cappuccino.png") },
    Palette { key: "violet", name: "Violet night", light: false, bg: rgb(0x0f0d17), sidebar: rgb(0x0c0a13), panel: rgb(0x16131f), head_bg: rgb(0x1c1828), stripe: rgb(0x191624), field: rgb(0x201c2d), hover: rgb(0x2b263b), border: rgb(0x241f33), box_border: rgb(0x5e5876), fg: rgb(0xece9f5), muted: rgb(0xa39dbb), faint: rgb(0x676181), off_fg: rgb(0x837d9a), accent: rgb(0xa78bfa), accent_hi: rgb(0xc4b5fd), accent_dn: rgb(0x8b5cf6), on_accent: rgb(0x1a1030), sel: rgb(0x2a2145), pill_bg: rgb(0x2a2145), pill_fg: rgb(0xc4b5fd), miss_bg: rgb(0x211c17), miss_fg: rgb(0xf5b971), have_bg: rgb(0x13221d), have_fg: rgb(0x86e3b0), ok: rgb(0x86e0a6), err: rgb(0xff7b9b), sync: rgb(0x7cc4ff), shift: rgb(0xffc46b), edit: rgb(0xffd479), logo: include_bytes!("../res/logo_violet.png") },
    Palette { key: "nord", name: "Nord", light: false, bg: rgb(0x2a2f3a), sidebar: rgb(0x242933), panel: rgb(0x2e3440), head_bg: rgb(0x343a47), stripe: rgb(0x313744), field: rgb(0x3b4252), hover: rgb(0x434c5e), border: rgb(0x3b4252), box_border: rgb(0x6b7488), fg: rgb(0xeceff4), muted: rgb(0xaeb7c7), faint: rgb(0x6e788c), off_fg: rgb(0x8690a2), accent: rgb(0x88c0d0), accent_hi: rgb(0x9fd0de), accent_dn: rgb(0x6fa9ba), on_accent: rgb(0x1f2733), sel: rgb(0x3b4a5c), pill_bg: rgb(0x34465a), pill_fg: rgb(0x9fd0de), miss_bg: rgb(0x3a3530), miss_fg: rgb(0xd08770), have_bg: rgb(0x2f3b36), have_fg: rgb(0xa3be8c), ok: rgb(0xa3be8c), err: rgb(0xbf616a), sync: rgb(0x81a1c1), shift: rgb(0xebcb8b), edit: rgb(0xebcb8b), logo: include_bytes!("../res/logo_nord.png") },
    Palette { key: "dracula", name: "Dracula", light: false, bg: rgb(0x21222c), sidebar: rgb(0x191a21), panel: rgb(0x282a36), head_bg: rgb(0x2f3240), stripe: rgb(0x2b2d3a), field: rgb(0x343746), hover: rgb(0x44475a), border: rgb(0x343746), box_border: rgb(0x6272a4), fg: rgb(0xf8f8f2), muted: rgb(0xbdbfd0), faint: rgb(0x6272a4), off_fg: rgb(0x8a8ca6), accent: rgb(0xff79c6), accent_hi: rgb(0xff96d3), accent_dn: rgb(0xe85fb0), on_accent: rgb(0x2a0f22), sel: rgb(0x44364f), pill_bg: rgb(0x3f2c45), pill_fg: rgb(0xff9fd8), miss_bg: rgb(0x332c28), miss_fg: rgb(0xffb86c), have_bg: rgb(0x24352c), have_fg: rgb(0x50fa7b), ok: rgb(0x50fa7b), err: rgb(0xff5555), sync: rgb(0x8be9fd), shift: rgb(0xf1fa8c), edit: rgb(0xf1fa8c), logo: include_bytes!("../res/logo_dracula.png") },
    Palette { key: "tokyo", name: "Tokyo Night", light: false, bg: rgb(0x16161e), sidebar: rgb(0x13131a), panel: rgb(0x1a1b26), head_bg: rgb(0x202233), stripe: rgb(0x1d1f2c), field: rgb(0x24283b), hover: rgb(0x2f354d), border: rgb(0x232637), box_border: rgb(0x565f89), fg: rgb(0xc0caf5), muted: rgb(0x9aa5ce), faint: rgb(0x565f89), off_fg: rgb(0x737aa2), accent: rgb(0x7aa2f7), accent_hi: rgb(0x98b6fa), accent_dn: rgb(0x5f8af0), on_accent: rgb(0x111628), sel: rgb(0x283457), pill_bg: rgb(0x24304f), pill_fg: rgb(0x9ab8fa), miss_bg: rgb(0x27221c), miss_fg: rgb(0xff9e64), have_bg: rgb(0x1b2a26), have_fg: rgb(0x9ece6a), ok: rgb(0x9ece6a), err: rgb(0xf7768e), sync: rgb(0x7dcfff), shift: rgb(0xe0af68), edit: rgb(0xe0af68), logo: include_bytes!("../res/logo_tokyo.png") },
    Palette { key: "gruvbox", name: "Gruvbox", light: false, bg: rgb(0x1d2021), sidebar: rgb(0x181a1b), panel: rgb(0x282828), head_bg: rgb(0x32302f), stripe: rgb(0x2c2b2a), field: rgb(0x3c3836), hover: rgb(0x504945), border: rgb(0x3c3836), box_border: rgb(0x7c6f64), fg: rgb(0xebdbb2), muted: rgb(0xbdae93), faint: rgb(0x7c6f64), off_fg: rgb(0x928374), accent: rgb(0xfe8019), accent_hi: rgb(0xff9a45), accent_dn: rgb(0xd65d0e), on_accent: rgb(0x1d2021), sel: rgb(0x45301f), pill_bg: rgb(0x45301f), pill_fg: rgb(0xffa25a), miss_bg: rgb(0x35291e), miss_fg: rgb(0xd79921), have_bg: rgb(0x2b3123), have_fg: rgb(0xb8bb26), ok: rgb(0xb8bb26), err: rgb(0xfb4934), sync: rgb(0x83a598), shift: rgb(0xfabd2f), edit: rgb(0xfabd2f), logo: include_bytes!("../res/logo_gruvbox.png") },
    Palette { key: "rosepine", name: "Rosé Pine", light: false, bg: rgb(0x191724), sidebar: rgb(0x15131f), panel: rgb(0x1f1d2e), head_bg: rgb(0x26233a), stripe: rgb(0x221f33), field: rgb(0x2a273f), hover: rgb(0x353149), border: rgb(0x26233a), box_border: rgb(0x6e6a86), fg: rgb(0xe0def4), muted: rgb(0x908caa), faint: rgb(0x6e6a86), off_fg: rgb(0x7d7994), accent: rgb(0xebbcba), accent_hi: rgb(0xf2d0ce), accent_dn: rgb(0xd9a3a0), on_accent: rgb(0x2a1a22), sel: rgb(0x3a2d3e), pill_bg: rgb(0x3a2a35), pill_fg: rgb(0xf2d0ce), miss_bg: rgb(0x2e2622), miss_fg: rgb(0xf6c177), have_bg: rgb(0x1d2a31), have_fg: rgb(0x9ccfd8), ok: rgb(0x9ccfd8), err: rgb(0xeb6f92), sync: rgb(0xc4a7e7), shift: rgb(0xf6c177), edit: rgb(0xf6c177), logo: include_bytes!("../res/logo_rosepine.png") },
    Palette { key: "forest", name: "Forest", light: false, bg: rgb(0x0d1310), sidebar: rgb(0x0a0f0c), panel: rgb(0x121a16), head_bg: rgb(0x17221c), stripe: rgb(0x141d18), field: rgb(0x1a251f), hover: rgb(0x24322a), border: rgb(0x1c2721), box_border: rgb(0x52665a), fg: rgb(0xe6efe9), muted: rgb(0x9db3a5), faint: rgb(0x617568), off_fg: rgb(0x7d9184), accent: rgb(0x4ade80), accent_hi: rgb(0x86efac), accent_dn: rgb(0x22c55e), on_accent: rgb(0x052e16), sel: rgb(0x173a26), pill_bg: rgb(0x14351f), pill_fg: rgb(0x86efac), miss_bg: rgb(0x211d16), miss_fg: rgb(0xf5b971), have_bg: rgb(0x1a2a12), have_fg: rgb(0xbef264), ok: rgb(0x86efac), err: rgb(0xff7b7b), sync: rgb(0x7cc4ff), shift: rgb(0xffc46b), edit: rgb(0xffd479), logo: include_bytes!("../res/logo_forest.png") },
    Palette { key: "ocean", name: "Ocean", light: false, bg: rgb(0x0b1220), sidebar: rgb(0x08101c), panel: rgb(0x0f1a2c), head_bg: rgb(0x142238), stripe: rgb(0x111d31), field: rgb(0x16243a), hover: rgb(0x1e3049), border: rgb(0x1a2940), box_border: rgb(0x4b6283), fg: rgb(0xe6eef9), muted: rgb(0x9cb0cc), faint: rgb(0x5f7594), off_fg: rgb(0x7b8faa), accent: rgb(0x3b82f6), accent_hi: rgb(0x60a5fa), accent_dn: rgb(0x2563eb), on_accent: rgb(0xffffff), sel: rgb(0x15315e), pill_bg: rgb(0x163056), pill_fg: rgb(0x93c5fd), miss_bg: rgb(0x201d18), miss_fg: rgb(0xf5b971), have_bg: rgb(0x10261f), have_fg: rgb(0x86e3b0), ok: rgb(0x86e0a6), err: rgb(0xff7b7b), sync: rgb(0x67e8f9), shift: rgb(0xffc46b), edit: rgb(0xffd479), logo: include_bytes!("../res/logo_ocean.png") },
    Palette { key: "crimson", name: "Crimson", light: false, bg: rgb(0x120c0e), sidebar: rgb(0x0e090b), panel: rgb(0x1a1114), head_bg: rgb(0x22161a), stripe: rgb(0x1d1317), field: rgb(0x25191d), hover: rgb(0x33222a), border: rgb(0x2a1c21), box_border: rgb(0x6e5560), fg: rgb(0xf3e8eb), muted: rgb(0xbca3ab), faint: rgb(0x7c626b), off_fg: rgb(0x947b84), accent: rgb(0xf43f5e), accent_hi: rgb(0xfb7185), accent_dn: rgb(0xe11d48), on_accent: rgb(0xffffff), sel: rgb(0x3d1620), pill_bg: rgb(0x3f1a24), pill_fg: rgb(0xfda4af), miss_bg: rgb(0x261d16), miss_fg: rgb(0xf5b971), have_bg: rgb(0x142219), have_fg: rgb(0x86e3b0), ok: rgb(0x86e0a6), err: rgb(0xff8a8a), sync: rgb(0x7cc4ff), shift: rgb(0xffc46b), edit: rgb(0xffd479), logo: include_bytes!("../res/logo_crimson.png") },
    Palette { key: "latte", name: "Latte (light)", light: true, bg: rgb(0xe6e9ef), sidebar: rgb(0xdce0e8), panel: rgb(0xeff1f5), head_bg: rgb(0xe3e6ed), stripe: rgb(0xe9ecf2), field: rgb(0xffffff), hover: rgb(0xd5d9e3), border: rgb(0xccd0da), box_border: rgb(0x8c8fa1), fg: rgb(0x4c4f69), muted: rgb(0x6c6f85), faint: rgb(0x9ca0b0), off_fg: rgb(0x8c8fa1), accent: rgb(0x8839ef), accent_hi: rgb(0x9d5cf3), accent_dn: rgb(0x7527d8), on_accent: rgb(0xffffff), sel: rgb(0xdcd0f7), pill_bg: rgb(0xe4d9fb), pill_fg: rgb(0x7527d8), miss_bg: rgb(0xf7e7da), miss_fg: rgb(0xc2570a), have_bg: rgb(0xdff0dc), have_fg: rgb(0x2f7d1f), ok: rgb(0x40a02b), err: rgb(0xd20f39), sync: rgb(0x1e66f5), shift: rgb(0xc27a0e), edit: rgb(0xdf8e1d), logo: include_bytes!("../res/logo_latte.png") },
];

static THEME: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn pal() -> &'static Palette { &THEMES[THEME.load(std::sync::atomic::Ordering::Relaxed).min(THEMES.len() - 1)] }
pub fn theme_key() -> &'static str { pal().key }

#[allow(non_snake_case)] #[inline] pub fn BG() -> Color32 { pal().bg }
#[allow(non_snake_case)] #[inline] pub fn SIDEBAR() -> Color32 { pal().sidebar }
#[allow(non_snake_case)] #[inline] pub fn PANEL() -> Color32 { pal().panel }
#[allow(non_snake_case)] #[inline] pub fn HEAD_BG() -> Color32 { pal().head_bg }
#[allow(non_snake_case)] #[inline] pub fn STRIPE() -> Color32 { pal().stripe }
#[allow(non_snake_case)] #[inline] pub fn FIELD() -> Color32 { pal().field }
#[allow(non_snake_case)] #[inline] pub fn HOVER() -> Color32 { pal().hover }
#[allow(non_snake_case)] #[inline] pub fn BORDER() -> Color32 { pal().border }
#[allow(non_snake_case)] #[inline] pub fn BOX_BORDER() -> Color32 { pal().box_border }
#[allow(non_snake_case)] #[inline] pub fn FG() -> Color32 { pal().fg }
#[allow(non_snake_case)] #[inline] pub fn MUTED() -> Color32 { pal().muted }
#[allow(non_snake_case)] #[inline] pub fn FAINT() -> Color32 { pal().faint }
#[allow(non_snake_case)] #[inline] pub fn OFF_FG() -> Color32 { pal().off_fg }
#[allow(non_snake_case)] #[inline] pub fn ACCENT() -> Color32 { pal().accent }
#[allow(non_snake_case)] #[inline] pub fn ACCENT_HI() -> Color32 { pal().accent_hi }
#[allow(non_snake_case)] #[inline] pub fn ACCENT_DN() -> Color32 { pal().accent_dn }
#[allow(non_snake_case)] #[inline] pub fn ON_ACCENT() -> Color32 { pal().on_accent }
#[allow(non_snake_case)] #[inline] pub fn SEL() -> Color32 { pal().sel }
#[allow(non_snake_case)] #[inline] pub fn PILL_BG() -> Color32 { pal().pill_bg }
#[allow(non_snake_case)] #[inline] pub fn PILL_FG() -> Color32 { pal().pill_fg }
#[allow(non_snake_case)] #[inline] pub fn MISS_BG() -> Color32 { pal().miss_bg }
#[allow(non_snake_case)] #[inline] pub fn MISS_FG() -> Color32 { pal().miss_fg }
#[allow(non_snake_case)] #[inline] pub fn HAVE_BG() -> Color32 { pal().have_bg }
#[allow(non_snake_case)] #[inline] pub fn HAVE_FG() -> Color32 { pal().have_fg }
#[allow(non_snake_case)] #[inline] pub fn OK() -> Color32 { pal().ok }
#[allow(non_snake_case)] #[inline] pub fn ERR() -> Color32 { pal().err }
#[allow(non_snake_case)] #[inline] pub fn SYNC() -> Color32 { pal().sync }
#[allow(non_snake_case)] #[inline] pub fn SHIFT() -> Color32 { pal().shift }
/// A language detected from the subtitle text
#[allow(non_snake_case)] #[inline] pub fn AUTO() -> Color32 { pal().sync }
#[allow(non_snake_case)] #[inline] pub fn EDIT() -> Color32 { pal().edit }


/// corner radius of buttons / fields, and of cards
pub const R_CTRL: u8 = 8;
pub const R_CARD: u8 = 14;

pub const SZ_BASE: f32 = 13.0;
pub const SZ_SMALL: f32 = 11.3;
pub const SZ_TITLE: f32 = 21.0;

pub fn base() -> FontId { FontId::new(SZ_BASE, FontFamily::Proportional) }
pub fn small() -> FontId { FontId::new(SZ_SMALL, FontFamily::Proportional) }
pub fn bold() -> FontId { FontId::new(SZ_BASE, FontFamily::Name("bold".into())) }
pub fn small_bold() -> FontId { FontId::new(SZ_SMALL, FontFamily::Name("bold".into())) }
pub fn title() -> FontId { FontId::new(SZ_TITLE, FontFamily::Name("title".into())) }
pub fn mono() -> FontId { FontId::new(SZ_BASE, FontFamily::Monospace) }

/// Segoe UI (+ Semibold, Bold), Segoe UI Symbol for ▶ ▼ ● ⟳ ✔ ✘, Microsoft YaHei for CJK file names, Consolas for logs
/// egui's own colours (windows, menus, text cursor, selection) from the active theme
pub fn apply_visuals(ctx: &egui::Context) {
    let mut v = if pal().light { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.panel_fill = BG();
    v.window_fill = BG();
    v.extreme_bg_color = FIELD();
    v.faint_bg_color = STRIPE();
    v.override_text_color = Some(FG());
    v.selection.bg_fill = SEL();
    v.selection.stroke = Stroke::new(1.0, FG());
    v.window_corner_radius = CornerRadius::same(R_CARD);
    v.menu_corner_radius = CornerRadius::same(R_CTRL);
    v.hyperlink_color = ACCENT();
    v.window_stroke = Stroke::new(1.0, BORDER());
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER());
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, FG());
    v.widgets.noninteractive.bg_fill = PANEL();
    v.widgets.inactive.bg_fill = FIELD();
    v.widgets.inactive.weak_bg_fill = FIELD();
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER());
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, FG());
    v.widgets.hovered.bg_fill = HOVER();
    v.widgets.hovered.weak_bg_fill = HOVER();
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER());
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, FG());
    v.widgets.active.bg_fill = BORDER();
    v.widgets.active.weak_bg_fill = BORDER();
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT());
    v.widgets.active.fg_stroke = Stroke::new(1.0, FG());
    v.widgets.open.bg_fill = FIELD();
    v.widgets.open.weak_bg_fill = FIELD();
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 4], blur: 12, spread: 0, color: Color32::from_black_alpha(if pal().light { 40 } else { 120 }) };
    v.window_shadow = v.popup_shadow;
    v.text_cursor.stroke = Stroke::new(1.5, FG());
    ctx.set_visuals(v);
}

/// Switch the colour theme (by key, e.g. "charcoal"); unknown keys fall back to the first theme
pub fn set_theme(ctx: &egui::Context, key: &str) {
    let i = THEMES.iter().position(|t| t.key == key).unwrap_or(0);
    THEME.store(i, std::sync::atomic::Ordering::Relaxed);
    apply_visuals(ctx);
    ctx.request_repaint_of(egui::ViewportId::ROOT);
}

pub fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into()) + r"\Fonts\";
    let mut load = |key: &str, file: &str| -> bool {
        match std::fs::read(format!("{dir}{file}")) {
            Ok(b) => {
                // Segoe UI: egui centres the whole line box (incl. room for descenders), so text looks ~1 px low
                // in buttons and rows; lift it so the letters themselves sit in the middle.
                let mut fd = egui::FontData::from_owned(b);
                if key.starts_with("segoe") || key == "semibold" { fd = fd.tweak(egui::FontTweak { y_offset_factor: -0.075, ..Default::default() }); }
                fonts.font_data.insert(key.into(), fd.into());
                true
            }
            Err(_) => false,
        }
    };
    let ui = load("segoe", "segoeui.ttf");
    let sb = load("semibold", "seguisb.ttf");
    let bd = load("segoebold", "segoeuib.ttf");
    let sym = load("symbol", "seguisym.ttf");
    let cjk = load("cjk", "msyh.ttc");
    let has_mono = load("cascadia", "CascadiaMono.ttf") || load("cascadia", "consola.ttf");
    let mut fallback: Vec<String> = vec![];
    if sym { fallback.push("symbol".into()); }
    if cjk { fallback.push("cjk".into()); }
    let defaults: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut prop: Vec<String> = vec![];
    if ui { prop.push("segoe".into()); }
    prop.extend(fallback.iter().cloned());
    prop.extend(defaults.iter().cloned());
    let mut boldf: Vec<String> = vec![];
    if sb { boldf.push("semibold".into()); } else if ui { boldf.push("segoe".into()); }
    boldf.extend(prop.iter().cloned());
    let mut titlef: Vec<String> = vec![];
    if bd { titlef.push("segoebold".into()); }
    titlef.extend(boldf.iter().cloned());
    let mut monof: Vec<String> = vec![];
    if has_mono { monof.push("cascadia".into()); }
    monof.extend(fallback.iter().cloned());
    monof.extend(fonts.families.get(&FontFamily::Monospace).cloned().unwrap_or_default());
    fonts.families.insert(FontFamily::Proportional, prop);
    fonts.families.insert(FontFamily::Monospace, monof);
    fonts.families.insert(FontFamily::Name("bold".into()), boldf);
    fonts.families.insert(FontFamily::Name("title".into()), titlef);
    ctx.set_fonts(fonts);
    apply_visuals(ctx);
    ctx.tessellation_options_mut(|t| { t.round_text_to_pixels = true; t.round_rects_to_pixels = true; });
    ctx.style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(6.0, 6.0);
        s.spacing.button_padding = Vec2::new(10.0, 4.0);
        s.spacing.scroll = egui::style::ScrollStyle::solid();
        s.spacing.scroll.bar_width = 10.0;
        s.text_styles.insert(egui::TextStyle::Body, base());
        s.text_styles.insert(egui::TextStyle::Button, base());
        s.text_styles.insert(egui::TextStyle::Small, small());
        s.text_styles.insert(egui::TextStyle::Monospace, mono());
        s.text_styles.insert(egui::TextStyle::Heading, title());
        s.interaction.tooltip_delay = 0.4;
    });
}

// ------------------------------------------------------------------ text helpers
pub fn text_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.fonts(|f| f.layout_no_wrap(text.to_string(), font.clone(), FG()).size().x)
}

/// Cut text with "…" to fit w points.
pub fn fit(ui: &Ui, text: &str, font: &FontId, w: f32) -> String {
    if w <= 10.0 { return String::new(); }
    if text_width(ui, text, font) <= w { return text.to_string(); }
    let chars: Vec<char> = text.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let s: String = chars[..mid].iter().collect::<String>() + "…";
        if text_width(ui, &s, font) <= w { lo = mid; } else { hi = mid - 1; }
    }
    chars[..lo].iter().collect::<String>() + "…"
}

/// Text in a rect: vertically centred, left / centre aligned, cut with "…"
pub fn cell_text(ui: &Ui, rect: Rect, text: &str, font: FontId, color: Color32, center: bool) {
    let t = fit(ui, text, &font, rect.width());
    if center { ui.painter().text(rect.center(), Align2::CENTER_CENTER, t, font, color); }
    else { ui.painter().text(Pos2::new(rect.left(), rect.center().y), Align2::LEFT_CENTER, t, font, color); }
}

pub fn label(ui: &mut Ui, text: &str, color: Color32, font: FontId) -> Response {
    ui.add(egui::Label::new(egui::RichText::new(text).font(font).color(color)).selectable(false))
}
pub fn head(ui: &mut Ui, text: &str) -> Response { label(ui, &text.to_uppercase(), MUTED(), small_bold()) }
pub fn muted(ui: &mut Ui, text: &str) -> Response { label(ui, text, MUTED(), base()) }
pub fn wrap_muted(ui: &mut Ui, text: &str, font: FontId) -> Response {
    ui.add(egui::Label::new(egui::RichText::new(text).font(font).color(MUTED())).wrap().selectable(false))
}

// ------------------------------------------------------------------ painted controls
pub fn paint_box(ui: &Ui, center: Pos2, state: &str) {
    let size = 16.0;
    let r = Rect::from_center_size(center, Vec2::splat(size * 0.8));
    let rad = CornerRadius::same((size * 0.22) as u8);
    let p = ui.painter();
    if state == "off" {
        p.rect(r, rad, FIELD(), Stroke::new(1.3, BOX_BORDER()), egui::StrokeKind::Inside);
    } else {
        p.rect_filled(r, rad, ACCENT());
        let o = center - Vec2::splat(size / 2.0);
        let pt = |x: f32, y: f32| o + Vec2::new(x * size, y * size);
        let st = Stroke::new(size * 0.13, ON_ACCENT());
        if state == "on" {
            p.line_segment([pt(0.28, 0.52), pt(0.44, 0.68)], st);
            p.line_segment([pt(0.44, 0.68), pt(0.74, 0.35)], st);
            p.circle_filled(pt(0.44, 0.68), size * 0.065, ON_ACCENT());
        } else {
            p.line_segment([pt(0.30, 0.5), pt(0.70, 0.5)], st);
        }
    }
}

pub fn paint_radio(ui: &Ui, center: Pos2, on: bool) {
    let d = 15.0;
    let p = ui.painter();
    if on {
        p.circle_filled(center, d / 2.0, ACCENT());
        p.circle_filled(center, d * 0.18, ON_ACCENT());
    } else {
        p.circle(center, d / 2.0 - 0.7, FIELD(), Stroke::new(1.4, BOX_BORDER()));
    }
}

/// Flat button. Accent = blue. Disabled: accent -> muted blue, others -> dim field (like the C# FlatBtn).
pub fn button_ex(ui: &mut Ui, text: &str, accent: bool, enabled: bool, min_w: f32) -> Response {
    let font = if accent { bold() } else { base() };
    let tw = text_width(ui, text, &font);
    let size = Vec2::new((tw + 28.0).max(min_w), 32.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    if ui.is_rect_visible(rect) {
        let (bg, border, fg) = if !enabled {
            if accent { (SEL(), SEL(), PILL_FG()) } else { (FIELD(), FIELD(), FAINT()) }
        } else if resp.is_pointer_button_down_on() {
            if accent { (ACCENT_DN(), ACCENT_DN(), ON_ACCENT()) } else { (BORDER(), BORDER(), FG()) }
        } else if resp.hovered() {
            if accent { (ACCENT_HI(), ACCENT_HI(), ON_ACCENT()) } else { (HOVER(), HOVER(), FG()) }
        } else if accent { (ACCENT(), ACCENT(), ON_ACCENT()) } else { (FIELD(), FIELD(), FG()) };
        ui.painter().rect(rect, CornerRadius::same(R_CTRL), bg, Stroke::new(1.0, border), egui::StrokeKind::Inside);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, fg);
    }
    if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}
/// "Browse…" button placed right after a field (small gap so the rounded shapes don't touch)
pub fn browse(ui: &mut Ui) -> Response { button(ui, "Browse…") }
/// Exact width a button_ex with this text will take (so fields next to buttons can be sized without overlap)
pub fn btn_w(ui: &Ui, text: &str, accent: bool) -> f32 { (text_width(ui, text, &if accent { bold() } else { base() }) + 28.0).max(80.0) }
pub fn button(ui: &mut Ui, text: &str) -> Response { button_ex(ui, text, false, true, 80.0) }
pub fn accent_button(ui: &mut Ui, text: &str) -> Response { button_ex(ui, text, true, true, 80.0) }

/// Button filling a given width
pub fn wide_button(ui: &mut Ui, text: &str, w: f32, h: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let bg = if resp.is_pointer_button_down_on() { BORDER() } else if resp.hovered() { HOVER() } else { FIELD() };
    ui.painter().rect_filled(rect, CornerRadius::same(R_CTRL), bg);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, base(), FG());
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Tick box + text
pub fn check(ui: &mut Ui, value: &mut bool, text: &str, enabled: bool) -> Response {
    let tw = text_width(ui, text, &base());
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(tw + 28.0, 26.0), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.clicked() { *value = !*value; resp.mark_changed(); }
    paint_box(ui, Pos2::new(rect.left() + 8.0, rect.center().y), if *value && enabled { "on" } else { "off" });
    ui.painter().text(Pos2::new(rect.left() + 24.0, rect.center().y), Align2::LEFT_CENTER, text, base(), if enabled { FG() } else { FAINT() });
    if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}

/// Round radio option
pub fn radio(ui: &mut Ui, value: &mut String, key: &str, text: &str) -> bool {
    let tw = text_width(ui, text, &base());
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(tw + 30.0, 24.0), Sense::click());
    let on = value == key;
    paint_radio(ui, Pos2::new(rect.left() + 8.5, rect.center().y), on);
    ui.painter().text(Pos2::new(rect.left() + 24.0, rect.center().y), Align2::LEFT_CENTER, text, base(), FG());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() && !on { *value = key.to_string(); return true; }
    false
}

/// Segmented control (tabs / options). Returns true when the value changed.
pub fn seg(ui: &mut Ui, value: &mut String, items: &[(&str, String)]) -> bool {
    let widths: Vec<f32> = items.iter().map(|(_, l)| text_width(ui, l, &bold()) + 28.0).collect();
    let total = widths.iter().sum::<f32>() + 8.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total, 32.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(R_CTRL + 2), FIELD());
    let mut x = rect.left() + 4.0;
    let mut changed = false;
    for (i, (k, l)) in items.iter().enumerate() {
        let r = Rect::from_min_size(Pos2::new(x, rect.top() + 4.0), Vec2::new(widths[i], rect.height() - 8.0));
        let resp = ui.interact(r, ui.id().with(("seg", k, rect.left() as i32, rect.top() as i32)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let on = value == k;
        if on || resp.hovered() { ui.painter().rect_filled(r, CornerRadius::same(R_CTRL - 1), if on { ACCENT() } else { HOVER() }); }
        ui.painter().text(r.center(), Align2::CENTER_CENTER, l, if on { bold() } else { base() }, if on { ON_ACCENT() } else { MUTED() });
        if resp.clicked() && !on { *value = k.to_string(); changed = true; }
        x += widths[i];
    }
    changed
}

/// Text field (32 high) with a border that turns blue when focused
/// Suggestion list under a text box. Nothing is highlighted until the user picks, so Enter keeps the typed text.
#[derive(Default)]
pub struct Suggest { pub files: Vec<String>, pub sel: Option<usize> }

impl Suggest {
    const MAX: usize = 10;
    fn hits(&self, typed: &str) -> Vec<String> { let mut h = crate::core::suggest_files(&self.files, typed); h.truncate(Self::MAX); h }

    /// Call before the text box: Up / Down move through the list, Enter takes the highlighted file
    pub fn keys(&mut self, ctx: &egui::Context, typed: &str) -> Option<String> {
        if self.files.is_empty() { return None; }
        let hits = self.hits(typed);
        if hits.is_empty() { self.sel = None; return None; }
        let n = hits.len();
        let none = egui::Modifiers::NONE;
        let (down, up) = ctx.input_mut(|i| (i.consume_key(none, egui::Key::ArrowDown), i.consume_key(none, egui::Key::ArrowUp)));
        if down { self.sel = match self.sel { None => Some(0), Some(k) if k + 1 < n => Some(k + 1), _ => None }; }
        if up { self.sel = match self.sel { None => Some(n - 1), Some(0) => None, Some(k) => Some(k - 1) }; }
        let k = self.sel.filter(|k| *k < n)?;
        ctx.input_mut(|i| i.consume_key(none, egui::Key::Enter)).then(|| hits[k].clone())
    }

    /// Call after the text box: draws the list below it (above when there is no room). Returns the file that was clicked.
    pub fn popup(&mut self, ctx: &egui::Context, anchor: Rect, typed: &str) -> Option<String> {
        if self.files.is_empty() { return None; }
        let hits = self.hits(typed);
        if hits.is_empty() { return None; }
        let (rh, screen) = (30.0, ctx.screen_rect());
        let h = hits.len() as f32 * rh + 8.0;
        let mut picked = None;
        let area = egui::Area::new(egui::Id::new("suggest")).order(egui::Order::Foreground).constrain(false);
        let w = ctx.fonts(|f| hits.iter().map(|p| f.layout_no_wrap(crate::core::file_name(p), base(), FG()).size().x).fold(0.0, f32::max)) + 32.0;
        let w = w.max(anchor.width()).min(screen.width() - 16.0);
        let y = if anchor.bottom() + 4.0 + h <= screen.bottom() - 4.0 { anchor.bottom() + 4.0 } else { anchor.top() - 4.0 - h };
        let pos = Pos2::new(anchor.left().min(screen.right() - 8.0 - w), y);
        let shown = area.fixed_pos(pos).show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click_and_drag());
            ui.painter().rect(r, CornerRadius::same(8), HEAD_BG(), Stroke::new(1.0, ACCENT()), egui::StrokeKind::Inside);
            let (pointer, pressed) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.primary_pressed()));
            for (k, p) in hits.iter().enumerate() {
                let rr = Rect::from_min_size(Pos2::new(r.left() + 4.0, r.top() + 4.0 + k as f32 * rh), Vec2::new(w - 8.0, rh));
                let over = pointer.map(|q| rr.contains(q)).unwrap_or(false);
                if over { ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand); }
                if over || self.sel == Some(k) { ui.painter().rect_filled(rr, CornerRadius::same(6), if self.sel == Some(k) { SEL() } else { HOVER() }); }
                let name = fit(ui, &crate::core::file_name(p), &base(), rr.width() - 20.0);
                ui.painter().text(Pos2::new(rr.left() + 10.0, rr.center().y), egui::Align2::LEFT_CENTER, name, base(), FG());
                // on press, not on release: the press already takes the keyboard from the text box, which ends the edit
                if over && pressed { picked = Some(p.clone()); }
            }
        });
        ctx.move_to_top(shown.response.layer_id);
        picked
    }
}

pub fn field(ui: &mut Ui, text: &mut String, width: f32, hint: &str, password: bool, font: FontId) -> Response {
    let (rect, slot) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(R_CTRL), FIELD());
    let inner = rect.shrink2(Vec2::new(8.0, 0.0));
    let te = egui::TextEdit::singleline(text).frame(false).font(font).password(password)
        .hint_text(egui::RichText::new(hint).color(FAINT())).desired_width(inner.width()).vertical_align(egui::Align::Center)
        .margin(egui::Margin::ZERO);
    // the editor goes into its own child area: ui.put would move the layout cursor back, and the next widget
    // (e.g. a Browse button) would then overlap the end of the field
    let er = Rect::from_min_max(Pos2::new(inner.left(), rect.top() + 1.0), Pos2::new(inner.right(), rect.bottom() - 1.0));
    let mut cu = ui.new_child(egui::UiBuilder::new().id_salt(slot.id).max_rect(er).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let resp = cu.add_sized(er.size(), te);
    ui.painter().rect_stroke(rect, CornerRadius::same(R_CTRL), if resp.has_focus() { Stroke::new(1.5, ACCENT()) } else { Stroke::new(1.0, BORDER()) }, egui::StrokeKind::Inside);
    resp
}

/// Card: rounded panel with a soft border; returns a child Ui inside it
pub fn card(ui: &mut Ui, rect: Rect) -> Ui {
    ui.painter().rect_filled(rect, CornerRadius::same(R_CARD), PANEL());
    ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(1.0)).layout(egui::Layout::top_down(egui::Align::Min)))
}

/// Grid row background. bar = coloured edge on the left (group colour); selected rows get the accent edge.
pub fn row_bg(ui: &Ui, rr: Rect, bg: Color32, selected: bool, bar: Option<Color32>) {
    ui.painter().rect_filled(rr, 0.0, if selected { SEL() } else { bg });
    if let Some(c) = if selected { Some(ACCENT()) } else { bar } {
        ui.painter().rect_filled(Rect::from_min_size(rr.min, Vec2::new(3.0, rr.height())), 0.0, c);
    }
}

/// The logo mark (res/logo.png), drawn at size x size
pub fn logo(ui: &Ui, rect: Rect) {
    let id = egui::Id::new(("logo_tex", theme_key()));
    let tex: Option<egui::TextureHandle> = ui.ctx().data(|d| d.get_temp(id));
    let tex = tex.unwrap_or_else(|| {
        let img = image::load_from_memory(pal().logo).map(|i| i.to_rgba8()).ok();
        let ci = match img { Some(r) => egui::ColorImage::from_rgba_unmultiplied([r.width() as usize, r.height() as usize], r.as_raw()), None => egui::ColorImage::new([1, 1], Color32::TRANSPARENT) };
        let t = ui.ctx().load_texture(format!("logo_{}", theme_key()), ci, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, t.clone()));
        t
    });
    ui.painter().image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
}

/// Thin progress bar; busy = moving block
pub fn progress(ui: &mut Ui, value: f64, busy: bool, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 6.0), Sense::hover());
    let rad = CornerRadius::same(3);
    ui.painter().rect_filled(rect, rad, FIELD());
    let w = rect.width();
    let (x0, bw) = if busy {
        let t = ui.input(|i| i.time) as f32;
        let phase = (t * 0.6) % 1.4;
        ((phase - 0.3) * w, w * 0.3)
    } else { (0.0, w * (value.clamp(0.0, 100.0) / 100.0) as f32) };
    let l = rect.left() + x0.max(0.0);
    let r = (rect.left() + x0 + bw).min(rect.right());
    if r - l > 1.0 { ui.painter().rect_filled(Rect::from_min_max(Pos2::new(l, rect.top()), Pos2::new(r, rect.bottom())), rad, ACCENT()); }
    if busy { ui.ctx().request_repaint(); }
}

// ------------------------------------------------------------------ log box
/// One log line: text segments with their colours
pub type LogLine = Vec<(String, Color32)>;

#[derive(Default)]
pub struct LogBox { pub lines: Vec<LogLine>, pub stick: bool }

static SHIFT_RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(
    r"([+-]\d+(?::\d{2})?\.\d{3} (?:s|min)\b)|\bby (-?\d+:\d{2}:\d{2}\.\d{3})").unwrap());

fn tag_color(tag: Option<&str>) -> Color32 {
    match tag { Some("ok") => OK(), Some("err") => ERR(), Some("head") => FG(), _ => MUTED() }
}

impl LogBox {
    pub fn write(&mut self, text: &str, tag: Option<&str>) {
        let c = tag_color(tag);
        for l in text.split('\n') { self.lines.push(vec![(l.trim_end_matches('\r').to_string(), c)]); }
        self.stick = true;
    }
    /// Like write, but every shift time in the line is shown in amber so it stands out.
    pub fn write_shift(&mut self, text: &str, tag: Option<&str>) {
        let c = tag_color(tag);
        let mut segs: LogLine = vec![];
        let mut pos = 0;
        for cap in SHIFT_RE.captures_iter(text) {
            let m = cap.get(1).or_else(|| cap.get(2)).unwrap();
            if m.start() > pos { segs.push((text[pos..m.start()].to_string(), c)); }
            segs.push((m.as_str().to_string(), SHIFT()));
            pos = m.end();
        }
        segs.push((text[pos..].to_string(), c));
        self.lines.push(segs);
        self.stick = true;
    }
    pub fn clear(&mut self) { self.lines.clear(); }

    pub fn show(&mut self, ui: &mut Ui, id: &str) {
        let rect = ui.available_rect_before_wrap();
        ui.painter().rect_filled(rect, CornerRadius::same(R_CTRL), BG());
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(6.0)));
        let stick = std::mem::take(&mut self.stick);
        let row_h = 15.0;
        let n = self.lines.len();
        egui::ScrollArea::both().id_salt(id).auto_shrink([false, false]).stick_to_bottom(true).show_rows(&mut child, row_h, n, |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for i in range {
                let mut job = egui::text::LayoutJob::default();
                for (t, c) in &self.lines[i] { job.append(t, 0.0, egui::TextFormat { font_id: mono(), color: *c, ..Default::default() }); }
                let g = ui.fonts(|f| f.layout_job(job));
                let (r, _) = ui.allocate_exact_size(Vec2::new(g.size().x.max(10.0), row_h), Sense::hover());
                ui.painter().galley(Pos2::new(r.left(), r.center().y - g.size().y / 2.0), g, FG());
            }
            if stick { ui.scroll_to_cursor(Some(egui::Align::BOTTOM)); }
        });
        ui.allocate_rect(rect, Sense::hover());
    }
}

// ------------------------------------------------------------------ grid (virtual rows, painted cells)
pub struct Col { pub title: &'static str, pub w: f32, pub fill: bool, pub min: f32, pub center: bool }

pub const fn col(title: &'static str, w: f32) -> Col { Col { title, w, fill: false, min: 40.0, center: false } }
pub const fn colc(title: &'static str, w: f32) -> Col { Col { title, w, fill: false, min: 40.0, center: true } }
pub const fn colf(title: &'static str, w: f32, min: f32) -> Col { Col { title, w, fill: true, min, center: false } }


/// Lay out columns over `width`: fixed widths, the fill column takes the rest (never below its minimum).
pub fn col_rects(cols: &[Col], left: f32, width: f32) -> Vec<(f32, f32)> {
    let fixed: f32 = cols.iter().filter(|c| !c.fill).map(|c| c.w).sum();
    let mut x = left;
    cols.iter().map(|c| {
        let w = if c.fill { (width - fixed).max(c.min) } else { c.w };
        let r = (x, w);
        x += w;
        r
    }).collect()
}

pub fn grid_width(cols: &[Col], avail: f32) -> f32 {
    let fixed: f32 = cols.iter().filter(|c| !c.fill).map(|c| c.w).sum();
    let fillmin: f32 = cols.iter().filter(|c| c.fill).map(|c| c.min).sum();
    avail.max(fixed + fillmin)
}

/// Header + virtual rows. paint(ui, row, cells, row_rect, response) draws one row and handles its clicks.
/// header_click gets the column index of a clicked header. extra(ui, rows_rect, first_row_top) draws overlays (drop line).
pub fn grid(
    ui: &mut Ui, id: &str, cols: &[Col], n: usize, row_h: f32, scroll_to: Option<f32>,
    mut paint: impl FnMut(&mut Ui, usize, &[Rect], Rect, &Response),
    mut header_click: impl FnMut(usize),
) -> Option<(Rect, f32)> {
    let outer = ui.available_rect_before_wrap();
    let width = grid_width(cols, outer.width() - 12.0);
    let mut info = None;
    egui::ScrollArea::horizontal().id_salt((id, "h")).auto_shrink([false, false]).drag_to_scroll(false).show(ui, |ui| {
        ui.set_min_width(width);
        // header
        let (hr, _) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::hover());
        let top = CornerRadius { nw: R_CARD - 1, ne: R_CARD - 1, sw: 0, se: 0 };
        ui.painter().rect_filled(Rect::from_min_size(hr.min, Vec2::new(width.max(outer.width()), 30.0)), top, HEAD_BG());
        ui.painter().hline(hr.left()..=hr.left() + width.max(outer.width()), hr.bottom() - 0.5, Stroke::new(1.0, BORDER()));
        let xs = col_rects(cols, hr.left(), width);
        for (i, c) in cols.iter().enumerate() {
            let r = Rect::from_min_size(Pos2::new(xs[i].0, hr.top()), Vec2::new(xs[i].1, 30.0));
            let resp = ui.interact(r, ui.id().with((id, "hdr", i)), Sense::click());
            if resp.clicked() { header_click(i); }
            let tr = r.shrink2(Vec2::new(6.0, 0.0));
            cell_text(ui, tr, c.title, small_bold(), MUTED(), c.center);
        }
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let mut sa = egui::ScrollArea::vertical().id_salt((id, "v")).auto_shrink([false, false]).drag_to_scroll(false);
        if let Some(o) = scroll_to { sa = sa.vertical_scroll_offset(o.max(0.0)); }
        let out = sa.show_rows(ui, row_h, n, |ui, range| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for row in range {
                let (rr, resp) = ui.allocate_exact_size(Vec2::new(width, row_h), Sense::click_and_drag());
                let xs = col_rects(cols, rr.left(), width);
                let cells: Vec<Rect> = xs.iter().map(|(x, w)| Rect::from_min_size(Pos2::new(*x, rr.top()), Vec2::new(*w, row_h))).collect();
                paint(ui, row, &cells, rr, &resp);
                if resp.hovered() { ui.painter().rect_filled(rr, 0.0, if pal().light { Color32::from_black_alpha(10) } else { Color32::from_rgba_premultiplied(5, 6, 7, 0) }); }
            }
        });
        info = Some((out.inner_rect, out.state.offset.y));
    });
    info
}

/// Which column an x position falls in
pub fn col_at(cells: &[Rect], x: f32) -> Option<usize> { cells.iter().position(|r| x >= r.left() && x < r.right()) }

// ------------------------------------------------------------------ painted icons (sidebar)
pub fn icon(ui: &Ui, kind: &str, c: Pos2, color: Color32) {
    let p = ui.painter();
    let st = Stroke::new(1.8, color);
    let v = |x: f32, y: f32| c + Vec2::new(x, y);
    match kind {
        "download" => {
            p.line_segment([v(0.0, -7.0), v(0.0, 3.0)], st);
            p.line_segment([v(-4.5, -1.5), v(0.0, 3.0)], st);
            p.line_segment([v(4.5, -1.5), v(0.0, 3.0)], st);
            p.line_segment([v(-7.0, 7.0), v(7.0, 7.0)], st);
        }
        "pick" => {
            p.line_segment([v(-7.5, -4.0), v(-5.5, -2.0)], st);
            p.line_segment([v(-5.5, -2.0), v(-2.0, -6.0)], st);
            p.line_segment([v(1.0, -4.0), v(7.5, -4.0)], st);
            p.line_segment([v(-7.0, 1.5), v(7.5, 1.5)], st);
            p.line_segment([v(-7.0, 6.5), v(4.0, 6.5)], st);
        }
        "order" => {
            p.line_segment([v(-3.5, -7.0), v(-3.5, 7.0)], st);
            p.line_segment([v(-7.0, -3.5), v(-3.5, -7.0)], st);
            p.line_segment([v(0.0, -3.5), v(-3.5, -7.0)], st);
            p.line_segment([v(3.5, -7.0), v(3.5, 7.0)], st);
            p.line_segment([v(0.0, 3.5), v(3.5, 7.0)], st);
            p.line_segment([v(7.0, 3.5), v(3.5, 7.0)], st);
        }
        "settings" => {
            p.circle_stroke(c, 3.0, st);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let d = Vec2::new(a.cos(), a.sin());
                p.line_segment([c + d * 5.5, c + d * 7.8], Stroke::new(2.4, color));
            }
            p.circle_stroke(c, 5.6, Stroke::new(1.4, color));
        }
        "folder" => {
            let r = Rect::from_center_size(v(0.0, 1.0), Vec2::new(15.0, 11.0));
            p.rect_stroke(r, CornerRadius::same(2), st, egui::StrokeKind::Middle);
            p.line_segment([r.left_top() + Vec2::new(0.0, 0.0), r.left_top() + Vec2::new(5.0, -2.5)], st);
            p.line_segment([r.left_top() + Vec2::new(5.0, -2.5), r.left_top() + Vec2::new(7.5, 0.0)], st);
        }
        "palette" => {
            p.circle_stroke(c, 7.0, st);
            for (dx, dy) in [(-3.0, -2.5), (1.0, -4.0), (4.0, -0.5)] { p.circle_filled(v(dx, dy), 1.4, color); }
            p.circle_filled(v(-1.5, 3.5), 2.0, color);
        }
        "film" => {
            let r = Rect::from_center_size(c, Vec2::new(15.0, 13.0));
            p.rect_stroke(r, CornerRadius::same(2), st, egui::StrokeKind::Middle);
            p.line_segment([v(-3.5, -6.5), v(-3.5, 6.5)], Stroke::new(1.2, color));
            p.line_segment([v(3.5, -6.5), v(3.5, 6.5)], Stroke::new(1.2, color));
        }
        _ => {}
    }
}

/// Sidebar navigation item: icon, label, optional count; active = tinted with an accent bar
pub fn nav_item(ui: &mut Ui, icon_kind: &str, text: &str, count: Option<usize>, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
    let p = ui.painter();
    if active {
        p.rect_filled(rect, CornerRadius::same(R_CTRL + 2), SEL());
        p.rect_filled(Rect::from_min_size(Pos2::new(rect.left(), rect.top() + 10.0), Vec2::new(3.0, 20.0)), CornerRadius::same(2), ACCENT());
    } else if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(R_CTRL + 2), HOVER());
    }
    icon(ui, icon_kind, Pos2::new(rect.left() + 22.0, rect.center().y), if active { ACCENT() } else { MUTED() });
    ui.painter().text(Pos2::new(rect.left() + 42.0, rect.center().y), Align2::LEFT_CENTER, text, if active { bold() } else { base() }, if active { FG() } else { MUTED() });
    if let Some(n) = count {
        let t = n.to_string();
        let w = text_width(ui, &t, &small_bold()) + 14.0;
        let br = Rect::from_center_size(Pos2::new(rect.right() - 12.0 - w / 2.0, rect.center().y), Vec2::new(w, 20.0));
        ui.painter().rect_filled(br, CornerRadius::same(10), if active { ACCENT() } else { FIELD() });
        ui.painter().text(br.center(), Align2::CENTER_CENTER, t, small_bold(), if active { ON_ACCENT() } else { MUTED() });
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Sidebar action button: icon + text, full width
pub fn side_button(ui: &mut Ui, icon_kind: &str, text: &str, accent: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::click());
    let bg = match (accent, resp.is_pointer_button_down_on(), resp.hovered()) {
        (true, true, _) => ACCENT_DN(), (true, _, true) => ACCENT_HI(), (true, _, _) => ACCENT(),
        (false, true, _) => BORDER(), (false, _, true) => HOVER(), _ => FIELD(),
    };
    let fg = if accent { ON_ACCENT() } else { FG() };
    ui.painter().rect_filled(rect, CornerRadius::same(R_CTRL), bg);
    icon(ui, icon_kind, Pos2::new(rect.left() + 20.0, rect.center().y), fg);
    ui.painter().text(Pos2::new(rect.left() + 38.0, rect.center().y), Align2::LEFT_CENTER, text, if accent { bold() } else { base() }, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Top-bar tab: icon + label (+ count); the active tab is bright with an accent underline
pub fn top_tab(ui: &mut Ui, icon_kind: &str, text: &str, count: Option<usize>, active: bool, h: f32) -> Response {
    let cnt = count.map(|n| n.to_string());
    let cw = cnt.as_ref().map(|t| text_width(ui, t, &small_bold()) + 14.0 + 8.0).unwrap_or(0.0);
    let w = 26.0 + text_width(ui, text, &if active { bold() } else { base() }) + cw + 22.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let p = ui.painter();
    if resp.hovered() && !active { p.rect_filled(rect.shrink2(Vec2::new(2.0, 10.0)), CornerRadius::same(R_CTRL), HOVER()); }
    let col = if active { FG() } else { MUTED() };
    icon(ui, icon_kind, Pos2::new(rect.left() + 20.0, rect.center().y), if active { ACCENT() } else { MUTED() });
    let tx = rect.left() + 36.0;
    let font = if active { bold() } else { base() };
    ui.painter().text(Pos2::new(tx, rect.center().y), Align2::LEFT_CENTER, text, font.clone(), col);
    if let Some(t) = cnt {
        let bx = tx + text_width(ui, text, &font) + 8.0;
        let bw = text_width(ui, &t, &small_bold()) + 14.0;
        let br = Rect::from_min_size(Pos2::new(bx, rect.center().y - 10.0), Vec2::new(bw, 20.0));
        ui.painter().rect_filled(br, CornerRadius::same(10), if active { PILL_BG() } else { FIELD() });
        ui.painter().text(br.center(), Align2::CENTER_CENTER, t, small_bold(), if active { PILL_FG() } else { MUTED() });
    }
    if active {
        ui.painter().rect_filled(Rect::from_min_max(Pos2::new(rect.left() + 8.0, rect.bottom() - 3.0), Pos2::new(rect.right() - 8.0, rect.bottom())), CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 }, ACCENT());
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Small square icon button (e.g. Settings) with a tooltip
pub fn icon_button(ui: &mut Ui, icon_kind: &str, tip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    let bg = if resp.is_pointer_button_down_on() { BORDER() } else if resp.hovered() { HOVER() } else { FIELD() };
    ui.painter().rect_filled(rect, CornerRadius::same(R_CTRL), bg);
    icon(ui, icon_kind, rect.center(), if resp.hovered() { FG() } else { MUTED() });
    resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Small preview card of a theme (used in Settings > Themes and the top-bar theme menu)
pub fn theme_card(ui: &mut Ui, t: &Palette, active: bool, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let rad = CornerRadius::same(R_CTRL + 2);
    p.rect(rect, rad, t.bg, Stroke::new(if active { 2.0 } else { 1.0 }, if active { ACCENT() } else if resp.hovered() { BOX_BORDER() } else { BORDER() }), egui::StrokeKind::Inside);
    // mini window: top bar, a card with rows, an accent button
    let inner = rect.shrink(8.0);
    let top = Rect::from_min_size(inner.min, Vec2::new(inner.width(), 14.0));
    p.rect_filled(top, CornerRadius::same(4), t.sidebar);
    p.rect_filled(Rect::from_min_size(top.min + Vec2::new(5.0, 4.0), Vec2::new(18.0, 6.0)), CornerRadius::same(3), t.accent);
    p.rect_filled(Rect::from_min_size(top.min + Vec2::new(28.0, 4.0), Vec2::new(16.0, 6.0)), CornerRadius::same(3), t.faint);
    let card = Rect::from_min_max(Pos2::new(inner.left(), top.bottom() + 5.0), Pos2::new(inner.right(), inner.bottom() - 22.0));
    p.rect_filled(card, CornerRadius::same(5), t.panel);
    let mut y = card.top() + 6.0;
    for (i, w) in [0.7f32, 0.5, 0.62].iter().enumerate() {
        if y + 6.0 > card.bottom() - 3.0 { break; }
        let row = Rect::from_min_size(Pos2::new(card.left() + 6.0, y), Vec2::new((card.width() - 12.0) * w, 5.0));
        p.rect_filled(row, CornerRadius::same(2), if i == 1 { t.accent } else { t.muted.gamma_multiply(0.7) });
        y += 10.0;
    }
    // name + active mark
    let ny = inner.bottom() - 8.0;
    p.text(Pos2::new(inner.left() + 2.0, ny), Align2::LEFT_CENTER, t.name, bold(), t.fg);
    if active { p.circle_filled(Pos2::new(inner.right() - 6.0, ny), 5.0, t.accent); }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One line of the top-bar theme menu: colour swatch + name
pub fn theme_row(ui: &mut Ui, t: &Palette, active: bool, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 32.0), Sense::click());
    let p = ui.painter();
    if active { p.rect_filled(rect, CornerRadius::same(R_CTRL), SEL()); } else if resp.hovered() { p.rect_filled(rect, CornerRadius::same(R_CTRL), HOVER()); }
    let sw = Rect::from_min_size(Pos2::new(rect.left() + 8.0, rect.center().y - 9.0), Vec2::new(34.0, 18.0));
    p.rect(sw, CornerRadius::same(5), t.bg, Stroke::new(1.0, BORDER()), egui::StrokeKind::Inside);
    p.circle_filled(Pos2::new(sw.left() + 10.0, sw.center().y), 4.5, t.accent);
    p.circle_filled(Pos2::new(sw.left() + 23.0, sw.center().y), 4.5, t.fg);
    p.text(Pos2::new(sw.right() + 10.0, rect.center().y), Align2::LEFT_CENTER, t.name, base(), if active { FG() } else { MUTED() });
    if active { p.circle_filled(Pos2::new(rect.right() - 12.0, rect.center().y), 4.0, ACCENT()); }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
