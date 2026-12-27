#![allow(unsafe_op_in_unsafe_fn)]

use super::*;

pub(in crate::fly::draw) unsafe fn cached_icon(wpath: &[u16], px: i32) -> HICON {
    ICONS.with_borrow_mut(|m| {
        if let Some(&ic) = m.get(wpath) {
            if ic.is_null() && ICON_RETRY.with_borrow_mut(|r| r.insert(wpath.to_vec())) {
                enqueue_icon(wpath.to_vec(), px);
            }
            ic
        } else {
            m.insert(wpath.to_vec(), null_mut());
            enqueue_icon(wpath.to_vec(), px);
            null_mut()
        }
    })
}

// A tile as in Windows 11: a 32 px icon 12 px down, the name 48 px down on up to two lines.
pub(super) const TILE_ICON: i32 = 32;
pub(super) const TILE_ICON_Y: i32 = 12;

pub(super) unsafe fn tile_name(dc: HDC, rc: RECT, name: &str) {
    let at = RECT { left: rc.left + sc(4), top: rc.top + sc(48), right: rc.right - sc(4), bottom: rc.top + sc(81) };
    winrust_common::dwrite::draw_text(dc, name, at, pal().text, DT_CENTER | DT_WORDBREAK | DT_NOPREFIX | DT_END_ELLIPSIS);
}

pub(super) fn subtle_hover() -> u32 {
    if style().light() { mix(start_bg(), pal().dim, 0.09) } else { mix(start_bg(), pal().text, 0.06) }
}

pub(super) fn accent_argb(alpha: u32) -> u32 {
    let ac = pal().accent;
    let rgb = (ac & 255) << 16 | (ac & 0xFF00) | (ac >> 16 & 255);
    (alpha << 24) | rgb
}

pub(super) unsafe fn draw_stack_on_outline(dc: HDC, target_rc: RECT) {
    fill_outline_alpha(dc, inset(target_rc, sc(4)), accent_argb(0x26), accent_argb(0xCC), sc(2).max(1) as f32, sc(8));
}

