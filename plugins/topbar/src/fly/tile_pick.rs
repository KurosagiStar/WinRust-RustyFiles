//! Which small switches the quick settings show: the pencil brings the rest back dimmed, and a click then shows or hides
//! one. The choice is `%APPDATA%\WinRust\tiles-hidden.txt`, the ids of the hidden ones; an empty file hides none.
use super::*;

/// The order when nothing was moved, and what is hidden until the user picks: six in two rows (a VPN comes as a seventh
/// where there is one), then accessibility, live captions and projecting.
pub(super) const ORDER: [u8; TILES as usize] = [0, 1, 2, 11, 7, 4, 6, 10, 9, 3, 5, 8];
const HIDDEN: [u8; 3] = [3, 5, 8];

thread_local! {
    static PICKED: Cell<Option<u32>> = const { Cell::new(None) }; // a bit per hidden id, read on first use
    static EDIT: Cell<bool> = const { Cell::new(false) };
}

fn file() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"WinRust\tiles-hidden.txt")
}

/// The wide ones are never hidden, whatever the file says.
fn mask(ids: impl IntoIterator<Item = u8>) -> u32 {
    ids.into_iter().filter(|&id| id < TILES && !grid::is_wide(id)).fold(0, |m, id| m | 1 << id)
}

fn parse(s: Option<&str>) -> u32 {
    s.map_or_else(|| mask(HIDDEN), |s| mask(s.split_whitespace().filter_map(|w| w.parse().ok())))
}

fn picked() -> u32 {
    PICKED.get().unwrap_or_else(|| {
        let m = parse(std::fs::read_to_string(file()).ok().as_deref());
        PICKED.set(Some(m));
        m
    })
}

pub(super) fn is_hidden(id: u8) -> bool {
    picked() >> id & 1 != 0
}

pub(super) fn editing() -> bool {
    EDIT.get() && !crate::mac()
}

pub(super) fn set_editing(on: bool) {
    EDIT.set(on);
}

/// A click on a switch while editing. The wide ones stay as they are.
pub(super) fn toggle(id: u8) {
    if grid::is_wide(id) { return; }
    let m = picked() ^ 1 << id;
    PICKED.set(Some(m));
    let f = file();
    let _ = f.parent().map(std::fs::create_dir_all);
    let ids: Vec<String> = (0..TILES).filter(|id| m >> id & 1 != 0).map(|id| id.to_string()).collect();
    let _ = std::fs::write(f, ids.join(" "));
}

#[test]
fn the_choice_survives_junk_and_never_hides_the_wide_ones() {
    assert_eq!(parse(None), 1 << 3 | 1 << 5 | 1 << 8);
    assert_eq!(parse(Some("")), 0);
    assert_eq!(parse(Some("0 1 4 x 99 4")), 1 << 4);
    let mut all = ORDER;
    all.sort();
    assert_eq!(all, std::array::from_fn::<u8, { TILES as usize }, _>(|i| i as u8));
}
