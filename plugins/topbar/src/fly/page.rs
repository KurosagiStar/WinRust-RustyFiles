//! topbar flyouts: the pages of the quick settings (Wi-Fi, Bluetooth, sound). They replace the switches in the same window,
//! with an arrow back. On the glass style, and by a right click on the bar, each is still a panel of its own.

use super::*;

thread_local! {
    static INSIDE: Cell<bool> = const { Cell::new(false) }; // the open page came from the quick settings
    static SINCE: Cell<u64> = const { Cell::new(0) }; // when it was opened
}

/// The place of the password under its network: the field, and two buttons.
pub(super) const PASS_H: i32 = 92;

/// A panel is being opened in a window of its own.
pub(super) fn opened() {
    INSIDE.set(false);
    SINCE.set(unsafe { now_ms() });
}

pub(super) fn inside() -> bool {
    INSIDE.get()
}

/// For the pictures of the tests: the page as if opened from the quick settings a while ago.
#[cfg(test)]
pub(super) fn pretend(inside: bool) {
    INSIDE.set(inside);
    SINCE.set(0);
}

/// How long the page has been shown, in ms: its rows appear one after another.
pub(super) fn age() -> u64 {
    unsafe { now_ms() }.saturating_sub(SINCE.get())
}

/// The panel whose button on the bar `k` belongs to.
pub(super) fn root(k: Kind) -> Kind {
    if inside() && matches!(k, Kind::Wifi | Kind::Bt | Kind::Sound) { Kind::Quick } else { k }
}

/// The height of a page that needs `need`: in the window of the quick settings never less than theirs, so that a short
/// list does not make the window jump.
pub(super) fn tall(need: i32) -> i32 {
    if inside() { need.max(size(Kind::Quick).1) } else { need }
}

/// Opens the page `k` from the quick settings.
pub(super) unsafe fn show(k: Kind) {
    if crate::mac() {
        return toggle_on(k, second_bar());
    }
    match k {
        // what the switches already know is shown at once; the first answer brings the rest
        Kind::Bt => {
            BT_READY.set(BT_ON.get().is_some());
            BT_BUSY.set(None);
            if let Ok(mut n) = BT_NOTE.lock() { *n = None; }
        }
        Kind::Sound => {
            read_volume();
            sound::forget();
        }
        _ => {}
    }
    turn(k, true);
}

pub(super) unsafe fn back() {
    read_volume();
    turn(Kind::Quick, false);
}

unsafe fn turn(k: Kind, inside: bool) {
    let hw = FH.get();
    opened();
    INSIDE.set(inside);
    tile_pick::set_editing(false);
    PASS.set(None);
    CTX.set(None);
    OVER.set(None);
    NOTE.set(String::new());
    FLY.set(Some(k));
    begin_state_reads(hw, k);
    resize_state_panel(hw, k);
    InvalidateRect(hw, null(), 0);
}

/// Gives the window the height its page needs now (the password field came or went).
pub(super) unsafe fn fit(hw: HWND) {
    if let Some(k @ (Kind::Wifi | Kind::Bt | Kind::Sound)) = FLY.get() {
        resize_state_panel(hw, k);
    }
}

pub(super) fn switch_rect(w: i32) -> RECT { r(w - 60, 18, w - 20, 40) }
pub(super) fn scan_rect(w: i32) -> RECT { r(w - 100, 13, w - 68, 45) }
pub(super) fn back_rect() -> RECT { r(12, 13, 44, 45) }

/// What can be clicked in the head of a page.
pub(super) fn head(w: i32, switch: Option<Act>, scan: Option<Act>) -> Vec<(RECT, Act)> {
    let back = inside().then(|| (back_rect(), Act::Back));
    back.into_iter().chain(scan.map(|a| (scan_rect(w), a))).chain(switch.map(|a| (switch_rect(w), a))).collect()
}

/// The field under a network's row that ends at `b`, and its buttons: 0 Cancel, 1 Connect.
pub(super) fn pass_field(w: i32, b: i32) -> RECT { r(28, b + 2, w - 28, b + 38) }
pub(super) fn pass_button(w: i32, b: i32, i: i32) -> RECT {
    let half = (w - 56 - 8) / 2;
    r(28 + i * (half + 8), b + 46, 28 + i * (half + 8) + half, b + 78)
}

#[test]
fn a_page_belongs_to_the_quick_settings_only_when_opened_from_them() {
    assert!(root(Kind::Wifi) == Kind::Wifi && head(360, None, None).is_empty());
    INSIDE.set(true);
    assert!(root(Kind::Sound) == Kind::Quick && root(Kind::Cal) == Kind::Cal);
    assert!(head(360, Some(Act::BtSwitch), None).iter().map(|h| h.1).collect::<Vec<_>>() == [Act::Back, Act::BtSwitch]);
    assert!(tall(0) == size(Kind::Quick).1 && tall(5000) == 5000);
    INSIDE.set(false);
}
