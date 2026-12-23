// SubPicker core logic - a 1:1 port of the C# Core class (languages, providers, SDH, PGS, time shifting)
use regex::Regex;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::{LazyLock, RwLock};

pub const SUB_EXTS: &[&str] = &[".srt", ".ass", ".ssa", ".vtt", ".sup"];
pub const ARCHIVE_EXTS: &[&str] = &[".zip", ".rar", ".7z"];
pub const MKV_EXTS: &[&str] = &[".mkv", ".mks", ".mka"];

const PROVIDERS0: &[(&str, &str)] = &[
    ("it", "iTunes"), ("itunes", "iTunes"), ("atvp", "Apple TV+"), ("nf", "Netflix"), ("amzn", "Amazon"),
    ("dsnp", "Disney+"), ("hmax", "HBO Max"), ("max", "Max"), ("pcok", "Peacock"), ("hulu", "Hulu"),
    ("pmtp", "Paramount+"), ("megogo", "MEGOGO"), ("viap", "Viaplay"), ("mstp", "Movistar+"),
    ("cgo", "CGO"), ("crav", "Crave"), ("stan", "Stan"), ("sky", "SkyShowtime"), ("skst", "SkyShowtime"),
    ("hbo", "HBO"), ("roku", "Roku"), ("tubi", "Tubi"), ("mubi", "MUBI"), ("kinopoisk", "Kinopoisk"),
    ("ivi", "ivi"), ("okko", "Okko"), ("zee5", "ZEE5"), ("jc", "JioCinema"), ("hs", "Hotstar"),
    ("mi", "Mediaset Infinity"), ("hoop", "Hoopla"), ("hoopla", "Hoopla"), ("ma", "Movies Anywhere"),
    ("plyr", "Player"), ("msi", "Mediaset Infinity"), ("osn", "OSN+"), ("osn+", "OSN+"), ("skytime", "SkyShowtime"), ("shahid", "Shahid"),
    ("flmn", "Filmin"), ("bb", "Blockbuster"), ("arte", "Arte VOD"), ("tving", "TVING"), ("wavve", "Wavve"), ("rtve", "RTVE Play"),
    ("timv", "TIMVision"), ("tctv", "TV+"), ("vld", "Videoland"), ("knpy", "Kanopy"), ("bfi", "BFI Player"), ("drkn", "Draken Film"),
];

/// Provider codes -> names (learned names are added at run time)
pub static PROVIDERS: LazyLock<RwLock<Vec<(String, String)>>> =
    LazyLock::new(|| RwLock::new(PROVIDERS0.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()));

pub fn provider_get(code_lower: &str) -> Option<String> {
    PROVIDERS.read().unwrap().iter().find(|(k, _)| k == code_lower).map(|(_, v)| v.clone())
}
pub fn provider_set(code_lower: &str, name: &str) {
    let mut p = PROVIDERS.write().unwrap();
    if let Some(e) = p.iter_mut().find(|(k, _)| k == code_lower) { e.1 = name.to_string(); } else { p.push((code_lower.to_string(), name.to_string())); }
}

pub const DEFAULT_PRIORITY: &[&str] = &["iTunes", "Blu-ray", "MEGOGO", "Netflix", "Amazon", "Disney+", "Apple TV+", "Max",
    "HBO Max", "Viaplay", "CGO", "Movistar+"];
pub const FLAG_WORDS: &[&str] = &["sdh", "cc", "forced", "full", "signs", "dub"];   // dub: Netflix subtitles for the dubbed audio       // "hi" is Hindi, never hearing impaired
pub const SDH_FLAGS: &[&str] = &["sdh", "cc"];

static ISO3: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    [("eng","en"),("fre","fr"),("fra","fr"),("ger","de"),("deu","de"),("spa","es"),("ita","it"),
     ("por","pt"),("rus","ru"),("jpn","ja"),("kor","ko"),("chi","zh"),("zho","zh"),("ara","ar"),
     ("heb","he"),("hin","hi"),("tha","th"),("tur","tr"),("pol","pl"),("dut","nl"),("nld","nl"),
     ("swe","sv"),("nor","no"),("nob","no"),("nb","no"),("dan","da"),("fin","fi"),("cze","cs"),
     ("ces","cs"),("slo","sk"),("slk","sk"),("hun","hu"),("gre","el"),("ell","el"),("ukr","uk"),
     ("vie","vi"),("ind","id"),("may","ms"),("msa","ms"),("rum","ro"),("ron","ro"),("bul","bg"),
     ("est","et"),("lav","lv"),("lit","lt"),("slv","sl"),("ice","is"),("isl","is"),("hrv","hr"),
     ("srp","sr"),("kaz","kk"),("kir","ky"),("aze","az"),("cat","ca"),("tam","ta"),("tel","te"),
     ("ben","bn"),("urd","ur"),("per","fa"),("fas","fa"),("fil","fil"),("tgl","fil"),("tl","fil"),
     ("yue","yue"),("baq","eu"),("eus","eu"),("glg","gl"),("mac","mk"),("mkd","mk"),("alb","sq"),
     ("sqi","sq"),("bos","bs"),("arm","hy"),("hye","hy"),("geo","ka"),("kat","ka"),("mal","ml"),
     ("kan","kn"),("mar","mr"),("gle","ga"),("wel","cy"),("cym","cy"),("khm","km"),("lao","lo"),
     ("bur","my"),("mya","my"),("sin","si"),("nep","ne"),("pan","pa"),("guj","gu"),("swa","sw"),
     ("afr","af"),("zul","zu"),("uzb","uz"),("bel","be"),("mon","mn"),("tib","bo"),("bod","bo"),
     ("uig","ug")].into_iter().collect()
});

