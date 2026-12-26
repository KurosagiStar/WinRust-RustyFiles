//! What the bar's settings are until the user chooses: Windows 11's look and Windows' own choices.
use super::{Style, bar_style};

/// The bar's opacity in `s` until one is chosen: Windows 11's bar lets a little of the wallpaper through.
pub fn fresh_opacity(s: Style) -> u8 {
    if matches!(s, Style::Win11Light | Style::Win11Dark) { 85 } else { 100 }
}

/// The size of the bar's symbols until one is chosen: Windows' own 16 px; the Oxid dock is drawn for 60 %.
pub fn fresh_icon_size() -> u8 {
    if bar_style() == Style::Mac { 60 } else { 100 }
}

/// What a small bar setting (a number in a file of its own) is while its file is missing: Start comes first, the gear and
/// the power buttons are off (Start and the bar's menu have them), the monitors share the apps as Windows is set to; every
/// other one starts at 0.
pub fn fresh_option(file: &str) -> u32 {
    match file {
        "topbar-start-first.txt" | "topbar-no-gear.txt" | "topbar-no-power.txt" => 1,
        "topbar-own-monitor.txt" => own_monitor(windows_app_bars()),
        "topbar-second-no-pins.txt" => (windows_app_bars() != 0) as u32, // Windows keeps its pins on the main bar then
        "topbar-start-places.txt" => 6, // what differs from Downloads, Documents and Settings: only Settings stays
        "topbar-no-store.txt" => 1,
        _ => 0,
    }
}

/// Windows' "Show my taskbar apps on": 0 all taskbars, 1 the main one and where the window is open, 2 where it is open.
fn windows_app_bars() -> u32 {
    crate::reg::get_dword(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "MMTaskbarMode").unwrap_or(0)
}

/// The same as topbar-own-monitor.txt has it: 0 every bar shows all windows, 1 each its monitor's, 2 the main one all.
fn own_monitor(windows: u32) -> u32 {
    match windows { 1 => 2, 2 => 1, _ => 0 }
}

#[test]
fn windows_choice_of_bars_for_the_apps() {
    assert_eq!([0, 1, 2, 7].map(own_monitor), [0, 2, 1, 0]);
}
