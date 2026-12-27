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

/// What a small bar setting (a number in a file of its own) is while its file is missing: Start comes first, the menu's hints, the gear and
/// the power buttons are off (Start and the bar's menu have them); every other one starts at 0.
pub fn fresh_option(file: &str) -> u32 {
    if let Some(v) = windows_option(file) { return v; }
    match file {
        "topbar-start-first.txt" | "topbar-no-menu-hints.txt" | "topbar-no-gear.txt" | "topbar-no-power.txt" | "topbar-no-store.txt" => 1,
        "topbar-no-snip.txt" => 1, // the screenshot keys are Windows' own (Snipping Tool)
        _ => 0,
    }
}

/// The bar settings Windows has its own switch for (Settings > Personalization > Taskbar): that one is followed, whatever the
/// file of ours says. None: Windows has nothing like it.
pub fn windows_option(file: &str) -> Option<u32> {
    if file == "topbar-start-places.txt" { return Some(start_places() ^ PLACES_DEFAULT); }
    of_windows(file, read_windows)
}

/// Start's own switches, turned in Start: Windows' setting goes with them.
pub fn set_windows_option(file: &str, v: u32) {
    let start = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Start";
    match file {
        "topbar-start-grid.txt" => _ = crate::reg::set_dword(start, "AllAppsViewMode", if v != 0 { 1 } else { 2 }),
        "topbar-pins-folded.txt" => _ = crate::reg::set_dword(start, "ShowAllPinsList", u32::from(v == 0)),
        _ => {}
    }
}

/// The bits of `START_LINKS` that topbar-start-places.txt turns over.
pub const PLACES_DEFAULT: u32 = 0b100_0110;