// English names as MediaInfo shows them (sorting uses these, so Kirghiz comes before Korean)
static LANG_NAMES: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    [("af","Afrikaans"),("am","Amharic"),("ar","Arabic"),("az","Azerbaijani"),("be","Belarusian"),
     ("bg","Bulgarian"),("bn","Bengali"),("bo","Tibetan"),("bs","Bosnian"),("ca","Catalan"),
     ("cs","Czech"),("cy","Welsh"),("da","Danish"),("de","German"),("el","Greek"),("en","English"),
     ("es","Spanish"),("et","Estonian"),("eu","Basque"),("fa","Persian"),("fi","Finnish"),
     ("fil","Filipino"),("fr","French"),("ga","Irish"),("gl","Galician"),("gu","Gujarati"),
     ("he","Hebrew"),("hi","Hindi"),("hr","Croatian"),("hu","Hungarian"),("hy","Armenian"),
     ("id","Indonesian"),("is","Icelandic"),("it","Italian"),("ja","Japanese"),("ka","Georgian"),
     ("kk","Kazakh"),("km","Khmer"),("kn","Kannada"),("ko","Korean"),("ky","Kirghiz"),("lo","Lao"),
     ("lt","Lithuanian"),("lv","Latvian"),("mk","Macedonian"),("ml","Malayalam"),("mn","Mongolian"),
     ("mr","Marathi"),("ms","Malay"),("my","Burmese"),("ne","Nepali"),("nl","Dutch"),
     ("no","Norwegian"),("pa","Panjabi"),("pl","Polish"),("pt","Portuguese"),("ro","Romanian"),
     ("ru","Russian"),("si","Sinhala"),("sk","Slovak"),("sl","Slovenian"),("sq","Albanian"),
     ("sr","Serbian"),("sv","Swedish"),("sw","Swahili"),("ta","Tamil"),("te","Telugu"),("th","Thai"),
     ("tr","Turkish"),("ug","Uighur"),("uk","Ukrainian"),("ur","Urdu"),("uz","Uzbek"),
     ("vi","Vietnamese"),("yue","Cantonese"),("zh","Chinese"),("zu","Zulu"),("und","Unknown")].into_iter().collect()
});

// Region variants per language, in MKV order: (codes, track title)
static VARIANTS: LazyLock<HashMap<&'static str, Vec<(Vec<&'static str>, &'static str)>>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    m.insert("en", vec![(vec!["US", ""], ""), (vec!["GB", "UK"], "British"), (vec!["AU"], "Australian"),
        (vec!["CA"], "Canadian"), (vec!["IE"], "Irish"), (vec!["NZ"], "New Zealand"), (vec!["IN"], "Indian")]);
    m.insert("es", vec![(vec!["ES"], "Castilian"), (vec![""], ""), (vec!["419"], "Latin American"), (vec!["MX"], "Mexican")]);
    m.insert("pt", vec![(vec!["PT"], "European"), (vec![""], ""), (vec!["BR"], "Brazilian")]);
    m.insert("fr", vec![(vec!["FR"], "Metropolitan"), (vec![""], ""), (vec!["CA"], "Canadian"), (vec!["BE"], "Belgian"), (vec!["CH"], "Swiss")]);
    m.insert("zh", vec![(vec!["Hans", "CN", "Hans-CN"], "Simplified"), (vec!["Hans-SG", "SG"], "Singapore / Simplified"), (vec![""], ""),
        (vec!["Hant"], "Traditional"), (vec!["Hant-HK", "HK"], "Hong Kong / Traditional"), (vec!["Hant-TW", "TW"], "Taiwan / Traditional")]);
    m.insert("yue", vec![(vec!["Hant", "HK"], "Cantonese (Traditional)"), (vec![""], "Cantonese"), (vec!["Hans"], "Cantonese (Simplified)")]);
    m.insert("de", vec![(vec!["DE", ""], ""), (vec!["AT"], "Austrian"), (vec!["CH"], "Swiss")]);
    m.insert("nl", vec![(vec!["NL", ""], ""), (vec!["BE"], "Flemish")]);
    m.insert("sr", vec![(vec!["", "Latn"], ""), (vec!["Cyrl"], "")]);      // Serbian: Latin, Cyrillic - no track name
    m
});

fn re(s: &str) -> Regex { Regex::new(s).unwrap() }

pub static TIME_RE: LazyLock<Regex> = LazyLock::new(|| re(r"(?:\d+:)?\d{2}:\d{2}[,.]\d{3}\s*-->"));
// SDH markers, checked line by line over the whole file (music notes are NOT counted: normal subs mark lyrics too):
//  [sound] anywhere · (sound) at the start or end of a line · SPEAKER: in capitals at the start of a line.
// Furigana readings right after CJK text - 芥子(けし) - are removed first: they are not sound descriptions.
const CJK: &str = "㐀-鿿豈-﫿々〆ヶ぀-ヿｦ-ﾟー･・";
static FURI_RE: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"([{CJK}])[(（][{CJK}\s·]{{1,20}}[)）]")));
static SDH_SQUARE_RE: LazyLock<Regex> = LazyLock::new(|| re(r"[\[［][^\]］]{2,}[\]］]"));
static SDH_PAREN_RE: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*[-‐-―]?\s*[(（][^)）]{2,}[)）]|[(（][^)）]{2,}[)）]\s*$"));
static SPEAKER_RE: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*[-‐-―]?\s*(\p{L}[\p{L}\p{N}]*(?:[ .'\-][\p{L}\p{N}]+){0,3})\s*[:：]"));
// Measured on 1,070 real subtitles: SDH files score >= 9.7 %, normal ones <= 5.7 % (sign translations in CJK / Thai).
pub const SDH_THRESHOLD: f64 = 0.08;   // >= 8% of cues with SDH markers ...
pub const SDH_MIN_CUES: f64 = 20.0;    // ... and at least 20 such cues (short forced / signs files never count)
pub const FORCED_RATIO: f64 = 0.20;    // < 20% of the folder's median cue count -> forced
pub static LANG_TAG_RE: LazyLock<Regex> = LazyLock::new(|| re(r"^[A-Za-z]{2,3}(?:-[A-Za-z0-9]{2,8})*$"));
pub const SKIP_DIRS: &[&str] = &["selected", "synced"];
static PROV_CODE_RE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)[.\-_ ]([A-Za-z0-9+]+)[.\-_ ](?:WEB|WEB-DL|WEBRip)\b"));
static BLURAY_RE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)blu-?ray|bdrip|bdremux|remux|uhd[.\- ]?bd|\bbd\b"));
pub static TAG_FILE_RE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(.+?)\s+Source Tag\.xml$"));
static TOK_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| re(r"[.\-_ \[\]]+"));

pub fn looks_sdh(text: &str) -> bool {
    let clean = FURI_RE.replace_all(text, "$1");
    for line in clean.split('\n') {
        if SDH_SQUARE_RE.is_match(line) || SDH_PAREN_RE.is_match(line) { return true; }
        if let Some(c) = SPEAKER_RE.captures(line) {
            let letters: Vec<char> = c[1].chars().filter(|ch| ch.is_alphabetic()).collect();
            if letters.len() >= 2 && letters.iter().all(|ch| ch.is_uppercase()) { return true; }
        }
    }
    false
}

