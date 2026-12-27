//! Pin group overlay geometry, selection, and rename caret/hit-testing helpers.

use super::*;
use super::rename::{cancel_group_rename};

pub(super) fn pt_in_rect(rc: RECT, x: i32, y: i32) -> bool {
    x >= rc.left && x < rc.right && y >= rc.top && y < rc.bottom
}

/// Number of visible rows inside an open Pinned Group card, clamped to fit `h` even at 175%-200% DPI.
pub(in crate::fly) fn group_visible_rows(h: i32) -> usize {
    ((h - 32 - GROUP_TITLE_H - GROUP_PAD) / GRID_H).clamp(1, GROUP_ROWS) as usize
}

fn group_max_scroll_row(h: i32, member_count: usize) -> usize {
    let total_rows = member_count.div_ceil(GROUP_COLS).max(1);
    total_rows.saturating_sub(group_visible_rows(h))
}

/// Centered 4-column card rect for an open Pinned Group (in physical client px), never overflowing `h`.
pub(in crate::fly) fn group_card_rect(w: i32, h: i32) -> RECT {
    let card_h = GROUP_TITLE_H + group_visible_rows(h) as i32 * GRID_H + GROUP_PAD;
    let card_w = GROUP_CARD_W.min((w - 24).max(200));
    let left = (w - card_w) / 2;
    let top = ((h - card_h) / 2).max(16);
    r(left, top, left + card_w, (top + card_h).min(h - 16))
}

pub(in crate::fly) fn group_title_rect(card: RECT) -> RECT {
    RECT { left: card.left + sc(GROUP_PAD), top: card.top + sc(34), right: card.right - sc(GROUP_PAD), bottom: card.top + sc(70) }
}

/// Visible rect of member `j` inside the open Pinned Group card, taking vertical row scroll into account.
pub(in crate::fly) fn group_member_rect(card: RECT, j: usize, scroll_row: usize, visible_rows: usize) -> Option<RECT> {
    let (col, row) = (j % GROUP_COLS, j / GROUP_COLS);
    if row < scroll_row || row >= scroll_row + visible_rows {
        return None;
    }
    let vis_row = (row - scroll_row) as i32;
    let cw = (card.right - card.left - 2 * sc(GROUP_PAD)) / GROUP_COLS as i32;
    let left = card.left + sc(GROUP_PAD) + col as i32 * cw;
    let top = card.top + sc(GROUP_TITLE_H) + vis_row * sc(GRID_H);
    Some(RECT { left, top, right: left + cw, bottom: top + sc(GRID_H) })
}

pub(in crate::fly) fn open_group_snapshot() -> Option<(OpenPinGroup, String, Vec<String>)> {
    let mut og = OPEN_PIN_GROUP.get()?;
    let layout = lock_pins();
    match layout.items.get(og.idx) {
        Some(crate::start_pins::StartItem::Group { name, apps }) => {
            let h = size(Kind::Start).1;
            let max_sr = group_max_scroll_row(h, apps.len());
            let clamped_sr = og.scroll_row.min(max_sr);
            let clamped_sel = og.sel.min(apps.len().saturating_sub(1));
            if clamped_sr != og.scroll_row || clamped_sel != og.sel {
                og.scroll_row = clamped_sr;
                og.sel = clamped_sel;
                OPEN_PIN_GROUP.set(Some(og));
            }
            Some((og, name.clone(), apps.clone()))
        }
        _ => None,
    }
}

pub(in crate::fly) fn scroll_pin_group(up: bool) -> bool {
    let Some((mut og, _, members)) = open_group_snapshot() else { return false };
    let h = size(Kind::Start).1;
    let max_sr = group_max_scroll_row(h, members.len());
    if max_sr == 0 {
        return false;
    }
    let next = if up { og.scroll_row.saturating_sub(1) } else { (og.scroll_row + 1).min(max_sr) };
    if next == og.scroll_row {
        return false;
    }
    og.scroll_row = next;
    OPEN_PIN_GROUP.set(Some(og));
    clear_tile_glide();
    true
}

