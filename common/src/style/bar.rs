//! Taskbar placement, sizing, opacity, auto-hide, and Alt+Tab monitor preferences.
use super::fresh::{fresh_icon_size, fresh_opacity};
use super::{CachedU8, Flag, Style, bar_style, windows_looks};
use std::io;

pub const OPACITIES: [u8; 6] = [100, 85, 70, 55, 40, 0];
pub const ICON_SIZES: [u8; 6] = [50, 60, 70, 80, 90, 100];
pub const SIDES: [Side; 4] = [Side::Bottom, Side::Top, Side::Left, Side::Right];
pub const AUTOHIDES: [AutoHide; 3] = [AutoHide::Off, AutoHide::Smart, AutoHide::Always];

/// is in its way, or always (#458). autohide.txt holds 0, 2 or 1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AutoHide {
    Off,
    Always,
    Smart,
}

static HIDE: CachedU8 = CachedU8::new("autohide.txt", 0);

/// Until one is chosen: 1 when Windows' taskbar hid itself before the bar replaced it. Its mode is read from the bar's note
/// of it, as Windows itself reports a hiding taskbar for as long as ours covers it.
fn windows_hides() -> u8 {
    let note = std::env::var_os("APPDATA").map(|p| std::path::PathBuf::from(p).join("topbar-taskbar-state.txt"));
    note.and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| s.trim().parse::<u8>().ok()).unwrap_or(0) & 1
}

/// Re-read once a second.
pub fn autohide_mode() -> AutoHide {
    match HIDE.get(|s| s.and_then(|s| s.trim().parse().ok()).unwrap_or_else(windows_hides)) {
        1 => AutoHide::Always,
        2 => AutoHide::Smart,
        _ => AutoHide::Off,
    }
}

/// The bar may hide, so it reserves no strip of the screen.
pub fn autohide() -> bool {
    autohide_mode() != AutoHide::Off
}

pub fn try_set_autohide_mode(m: AutoHide) -> io::Result<()> {
    HIDE.set(m as u8, &(m as u8).to_string())
}

pub fn set_autohide_mode(m: AutoHide) {
    let _ = try_set_autohide_mode(m);
}

static FLOATING: Flag = Flag::new("floating.txt");

/// Whether non-Dock bars use the floating appearance. Re-read once a second.
pub fn floating() -> bool {
    FLOATING.get(|| false)
}

pub fn set_floating(on: bool) {
    let _ = FLOATING.set(on);
}

static ALIGN_LEFT: Flag = Flag::new("align-left.txt");

/// Start and the pinned apps sit at the bar's left end, like Windows 10. The file says 1 or 0; without it the bar looks like the
/// Windows it runs on: left on 10, centered on 11. Re-read once a second.
pub fn align_left() -> bool {
    if bar_style().is_win7() {
        return true; // the Windows 7 style always runs from the left corner
    }
    if let Some(v) = super::fresh::read_windows("TaskbarAl").filter(|_| crate::win11()) {
        return v == 0; // Windows' own "Taskbar alignment"
    }
    ALIGN_LEFT.get(|| !crate::win11())
}

pub fn try_set_align_left(on: bool) -> io::Result<()> {
    ALIGN_LEFT.set(on)
}

pub fn set_align_left(on: bool) {
    let _ = try_set_align_left(on);
}

static TRAY_ALL: Flag = Flag::new("tray-all.txt");

/// Every tray icon sits on the bar, none behind the arrow. Without a choice of ours: Windows 10's "Always show all icons"
/// (Windows 11 dropped that switch; its per-icon choices seed the bar instead, see topbar's tray.rs).
pub fn tray_all() -> bool {
    TRAY_ALL.get(|| !crate::win11() && crate::reg::get_dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer", "EnableAutoTray") == Some(0))
}

pub fn set_tray_all(on: bool) {
    let _ = TRAY_ALL.set(on);
}

static START_LEFT: Flag = Flag::new("start-left.txt");

/// Start (Windows) button sits at the bar's far left end next to the gear, even when app buttons stay centered. Re-read once a second.
pub fn start_left() -> bool {
    if bar_style().is_win7() {
        return true; // in the Windows 7 style Start sits in the left corner, as on Windows 7
    }
    START_LEFT.get(|| false)
}

pub fn try_set_start_left(on: bool) -> io::Result<()> {
    START_LEFT.set(on)
}

pub fn set_start_left(on: bool) {
    let _ = try_set_start_left(on);
}

/// Which screen edge the topbar sits on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Bottom,
    Top,
    Left,
    Right,
}

impl Side {
    pub fn parse(s: &str) -> Side {
        match s.trim().to_ascii_lowercase().as_str() {
            "top" => Side::Top,
            "left" => Side::Left,
            "right" => Side::Right,
            _ => Side::Bottom,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Side::Bottom => "bottom",
            Side::Top => "top",
            Side::Left => "left",
            Side::Right => "right",
        }
    }
}

static SIDE: CachedU8 = CachedU8::new("side.txt", 0);

/// The code of a chosen edge. 0 = none chosen: the bottom, except in the tiling style (see `tiling_top`).
fn side_code(s: Side) -> u8 {
    match s {
        Side::Left => 1,
        Side::Right => 2,
        Side::Top => 3,
        Side::Bottom => 4,
    }
}

fn saved_side(text: Option<&str>) -> u8 {
    text.map(|s| (Side::parse(s), s.trim())).filter(|(side, s)| side.name().eq_ignore_ascii_case(s)).map_or(0, |(side, _)| side_code(side))
}

/// The bar's edge (bottom unless %ProgramData%\WinRust\side.txt names another edge). Re-read once a second.
pub fn side() -> Side {
    match SIDE.get(|s| saved_side(s.as_deref())) {
        1 => Side::Left,
        2 => Side::Right,
        3 => Side::Top,
        _ => Side::Bottom,
    }
}

