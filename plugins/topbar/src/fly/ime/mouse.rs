//! Selecting the search field's text with the mouse: a drag, Shift+click, or a double click for a word.

use super::*;

thread_local! {
    static DRAGGING: Cell<bool> = const { Cell::new(false) }; // the button went down in the field and is held
    static LAST_DOWN: Cell<(u64, i32)> = const { Cell::new((0, 0)) }; // when and where, for a double click
}

/// What the mouse asks of the text: put the caret there, select up to there, or select the word there.
#[derive(Clone, Copy)]
pub(super) enum Press { Caret, Extend, Word }

/// The left button went down at client `x` in the search field.
pub(in crate::fly) unsafe fn press(hw: HWND, x: i32, shift: bool) {
    let (now, last) = (now_ms(), LAST_DOWN.get());
    let double = now.saturating_sub(last.0) <= GetDoubleClickTime() as u64 && (x - last.1).abs() <= sc(4);
    LAST_DOWN.set(if double { (0, 0) } else { (now, x) });
    PRESSED.set(Some((x, if double { Press::Word } else if shift { Press::Extend } else { Press::Caret })));
    InvalidateRect(hw, null(), 0);
    UpdateWindow(hw); // paint finds the letter: before a drag asks for the next one
    if !double {
        DRAGGING.set(true);
        SetCapture(hw);
    }
}

/// The pointer moved to `x`: true while it selects text.
pub(in crate::fly) unsafe fn drag(hw: HWND, x: i32, held: bool) -> bool {
    if !held { release(); }
    if DRAGGING.get() {
        PRESSED.set(Some((x, Press::Extend)));
        InvalidateRect(hw, null(), 0);
    }
    DRAGGING.get()
}

/// The button is up, or the field lost the keyboard. True when text was being selected.
pub(in crate::fly) unsafe fn release() -> bool {
    let was = DRAGGING.replace(false);
    if was { ReleaseCapture(); }
    was
}

/// The selected text, for the clipboard.
pub(in crate::fly) fn selected_text() -> Option<String> {
    QUERY.with_borrow(|q| selection(q).map(|(a, b)| q[a..b].to_string()))
}

/// The word (or the run of spaces) at byte `i`.
fn word_at(query: &str, i: usize) -> (usize, usize) {
    let i = if i < query.len() { i } else { previous_boundary(query, i) };
    let space = query[i..].starts_with(char::is_whitespace);
    let other = |c: char| c.is_whitespace() != space;
    let start = query[..i].char_indices().rev().find(|&(_, c)| other(c)).map_or(0, |(k, c)| k + c.len_utf8());
    (start, query[i..].find(other).map_or(query.len(), |k| i + k))
}

pub(super) fn mouse_select(query: &str, i: usize, how: Press) {
    let (anchor, to) = match how {
        Press::Caret => (i, i),
        Press::Extend => (if SELALL.get() { 0 } else { QUERY_ANCHOR.get().unwrap_or_else(|| query_caret(query)) }, i),
        Press::Word => word_at(query, i),
    };
    SELALL.set(false);
    QUERY_ANCHOR.set((anchor != to).then_some(anchor));
    set_query_caret(query, to);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mouse_selects_a_run_a_word_and_drops_the_selection() {
        reset();
        clear_selection();
        let q = "uno \u{4e2d}\u{1f600} dos";
        mouse_select(q, 1, Press::Caret);
        assert_eq!(selection(q), None);
        mouse_select(q, 7, Press::Extend);
        assert_eq!(selection(q), Some((1, 7)));
        mouse_select(q, 0, Press::Extend); // back over the start of the drag
        assert_eq!(selection(q), Some((0, 1)));
        mouse_select(q, 1, Press::Extend);
        assert_eq!(selection(q), None);
        mouse_select(q, 7, Press::Word);
        assert_eq!(selection(q), Some((4, 11)));
        mouse_select(q, q.len(), Press::Word);
        assert_eq!(selection(q), Some((12, 15)));
        assert_eq!(word_at("", 0), (0, 0));
        reset();
    }
}