pub(super) unsafe fn draw_pin_tile(dc: HDC, rc: RECT, item: &crate::start_pins::StartItem, apps: &[AppEntry], card: u32, f_small: HFONT, f_txt: HFONT) {
    let px = sc(TILE_ICON);
    match item {
        crate::start_pins::StartItem::App(path) => {
            let wpath = wide(path);
            let ic = cached_icon(&wpath, px);
            if !ic.is_null() {
                crate::mac::draw_icon(dc, ic, ((rc.left + rc.right - px) / 2) as f32, (rc.top + sc(TILE_ICON_Y)) as f32, px as f32, 0.0);
            }
            SelectObject(dc, f_small);
            tile_name(dc, rc, &app_name_for_path(apps, path));
            SelectObject(dc, f_txt);
        }
        crate::start_pins::StartItem::Group { name, apps: members } => {
            let box_sz = sc(TILE_ICON + 8);
            let bx = (rc.left + rc.right - box_sz) / 2;
            let by = rc.top + sc(8);
            let box_rc = RECT { left: bx, top: by, right: bx + box_sz, bottom: by + box_sz };
            surface(dc, box_rc, mix(card, pal().text, 0.04), sc(10));
            let pad = sc(4);
            let gap = sc(2).max(1);
            let mini = ((box_sz - pad * 2 - gap) / 2).max(sc(10));
            for (m, mpath) in members.iter().take(4).enumerate() {
                let wpath = wide(mpath);
                let ic = cached_icon(&wpath, px);
                if !ic.is_null() {
                    let (mc, mr) = ((m % 2) as i32, (m / 2) as i32);
                    let mx = box_rc.left + pad + mc * (mini + gap);
                    let my = box_rc.top + pad + mr * (mini + gap);
                    crate::mac::draw_icon(dc, ic, mx as f32, my as f32, mini as f32, 0.0);
                }
            }
            SelectObject(dc, f_small);
            tile_name(dc, rc, name);
            SelectObject(dc, f_txt);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn draw_drag_ghost(dc: HDC, d: PinDrag, pin_items: &[crate::start_pins::StartItem], apps: &[AppEntry], card: u32, f_small: HFONT, f_txt: HFONT) {
    let dragged_item = match d.src {
        PinDragSrc::Top(idx) => pin_items.get(idx).cloned(),
        PinDragSrc::Member { group, member } => pin_items.get(group).and_then(|it| match it {
            crate::start_pins::StartItem::Group { apps, .. } => apps.get(member).map(|p| crate::start_pins::StartItem::App(p.clone())),
            _ => None,
        }),
    };
    let Some(item) = dragged_item else { return };
    // Read live cursor position at paint time so the held icon tracks the pointer without queue lag.
    let mut cur = POINT { x: d.cur.0, y: d.cur.1 };
    if GetCursorPos(&mut cur) == 0 || ScreenToClient(FH.get(), &mut cur) == 0 {
        cur = POINT { x: d.cur.0, y: d.cur.1 };
    }
    let (gw, gh) = (sc(96), sc(PIN_H));
    let ghost = RECT { left: cur.x - gw / 2, top: cur.y - gh / 2, right: cur.x + gw / 2, bottom: cur.y + gh / 2 };
    winrust_common::dwrite::flush_text_frame();
    fill_alpha(dc, RECT { left: ghost.left - sc(2), top: ghost.top + sc(4), right: ghost.right + sc(2), bottom: ghost.bottom + sc(8) }, 0x5500_0000, sc(12));
    surface(dc, ghost, mix(card, pal().accent, 0.14), sc(10));
    draw_pin_tile(dc, ghost, &item, apps, card, f_small, f_txt);
}

/// Windows 11's darker strips behind the search field and the foot.
fn band_bg() -> u32 { mix(start_bg(), 0, if style().light() { 0.03 } else { 0.22 }) }

/// One of them: `whole` reaches past `part`, so that only the panel's own corners are round.
pub(super) unsafe fn band(dc: HDC, part: RECT, whole: RECT) {
    let saved = SaveDC(dc);
    IntersectClipRect(dc, part.left, part.top, part.right, part.bottom);
    fill(dc, whole, band_bg(), sc(16));
    RestoreDC(dc, saved);
}

pub(super) unsafe fn draw_start_footer(dc: HDC, w: i32, h: i32, f_glyph: HFONT, f_small: HFONT, f_txt: HFONT, over: Option<Act>) {
    band(dc, r(1, h - START_FOOT, w - 1, h - 1), r(1, h - START_FOOT - 16, w - 1, h - 1));
    let note = NOTE.with_borrow(|n| n.clone());
    let hint = foot_hint(CONFIRM.get(), &note);
    let mut room = r(64, h - 52, w - 310, h - 12); // beside the question's two buttons
    for (rc, a) in foot_rects(w, h) {
        let key = rc.top * 4096 + rc.left + 1_000_000;
        match a {
            Act::PowerMenu | Act::Store | Act::Link(_) => {
                glow(dc, key, over == Some(a), rc, band_bg(), pal().hover, sc(8));
                SelectObject(dc, f_glyph);
                let glyph = match a { Act::Link(i) => i18n::style::START_LINKS[i as usize].0, Act::Store => "\u{E719}", _ => "\u{E7E8}" };
                text(dc, glyph, rc, pal().text, DT_CENTER);
            }
            // who is signed in; a hint takes the name's place while there is one
            Act::UserMenu => {
                room = RECT { left: rc.left + sc(8), ..rc };
                if hint.is_empty() {
                    glow(dc, key, over == Some(a), rc, band_bg(), pal().hover, sc(8));
                    let (ax, ay, d) = (rc.left + sc(8), rc.top + sc(4), sc(32));
                    draw_user(dc, ax, ay, d, band_bg(), f_glyph);
                    SelectObject(dc, f_txt);
                    text(dc, &crate::mac::user_name(), RECT { left: ax + d + sc(12), right: rc.right - sc(8), ..rc }, pal().text, DT_LEFT | DT_END_ELLIPSIS);
                }
            }
            // the question after a power button: the red button does it (red even at rest), the other leaves it
            Act::PowerGo(p) => {
                let rest = mix(band_bg(), BAD, 0.45);
                fill(dc, rc, rest, sc(8));
                glow(dc, key, over == Some(a), rc, rest, BAD, sc(8));
                SelectObject(dc, f_small);
                text(dc, crate::power_verb(p), rc, pal().text, DT_CENTER);
            }
            Act::PowerNo => {
                let rest = mix(band_bg(), pal().hover, 0.6);
                fill(dc, rc, rest, sc(8));
                glow(dc, key, over == Some(a), rc, rest, pal().hover, sc(8));
                SelectObject(dc, f_small);
                text(dc, crate::power_cancel(), rc, pal().text, DT_CENTER);
            }
            _ => {}
        }
    }
    SelectObject(dc, f_small);
    text(dc, &hint, room, if asks_power() { pal().text } else { pal().dim }, DT_LEFT | DT_END_ELLIPSIS);
}

/// A switch beside a heading of Start: what it shows now, or what a click does to the pins.
pub(super) unsafe fn draw_head_switch(dc: HDC, rc: RECT, pins: bool, hot: bool, f_glyph: HFONT, f_txt: HFONT) {
    let ink = if hot { pal().accent } else { pal().text };
    let folded = crate::opt(crate::Opt::PinsFolded) != 0;
    let name = if pins && folded {
        t!("Показать больше", "Show more", es: "Mostrar más", pt: "Mostrar mais", de: "Mehr anzeigen", fr: "Afficher plus", zh: "显示更多", ja: "表示を増やす")
    } else if pins {
        t!("Показать меньше", "Show less", es: "Mostrar menos", pt: "Mostrar menos", de: "Weniger anzeigen", fr: "Afficher moins", zh: "显示更少", ja: "表示を減らす")
    } else if crate::opt(crate::Opt::StartGrid) != 0 { t!("Вид: сетка", "View: Grid", es: "Visualización: Cuadrícula", pt: "Exibição: Grade", de: "Ansicht: Raster", fr: "Affichage : Grille", zh: "视图：网格", ja: "表示: グリッド") } else { t!("Вид: список", "View: List", es: "Visualización: Lista", pt: "Exibição: Lista", de: "Ansicht: Liste", fr: "Affichage : Liste", zh: "视图：列表", ja: "表示: リスト") };
    text(dc, name, RECT { right: rc.right - sc(24), ..rc }, ink, DT_RIGHT);
    SelectObject(dc, f_glyph);
    text(dc, if pins && !folded { "\u{E70E}" } else { "\u{E70D}" }, RECT { left: rc.right - sc(22), ..rc }, ink, DT_CENTER);
    SelectObject(dc, f_txt);
}

/// A card over Start: in the dark its edge is darker than what is around it, not lighter.
pub(super) unsafe fn popup(dc: HDC, rc: RECT, card: u32) {
    if style().light() { return surface(dc, rc, card, sc(8)); }
    fill(dc, rc, band_bg(), sc(16));
    fill(dc, inset(rc, 1), card, sc(14));
}

/// The picture of who is signed in, or a figure.
unsafe fn draw_user(dc: HDC, x: i32, y: i32, d: i32, back: u32, f_glyph: HFONT) {
    if crate::mac::draw_avatar(dc, x as f32, y as f32, d as f32) { return; }
    let rc = RECT { left: x, top: y, right: x + d, bottom: y + d };
    fill(dc, rc, mix(back, pal().text, 0.12), d);
    SelectObject(dc, f_glyph);
    text(dc, "\u{E77B}", rc, pal().dim, DT_CENTER);
}

/// The power menu or the user's card, over the list.
pub(super) unsafe fn draw_power_menu(dc: HDC, w: i32, h: i32, f_glyph: HFONT, f_semi: HFONT, f_txt: HFONT, over: Option<Act>) {
    let Some((menu, rows)) = foot_menu(w, h) else { return };
    let card = card();
    winrust_common::dwrite::flush_text_frame(); // the card covers the names under it
    popup(dc, menu, card);
    if USER_CARD.get() {
        draw_user(dc, menu.left + sc(16), menu.top + sc(52), sc(56), card, f_glyph);
        let name = RECT { left: menu.left + sc(92), top: menu.top + sc(50), right: menu.right - sc(8), bottom: menu.top + sc(74) };
        SelectObject(dc, f_txt);
        text(dc, t!("Учётная запись", "Account", ar: "الحساب", ja: "アカウント", pt: "Conta", zh: "帐户", es: "Cuenta", de: "Konto", fr: "Compte", tr: "Hesap", tw: "帳戶", ko: "계정", uk: "Обліковий запис"), RECT { left: menu.left + sc(16), top: menu.top + sc(8), right: menu.left + sc(200), bottom: menu.top + sc(40) }, pal().dim, DT_LEFT | DT_END_ELLIPSIS);
        SelectObject(dc, f_semi);
        text(dc, &crate::mac::user_name(), name, pal().text, DT_LEFT | DT_END_ELLIPSIS);
        SelectObject(dc, f_txt);
        for (rc, a) in rows {
            if over == Some(a) { fill(dc, rc, mix(card, pal().text, 0.08), sc(4)); }
            match a {
                Act::Power(p) => text(dc, power_face(p).1, rc, pal().text, DT_CENTER),
                _ => text(dc, t!("Моя учётная запись", "My account", ar: "حسابي", ja: "マイ アカウント", pt: "Minha conta", zh: "我的帐户", es: "Mi cuenta", de: "Mein Konto", fr: "Mon compte", tr: "Hesabım", tw: "我的帳戶", ko: "내 계정", uk: "Мій обліковий запис"), RECT { left: name.left, ..rc }, pal().accent, DT_LEFT),
            }
        }
        return;
    }
    for (rc, a) in rows {
        let Act::Power(p) = a else { continue };
        if over == Some(a) { fill(dc, rc, mix(card, pal().text, 0.08), sc(6)); }
        let (glyph, label) = power_face(p);
        SelectObject(dc, f_glyph);
        text(dc, glyph, RECT { left: rc.left + sc(8), right: rc.left + sc(36), ..rc }, pal().text, DT_CENTER);
        SelectObject(dc, f_txt);
        text(dc, label, RECT { left: rc.left + sc(46), right: rc.right - sc(8), ..rc }, pal().text, DT_LEFT | DT_END_ELLIPSIS);
    }
}

/// What the foot says in place of the user's name: the question, or a note.
fn foot_hint(confirm: i32, note: &str) -> String {
    match confirm {
        p @ 0..=6 => crate::power_question(p as u8).to_string(),
        _ => note.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_foot_asks_first_and_then_shows_the_note() {
        for p in 0..=6i32 { assert_eq!(foot_hint(p, "note"), crate::power_question(p as u8)); }
        assert_eq!(foot_hint(-1, "note"), "note");
    }
}