pub fn try_set_side(s: Side) -> io::Result<()> {
    SIDE.set(side_code(s), s.name())
}

pub fn set_side(s: Side) {
    let _ = try_set_side(s);
}

/// Back to no chosen edge. The file is emptied, not deleted: users may only write it.
pub fn reset_side() {
    let _ = SIDE.set(0, "");
}

/// The tiling style's strip sits at the top until an edge is chosen; a chosen bottom counts too (#1745).
pub fn tiling_top() -> bool {
    tiling_top_of(bar_style(), SIDE.get(|s| saved_side(s.as_deref())))
}

fn tiling_top_of(style: Style, side: u8) -> bool {
    style == Style::Tiling && side == 0
}

const UNSET: u8 = u8::MAX; // nothing chosen: the style's own

static OPACITY: CachedU8 = CachedU8::new("bar-opacity.txt", UNSET);

/// How opaque the topbar's background is, percent (0..=100; 0 = only the icons and texts show). Re-read once a second.
pub fn bar_opacity() -> u8 {
    if super::native() {
        return if super::fresh::read_windows("EnableTransparency") == Some(0) { 100 } else { fresh_opacity(bar_style()) };
    }
    if let Some(look) = windows_looks::active() { return look.opacity; }
    match OPACITY.get(|s| s.and_then(|s| s.trim().parse::<u8>().ok()).map_or(UNSET, |v| v.min(100))) {
        UNSET => fresh_opacity(bar_style()),
        v => v,
    }
}

pub fn try_set_bar_opacity(v: u8) -> io::Result<()> {
    let v = v.min(100);
    OPACITY.set(v, &v.to_string())?;
    windows_looks::clear(); // a manual change ends "Follow Windows"
    Ok(())
}

pub fn set_bar_opacity(v: u8) {
    let _ = try_set_bar_opacity(v);
}


static SIZE: CachedU8 = CachedU8::new("bar-size.txt", 1);

/// A saved size as the bar uses it. The bar is never taller than Windows' own taskbar (48 px at 100%), so the former
/// "large" (2, 56 px) is normal; its number stays reserved, for old settings and bar backups.
pub(super) fn valid_bar_size(v: u8) -> Option<u8> {
    match v {
        2 => Some(1),
        0 | 1 | 3 => Some(v),
        _ => None,
    }
}

/// Height class of the topbar: 0 small, 1 normal (default), 3 very small (added last, so a saved size keeps its
/// meaning). Re-read once a second.
pub fn bar_size() -> u8 {
    SIZE.get(|s| s.and_then(|s| s.trim().parse::<u8>().ok()).and_then(valid_bar_size).unwrap_or(1))
}

/// The bar sizes in the order the settings list them, smallest first.
pub const BAR_SIZES: [u8; 3] = [3, 0, 1];

pub fn try_set_bar_size(v: u8) -> io::Result<()> {
    let v = valid_bar_size(v).unwrap_or(1);
    SIZE.set(v, &v.to_string())
}

pub fn set_bar_size(v: u8) {
    let _ = try_set_bar_size(v);
}

static ICON_SIZE: CachedU8 = CachedU8::new("icon-size.txt", UNSET);

pub(super) fn valid_icon_size(v: u8) -> Option<u8> {
    (50..=100).contains(&v).then_some(v).filter(|v| v % 10 == 0)
}

/// Icon size as a percentage of the original. Re-read once a second.
pub fn icon_size() -> u8 {
    match ICON_SIZE.get(|s| s.and_then(|s| s.trim().parse::<u8>().ok()).and_then(valid_icon_size).unwrap_or(UNSET)) {
        UNSET => fresh_icon_size(),
        v => v,
    }
}

pub fn try_set_icon_size(v: u8) -> io::Result<()> {
    let v = valid_icon_size(v).unwrap_or_else(fresh_icon_size);
    ICON_SIZE.set(v, &v.to_string())
}

pub fn set_icon_size(v: u8) {
    let _ = try_set_icon_size(v);
}

static ALTTAB_MON: Flag = Flag::new("alttab-monitor.txt");

/// Alt+Tab lists only the windows of the monitor the active window is on (off unless the file says 1). Re-read once a second.
pub fn alttab_per_monitor() -> bool {
    ALTTAB_MON.get(|| false)
}

pub fn set_alttab_per_monitor(on: bool) {
    let _ = ALTTAB_MON.set(on);
}


pub(super) fn invalidate_all() {
    for f in [&FLOATING, &ALIGN_LEFT, &TRAY_ALL, &START_LEFT, &ALTTAB_MON] {
        f.invalidate();
    }
    for c in [&HIDE, &SIDE, &SIZE, &ICON_SIZE, &OPACITY] {
        c.invalidate();
    }
}

pub(super) fn invalidate_opacity() {
    OPACITY.invalidate();
}

pub(super) fn clear_tray_all() {
    TRAY_ALL.clear();
}

#[cfg(test)]
mod side_tests {
    use super::*;

    #[test]
    fn tiling_is_at_the_top_until_an_edge_is_chosen() {
        for unset in [None, Some(""), Some("unknown")] {
            assert!(tiling_top_of(Style::Tiling, saved_side(unset)), "{unset:?}");
            assert!(!tiling_top_of(Style::Normal, saved_side(unset)), "{unset:?}");
        }
        for side in SIDES {
            assert_eq!(saved_side(Some(side.name())), side_code(side));
            assert!(!tiling_top_of(Style::Tiling, saved_side(Some(side.name()))), "{side:?}");
        }
        assert_eq!(saved_side(Some(" Bottom\r\n")), side_code(Side::Bottom));
    }
}
