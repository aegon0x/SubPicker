# theme definitions -> Rust code for theme.rs (+ logo gradients for make_logo.py)
FIELDS = ["bg","sidebar","panel","head_bg","stripe","field","hover","border","box_border","fg","muted","faint","off_fg",
          "accent","accent_hi","accent_dn","on_accent","sel","pill_bg","pill_fg","miss_bg","miss_fg","have_bg","have_fg",
          "ok","err","sync","shift","edit"]
THEMES = [
 ("midnight","Midnight teal", dict(bg=0x0a0f17,sidebar=0x0d141f,panel=0x101824,head_bg=0x142030,stripe=0x131c29,field=0x17212e,hover=0x1f2b3a,border=0x1d2836,box_border=0x4f6176,
   fg=0xe8eef5,muted=0x9aabbf,faint=0x62738a,off_fg=0x7a889a,accent=0x2dd4bf,accent_hi=0x5eead4,accent_dn=0x14b8a6,on_accent=0x042a26,sel=0x113a3e,pill_bg=0x0f3338,pill_fg=0x8ff0e0,
   miss_bg=0x1f1c17,miss_fg=0xf5b971,have_bg=0x10231f,have_fg=0x86e3b0,ok=0x86e0a6,err=0xff7b7b,sync=0x7cc4ff,shift=0xffc46b,edit=0xffd479),
   (0x38bdf8,0x2dd4bf,0x10b981), 0x0b1420),
 ("charcoal","Charcoal", dict(bg=0x121212,sidebar=0x0e0e0e,panel=0x191919,head_bg=0x1e1e1e,stripe=0x1c1c1c,field=0x232323,hover=0x2d2d2d,border=0x272727,box_border=0x5c5c5c,
   fg=0xededed,muted=0xa3a3a3,faint=0x676767,off_fg=0x808080,accent=0xe4e4e7,accent_hi=0xffffff,accent_dn=0xc4c4c8,on_accent=0x141414,sel=0x2b2b2e,pill_bg=0x2a2a2a,pill_fg=0xe0e0e0,
   miss_bg=0x221d17,miss_fg=0xf2b56b,have_bg=0x15211a,have_fg=0x8ad9a8,ok=0x8ad9a8,err=0xff8080,sync=0x82b8ff,shift=0xffc46b,edit=0xf5d77e),
   (0xf4f4f5,0xa1a1aa,0x52525b), 0x161616),
 ("catppuccin","Catppuccin Mocha", dict(bg=0x181825,sidebar=0x11111b,panel=0x1e1e2e,head_bg=0x252536,stripe=0x222233,field=0x313244,hover=0x45475a,border=0x2b2c3e,box_border=0x6c7086,
   fg=0xcdd6f4,muted=0xa6adc8,faint=0x6c7086,off_fg=0x7f849c,accent=0xcba6f7,accent_hi=0xdcc3fb,accent_dn=0xb48ef0,on_accent=0x1e1e2e,sel=0x3a3250,pill_bg=0x352f4a,pill_fg=0xdcc3fb,
   miss_bg=0x2a2424,miss_fg=0xfab387,have_bg=0x1f2b28,have_fg=0xa6e3a1,ok=0xa6e3a1,err=0xf38ba8,sync=0x89b4fa,shift=0xf9e2af,edit=0xf9e2af),
   (0xf5c2e7,0xcba6f7,0x89b4fa), 0x1e1e2e),
 ("cappuccino","Cappuccino", dict(bg=0x1a1411,sidebar=0x15100d,panel=0x221a16,head_bg=0x2a201a,stripe=0x261d18,field=0x2e241e,hover=0x3b2f27,border=0x33281f,box_border=0x7a6555,
   fg=0xf3e9dc,muted=0xc2ae98,faint=0x85705f,off_fg=0x957f6d,accent=0xd4a373,accent_hi=0xe2bb91,accent_dn=0xbf8b59,on_accent=0x2a1a0e,sel=0x3e2d20,pill_bg=0x3b2a1d,pill_fg=0xebc7a1,
   miss_bg=0x2e2116,miss_fg=0xf0b06a,have_bg=0x1f2a1c,have_fg=0xa8d5a2,ok=0xa8d5a2,err=0xf08a7e,sync=0x9cc7e6,shift=0xf4c56b,edit=0xf4d58d),
   (0xead2b5,0xc69c72,0x8b5e3c), 0x241a14),
 ("violet","Violet night", dict(bg=0x0f0d17,sidebar=0x0c0a13,panel=0x16131f,head_bg=0x1c1828,stripe=0x191624,field=0x201c2d,hover=0x2b263b,border=0x241f33,box_border=0x5e5876,
   fg=0xece9f5,muted=0xa39dbb,faint=0x676181,off_fg=0x837d9a,accent=0xa78bfa,accent_hi=0xc4b5fd,accent_dn=0x8b5cf6,on_accent=0x1a1030,sel=0x2a2145,pill_bg=0x2a2145,pill_fg=0xc4b5fd,
   miss_bg=0x211c17,miss_fg=0xf5b971,have_bg=0x13221d,have_fg=0x86e3b0,ok=0x86e0a6,err=0xff7b9b,sync=0x7cc4ff,shift=0xffc46b,edit=0xffd479),
   (0x818cf8,0xa78bfa,0xf472b6), 0x16131f),
 ("nord","Nord", dict(bg=0x2a2f3a,sidebar=0x242933,panel=0x2e3440,head_bg=0x343a47,stripe=0x313744,field=0x3b4252,hover=0x434c5e,border=0x3b4252,box_border=0x6b7488,
   fg=0xeceff4,muted=0xaeb7c7,faint=0x6e788c,off_fg=0x8690a2,accent=0x88c0d0,accent_hi=0x9fd0de,accent_dn=0x6fa9ba,on_accent=0x1f2733,sel=0x3b4a5c,pill_bg=0x34465a,pill_fg=0x9fd0de,
   miss_bg=0x3a3530,miss_fg=0xd08770,have_bg=0x2f3b36,have_fg=0xa3be8c,ok=0xa3be8c,err=0xbf616a,sync=0x81a1c1,shift=0xebcb8b,edit=0xebcb8b),
   (0x8fbcbb,0x88c0d0,0x5e81ac), 0x2e3440),
 ("dracula","Dracula", dict(bg=0x21222c,sidebar=0x191a21,panel=0x282a36,head_bg=0x2f3240,stripe=0x2b2d3a,field=0x343746,hover=0x44475a,border=0x343746,box_border=0x6272a4,
   fg=0xf8f8f2,muted=0xbdbfd0,faint=0x6272a4,off_fg=0x8a8ca6,accent=0xff79c6,accent_hi=0xff96d3,accent_dn=0xe85fb0,on_accent=0x2a0f22,sel=0x44364f,pill_bg=0x3f2c45,pill_fg=0xff9fd8,
   miss_bg=0x332c28,miss_fg=0xffb86c,have_bg=0x24352c,have_fg=0x50fa7b,ok=0x50fa7b,err=0xff5555,sync=0x8be9fd,shift=0xf1fa8c,edit=0xf1fa8c),
   (0xbd93f9,0xff79c6,0x8be9fd), 0x282a36),
 ("tokyo","Tokyo Night", dict(bg=0x16161e,sidebar=0x13131a,panel=0x1a1b26,head_bg=0x202233,stripe=0x1d1f2c,field=0x24283b,hover=0x2f354d,border=0x232637,box_border=0x565f89,
   fg=0xc0caf5,muted=0x9aa5ce,faint=0x565f89,off_fg=0x737aa2,accent=0x7aa2f7,accent_hi=0x98b6fa,accent_dn=0x5f8af0,on_accent=0x111628,sel=0x283457,pill_bg=0x24304f,pill_fg=0x9ab8fa,
   miss_bg=0x27221c,miss_fg=0xff9e64,have_bg=0x1b2a26,have_fg=0x9ece6a,ok=0x9ece6a,err=0xf7768e,sync=0x7dcfff,shift=0xe0af68,edit=0xe0af68),
   (0x7dcfff,0x7aa2f7,0xbb9af7), 0x1a1b26),
 ("gruvbox","Gruvbox", dict(bg=0x1d2021,sidebar=0x181a1b,panel=0x282828,head_bg=0x32302f,stripe=0x2c2b2a,field=0x3c3836,hover=0x504945,border=0x3c3836,box_border=0x7c6f64,
   fg=0xebdbb2,muted=0xbdae93,faint=0x7c6f64,off_fg=0x928374,accent=0xfe8019,accent_hi=0xff9a45,accent_dn=0xd65d0e,on_accent=0x1d2021,sel=0x45301f,pill_bg=0x45301f,pill_fg=0xffa25a,
   miss_bg=0x35291e,miss_fg=0xd79921,have_bg=0x2b3123,have_fg=0xb8bb26,ok=0xb8bb26,err=0xfb4934,sync=0x83a598,shift=0xfabd2f,edit=0xfabd2f),
   (0xfabd2f,0xfe8019,0xfb4934), 0x282828),
 ("rosepine","Rosé Pine", dict(bg=0x191724,sidebar=0x15131f,panel=0x1f1d2e,head_bg=0x26233a,stripe=0x221f33,field=0x2a273f,hover=0x353149,border=0x26233a,box_border=0x6e6a86,
   fg=0xe0def4,muted=0x908caa,faint=0x6e6a86,off_fg=0x7d7994,accent=0xebbcba,accent_hi=0xf2d0ce,accent_dn=0xd9a3a0,on_accent=0x2a1a22,sel=0x3a2d3e,pill_bg=0x3a2a35,pill_fg=0xf2d0ce,
   miss_bg=0x2e2622,miss_fg=0xf6c177,have_bg=0x1d2a31,have_fg=0x9ccfd8,ok=0x9ccfd8,err=0xeb6f92,sync=0xc4a7e7,shift=0xf6c177,edit=0xf6c177),
   (0xc4a7e7,0xebbcba,0xeb6f92), 0x1f1d2e),
 ("forest","Forest", dict(bg=0x0d1310,sidebar=0x0a0f0c,panel=0x121a16,head_bg=0x17221c,stripe=0x141d18,field=0x1a251f,hover=0x24322a,border=0x1c2721,box_border=0x52665a,
   fg=0xe6efe9,muted=0x9db3a5,faint=0x617568,off_fg=0x7d9184,accent=0x4ade80,accent_hi=0x86efac,accent_dn=0x22c55e,on_accent=0x052e16,sel=0x173a26,pill_bg=0x14351f,pill_fg=0x86efac,
   miss_bg=0x211d16,miss_fg=0xf5b971,have_bg=0x1a2a12,have_fg=0xbef264,ok=0x86efac,err=0xff7b7b,sync=0x7cc4ff,shift=0xffc46b,edit=0xffd479),
   (0xa3e635,0x4ade80,0x059669), 0x121a16),
 ("ocean","Ocean", dict(bg=0x0b1220,sidebar=0x08101c,panel=0x0f1a2c,head_bg=0x142238,stripe=0x111d31,field=0x16243a,hover=0x1e3049,border=0x1a2940,box_border=0x4b6283,
   fg=0xe6eef9,muted=0x9cb0cc,faint=0x5f7594,off_fg=0x7b8faa,accent=0x3b82f6,accent_hi=0x60a5fa,accent_dn=0x2563eb,on_accent=0xffffff,sel=0x15315e,pill_bg=0x163056,pill_fg=0x93c5fd,
   miss_bg=0x201d18,miss_fg=0xf5b971,have_bg=0x10261f,have_fg=0x86e3b0,ok=0x86e0a6,err=0xff7b7b,sync=0x67e8f9,shift=0xffc46b,edit=0xffd479),
   (0x22d3ee,0x3b82f6,0x6366f1), 0x0f1a2c),
 ("crimson","Crimson", dict(bg=0x120c0e,sidebar=0x0e090b,panel=0x1a1114,head_bg=0x22161a,stripe=0x1d1317,field=0x25191d,hover=0x33222a,border=0x2a1c21,box_border=0x6e5560,
   fg=0xf3e8eb,muted=0xbca3ab,faint=0x7c626b,off_fg=0x947b84,accent=0xf43f5e,accent_hi=0xfb7185,accent_dn=0xe11d48,on_accent=0xffffff,sel=0x3d1620,pill_bg=0x3f1a24,pill_fg=0xfda4af,
   miss_bg=0x261d16,miss_fg=0xf5b971,have_bg=0x142219,have_fg=0x86e3b0,ok=0x86e0a6,err=0xff8a8a,sync=0x7cc4ff,shift=0xffc46b,edit=0xffd479),
   (0xfb7185,0xf43f5e,0x9f1239), 0x1a1114),
 ("latte","Latte (light)", dict(bg=0xe6e9ef,sidebar=0xdce0e8,panel=0xeff1f5,head_bg=0xe3e6ed,stripe=0xe9ecf2,field=0xffffff,hover=0xd5d9e3,border=0xccd0da,box_border=0x8c8fa1,
   fg=0x4c4f69,muted=0x6c6f85,faint=0x9ca0b0,off_fg=0x8c8fa1,accent=0x8839ef,accent_hi=0x9d5cf3,accent_dn=0x7527d8,on_accent=0xffffff,sel=0xdcd0f7,pill_bg=0xe4d9fb,pill_fg=0x7527d8,
   miss_bg=0xf7e7da,miss_fg=0xc2570a,have_bg=0xdff0dc,have_fg=0x2f7d1f,ok=0x40a02b,err=0xd20f39,sync=0x1e66f5,shift=0xc27a0e,edit=0xdf8e1d),
   (0xea76cb,0x8839ef,0x1e66f5), 0x303446),
]
LIGHT = {"latte"}
if __name__ == '__main__':
    out = []
    out.append("/// One colour theme. Switch with set_theme; the colour functions below always return the active theme's colours.")
    out.append("pub struct Palette { pub key: &'static str, pub name: &'static str, pub light: bool, " + ", ".join(f"pub {f}: Color32" for f in FIELDS) + ", pub logo: &'static [u8] }")
    out.append("")
    out.append("pub static THEMES: [Palette; %d] = [" % len(THEMES))
    for key, name, c, _, _ in THEMES:
        assert set(c) == set(FIELDS), (key, set(FIELDS) ^ set(c))
        body = ", ".join(f"{f}: rgb(0x{c[f]:06x})" for f in FIELDS)
        out.append(f'    Palette {{ key: "{key}", name: "{name}", light: {"true" if key in LIGHT else "false"}, {body}, logo: include_bytes!("../res/logo_{key}.png") }},')
    out.append("];")
    out.append("")
    out.append("static THEME: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);")
    out.append("pub fn pal() -> &'static Palette { &THEMES[THEME.load(std::sync::atomic::Ordering::Relaxed).min(THEMES.len() - 1)] }")
    out.append("pub fn theme_key() -> &'static str { pal().key }")
    out.append("")
    for f in FIELDS:
        out.append(f"#[allow(non_snake_case)] #[inline] pub fn {f.upper()}() -> Color32 {{ pal().{f} }}")
    open(__file__.replace('themes.py', 'themes_rs.txt'), 'w', encoding='utf-8').write("\n".join(out) + "\n")
    print("ok", len(FIELDS))
