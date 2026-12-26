//! The quick settings' switches outside the glass style: Wi-Fi and Bluetooth wide side by side, the others small under
//! them, three a row, with the name below the button. Unscaled px; `tiles` puts the switches into these places.

const LEFT: i32 = 20; // the panel's margin
const WIDTH: i32 = 320; // between the margins
const GAP: i32 = 12;
const WIDE_H: i32 = 60;
const PER_ROW: usize = 3;
const SMALL_W: i32 = 98;
const SMALL_DX: i32 = (WIDTH - SMALL_W) / 2;
/// The small button itself; the rest of its place is the name.
pub(super) const PILL_H: i32 = 44;
/// Room for the name, a little wider than its button.
pub(super) const LABEL_GAP: i32 = 6;
pub(super) const LABEL_W: i32 = SMALL_W + 6;
const ROW_GAP: i32 = 14;

/// The height of a small place: the button and its name.
fn small_h(lines: i32) -> i32 {
    PILL_H + LABEL_GAP + 16 * lines
}
/// The part of a small button at its right end that opens its list or settings page.
pub(super) const ARROW_W: i32 = 28;
/// The part at its left end with the VPN's cross.
pub(super) const CROSS_W: i32 = 22;

/// The switches that take the wide places, whichever order the user put them in.
pub(super) fn is_wide(id: u8) -> bool {
    id < 2
}

fn small_top(wide: usize) -> i32 {
    LEFT + if wide > 0 { WIDE_H + ROW_GAP } else { 0 }
}

/// Left, top and size of place `p`, the first `wide` of them wide. One alone (a PC without Wi-Fi) takes the whole row.
pub(super) fn place(p: usize, wide: usize, lines: i32) -> ((i32, i32), (i32, i32)) {
    if p < wide {
        let w = (WIDTH - GAP * (wide as i32 - 1)) / wide as i32;
        return ((LEFT + (w + GAP) * p as i32, LEFT), (w, WIDE_H));
    }
    let n = p - wide;
    let (col, row) = ((n % PER_ROW) as i32, (n / PER_ROW) as i32);
    ((LEFT + SMALL_DX * col, small_top(wide) + (small_h(lines) + ROW_GAP) * row), (SMALL_W, small_h(lines)))
}

/// Where the switches end.
pub(super) fn bottom(count: usize, wide: usize, lines: i32) -> i32 {
    small_top(wide) + (small_h(lines) + ROW_GAP) * (count - wide).div_ceil(PER_ROW) as i32 - ROW_GAP
}

#[test]
fn places_fill_the_panel_and_never_overlap() {
    for (wide, lines) in [(0, 1), (1, 1), (2, 1), (2, 2)] {
        let all: Vec<_> = (0..wide + 10).map(|p| place(p, wide, lines)).collect();
        for (i, &((l, t), (w, h))) in all.iter().enumerate() {
            assert!(l >= LEFT && l + w <= LEFT + WIDTH && t + h <= bottom(all.len(), wide, lines), "place {i} of {wide} wide");
            assert!(all[..i].iter().all(|&((l2, t2), (w2, h2))| l >= l2 + w2 || l2 >= l + w || t >= t2 + h2 || t2 >= t + h), "place {i} of {wide} wide");
        }
    }
    assert_eq!(place(0, 1, 1).1.0, WIDTH);
    // the last row ends at the end; without small ones the wide do
    assert_eq!([(12, 2, 1), (6, 2, 2), (2, 2, 1)].map(|(n, wide, lines)| bottom(n, wide, lines)), [94 + 4 * 66 + 3 * 14, 94 + 2 * 82 + 14, 80]);
}