// ------------------------------------------------------------ paths
pub fn has_ext(path: &str, exts: &[&str]) -> bool {
    let low = path.to_lowercase();
    exts.iter().any(|e| low.ends_with(e))
}
pub fn file_name(p: &str) -> String {
    let t = p.trim_end_matches(['\\', '/']);
    t.rsplit(['\\', '/']).next().unwrap_or(t).to_string()
}
pub fn stem(p: &str) -> String {
    let n = file_name(p);
    match n.rfind('.') { Some(i) if i > 0 => n[..i].to_string(), _ => n }
}
pub fn ext_of(p: &str) -> String {
    let n = file_name(p);
    match n.rfind('.') { Some(i) if i > 0 => n[i..].to_string(), _ => String::new() }
}
pub fn dir_of(p: &str) -> String {
    let t = p.trim_end_matches(['\\', '/']);
    match t.rfind(['\\', '/']) {
        Some(i) => { let d = &t[..i]; if d.ends_with(':') { format!("{d}\\") } else { d.to_string() } }
        None => String::new(),
    }
}
pub fn join(a: &str, b: &str) -> String {
    if a.is_empty() { return b.to_string(); }
    if a.ends_with('\\') || a.ends_with('/') { format!("{a}{b}") } else { format!("{a}\\{b}") }
}
pub fn exists_file(p: &str) -> bool { !p.is_empty() && Path::new(p).is_file() }
pub fn exists_dir(p: &str) -> bool { !p.is_empty() && Path::new(p).is_dir() }
pub fn eq_ic(a: &str, b: &str) -> bool { a.to_lowercase() == b.to_lowercase() }

// ------------------------------------------------------------ providers
pub fn provider_code(stem: &str) -> Option<String> {
    PROV_CODE_RE.captures(stem).map(|c| c[1].to_string())
}

pub fn detect_provider(stem: &str) -> String {
    if BLURAY_RE.is_match(stem) { return "Blu-ray".into(); }
    if let Some(c) = PROV_CODE_RE.captures(stem) {
        let code = &c[1];
        return provider_get(&code.to_lowercase()).unwrap_or_else(|| code.to_uppercase());
    }
    for tok in TOK_SPLIT_RE.split(stem) {
        if tok.chars().count() > 2 { if let Some(v) = provider_get(&tok.to_lowercase()) { return v; } }
    }
    "Unknown".into()
}

pub fn provider_label(code: &str) -> String {
    let low = code.trim().to_lowercase();
    if let Some(v) = provider_get(&low) { return v; }
    let p = PROVIDERS.read().unwrap();
    p.iter().find(|(_, v)| v.to_lowercase() == low).map(|(_, v)| v.clone()).unwrap_or_else(|| code.trim().to_string())
}

/// Compare key for provider codes / names: "Blu-ray" = "BluRay", "OSN+" = "osn"
pub fn tag_key(code: &str) -> String {
    let k: String = code.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    if k.is_empty() { code.trim().to_lowercase() } else { k }
}

/// Keys a subtitle's source tag is looked up by, most specific first: the code in its name, the provider's name, its other codes
pub fn provider_keys(s: &Sub) -> Vec<String> {
    if s.provider == "Blu-ray" { return vec![]; }       // discs differ per release: the user checks and picks the tag
    let mut keys: Vec<String> = vec![];
    let mut add = |k: &str| { let k = tag_key(k); if !k.is_empty() && !keys.contains(&k) { keys.push(k) } };
    if let Some(raw) = provider_code(&stem(&s.name)) { add(&raw); }
    add(&s.provider);
    for (k, v) in PROVIDERS.read().unwrap().iter() { if *v == s.provider { add(k); } }
    keys
}

/// All '<code> Source Tag.xml' files of a folder: [(code, path)]
pub fn scan_tags_dir(folder: &str) -> Vec<(String, String)> {
    let Ok(rd) = std::fs::read_dir(folder) else { return vec![] };
    let mut names: Vec<String> = rd.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().to_string()).collect();
    names.sort();
    names.iter().filter_map(|f| TAG_FILE_RE.captures(f).map(|c| (c[1].trim().to_string(), join(folder, f)))).collect()
}

/// XML files of the tags folder that can be a track's source tag (the film-wide "Global Tags" files can't)
pub fn tag_xml_files(folder: &str) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(folder) else { return vec![] };
    rd.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|f| { let l = f.to_lowercase(); l.ends_with(".xml") && !l.contains("global tags") }).map(|f| join(folder, &f)).collect()
}

/// Files whose name contains every typed word ("arr usa", "bluray" = "Blu-ray"), best first: the name starts with the text, a word of it does, the rest
pub fn suggest_files(files: &[String], typed: &str) -> Vec<String> {
    let q = typed.trim().to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    if words.is_empty() { return vec![]; }
    let mut hits: Vec<(u8, String, &String)> = files.iter().filter_map(|f| {
        let name = stem(f).to_lowercase();
        let flat = tag_key(&name);
        if !words.iter().all(|w| name.contains(w) || flat.contains(&tag_key(w))) { return None; }
        let rank = if name.starts_with(&q) { 0 } else if TOK_SPLIT_RE.split(&name).any(|t| t.starts_with(words[0])) { 1 } else { 2 };
        Some((rank, name, f))
    }).collect();
    hits.sort();
    hits.into_iter().map(|h| h.2.clone()).collect()
}

/// Bring the code -> XML table up to date with the tags folder. Entries whose file still exists are never changed;
/// an entry whose XML was renamed or deleted takes the new file. Returns the codes that were added or repaired.
pub fn merge_tag_files(table: &mut Vec<(String, String)>, folder: &str) -> Vec<String> {
    let mut changed = vec![];
    for (code, path) in scan_tags_dir(folder) {
        let k = tag_key(&code);
        if detect_provider(&code) == "Blu-ray" { continue; }       // never added on its own
        match table.iter_mut().find(|(c, _)| tag_key(c) == k) {
            Some(e) => if !exists_file(&e.1) { e.1 = path; changed.push(code); },
            None => { table.push((code.clone(), path)); changed.push(code); }
        }
    }
    // a renamed file leaves its old entry behind ("Player" -> "PLYR"): drop it when the same provider has a working one
    if !changed.is_empty() {
        let good: BTreeSet<String> = table.iter().filter(|(_, p)| exists_file(p)).map(|(c, _)| provider_label(c)).collect();
        table.retain(|(c, p)| exists_file(p) || !good.contains(&provider_label(c)));
    }
    changed
}

