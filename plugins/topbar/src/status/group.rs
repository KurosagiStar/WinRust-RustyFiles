//! The system button: network, sound, battery and connected devices as one button that opens the quick settings.
//! The bottom bar and the side bar share its slots, hit test, tip and drawing; the Oxid dock lays out its own.
use super::*;
use crate::devbat::Dev;

/// At this level or below, a device takes the Bluetooth symbol's place.
const LOW: u8 = 20;

/// Its icons in order, with the length of their slots in logical px (0: not there).
pub(crate) fn slots() -> [(i32, i32); 4] {
    [
        (WIFI_I, net_slot()),
        (VOL_I, vol_slot()),
        (BAT_I, if BAT.get().0 >= 0 { SYS_BAT } else { 0 }),
        (DEV_I, if devbat::list().is_empty() { 0 } else { SYS_DEV }),
    ]
}

pub(crate) fn has(h: i32) -> bool {
    matches!(h, WIFI_I | VOL_I | BAT_I | DEV_I)
}

/// The icon `d` px into the button; the air after the last one belongs to it. NONE when there are no icons.
pub(crate) fn under(slots: &[(i32, i32)], d: i32) -> i32 {
    let (mut end, mut last) = (0, NONE);
    for &(key, len) in slots.iter().filter(|s| s.1 > 0) {
        (end, last) = (end + len, key);
        if d < end { break; }
    }
    last
}

/// The middle of an icon's slot, from the button's start.
pub(crate) fn middle(slots: &[(i32, i32)], key: i32) -> i32 {
    let before: i32 = slots.iter().take_while(|s| s.0 != key).map(|s| s.1).sum();
    before + slots.iter().find(|s| s.0 == key).map_or(0, |s| s.1 / 2)
}

/// The symbol that stands for all devices, and its level when that is worth showing: the emptiest one once it is low,
/// else Bluetooth, or the device itself when none of them is on Bluetooth.
fn device(devs: &[Dev]) -> Option<(&'static str, Option<u8>)> {
    let least = devs.iter().min_by_key(|d| d.pct)?;
    Some(if least.pct <= LOW {
        (least.glyph, Some(least.pct))
    } else if devs.iter().any(|d| d.bt) {
        ("\u{E702}", None)
    } else {
        (least.glyph, None)
    })
}

/// One tip for the whole button: a line for each thing it stands for.
unsafe fn tip() -> String {
    let mut lines: Vec<String> = slots().iter().filter(|s| s.1 > 0 && s.0 != DEV_I).map(|s| crate::popups::item_tip(s.0)).collect();
    lines.extend(devbat::list().iter().map(|d| format!("{} {}%", d.name, d.pct)));
    lines.retain(|l| !l.is_empty());
    lines.join("\n")
}

/// Tooltip text of a bar element ("" = none). The system button has one for all its icons; the Oxid dock one for each.
pub(crate) unsafe fn tip_text(h: i32) -> String {
    if has(h) && !mac_dock() { tip() } else { crate::popups::item_tip(h) }
}

pub(crate) fn vol_tip() -> String {
    match VOL.get() {
        (v, false) if v >= 0 => tf!("Громкость {v}%", "Volume {v}%", ar: "مستوى الصوت {v}%", ja: "音量 {v}%", pt: "Volume {v}%", de: "Lautstärke {v} %", fr: "Volume {v}\u{00A0}%", tr: "Ses %{v}", ko: "볼륨 {v}%", tw: "音量 {v}%", zh: "音量 {v}%", es: "Volumen {v}%", uk: "Гучність {v}%"),
        (_, true) => t!("Без звука", "Muted", ar: "مكتوم", ja: "ミュート", pt: "Sem som", de: "Stumm", fr: "Muet", tr: "Sessiz", ko: "음소거", tw: "已靜音", zh: "已静音", es: "Silenciado", uk: "Без звуку").into(),
        _ => t!("Громкость", "Volume", ar: "مستوى الصوت", ja: "音量", pt: "Volume", de: "Lautstärke", fr: "Volume", tr: "Ses", ko: "볼륨", tw: "音量", zh: "音量", es: "Volumen", uk: "Гучність").into(),
    }
}

