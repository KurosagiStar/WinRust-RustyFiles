//! Built-in style palettes, custom colour overrides, and colour mixing helpers.
use super::{ALL, Cached, Style, broadcast, data_file, mac_light, own, read_file, style, try_set_bar_opacity, windows_looks, write_file};
use std::{io, sync::atomic::{AtomicU64, Ordering::Relaxed}};

/// Colours of one style, as COLORREF (0x00BBGGRR) like GDI wants them.
#[derive(Clone, Copy)]
pub struct Pal {
    pub bg: u32,
    pub line: u32,
    pub hover: u32,
    pub active: u32,
    pub accent: u32,
    pub text: u32,
    pub dim: u32,
}

pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | (g as u32) << 8 | (b as u32) << 16
}

/// In the order of `ALL`. Neutral, low-contrast surfaces and one restrained accent (the look of macOS / modern fintech apps).
pub const PALS: [Pal; 14] = [
    // normal: graphite with the Apple system blue
    Pal { bg: rgb(22, 22, 24), line: rgb(46, 46, 50), hover: rgb(36, 36, 40), active: rgb(44, 44, 49), accent: rgb(10, 132, 255), text: rgb(245, 245, 247), dim: rgb(142, 142, 147) },
    // terminal: green on black
    Pal { bg: rgb(8, 11, 9), line: rgb(30, 48, 35), hover: rgb(16, 28, 20), active: rgb(22, 38, 27), accent: rgb(74, 222, 128), text: rgb(204, 232, 212), dim: rgb(98, 132, 108) },
    // dock: midnight ink with indigo
    Pal { bg: rgb(17, 18, 25), line: rgb(40, 42, 56), hover: rgb(29, 31, 42), active: rgb(37, 40, 54), accent: rgb(124, 134, 255), text: rgb(240, 241, 246), dim: rgb(138, 142, 160) },
    // tiling: dark with amber
    Pal { bg: rgb(16, 17, 20), line: rgb(38, 40, 46), hover: rgb(27, 29, 34), active: rgb(35, 37, 43), accent: rgb(245, 182, 82), text: rgb(224, 226, 231), dim: rgb(120, 125, 138) },
    // white road: warm ivory with gold
    Pal { bg: rgb(247, 245, 240), line: rgb(226, 220, 207), hover: rgb(238, 233, 222), active: rgb(232, 225, 210), accent: rgb(176, 134, 52), text: rgb(28, 26, 22), dim: rgb(124, 117, 104) },
    // ruby: deep garnet surfaces, a bright ruby accent, warm rose-white text
    Pal { bg: rgb(26, 7, 13), line: rgb(72, 22, 36), hover: rgb(46, 13, 24), active: rgb(60, 17, 31), accent: rgb(232, 52, 84), text: rgb(252, 238, 241), dim: rgb(178, 126, 139) },
    // win98: button-face grey, navy title colour
    Pal { bg: rgb(192, 192, 192), line: rgb(128, 128, 128), hover: rgb(212, 208, 200), active: rgb(160, 160, 160), accent: rgb(0, 0, 128), text: rgb(0, 0, 0), dim: rgb(64, 64, 64) },
    // win7: Aero glass blue
    Pal { bg: rgb(38, 62, 92), line: rgb(92, 122, 158), hover: rgb(58, 90, 128), active: rgb(78, 115, 158), accent: rgb(112, 200, 255), text: rgb(255, 255, 255), dim: rgb(184, 201, 222) },
    // win7-dark: sleek charcoal surfaces with a cool blue accent (the dark look #1422 was merged with)
    Pal { bg: rgb(18, 20, 26), line: rgb(46, 51, 63), hover: rgb(33, 37, 47), active: rgb(45, 51, 65), accent: rgb(88, 156, 255), text: rgb(243, 245, 249), dim: rgb(150, 158, 174) },
    // Windows 11 light: neutral surfaces, subtle borders, and the system blue accent
    Pal { bg: rgb(243, 243, 243), line: rgb(229, 229, 229), hover: rgb(234, 234, 234), active: rgb(214, 214, 214), accent: rgb(0, 103, 192), text: rgb(26, 26, 26), dim: rgb(97, 97, 97) },
    // Windows 11 dark: charcoal surfaces and the brighter dark-mode system accent
    Pal { bg: rgb(32, 32, 32), line: rgb(59, 59, 59), hover: rgb(42, 42, 42), active: rgb(51, 51, 51), accent: rgb(96, 205, 255), text: rgb(255, 255, 255), dim: rgb(157, 157, 157) },
    // macos: dark vibrancy. Window graphite, separator grey, the system blue, label white and secondary label grey
    Pal { bg: rgb(30, 30, 32), line: rgb(62, 62, 66), hover: rgb(50, 50, 54), active: rgb(64, 64, 68), accent: rgb(10, 132, 255), text: rgb(242, 242, 247), dim: rgb(152, 152, 158) },
    // sakura: blush paper, raspberry accent, plum-brown text
    Pal { bg: rgb(253, 240, 245), line: rgb(243, 205, 220), hover: rgb(249, 226, 236), active: rgb(244, 212, 226), accent: rgb(214, 51, 121), text: rgb(58, 24, 40), dim: rgb(142, 92, 112) },
    // lagoon: deep sea green, a bright turquoise accent, foam-white text
    Pal { bg: rgb(6, 30, 34), line: rgb(24, 74, 80), hover: rgb(12, 48, 54), active: rgb(18, 62, 69), accent: rgb(45, 212, 191), text: rgb(226, 250, 247), dim: rgb(128, 176, 178) },
];