/// Windows' "Folders" next to Start's power button, as bits of `START_LINKS`.
fn start_places() -> u32 {
    crate::reg::raw(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Start", Some("VisiblePlaces")).map_or(0, |(_, ids)| places_of(&ids))
}

/// `ids`: one GUID per place, 16 bytes each.
fn places_of(ids: &[u8]) -> u32 {
    const PLACES: [(u32, u32); 8] = [(0, 0xBC248A14), (1, 0x2FB367E3), (2, 0xCED5342D), (3, 0xA0073F38), (4, 0x20060BB0), (5, 0xC5A5B342), (6, 0x86087352), (13, 0x448175FE)];
    ids.as_chunks::<16>().0.iter().filter_map(|id| PLACES.iter().find(|p| id.starts_with(&p.1.to_be_bytes()))).fold(0, |all, p| all | 1 << p.0)
}

/// What `windows_option` and the bar's place go by: a different answer means that Windows' settings changed.
pub fn windows_choices() -> Vec<Option<u32>> { VALUES.iter().map(|v| read_windows(v)).chain([Some(start_places())]).collect() }

const VALUES: [&str; 20] = ["ShowSecondsInSystemClock", "SearchboxTaskbarMode", "ShowTaskViewButton", "TaskbarGlomLevel", "ShowNotificationIcon", "TaskbarFlashing", "TaskbarBadges",
    "ShowSystrayDateTimeValueName", "MMTaskbarMode", "MMTaskbarEnabled", "TaskbarAl", "AllAppsViewMode", "ShowAllPinsList", "ShowFrequentList",
    "ShowLockOption", "ShowSleepOption", "ShowHibernateOption", "SystemUsesLightTheme", "AppsUseLightTheme", "EnableTransparency"];

pub(super) fn read_windows(name: &str) -> Option<u32> {
    let (root, key) = match name {
        "SearchboxTaskbarMode" => ("HKCU", "Search"),
        "AllAppsViewMode" | "ShowAllPinsList" | "ShowFrequentList" => ("HKCU", "Start"),
        "ShowLockOption" | "ShowSleepOption" | "ShowHibernateOption" => ("HKLM", r"Explorer\FlyoutMenuSettings"), // Control Panel > Power Options
        "SystemUsesLightTheme" | "AppsUseLightTheme" | "EnableTransparency" => ("HKCU", r"Themes\Personalize"),
        _ => ("HKCU", r"Explorer\Advanced"),
    };
    crate::reg::get_dword(&format!(r"{root}\Software\Microsoft\Windows\CurrentVersion\{key}"), name)
}

/// Whether Windows shows its taskbar on every display; None: never chosen.
pub fn windows_all_displays() -> Option<bool> { read_windows("MMTaskbarEnabled").map(|v| v != 0) }

fn of_windows(file: &str, read: impl Fn(&str) -> Option<u32>) -> Option<u32> {
    let off = |name| u32::from(read(name) == Some(0));
    let search = read("SearchboxTaskbarMode").unwrap_or(1); // 0 hidden, 1 icon, 2 box, 3 icon and label
    let bars = read("MMTaskbarMode").unwrap_or(0); // the apps are on: 0 all taskbars, 1 the main one and the window's, 2 the window's
    Some(match file {
        "topbar-no-search.txt" => u32::from(search == 0),
        "topbar-search-pill.txt" => u32::from(search >= 2),
        "topbar-no-taskview.txt" => off("ShowTaskViewButton"),
        "topbar-never-combine.txt" => u32::from(read("TaskbarGlomLevel").unwrap_or(0) != 0), // "when the taskbar is full" has titles too
        "topbar-no-bell.txt" => off("ShowNotificationIcon"),
        "topbar-attention.txt" => off("TaskbarFlashing") * 2,
        "topbar-no-discord-count.txt" => off("TaskbarBadges"),
        "topbar-no-clock.txt" | "topbar-second-no-clock.txt" => off("ShowSystrayDateTimeValueName"),
        "topbar-start-grid.txt" => u32::from(read("AllAppsViewMode") == Some(1)), // 0 categories, 1 grid, 2 list
        "topbar-pins-folded.txt" => u32::from(read("ShowAllPinsList").unwrap_or(0) == 0),
        "topbar-start-recent.txt" => u32::from(read("ShowFrequentList") == Some(1)) * 2, // "most used apps": ours in a row
        // by the number of the power button: 0 lock, 1 sleep, 4 hibernate
        "topbar-hide-start-power.txt" => off("ShowLockOption") | off("ShowSleepOption") << 1 | u32::from(read("ShowHibernateOption").unwrap_or(0) == 0) << 4,
        "topbar-own-monitor.txt" => own_monitor(bars),
        "topbar-second-no-pins.txt" => u32::from(bars != 0), // Windows keeps its pins on the main bar then
        _ => return None,
    })
}

/// The same as topbar-own-monitor.txt has it: 0 every bar shows all windows, 1 each its monitor's, 2 the main one all.
fn own_monitor(windows: u32) -> u32 {
    match windows { 1 => 2, 2 => 1, _ => 0 }
}

#[test]
fn windows_own_switches_are_followed() {
    let with = |name: &'static str, v: u32| move |n: &str| (n == name).then_some(v);
    for (file, name, values) in [
        ("topbar-no-search.txt", "SearchboxTaskbarMode", [1, 0, 0]),
        ("topbar-search-pill.txt", "SearchboxTaskbarMode", [0, 0, 1]),
        ("topbar-no-taskview.txt", "ShowTaskViewButton", [1, 0, 0]),
        ("topbar-never-combine.txt", "TaskbarGlomLevel", [0, 1, 1]),
        ("topbar-attention.txt", "TaskbarFlashing", [2, 0, 0]),
    ] {
        assert_eq!([0, 1, 2].map(|v| of_windows(file, with(name, v)).unwrap()), values, "{file}");
    }
    assert_eq!(of_windows("topbar-no-bell.txt", |_| None), Some(0)); // never touched: as Windows shows it
    assert_eq!(of_windows("topbar-no-store.txt", |_| Some(0)), None);
    assert_eq!(of_windows("topbar-hide-start-power.txt", |_| None), Some(1 << 4)); // hibernation is off until asked for
    let settings = [0x86, 0x08, 0x73, 0x52, 0xAA, 0x51, 0x43, 0x42, 0x9F, 0x7B, 0x27, 0x76, 0x58, 0x46, 0x59, 0xD4];
    assert_eq!((places_of(&settings), places_of(&[]), places_of(&[7; 20])), (1 << 6, 0, 0));
}

#[test]
fn windows_choice_of_bars_for_the_apps() {
    assert_eq!([0, 1, 2, 7].map(own_monitor), [0, 2, 1, 0]);
}