// ------------------------------------------------------------ languages
static BRACKET_INNER_RE: LazyLock<Regex> = LazyLock::new(|| re(r"\[([^\]]*)\]"));
static DUP_SUFFIX_RE: LazyLock<Regex> = LazyLock::new(|| re(r"-\d{1,2}$"));

pub fn parse_lang(stem: &str) -> (String, BTreeSet<String>) {
    let mut flags = BTreeSet::new();
    let mut toks: Vec<&str> = stem.split('.').collect();
    while toks.len() > 1 {
        let l = toks[toks.len() - 1].to_lowercase();
        if FLAG_WORDS.contains(&l.as_str()) { flags.insert(l); toks.pop(); } else { break; }
    }
    let last_tok = toks[toks.len() - 1];
    // "es-419[es-419_dub]", "_track3_[en][sdh]", "en-US[forced]": the text before the brackets, then what is inside them
    let (head, rest) = last_tok.split_at(last_tok.find('[').unwrap_or(last_tok.len()));
    let mut in_brackets: Option<String> = None;
    for c in BRACKET_INNER_RE.captures_iter(rest) {
        for w in c[1].split(['_', ' ', ',']).filter(|w| !w.is_empty()) {
            let l = w.to_lowercase();
            if FLAG_WORDS.contains(&l.as_str()) { flags.insert(l); }
            else if in_brackets.is_none() && LANG_TAG_RE.is_match(w) { in_brackets = Some(w.to_string()); }
        }
    }
    let head = head.rsplit('_').next().unwrap_or(head).trim_matches(['(', ')', ' ']);   // ..._track3_ -> ""
    let mut last = if LANG_TAG_RE.is_match(&DUP_SUFFIX_RE.replace(head, "")) { head.to_string() } else { in_brackets.unwrap_or_else(|| head.to_string()) };
    last = DUP_SUFFIX_RE.replace(&last, "").to_string();                            // duplicate suffix "-1" (keeps es-419)
    if !LANG_TAG_RE.is_match(&last) { return ("und".into(), flags); }
    let mut parts: Vec<String> = last.split('-').map(|s| s.to_string()).collect();
    parts[0] = parts[0].to_lowercase();
    for p in parts.iter_mut().skip(1) {
        let alpha = p.chars().all(|c| c.is_alphabetic());
        if alpha && p.chars().count() == 2 { *p = p.to_uppercase(); }
        else if alpha && p.chars().count() == 4 { let mut c = p.chars(); let f = c.next().unwrap(); *p = f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(); }
    }
    (parts.join("-"), flags)
}

pub fn base_of(tag: &str) -> String {
    let b = tag.split('-').next().unwrap_or("").to_lowercase();
    ISO3.get(b.as_str()).map(|s| s.to_string()).unwrap_or(b)
}
pub fn lang_name(b: &str) -> String { LANG_NAMES.get(b).map(|s| s.to_string()).unwrap_or_else(|| b.to_string()) }
pub fn family(b: &str) -> String { if b == "yue" { "Chinese".into() } else { lang_name(b) } }

pub fn lang_display(tag: &str) -> String {
    let b = base_of(tag);
    let mut region = tag.find('-').map(|i| tag[i + 1..].to_string()).unwrap_or_default();
    match region.to_lowercase().as_str() {
        "hans" => region = "Simplified".into(), "hant" => region = "Traditional".into(),
        "419" => region = "Latin America".into(), "latn" => region = "Latin".into(),
        "cyrl" => region = "Cyrillic".into(), _ => {}
    }
    lang_name(&b) + &(if region.is_empty() { String::new() } else { format!(" ({region})") })
}

/// (rank, track title, unknown-region key) of a sub's region variant
pub fn region_info(s: &Sub) -> (i32, String, String) {
    let reg = &s.region;
    if let Some(table) = VARIANTS.get(s.base.as_str()) {
        let mut cands = vec![reg.clone()];
        if reg.contains('-') { cands.push(reg.split('-').next().unwrap().to_string()); }
        for c in &cands {
            for (i, (codes, title)) in table.iter().enumerate() {
                if codes.iter().any(|x| x.to_lowercase() == c.to_lowercase()) { return (i as i32, title.to_string(), String::new()); }
            }
        }
        return (table.len() as i32, String::new(), reg.to_lowercase());
    }
    if reg.is_empty() { (0, String::new(), String::new()) } else { (1, String::new(), reg.to_lowercase()) }
}

// ------------------------------------------------------------ subtitle content
fn pgs_segments(data: &[u8]) -> Vec<(usize, u8, usize, usize)> {
    let mut out = vec![];
    let (mut i, n) = (0usize, data.len());
    while i + 13 <= n && data[i] == b'P' && data[i + 1] == b'G' {
        let size = ((data[i + 11] as usize) << 8) | data[i + 12] as usize;
        out.push((i, data[i + 10], i + 13, size));
        i += 13 + size;
    }
    out
}

/// PGS/.sup: (subtitle events, share of events whose objects all carry the forced flag)
pub fn pgs_info(path: &str) -> (i64, f64) {
    let Ok(data) = std::fs::read(path) else { return (0, 0.0) };
    let (mut events, mut forced) = (0i64, 0i64);
    for (_, typ, p, size) in pgs_segments(&data) {
        if typ != 0x16 || size < 11 || p + 10 >= data.len() { continue; }       // PCS
        let nobj = data[p + 10] as usize;
        if nobj == 0 { continue; }                                              // clear screen
        events += 1;
        let mut q = p + 11;
        let mut all_forced = true;
        for _ in 0..nobj {
            if q + 8 > p + size || q + 3 >= data.len() { break; }
            let fl = data[q + 3];
            all_forced &= fl & 0x40 != 0;
            q += 8 + if fl & 0x80 != 0 { 8 } else { 0 };
        }
        if all_forced { forced += 1; }
    }
    (events, if events > 0 { forced as f64 / events as f64 } else { 0.0 })
}