/// Status colours shared by every style (Apple's dark-mode system green, yellow, red).
pub const GOOD: u32 = rgb(48, 209, 88);
pub const WARN: u32 = rgb(255, 214, 10);
pub const BAD: u32 = rgb(255, 69, 58);

pub fn pal() -> &'static Pal {
    let base = if style() == Style::Mac && mac_light() { &MAC_LIGHT } else { &PALS[ALL.iter().position(|&s| s == style()).unwrap_or(0)] };
    let Some(mut o) = custom_colors() else { return base };
    if o[ACCENT] == WINDOWS_ACCENT { o[ACCENT] = windows_accent(style().light()); } // MAX without one: the style's own
    // one leaked copy per (style, overrides): a handful at most, and pal() has to hand out a reference
    static CACHE: std::sync::Mutex<Vec<(usize, [u32; 7], &'static Pal)>> = std::sync::Mutex::new(Vec::new());
    let key = base as *const Pal as usize;
    let mut v = CACHE.lock().unwrap();
    if let Some(e) = v.iter().find(|e| e.0 == key && e.1 == o) {
        return e.2;
    }
    let p: &'static Pal = Box::leak(Box::new(custom_pal(base, o)));
    v.push((key, o, p));
    p
}

/// The style's palette with the user's colours on top. Lines, hover and pressed colours that were not set follow the
/// background and text colours, so changing just the background still gives a consistent bar.
pub(super) fn custom_pal(base: &Pal, o: [u32; 7]) -> Pal {
    let get = |i: usize, d: u32| if o[i] == u32::MAX { d } else { o[i] };
    let bg = get(0, base.bg);
    let text = get(5, base.text);
    let derive = o[0] != u32::MAX || o[5] != u32::MAX;
    Pal {
        bg,
        line: get(1, if derive { mix(bg, text, 0.12) } else { base.line }),
        hover: get(2, if derive { mix(bg, text, 0.07) } else { base.hover }),
        active: get(3, if derive { mix(bg, text, 0.12) } else { base.active }),
        accent: get(4, base.accent),
        text,
        dim: get(6, if derive { mix(bg, text, 0.55) } else { base.dim }),
    }
}

/// Names of the colours the user can set, in the order of `Pal`'s fields (bg, line, hover, active, accent, text, dim).
/// The macOS style's own settings, from %ProgramData%\WinRust\glass.txt (`name=value` lines, written by the Glass
/// The macOS style's light colours (light glass, dark text).
pub const MAC_LIGHT: Pal = Pal { bg: rgb(236, 238, 242), line: rgb(204, 206, 212), hover: rgb(224, 226, 231), active: rgb(212, 215, 221), accent: rgb(0, 122, 255), text: rgb(28, 28, 30), dim: rgb(98, 100, 108) };

pub const COLOR_NAMES: [&str; 7] = ["bg", "line", "hover", "active", "accent", "text", "dim"];

/// The accent's place in `COLOR_NAMES`.
pub const ACCENT: usize = 4;
/// Instead of a colour of the user's: the accent chosen in Windows (`accent=windows` in colors.txt).
pub const WINDOWS_ACCENT: u32 = 0x0100_0000;

