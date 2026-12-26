//! The bell beside the clock: part of the clock's button, with the number of notifications not looked at yet.
use super::*;

/// Its room along the bar, after the clock. The macOS style has a bell of its own; Windows 7 had none.
pub(crate) fn slot() -> i32 {
    if mac_dock() || win7() || opt(Opt::NoBell) != 0 { 0 } else if vert() { sc(26) } else { sc(34) }
}

/// `clock` without the bell, and the bell's part.
pub(crate) fn split(clock: RECT) -> (RECT, RECT) {
    let s = slot();
    if vert() {
        (RECT { bottom: clock.bottom - s, ..clock }, RECT { top: clock.bottom - s, ..clock })
    } else {
        (RECT { right: clock.right - s, ..clock }, RECT { left: clock.right - s, ..clock })
    }
}

fn number(n: usize) -> String { if n > 9 { "9+".into() } else { n.to_string() } }

pub(crate) unsafe fn paint(dc: HDC, rc: RECT, f_glyph: HFONT, f_small: HFONT) {
    if slot() == 0 { return; }
    let (quiet, n) = (quiet::on(), notif::local::unread());
    SelectObject(dc, f_glyph);
    let ink = if quiet || n == 0 { mix(pal().dim, pal().text, 0.35) } else { pal().text };
    let at = if vert() { rc } else { RECT { right: rc.right - sc(10), ..rc } };
    themes::control(dc, if quiet { "\u{E7ED}" } else { "\u{EA8F}" }, at, ink, DT_CENTER);
    if quiet || n == 0 { return; }
    let label = number(n);
    SelectObject(dc, f_small);
    let (h, cy) = (sc(14), (at.top + at.bottom) / 2);
    let w = (text_size(dc, f_small, &label).0 + sc(6)).max(h);
    let left = ((at.left + at.right) / 2 + sc(3)).min(rc.right - w);
    let pill = RECT { left, top: cy - sc(15), right: left + w, bottom: cy - sc(15) + h };
    fill(dc, pill, pal().accent, h);
    text(dc, &label, pill, pal().bg, DT_CENTER);
}

#[test]
fn the_number_stays_short() {
    assert_eq!((number(3), number(10)), ("3".into(), "9+".into()));
}