/// Copy a .sup moving every PTS/DTS (90 kHz) by ms milliseconds.
pub fn shift_pgs(src: &str, dst: &str, ms: i64) -> std::io::Result<()> {
    let mut data = std::fs::read(src)?;
    let d = ms * 90;
    for (off, _, _, _) in pgs_segments(&data.clone()) {
        for k in [off + 2, off + 6] {
            let v = u32::from_be_bytes([data[k], data[k + 1], data[k + 2], data[k + 3]]);
            if v != 0 || k == off + 2 {                                          // DTS 0 = unused, keep it
                let nv = (v as i64 + d).max(0) as u32;
                data[k..k + 4].copy_from_slice(&nv.to_be_bytes());
            }
        }
    }
    std::fs::write(dst, data)
}

pub fn read_text(path: &str) -> std::io::Result<String> {
    let raw = std::fs::read(path)?;
    let start = if raw.len() >= 3 && raw[..3] == [0xEF, 0xBB, 0xBF] { 3 } else { 0 };
    Ok(String::from_utf8_lossy(&raw[start..]).to_string())
}

static ASS_TAG_RE: LazyLock<Regex> = LazyLock::new(|| re(r"\{[^}]*\}"));
static SRT_TAG_RE: LazyLock<Regex> = LazyLock::new(|| re(r"<[^>]*>|\{\\[^}]*\}"));
static BLOCK_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| re(r"\n\s*\n"));

/// (cue count, share of cues that look like SDH). PGS: events counted, SDH unknown.
/// Cue count and share of SDH-looking cues
pub fn analyse(path: &str) -> (i64, f64) {
    if has_ext(path, &[".sup"]) { return (pgs_info(path).0, 0.0); }
    let texts = cue_texts(path);
    let n = texts.len();
    (n as i64, if n > 0 { texts.iter().filter(|t| looks_sdh(t)).count() as f64 / n as f64 } else { 0.0 })
}

/// The text of every cue of an .srt / .ass / .ssa / .vtt file
pub fn cue_texts(path: &str) -> Vec<String> {
    let Ok(data) = read_text(path) else { return vec![] };
    let mut texts: Vec<String> = vec![];
    if has_ext(path, &[".ass", ".ssa"]) {
        for ln in data.split("\r\n").flat_map(|x| x.split('\n')).flat_map(|x| x.split('\r')) {
            if ln.starts_with("Dialogue:") {
                let last = ln.splitn(10, ',').last().unwrap_or("");
                texts.push(ASS_TAG_RE.replace_all(last, "").replace("\\N", "\n"));
            }
        }
    } else {
        let data = data.replace("\r\n", "\n").replace('\r', "\n");
        for block in BLOCK_SPLIT_RE.split(&data) {
            let Some(m) = TIME_RE.find(block) else { continue };
            let rest = &block[m.end()..];
            let body = match rest.find('\n') { Some(nl) => &rest[nl + 1..], None => "" };
            texts.push(SRT_TAG_RE.replace_all(body, "").to_string());
        }
    }
    texts
}

static SOUND_RE: LazyLock<Regex> = LazyLock::new(|| re(r"\[[^\]]*\]|\([^)]*\)|♪|^\s*-\s*|[A-Z][A-Z .']+:"));

/// Language of a subtitle from its text, when the guess is reliable: "hi", "zh-Hans", ...
pub fn detect_lang(texts: &[String]) -> Option<String> {
    let mut text = String::new();
    for t in texts { let t = SOUND_RE.replace_all(t, " "); text.push_str(t.trim()); text.push('\n'); if text.len() > 20_000 { break; } }
    if text.chars().filter(|c| c.is_alphabetic()).map(|c| if c as u32 >= 0x2E80 { 3 } else { 1 }).sum::<usize>() < 150 { return None; }       // CJK: one character carries a word
    let info = whatlang::detect(&text)?;
    if !info.is_reliable() { return None; }
    use whatlang::Lang::*;
    let code = match info.lang() {
        Eng => "en", Rus => "ru", Spa => "es", Por => "pt", Ita => "it", Ben => "bn", Fra => "fr", Deu => "de", Ukr => "uk", Kat => "ka",
        Ara => "ar", Hin => "hi", Jpn => "ja", Heb => "he", Yid => "yi", Pol => "pl", Amh => "am", Jav => "jv", Kor => "ko", Nob => "no",
        Dan => "da", Swe => "sv", Fin => "fi", Tur => "tr", Nld => "nl", Hun => "hu", Ces => "cs", Ell => "el", Bul => "bg", Bel => "be",
        Mar => "mr", Kan => "kn", Ron => "ro", Slv => "sl", Hrv => "hr", Srp => "sr", Mkd => "mk", Lit => "lt", Lav => "lv", Est => "et",
        Tam => "ta", Vie => "vi", Urd => "ur", Tha => "th", Guj => "gu", Uzb => "uz", Pan => "pa", Aze => "az", Tel => "te",
        Ind => {
            // Malay reads as Indonesian: tell them apart by words only one of them uses
            let words: Vec<String> = text.to_lowercase().split(|c: char| !c.is_alphabetic()).map(|w| w.to_string()).collect();
            let n = |set: &[&str]| words.iter().filter(|w| set.contains(&w.as_str())).count();
            let ms = n(&["boleh", "mahu", "kerana", "sahaja", "awak", "beritahu", "bagaimanapun", "betul", "kenapa", "faham", "cakap", "nak", "tak"]);
            let id = n(&["bisa", "mau", "karena", "saja", "kamu", "bilang", "nggak", "enggak", "gimana", "benar", "mengerti", "ngomong", "banget"]);
            if ms > id { "ms" } else { "id" }
        }
        Pes => "fa", Mal => "ml", Ori => "or", Mya => "my", Nep => "ne", Sin => "si", Khm => "km", Tuk => "tk", Aka => "ak", Zul => "zu",
        Sna => "sn", Afr => "af", Lat => "la", Slk => "sk", Cat => "ca", Tgl => "fil", Hye => "hy", Epo => "eo",
        Cmn => {
            // Simplified or Traditional: count characters that exist in only one of them
            let (s, t) = ("这们个来时会为国对过还没说话么后见门问长车东专业书", "這們個來時會為國對過還沒說話麼後見門問長車東專業書");
            let n = |set: &str| text.chars().filter(|c| set.contains(*c)).count();
            return Some(if n(t) > n(s) { "zh-Hant" } else { "zh-Hans" }.into());
        }
        _ => return None,
    };
    Some(code.into())
}