/// Windows' accent for light looks and, in the high half, for dark ones; 0 = not read yet.
static WIN_ACCENT: AtomicU64 = AtomicU64::new(0);

/// The shades Windows 11 itself draws with, out of its eight (light 3..1, the accent, dark 1..3, a spare): dark 1 on light
/// surfaces, light 2 on dark ones. Without them, the style's own accent.
fn accent_shades(palette: &[u8]) -> [u32; 2] {
    let shade = |i: usize| palette.get(i * 4..i * 4 + 3).map_or(u32::MAX, |c| rgb(c[0], c[1], c[2]));
    [shade(4), shade(1)]
}

/// Reads Windows' accent again: whether the colours shown now changed with it.
pub(super) fn refresh_accent() -> bool {
    let all = crate::reg::values(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent");
    let [light, dark] = accent_shades(all.iter().find(|v| v.0 == "AccentPalette").map_or(&[], |v| &v.2));
    let now = u64::from(light) | u64::from(dark) << 32;
    WIN_ACCENT.swap(now, Relaxed) != now && custom_colors().is_some_and(|c| c[ACCENT] == WINDOWS_ACCENT)
}

fn windows_accent(light: bool) -> u32 {
    if WIN_ACCENT.load(Relaxed) == 0 { refresh_accent(); }
    let both = WIN_ACCENT.load(Relaxed);
    if light { both as u32 } else { (both >> 32) as u32 }
}

/// Where the accent comes from: 0 the theme, 1 Windows, 2 a colour of the user's.
pub fn accent_source() -> usize {
    match custom_colors().map_or(u32::MAX, |c| c[ACCENT]) {
        u32::MAX => 0,
        WINDOWS_ACCENT => 1,
        _ => 2,
    }
}

/// `accent_source`'s values as the user sees them.
pub fn accent_sources() -> [&'static str; 3] {
    use crate::t;
    [
        t!("Как в теме", "The theme's", ar: "لون السمة", ja: "テーマの色", pt: "Do tema", zh: "主题颜色", es: "Del tema", de: "Vom Design", fr: "Du thème", tr: "Temanınki", tw: "佈景主題色彩", ko: "테마 색", uk: "Як у темі"),
        t!("Как в Windows", "Windows' own", ar: "لون Windows", ja: "Windows の色", pt: "Do Windows", zh: "Windows 颜色", es: "De Windows", de: "Von Windows", fr: "De Windows", tr: "Windows'unki", tw: "Windows 色彩", ko: "Windows 색", uk: "Як у Windows"),
        t!("Свой…", "Custom…", ar: "مخصص…", ja: "カスタム…", pt: "Personalizada…", zh: "自定义…", es: "Personalizado…", de: "Eigene…", fr: "Personnalisée…", tr: "Özel…", tw: "自訂…", ko: "사용자 지정…", uk: "Власний…"),
    ]
}

static COLORS: Cached<[u32; 7]> = Cached::new("colors.txt", [u32::MAX; 7]); // COLORREF, u32::MAX = the style's own

pub(super) fn read_colors() -> [u32; 7] {
    parse_colors(&read_file("colors.txt").unwrap_or_default())
}

/// `bg=RRGGBB` pairs, one per line or separated by `;` (colors.txt and the templates); unknown names and junk are skipped.
pub(super) fn parse_colors(text: &str) -> [u32; 7] {
    let mut o = [u32::MAX; 7];
    for l in text.split(['\n', ';']) {
        if let Some((k, v)) = l.split_once('=') {
            if k.trim() == COLOR_NAMES[ACCENT] && v.trim() == "windows" { o[ACCENT] = WINDOWS_ACCENT; }
            if let (Some(i), Ok(v)) = (COLOR_NAMES.iter().position(|n| *n == k.trim()), u32::from_str_radix(v.trim(), 16)) {
                if v <= 0xFFFFFF { o[i] = rgb((v >> 16) as u8, (v >> 8) as u8, v as u8); }
            }
        }
    }
    o
}

pub(super) fn colors_text(c: &[u32; 7], sep: &str) -> String {
    c.iter().enumerate().filter(|(_, v)| **v != u32::MAX).map(|(i, v)| match *v {
        WINDOWS_ACCENT => format!("{}=windows{sep}", COLOR_NAMES[i]),
        v => format!("{}={:02X}{:02X}{:02X}{sep}", COLOR_NAMES[i], v & 255, (v >> 8) & 255, (v >> 16) & 255),
    }).collect()
}

/// The user's colours (one per `COLOR_NAMES`, u32::MAX = not set), None when none is set. Re-read once a second.
pub fn custom_colors() -> Option<[u32; 7]> {
    if own::active().is_some() { return None; } // they were picked for the shared style
    if super::native() {
        let mut c = [u32::MAX; 7];
        c[ACCENT] = WINDOWS_ACCENT;
        return Some(c);
    }
    if let Some(look) = windows_looks::active() {
        return look.colors.iter().any(|&v| v != u32::MAX).then_some(look.colors);
    }
    let c = COLORS.get(|t| parse_colors(t.unwrap_or_default()));
    c.iter().any(|v| *v != u32::MAX).then_some(c)
}

/// Sets colour `i` (COLORREF; None = back to the style's own) and tells the other WinRust windows to repaint.
pub fn try_set_custom_color(i: usize, c: Option<u32>) -> io::Result<()> {
    let mut cur = read_colors();
    cur[i] = c.unwrap_or(u32::MAX);
    save_colors(cur)
}

pub fn set_custom_color(i: usize, c: Option<u32>) {
    let _ = try_set_custom_color(i, c);
}

/// Back to the style's own colours and opacity.
pub fn try_reset_custom() -> io::Result<()> {
    save_colors([u32::MAX; 7])?;
    try_set_bar_opacity(super::fresh_opacity(super::bar_style()))
}

pub fn reset_custom() {
    let _ = try_reset_custom();
}

pub(super) fn save_colors(c: [u32; 7]) -> io::Result<()> {
    let text = colors_text(&c, "\n");
    let f = data_file("colors.txt").ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "ProgramData"))?;
    if !text.is_empty() || f.exists() {
        write_file("colors.txt", &text)?;
    }
    windows_looks::clear();
    COLORS.store(c);
    broadcast();
    Ok(())
}