/// How lit and how pressed the main bar's button is.
pub(crate) unsafe fn state(hot: i32) -> (f32, f32) {
    (hv(SYS_GRP, has(hot) || fly::is_open(fly::Kind::Quick)), slots().iter().map(|s| press_t(s.0)).fold(0.0, f32::max))
}

/// Draws the button in `grp`. `at(start, length)` is the cell of a slot along the bar, in px from the first icon.
pub(crate) unsafe fn paint(dc: HDC, (lit, press): (f32, f32), f_glyph: HFONT, grp: RECT, devs: &[Dev], at: impl Fn(i32, i32) -> RECT) {
    let mut slots = slots();
    slots[3].1 = if devs.is_empty() { 0 } else { SYS_DEV };
    if slots.iter().all(|s| s.1 == 0) { return; }
    let ground = mix(mix(pal().bg, tray::hover::color(), lit), pal().accent, 0.5 * press);
    if lit > 0.01 || press > 0.0 { fill(dc, grp, ground, sc(8)); }
    let mut start = 0;
    for (key, len) in slots.into_iter().filter(|s| s.1 > 0) {
        let rc = at(start, sc(len));
        start += sc(len);
        let (cx, cy) = ((rc.left + rc.right) / 2, (rc.top + rc.bottom) / 2);
        SelectObject(dc, f_glyph);
        match key {
            WIFI_I => net_icon(dc, cx, cy, icon_sc(17), f_glyph),
            VOL_I => sound(dc, rc, cx, cy),
            BAT_I => battery(dc, cx, cy, ground),
            _ => devices(dc, rc, cx, cy, devs),
        }
    }
}

unsafe fn sound(dc: HDC, rc: RECT, cx: i32, cy: i32) {
    if themes::speaker(dc, cx, cy, icon_sc(19).min(sc(SYS_VOL)), pal().text) { return; }
    let (vol, muted) = VOL.get();
    let glyph = if muted || vol == 0 { "\u{E74F}" } else if vol < 34 { "\u{E993}" } else if vol < 67 { "\u{E994}" } else { "\u{E995}" };
    text(dc, glyph, rc, if muted { BAD } else { pal().text }, DT_CENTER);
}

unsafe fn battery(dc: HDC, cx: i32, cy: i32, ground: u32) {
    let (pct, ac) = BAT.get();
    let col = battery_color(pct, ac, SAVER.load(Relaxed), pal().text);
    let (w, h) = (icon_sc(SYS_BAT_W), icon_sc(11));
    if themes::battery(dc, cx, cy, w + sc(1), col) { return; }
    let (x, y) = (cx - (w + sc(3)) / 2, cy - h / 2);
    let body = RECT { left: x, top: y, right: x + w, bottom: y + h };
    fill(dc, body, col, sc(4)); // outline
    fill(dc, RECT { left: x + sc(1), top: y + sc(1), right: x + w - sc(1), bottom: y + h - sc(1) }, ground, sc(3));
    crate::paint::battery_level(dc, body, pct, ac, col);
    fill(dc, RECT { left: x + w + sc(1), top: y + sc(3), right: x + w + sc(3), bottom: y + h - sc(3) }, col, sc(1)); // terminal nub
}

unsafe fn devices(dc: HDC, rc: RECT, cx: i32, cy: i32, devs: &[Dev]) {
    let Some((glyph, level)) = device(devs) else { return };
    let up = if level.is_some() { sc(2) } else { 0 }; // room for the line
    text(dc, glyph, RECT { top: rc.top - up, bottom: rc.bottom - up, ..rc }, pal().text, DT_CENTER);
    let Some(pct) = level else { return };
    let w = icon_sc(18);
    let (left, top) = (cx - w / 2, cy - up + icon_sc(8) + sc(2));
    fill(dc, RECT { left, top, right: left + w, bottom: top + sc(2) }, mix(pal().bg, pal().text, 0.3), 0);
    fill(dc, RECT { left, top, right: left + (w * pct as i32 / 100).max(sc(2)), bottom: top + sc(2) }, WARN, 0);
}

#[cfg(test)]
#[path = "group_tests.rs"]
mod tests;