static ASS_TIME_RE: LazyLock<Regex> = LazyLock::new(|| re(r"(\d+):(\d{2}):(\d{2})\.(\d{2})"));
static SRT_TIME_RE: LazyLock<Regex> = LazyLock::new(|| re(r"(?:(\d+):)?(\d{2}):(\d{2})([,.])(\d{3})"));

/// Copy a subtitle file, moving every timestamp by ms milliseconds.
pub fn shift_file(src: &str, dst: &str, ms: i64) -> std::io::Result<()> {
    let raw = std::fs::read(src)?;
    let bom = raw.len() >= 3 && raw[..3] == [0xEF, 0xBB, 0xBF];
    let text = read_text(src)?;
    let ass = has_ext(src, &[".ass", ".ssa"]);
    let p = |c: &regex::Captures, i: usize| c.get(i).map(|m| m.as_str().parse::<i64>().unwrap_or(0)).unwrap_or(0);
    let lines: Vec<String> = text.split('\n').map(|line| {
        if ass {
            if !line.starts_with("Dialogue:") { return line.to_string(); }
            ASS_TIME_RE.replacen(line, 2, |c: &regex::Captures| {
                let t = (((p(c, 1) * 60 + p(c, 2)) * 60 + p(c, 3)) * 1000 + p(c, 4) * 10 + ms).max(0);
                let cs = t / 10; let h = cs / 360000; let mut r = cs % 360000; let mi = r / 6000; r %= 6000;
                format!("{}:{:02}:{:02}.{:02}", h, mi, r / 100, r % 100)
            }).to_string()
        } else {
            if !line.contains("-->") { return line.to_string(); }
            SRT_TIME_RE.replace_all(line, |c: &regex::Captures| {
                let t = (((p(c, 1) * 60 + p(c, 2)) * 60 + p(c, 3)) * 1000 + p(c, 5) + ms).max(0);
                let hh = t / 3600000; let mut r = t % 3600000; let mm = r / 60000; r %= 60000;
                format!("{:02}:{:02}:{:02}{}{:03}", hh, mm, r / 1000, &c[4], r % 1000)
            }).to_string()
        }
    }).collect();
    let mut out = Vec::new();
    if bom { out.extend_from_slice(&[0xEF, 0xBB, 0xBF]); }
    out.extend_from_slice(lines.join("\n").as_bytes());
    std::fs::write(dst, out)
}

pub fn is_xml_path(v: &str) -> bool {
    !v.is_empty() && v.to_lowercase().ends_with(".xml") && (v.contains('\\') || v.contains('/') || exists_file(v))
}

fn xml_esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }

pub fn source_xml(text: &str) -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Tags>\n  <Tag>\n    <Targets />\n    <Simple>\n      <Name>Source</Name>\n      <String>{}</String>\n    </Simple>\n  </Tag>\n</Tags>\n", xml_esc(text))
}

pub fn common_title(names: &[String], fallback: &str) -> String {
    if names.is_empty() { return fallback.to_string(); }
    let mut pre: Vec<char> = names[0].chars().collect();
    for n in names {
        let nc: Vec<char> = n.chars().collect();
        let mut i = 0;
        while i < pre.len() && i < nc.len() && pre[i] == nc[i] { i += 1; }
        pre.truncate(i);
    }
    let mut s: String = pre.into_iter().collect();
    s = match s.rfind('.') { Some(i) => s[..i].to_string(), None => String::new() };
    let s = s.trim_matches(['.', '_', '-', ' ']).to_string();
    if s.is_empty() { fallback.to_string() } else { s }
}

fn sorted_entries(dir: &str) -> Option<(Vec<String>, Vec<String>)> {
    let rd = std::fs::read_dir(dir).ok()?;
    let (mut files, mut dirs) = (vec![], vec![]);
    for e in rd.flatten() {
        let p = join(dir, &e.file_name().to_string_lossy());
        match e.file_type() { Ok(t) if t.is_dir() => dirs.push(p), Ok(_) => files.push(p), _ => {} }
    }
    files.sort(); dirs.sort();
    Some((files, dirs))
}

/// Subtitle files in folder and its sub-folders (export / Synced folders and the folders
/// .mks tracks were extracted to are skipped - an .mks is opened on its own).
pub fn list_subs(folder: &str) -> Vec<String> {
    fn walk(dir: &str, out: &mut Vec<String>) {
        let Some((files, dirs)) = sorted_entries(dir) else { return };
        out.extend(files.into_iter().filter(|f| has_ext(f, SUB_EXTS)));
        for d in dirs {
            let n = file_name(&d);
            if SKIP_DIRS.contains(&n.to_lowercase().as_str()) || n.starts_with('.') || n.starts_with('_') { continue; }
            if exists_file(&format!("{d}.mks")) || (n.ends_with(" Subs") && exists_file(&format!("{}.mks", &d[..d.len() - 5]))) { continue; }
            walk(&d, out);
        }
    }
    let mut out = vec![];
    walk(folder, &mut out);
    out
}

/// Every file under dir (recursive), sorted.
pub fn all_files(dir: &str) -> Vec<String> {
    fn walk(dir: &str, out: &mut Vec<String>) {
        let Some((files, dirs)) = sorted_entries(dir) else { return };
        out.extend(files);
        for d in dirs { walk(&d, out); }
    }
    let mut out = vec![];
    walk(dir, &mut out);
    out
}

pub fn unique_path(path: &str) -> String {
    if !Path::new(path).exists() { return path.to_string(); }
    let st = join(&dir_of(path), &stem(path));
    let ext = ext_of(path);
    let mut k = 2;
    while Path::new(&format!("{st}_{k}{ext}")).exists() { k += 1; }
    format!("{st}_{k}{ext}")
}

static CUE_START_RE: LazyLock<Regex> = LazyLock::new(|| re(r"(?:(\d+):)?(\d{1,2}):(\d{2})[,.](\d{3})\s*-->"));

/// Start time (ms) of every cue in an .srt / .vtt file.
pub fn cue_starts(path: &str) -> Vec<i64> {
    let Ok(t) = read_text(path) else { return vec![] };
    CUE_START_RE.captures_iter(&t).map(|c| {
        let g = |i: usize| c.get(i).map(|m| m.as_str().parse::<i64>().unwrap_or(0)).unwrap_or(0);
        ((g(1) * 60 + g(2)) * 60 + g(3)) * 1000 + g(4)
    }).collect()
}