/// A raised surface (a card, a tile): pure white on the light style, a step up from the background on the dark ones.
pub fn card() -> u32 {
    if style().light() { rgb(255, 255, 255) } else { mix(pal().bg, pal().text, 0.06) }
}

/// Text and glyphs drawn on an accent fill.
pub fn on_accent() -> u32 {
    if style().light() || matches!(style(), Style::Ruby | Style::Mac) || dark(pal().accent) { rgb(255, 255, 255) } else { pal().bg }
}

/// Too dark for dark text on it: only an accent the user picked is.
fn dark(accent: u32) -> bool {
    let [r, g, b, _] = accent.to_le_bytes().map(u32::from);
    r * 299 + g * 587 + b * 114 < 90_000
}

/// `a` moved toward `b` by `t` (0..1), per channel.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32);
        (x + (y - x) * t.clamp(0.0, 1.0)).round() as u32
    };
    ch(0) | ch(8) << 8 | ch(16) << 16
}

/// The White road background over `r`: faceted ivory triangles, a few of them traced in gold.
/// Does nothing in the other styles. Needs GDI+ started (GdiplusStartup) by the program.
pub(super) fn invalidate_colors() {
    COLORS.invalidate();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_accent_is_kept_in_the_file_and_takes_the_shade_for_the_look() {
        let mut c = [u32::MAX; 7];
        (c[0], c[ACCENT]) = (rgb(1, 2, 3), WINDOWS_ACCENT);
        assert_eq!(colors_text(&c, ";"), "bg=010203;accent=windows;");
        assert_eq!(parse_colors(&colors_text(&c, "\n")), c);
        assert_eq!(parse_colors("bg=windows"), [u32::MAX; 7]);
        let palette: Vec<u8> = (0..32).collect();
        assert_eq!(accent_shades(&palette), [rgb(16, 17, 18), rgb(4, 5, 6)]);
        assert_eq!(accent_shades(&[]), [u32::MAX; 2]);
    }

    #[test]
    fn only_a_picked_accent_is_too_dark_for_dark_text() {
        for (style, p) in ALL.iter().zip(&PALS).filter(|(s, _)| !s.light()) {
            assert!(!dark(p.accent), "{}", style.name());
        }
        assert!(dark(rgb(0, 0, 160)) && dark(rgb(120, 20, 40)) && dark(rgb(90, 90, 80)));
        assert!(!dark(rgb(0, 200, 0)) && !dark(rgb(255, 255, 255)));
    }
}
