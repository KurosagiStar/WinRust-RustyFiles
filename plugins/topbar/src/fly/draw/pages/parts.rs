//! What the pages of the quick settings (Wi-Fi, Bluetooth, sound) are made of: the head, soft grounds, the link at the foot.
use super::*;

/// The ground of something that rests on the panel, and of what is on or in use: soft, without edges.
pub(super) fn grounds() -> (u32, u32) {
    (mix(pal().bg, if style().light() { 0 } else { pal().text }, 0.065), mix(pal().bg, pal().accent, 0.24))
}

pub(in crate::fly::draw) struct Fonts {
    pub txt: HFONT,
    pub small: HFONT,
    pub glyph: HFONT,
    pub title: HFONT,
    pub semi: HFONT,
    pub gs: HFONT,
}

/// The hover of `a`, over the ground `from`.
pub(super) unsafe fn wash(dc: HDC, a: Act, rc: RECT, from: u32, to: u32, rad: i32) {
    glow(dc, rc.top * 4096 + rc.left + 1_000_000, OVER.get() == Some(a), rc, from, to, rad);
}

/// The arrow back, the title with a line under it when there is something to say, the refresh button (`since`: ms since
/// it was pressed, it turns for `spin` ms) and the switch.
pub(super) unsafe fn head(dc: HDC, w: i32, f: &Fonts, title: &str, sub: Option<(&str, u32)>, scan: Option<(Act, u64, u64)>, switch: Option<(i32, bool)>) {
    let (bg, over) = (pal().bg, mix(pal().bg, pal().text, 0.08));
    let left = if page::inside() {
        let b = page::back_rect();
        wash(dc, Act::Back, b, bg, over, sc(16));
        SelectObject(dc, f.glyph);
        crate::status::themes::control(dc, "\u{E72B}", b, pal().text, DT_CENTER);
        50
    } else {
        20
    };
    let right = w - if switch.is_some() { 104 } else { 20 };
    SelectObject(dc, f.title);
    if let Some((s, c)) = sub {
        text(dc, title, r(left, 10, right, 30), pal().text, DT_LEFT);
        SelectObject(dc, f.small);
        text(dc, s, r(left, 30, right, 48), c, DT_LEFT | DT_END_ELLIPSIS);
    } else {
        text(dc, title, r(left, 17, right, 41), pal().text, DT_LEFT);
    }
    if let Some((a, since, spin)) = scan {
        let b = page::scan_rect(w);
        wash(dc, a, b, bg, over, sc(16));
        if since < spin {
            spinner(dc, b, pal().accent, (since % 900) as f32 * 0.4);
            BUSY.set(true);
        } else {
            SelectObject(dc, f.glyph);
            crate::status::themes::control(dc, "\u{E72C}", b, pal().text, DT_CENTER);
        }
    }
    if let Some((key, on)) = switch {
        // the track fades to the accent, a white knob glides across
        let sw = page::switch_rect(w);
        let t = ease(hv(key, on));
        let high = sw.bottom - sw.top;
        fill(dc, sw, mix(mix(bg, pal().text, 0.28), pal().accent, t), high);
        let k = high / 2 - sc(3);
        let (x, y) = (sw.left + high / 2 + ((sw.right - sw.left - high) as f32 * t) as i32, (sw.top + sw.bottom) / 2);
        fill(dc, RECT { left: x - k, top: y - k, right: x + k, bottom: y + k }, rgb(255, 255, 255), 2 * k);
    }
}

/// How far row `i` has appeared: one after another when the page opens, all at once with animation effects off.
pub(super) unsafe fn appear(i: usize) -> f32 {
    let t = if winrust_common::motion::enabled() { ease(((page::age() as f32 - 30.0 * i as f32) / 200.0).clamp(0.0, 1.0)) } else { 1.0 };
    if t < 1.0 { BUSY.set(true); }
    t
}

/// The two lines of a row (one, when `sub` is empty) from `left` to `right`.
pub(super) unsafe fn lines(dc: HDC, f: &Fonts, rc: RECT, (left, right): (i32, i32), (name, name_c): (&str, u32), (sub, sub_c): (&str, u32), strong: bool) {
    let cy = (rc.top + rc.bottom) / 2;
    SelectObject(dc, if strong { f.semi } else { f.txt });
    if sub.is_empty() {
        return text(dc, name, RECT { left, right, ..rc }, name_c, DT_LEFT | DT_END_ELLIPSIS);
    }
    text(dc, name, RECT { left, top: cy - sc(19), right, bottom: cy + sc(1) }, name_c, DT_LEFT | DT_END_ELLIPSIS);
    SelectObject(dc, f.small);
    text(dc, sub, RECT { left, top: cy, right, bottom: cy + sc(18) }, sub_c, DT_LEFT | DT_END_ELLIPSIS);
}

/// A bar without an end, sliding along the bottom of a row that is being connected.
pub(super) unsafe fn busy_bar(dc: HDC, rc: RECT) {
    BUSY.set(true);
    let (l, rr) = (rc.left + sc(48), rc.right - sc(16));
    let span = rr - l;
    let p = (now_ms() % 1300) as f32 / 1300.0;
    let a = l + ((span as f32) * (ease(p) * 1.3 - 0.3)) as i32;
    fill(dc, RECT { left: l, top: rc.bottom - sc(5), right: rr, bottom: rc.bottom - sc(3) }, mix(pal().bg, pal().accent, 0.18), sc(2));
    fill(dc, RECT { left: a.max(l), top: rc.bottom - sc(5), right: (a + span * 3 / 10).min(rr), bottom: rc.bottom - sc(3) }, pal().accent, sc(2));
}

/// The Disconnect button of a connected row.
pub(super) unsafe fn leave(dc: HDC, f: &Fonts, a: Act, rc: RECT, ground: u32) {
    wash(dc, a, rc, ground, mix(ground, BAD, 0.16), sc(16));
    SelectObject(dc, f.semi);
    text(dc, t!("Отключиться", "Disconnect", ar: "قطع الاتصال", ja: "切断", pt: "Desconectar", zh: "断开连接", es: "Desconectar", de: "Trennen", fr: "Déconnecter", tr: "Bağlantıyı kes", tw: "中斷連線", uk: "Відключитися"), rc, BAD, DT_CENTER);
}

/// The small caption over a list.
pub(super) unsafe fn caption(dc: HDC, f: &Fonts, label: &str, w: i32, y: i32) {
    SelectObject(dc, f.small);
    text(dc, label, r(20, y, w - 20, y + 20), pal().dim, DT_LEFT);
}

/// The link to Windows' own page, at the foot.
pub(super) unsafe fn page_link(dc: HDC, f: &Fonts, label: &str, (rc, a): (RECT, Act)) {
    wash(dc, a, rc, pal().bg, mix(pal().bg, pal().text, 0.08), sc(16));
    SelectObject(dc, f.txt);
    text(dc, label, RECT { left: rc.left + sc(8), ..rc }, pal().dim, DT_LEFT);
    SelectObject(dc, f.gs);
    crate::status::themes::control(dc, "\u{E76C}", RECT { left: rc.right - sc(34), ..rc }, pal().dim, DT_CENTER);
}