pub fn fmt_shift(ms: i64) -> String {
    let sign = if ms < 0 { "-" } else { "+" };
    let a = ms.abs();
    if a >= 60000 { format!("{sign}{}:{:06.3} min", a / 60000, (a % 60000) as f64 / 1000.0) }
    else { format!("{sign}{:.3} s", a as f64 / 1000.0) }
}

pub fn fmt_n0(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push(','); }
        out.push(ch);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// How a sync moved a subtitle: compares the cue times of the original and the synced copy.
pub fn shift_summary(original: &str, synced: &str) -> String {
    let a = cue_starts(original);
    let b = cue_starts(synced);
    if a.is_empty() || a.len() != b.len() { return "shift unknown".into(); }
    let d: Vec<i64> = a.iter().zip(&b).map(|(x, y)| y - x).collect();
    let mut parts: Vec<(i64, i64)> = vec![];
    for &x in &d {
        match parts.last_mut() {
            Some(last) if (x - last.0).abs() <= 15 => last.1 += 1,
            _ => parts.push((x, 1)),
        }
    }
    if parts.len() == 1 { return if parts[0].0 == 0 { "no change".into() } else { fmt_shift(parts[0].0) }; }
    if parts.len() <= 6 {
        return format!("split into {} parts: ", parts.len())
            + &parts.iter().map(|(s, c)| format!("{} ({} lines)", fmt_shift(*s), fmt_n0(*c))).collect::<Vec<_>>().join("  ·  ");
    }
    format!("{} at the start → {} at the end (speed changed)", fmt_shift(d[0]), fmt_shift(d[d.len() - 1]))
}

pub fn median(xs: &[i64]) -> f64 {
    if xs.is_empty() { return 1.0; }
    let mut s = xs.to_vec();
    s.sort();
    let n = s.len();
    if n % 2 == 1 { s[n / 2] as f64 } else { (s[n / 2 - 1] + s[n / 2]) as f64 / 2.0 }
}

pub fn kb(size: u64) -> String { format!("{} KB", (size as f64 / 1024.0).round() as i64) }

// ------------------------------------------------------------ one subtitle file
#[derive(Clone, Debug)]
pub struct Sub {
    pub path: String,
    pub name: String,
    pub provider: String,
    pub tag: String,
    pub base: String,
    pub region: String,
    pub flags: BTreeSet<String>,
    pub auto: BTreeSet<String>,
    pub size: u64,
    pub pgs: bool,
    pub cues: i64,
    pub sdh_ratio: f64,
    pub lang_auto: bool,        // the language comes from the subtitle text, not the file name
}

impl Sub {
    pub fn new(path: &str) -> Sub {
        let name = file_name(path);
        let st = stem(&name);
        let provider = detect_provider(&st);
        let (mut tag, flags) = parse_lang(&st);
        let b = tag.split('-').next().unwrap_or("").to_lowercase();
        let base = ISO3.get(b.as_str()).map(|s| s.to_string()).unwrap_or(b);
        if !tag.contains('-') && tag != base { tag = base.clone(); }                       // eng -> en
        let region = tag.find('-').map(|i| tag[i + 1..].to_string()).unwrap_or_default();
        let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let pgs = has_ext(path, &[".sup"]);
        let mut s = Sub { path: path.to_string(), name, provider, tag, base, region, flags, auto: BTreeSet::new(), size, pgs, cues: 0, sdh_ratio: 0.0, lang_auto: false };
        if pgs {
            let (ev, share) = pgs_info(path);
            s.cues = ev;
            if !s.flags.contains("forced") && s.cues > 0 && share >= 0.9 { s.auto.insert("forced".into()); }   // PGS forced flag
        } else {
            let texts = cue_texts(path);
            let n = texts.len();
            s.cues = n as i64;
            s.sdh_ratio = if n > 0 { texts.iter().filter(|t| looks_sdh(t)).count() as f64 / n as f64 } else { 0.0 };
            // no language in the name: guess it from the text (shown in its own colour, so the user can check it)
            if s.tag == "und" {
                if let Some(t) = detect_lang(&texts) {
                    s.base = t.split('-').next().unwrap_or("").to_string();
                    s.region = t.find('-').map(|i| t[i + 1..].to_string()).unwrap_or_default();
                    s.tag = t;
                    s.lang_auto = true;
                }
            }
        }
        let has_sdh_flag = SDH_FLAGS.iter().any(|f| s.flags.contains(*f));
        if !has_sdh_flag && !s.flags.contains("forced") && s.sdh_ratio >= SDH_THRESHOLD && s.sdh_ratio * s.cues as f64 >= SDH_MIN_CUES {
            s.auto.insert("sdh".into());
        }
        s
    }
    pub fn is_sdh(&self) -> bool { SDH_FLAGS.iter().any(|f| self.flags.contains(*f) || self.auto.contains(*f)) }
    pub fn is_forced(&self) -> bool { self.flags.contains("forced") || self.auto.contains("forced") }
    pub fn is_dub(&self) -> bool { self.flags.contains("dub") }
    pub fn variant(&self) -> String {
        let mut s = self.tag.clone() + if self.pgs { "  [PGS]" } else { "" };
        for f in &self.flags { s += &format!("  [{}]", f.to_uppercase()); }
        for f in &self.auto { s += &format!("  [{} auto]", f.to_uppercase()); }
        s
    }
}