pub(in crate::fly) fn move_pin_group_sel(wp: usize) -> bool {
    let Some((mut og, _, members)) = open_group_snapshot() else { return false };
    let n = members.len();
    if n == 0 {
        return false;
    }
    let cur = og.sel.min(n - 1);
    let next = match wp as u16 {
        VK_LEFT => cur.saturating_sub(1),
        VK_RIGHT => (cur + 1).min(n - 1),
        VK_UP => cur.saturating_sub(GROUP_COLS),
        VK_DOWN => (cur + GROUP_COLS).min(n - 1),
        _ => return false,
    };
    let next = if og.marked { next } else { cur }; // the first arrow only shows where it stands
    og.marked = true;
    let h = size(Kind::Start).1;
    let vis = group_visible_rows(h);
    let row = next / GROUP_COLS;
    if row < og.scroll_row {
        og.scroll_row = row;
    } else if row >= og.scroll_row + vis {
        og.scroll_row = row + 1 - vis;
    }
    og.sel = next;
    OPEN_PIN_GROUP.set(Some(og));
    true
}

pub(in crate::fly) unsafe fn activate_pin_group_sel() -> bool {
    let Some((og, _, members)) = open_group_snapshot() else { return false };
    if let Some(path) = members.get(og.sel) {
        launch_path(path);
        return true;
    }
    false
}

/// Closes the card when its group is gone (one app left is a pin again).
pub(in crate::fly) unsafe fn settle_open_group(hw: HWND) {
    if OPEN_PIN_GROUP.get().is_some() && open_group_snapshot().is_none() { close_pin_group(hw, false); }
}

/// The caller deletes it.
pub(in crate::fly) unsafe fn group_title_font() -> HFONT {
    CreateFontW(-sc(20), 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 5, 0, wide(ui_face()).as_ptr())
}

pub(in crate::fly) unsafe fn close_pin_group(hw: HWND, commit: bool) {
    if commit {
        commit_group_rename(hw);
    } else {
        cancel_group_rename(hw);
    }
    OPEN_PIN_GROUP.set(None);
    reset_start_wheel();
}

pub(in crate::fly) fn char_byte_idx(s: &str, ci: usize) -> usize {
    s.char_indices().nth(ci).map_or(s.len(), |(b, _)| b)
}

pub(super) unsafe fn group_rename_hit_char(hw: HWND, title_rc: RECT, buf: &str, x: i32) -> usize {
    let dc = GetDC(hw);
    if dc.is_null() {
        return buf.chars().count();
    }
    let f = group_title_font();
    let old = SelectObject(dc, f);
    let inner_l = title_rc.left + sc(10);
    let inner_r = title_rc.right - sc(10);
    let mut full_rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    if !buf.is_empty() {
        DrawTextW(dc, wide(buf).as_ptr(), -1, &mut full_rc, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
    }
    let tx = ((inner_l + inner_r - full_rc.right) / 2).max(inner_l);
    let rel = x - tx;
    let count = buf.chars().count();
    let mut best = count;
    let mut prev_w = 0;
    for i in 0..=count {
        let w = if i == 0 {
            0
        } else {
            let b = char_byte_idx(buf, i);
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            DrawTextW(dc, wide(&buf[..b]).as_ptr(), -1, &mut rc, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
            rc.right
        };
        if i > 0 && rel < (prev_w + w) / 2 {
            best = i - 1;
            break;
        }
        prev_w = w;
    }
    SelectObject(dc, old);
    DeleteObject(f);
    ReleaseDC(hw, dc);
    best
}

/// The caret shows now and blinks as Windows is set to.
pub(in crate::fly) unsafe fn reset_caret_timer(hw: HWND) {
    CARET_ON.set(true);
    if !hw.is_null() {
        match windows_sys::Win32::UI::WindowsAndMessaging::GetCaretBlinkTime() {
            0 | u32::MAX => { KillTimer(hw, CARET_TIMER_ID); } // blinking is off
            ms => { SetTimer(hw, CARET_TIMER_ID, ms, None); }
        }
    }
}

pub(super) unsafe fn stop_caret_timer(hw: HWND) {
    if is_open(Kind::Start) { return reset_caret_timer(hw); } // the search field has the caret again
    CARET_ON.set(true);
    if !hw.is_null() {
        KillTimer(hw, CARET_TIMER_ID);
    }
}

pub(in crate::fly) unsafe fn end_group_rename_drag() {
    let was_dragging = GROUP_RENAME.with_borrow_mut(|slot| {
        if let Some(r) = slot.as_mut() {
            let d = r.dragging;
            r.dragging = false;
            d
        } else {
            false
        }
    });
    if was_dragging {
        ReleaseCapture();
    }
}

