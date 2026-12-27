//! The language label and the system button (network, sound, battery, devices) on another monitor's bar: the main bar's
//! own slots and drawing, between the tray and the clock.

use super::layout::Side;
use super::*;
use crate::status::group;
use crate::{LANG, SYS_END, lang_slot};

fn lang_w() -> i32 { sc(lang_slot()) }

fn slots() -> [(i32, i32); 4] { group::slots().map(|(k, w)| (k, sc(w))) }

fn pill_w() -> i32 {
    let icons: i32 = slots().iter().map(|s| s.1).sum();
    if icons > 0 { icons + sc(SYS_END) } else { 0 }
}

/// Its length along the bar, the air before the clock included.
pub(super) fn width() -> i32 {
    let w = lang_w() + pill_w();
    if w > 0 { w + sc(4) } else { 0 }
}

/// LANG or one of the button's icons at `pos` on a bar `len` long.
pub(super) fn hit(side: &Side, len: i32, pos: i32) -> Option<i32> {
    let d = pos - side.sys_x(len);
    if d < 0 || d >= side.sys_w { return None; }
    Some(if d < lang_w() { LANG } else if d < lang_w() + pill_w() { group::under(&slots(), d - lang_w()) } else { NONE })
}

/// Where element `h` stands along the bar: (start, length).
pub(super) fn span(side: &Side, len: i32, h: i32) -> (i32, i32) {
    let x = side.sys_x(len);
    if h == LANG { (x, lang_w()) } else { (x + lang_w(), pill_w()) }
}

/// `at(start, length)` is a cell along the bar.
pub(super) unsafe fn paint(dc: HDC, side: &Side, len: i32, hot: i32, fonts: [HFONT; 4], at: impl Fn(i32, i32) -> RECT) {
    if side.sys_w == 0 { return; }
    let [_, f_small, f_glyph, _] = fonts;
    let (x, w) = span(side, len, VOL_I);
    let lit = if group::has(hot) || fly::lit(fly::Kind::Quick) { 1.0 } else { 0.0 };
    group::paint(dc, (lit, 0.0), f_glyph, at(x, w), &crate::devbat::list(), |d, l| at(x + d, l));
    SelectObject(dc, f_small);
    if lang_w() > 0 {
        let (x, w) = span(side, len, LANG);
        if hot == LANG { fill(dc, at(x, w), tray::hover::color(), sc(8)); }
        crate::paint_language(dc, at(x, w), pal().text);
    }
}