/// One row of the Track order page.
#[derive(Clone, Debug)]
pub struct Track {
    pub path_key: String,       // original subtitle path (identity)
    pub sub: Sub,
    pub lang: String,
    pub name: String,
    pub tags: String,
    pub synced: String,
    pub src: String,
    pub sdh: bool,
    pub forced: bool,
    pub default: bool,
    pub delay: i64,
    pub i: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sub(name: &str) -> Sub { Sub::new(&format!("Z:\\none\\{name}")) }
    fn dir(files: &[&str]) -> String {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!("subpicker_test_{}_{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        std::fs::create_dir_all(&d).unwrap();
        for f in files { std::fs::write(d.join(f), "x").unwrap(); }
        d.to_string_lossy().to_string()
    }
    fn tag_for(table: &[(String, String)], name: &str) -> String {
        let keys = provider_keys(&sub(name));
        keys.iter().find_map(|k| table.iter().find(|(c, _)| tag_key(c) == *k)).map(|(_, p)| file_name(p)).unwrap_or_default()
    }

    #[test]
    fn every_source_tag_file_is_found() {
        let d = dir(&["PLYR Source Tag.xml", "BluRay Source Tag.xml", "GBR Blu-ray Source Tag.xml", "BD Source Tag.xml", "OSN+ Source Tag.xml", "XYZ Source Tag.xml", "iTunes Source Tag.xml", "Global Tags.xml", "NORDiC Source Tag.txt"]);
        let mut t = vec![];
        assert_eq!(merge_tag_files(&mut t, &d).len(), 4);
        assert_eq!(tag_for(&t, "Rebelia.2026.PLYR.WEB.pl.srt"), "PLYR Source Tag.xml");
        assert_eq!(tag_for(&t, "Film.2026.1080p.BluRay.REMUX.AVC-X_track6_[eng].srt"), "");
        assert_eq!(tag_for(&t, "Film.2026.OSN.WEB.ar.srt"), "OSN+ Source Tag.xml");
        assert_eq!(tag_for(&t, "Film.2026.XYZ.WEB-DL.en.srt"), "XYZ Source Tag.xml");
        assert_eq!(tag_for(&t, "Film.2026.iT.WEB.en.srt"), "iTunes Source Tag.xml");
        assert_eq!(tag_for(&t, "Film.2026.NF.WEB.en.srt"), "");
        assert!(merge_tag_files(&mut t, &d).is_empty());
        t.push(("BluRay".into(), join(&d, "BluRay Source Tag.xml")));       // also not when the table has one
        assert_eq!(tag_for(&t, "Film.2026.1080p.BluRay.REMUX.AVC-X_track6_[eng].srt"), "");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn hi_is_hindi() {
        let p = |n: &str| { let (t, f) = parse_lang(&stem(n)); (t, f.into_iter().collect::<Vec<_>>().join(",")) };
        let x = |t: &str, f: &str| (t.to_string(), f.to_string());
        assert_eq!(p("Show.S02E02.1080p.BluRay.REMUX-BTBN_track18_[hi].srt"), x("hi", ""));
        assert_eq!(p("Show.S02E02.1080p.BluRay.REMUX-BTBN_track18_[hi][sdh].srt"), x("hi", "sdh"));
        assert_eq!(p("Show.S02E02.1080p.BluRay.REMUX-BTBN_track3_[en][sdh].srt"), x("en", "sdh"));
        assert_eq!(p("Show.2026.iT.WEB.hi.srt"), x("hi", ""));
        assert_eq!(p("Show.2026.iT.WEB.en.sdh.srt"), x("en", "sdh"));
        assert_eq!(p("In.Waves.2026.NF.WEB.es-419[es-419_dub].srt"), x("es-419", "dub"));
        assert_eq!(p("In.Waves.2026.NF.WEB.ja[ja_dub].srt"), x("ja", "dub"));
        assert_eq!(p("In.Waves.2026.NF.WEB.en-US[forced].srt"), x("en-US", "forced"));
        assert_eq!(p("In.Waves.2026.NF.WEB.fr-FR-1.srt"), x("fr-FR", ""));
        assert_eq!(p("Film-X_track6_[eng].srt"), x("eng", ""));
        assert_eq!(p("Film-X_track7_[zh-Hant].srt"), x("zh-Hant", ""));
        assert_eq!(p("Film.2026.srt"), x("und", ""));
    }

    #[test]
    fn language_is_detected_from_the_text() {
        let lines = |s: &str| s.split('|').map(|x| x.to_string()).collect::<Vec<_>>();
        let hi = lines("मैं इस बात की मंज़ूरी देती हूँ|कि आगे और तीन सालों के लिए नाइट आउल यूनिट बरकरार रहेगा।|इसका नाम याको ब्राउवर है।|उसे कैसे जानते हो?|पिछली ज़िंदगी से।|तीन दिनों में हम वहाँ पहुँच जाएँगे और फिर देखेंगे कि क्या होता है।|मुझे नहीं पता कि वह कहाँ है।");
        assert_eq!(detect_lang(&hi).as_deref(), Some("hi"));
        let en = lines("[door creaks]|I approve the extension of the Night Owl unit for another three years.|His name is Jaco Brouwer.|- How do you know him?|- From a previous life.|We will be there in three days, and then we will see what happens next.");
        assert_eq!(detect_lang(&en).as_deref(), Some("en"));
        let hant = lines("我們這個時候還沒說過話。|你為什麼來這裡？|他們會在國外見面。|這是對的，我們走吧。|門後面有一個人在等你。|我們明天再說這件事吧。|他說他會在車站等我們。");
        assert_eq!(detect_lang(&hant).as_deref(), Some("zh-Hant"));
        assert_eq!(detect_lang(&lines("Hi.|OK.")), None);
    }

    #[test]
    fn typed_text_suggests_tag_files() {
        let d = dir(&["Arrow USA Source Tag.xml", "CEE Blu-ray Source Tag.xml", "GBR BluRay Source Tag.xml", "Warner Bros. FRA Blu-ray (2010).xml", "MA Source Tag.xml", "Penguin BluRay Source Tag.xml", "Silo Global Tags.xml", "NORDiC Source Tag.txt"]);
        let files = tag_xml_files(&d);
        let s = |q: &str| suggest_files(&files, q).iter().map(|p| file_name(p)).collect::<Vec<_>>();
        assert_eq!(files.len(), 6);
        assert_eq!(s("Arr"), ["Arrow USA Source Tag.xml"]);
        assert_eq!(s("usa arr"), ["Arrow USA Source Tag.xml"]);
        assert_eq!(s("bluray").len(), 4);
        assert_eq!(s("ma")[0], "MA Source Tag.xml");
        for none in ["", "  ", "Bongo WEB-DL", "MA WEB-DL", "silo"] { assert!(s(none).is_empty(), "{none}"); }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn renamed_tag_files_are_repaired() {
        let d = dir(&["CGO Source Tag.xml", "PLYR Source Tag.xml", "NF Source Tag.xml"]);
        let mut t: Vec<(String, String)> = vec![("CGO".into(), join(&d, "CosmoGo Source Tag.xml")), ("Player".into(), join(&d, "Player Source Tag.xml")), ("nf".into(), join(&d, "NF Source Tag.xml"))];
        merge_tag_files(&mut t, &d);
        assert!(t.iter().all(|(_, p)| exists_file(p)), "{t:?}");
        assert_eq!(t.len(), 3);
        assert_eq!(tag_for(&t, "F.CGO.WEB.en-GB.srt"), "CGO Source Tag.xml");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
