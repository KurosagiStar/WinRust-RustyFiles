//! The index over Start's list: a click on a letter heading shows every letter, a click on one of them goes to its apps.

use super::*;

/// What `Act::Letter` carries for a heading of the list and for "Back": opens and closes the index.
pub(in crate::fly) const INDEX: char = '\0';
const CELL: i32 = 52;

thread_local! { static OPEN: Cell<bool> = const { Cell::new(false) }; }

pub(in crate::fly) fn letters_open() -> bool { OPEN.get() }
pub(in crate::fly) fn close_letters() -> bool { OPEN.replace(false) }

/// The letters of the index, each with whether the list has it.
fn letters(layout: &StartLayout) -> Vec<(char, bool)> {
    let have: std::collections::BTreeSet<char> = layout.nodes.iter().filter_map(|n| if let StartNode::LetterHeader { label, .. } = n { label.chars().next() } else { None }).collect();
    let all: std::collections::BTreeSet<char> = have.iter().copied().chain(['#']).chain('A'..='Z').collect();
    all.into_iter().map(|c| (c, have.contains(&c))).collect()
}

/// (place, letter, whether it can be clicked): in the middle of the page, wider when an alphabet of its own joins A to Z.
fn cells(layout: &StartLayout, w: i32) -> Vec<(RECT, char, bool)> {
    let all = letters(layout);
    let cols = if all.len() <= 36 { 4 } else { 8 };
    let rows = all.len().div_ceil(cols) as i32;
    let (left, top) = ((w - cols as i32 * CELL) / 2, list_y() + ((start_vp_h() - rows * CELL) / 2).max(0));
    all.into_iter().enumerate().map(|(i, (c, on))| {
        let (x, y) = (left + (i % cols) as i32 * CELL, top + (i / cols) as i32 * CELL);
        (r(x + 2, y + 2, x + CELL - 2, y + CELL - 2), c, on)
    }).collect()
}

fn back_rect(w: i32) -> RECT { r(w - 160, list_y() + 23, w - 52, list_y() + 55) }

/// Where the index can be clicked.
pub(in crate::fly) fn letter_rects(layout: &StartLayout, w: i32) -> Vec<(RECT, Act)> {
    let mut v: Vec<_> = cells(layout, w).into_iter().filter(|c| c.2).map(|(rc, c, _)| (rc, Act::Letter(c))).collect();
    v.push((back_rect(w), Act::Letter(INDEX)));
    v
}

pub(in crate::fly) unsafe fn paint_letters(dc: HDC, layout: &StartLayout, w: i32, f_semi: HFONT, f_txt: HFONT, over: Option<Act>) {
    let lit = |rc, a| if over == Some(a) { fill(dc, rc, mix(start_bg(), pal().text, 0.08), sc(4)); };
    SelectObject(dc, f_semi);
    text(dc, all_heading(), r(64, list_y() + 23, w - 252, list_y() + 55), pal().text, DT_LEFT);
    SelectObject(dc, f_txt);
    let back = back_rect(w);
    lit(back, Act::Letter(INDEX));
    text(dc, &format!("‹  {}", t!("Назад", "Back", ar: "رجوع", ja: "戻る", pt: "Voltar", zh: "返回", es: "Atrás", de: "Zurück", fr: "Retour", tr: "Geri", tw: "返回", ko: "뒤로", uk: "Назад")), back, pal().text, DT_CENTER);
    let big = CreateFontW(-sc(18), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide(ui_face()).as_ptr());
    SelectObject(dc, big);
    for (rc, c, on) in cells(layout, w) {
        lit(rc, Act::Letter(c));
        text(dc, c.encode_utf8(&mut [0; 4]), rc, if on { pal().text } else { mix(start_bg(), pal().dim, 0.45) }, DT_CENTER);
    }
    SelectObject(dc, f_txt);
    DeleteObject(big);
}

/// A heading or "Back" switches the index; a letter closes it with the list at that letter.
pub(in crate::fly) fn go_letter(c: char) {
    OVER.set(None);
    reset_start_wheel();
    if c == INDEX {
        OPEN.set(!OPEN.get());
        return;
    }
    OPEN.set(false);
    let w = size(Kind::Start).0;
    let layout = start_layout(w);
    let at = layout.nodes.iter().find_map(|n| if let StartNode::LetterHeader { label, top, .. } = n { label.starts_with(c).then_some(*top) } else { None });
    if let Some(top) = at { SCROLL_Y.set(top.min(max_scroll_y(layout.content_h))); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_index_has_every_letter_and_tells_which_the_list_has() {
        let head = |l: &str| StartNode::LetterHeader { label: l.into(), top: 0, bottom: 0 };
        let of = |heads: &[&str]| letters(&StartLayout { nodes: heads.iter().map(|l| head(l)).collect(), filtered: vec![], content_h: 0, pin_count: 0, recent_count: 0, horizontal_recent: false, app_count: 0, all_grid: false });
        let v = of(&["A", "Ñ"]);
        assert_eq!((v.len(), v[0], v[1], v[2]), (28, ('#', false), ('A', true), ('B', false)));
        assert_eq!(v[27], ('Ñ', true));
        assert_eq!(of(&["#"])[0], ('#', true));
    }
}
