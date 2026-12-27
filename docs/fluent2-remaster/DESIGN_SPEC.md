# WinRust + RustyFiles — Windows 11 Fluent 2 UI Remaster Spec

## 1. Fork Overview

- **Repository:** `KurosagiStar/WinRust-RustyFiles` (fork of `HuhDept/WinRust`, target: **Windows x64 only**).
- **Bundled file manager:** `KurosagiStar/rustyfiles_legacy` (replaces `rust-explorer` for folder browsing; `rust-explorer.exe --desktop` is kept for desktop icons).
- **Interactive concept (current):** [concept-v2.html](concept-v2.html), self-contained; its "Escenarios" window switches panels, network states, laptop/desktop, theme and accent. Where this text and v2 differ, v2 wins.
- **First concept (superseded):** [concept.html](concept.html); it needs a CDN to render.

## 2. How RustyFiles Legacy Is Integrated

| Area | File | Notes |
| --- | --- | --- |
| Payload manifest | `payload.txt` | Lists `rustyfiles.exe`, `directlook.exe`, `rustyfiles_dialog.dll` from `payload-ext/` |
| Download/stage script | `scripts/build-plugins.ps1` | Auto-downloads latest `rustyfiles-win-Portable.zip` from `KurosagiStar/rustyfiles_legacy` if `payload-ext/rustyfiles.exe` is missing |
| File manager lookup | `common/src/lib.rs` | `file_manager()` prefers `rust-explorer\rustyfiles.exe`, falls back to `rust-explorer\rust-explorer.exe` |
| Taskbar integration | `plugins/topbar/src/file_manager.rs`, `pins.rs`, `dropopen.rs`, `apps/process.rs` | Recognizes `rustyfiles.exe` as the file manager window, pin alias, folder drop target, and non-swept process |
| Installer | `src/install/explorer/mod.rs`, `src/install/tools/apps.rs` | Installs `rustyfiles.exe`, `directlook.exe`, `rustyfiles_dialog.dll` and points folder verbs (`Directory`, `Folder`, `Drive`) + Start Menu shortcut `"RustyFiles"` to `rustyfiles.exe` |
| Start Menu pins | `%APPDATA%\topbar-start.txt` | Plain-text pin list (`[Group]` + 2-space indented paths). RustyFiles Legacy reads/writes it directly from `crates/rf-win/src/winrust_pins.rs` |
| CI & Releases | `.github/workflows/build.yml` | Builds **Windows x64 only** and publishes `WinRust-RustyFiles-Setup.exe` on `v*` tags |

## 3. UI Remaster Target: Windows 11 24H2 Fluent 2

The current `topbar` Quick Settings flyout and Taskbar look dated (heavy blue outer borders, large circular icon backgrounds, Vista/Android-like chrome). Redesign them to match native Windows 11 Fluent 2:

### Taskbar (`plugins/topbar/src/paint/`, `status/group.rs`)
- **Surface:** dark Acrylic `#1C1C1C` @ ~84% opacity, `1px` top highlight `rgba(255,255,255,0.08)`.
- **Accent:** the theme's, Windows' own (`accent=windows` in `colors.txt`, follows changes live) or a custom colour.
- **Other monitors:** the same right end as the main bar (chevron, tray icons, language, system button, clock with bell); a panel opens over the bar that was clicked. Which apps each bar shows follows Windows' "Show my taskbar apps on" until it is set in the bar.
- **Default look:** with no style chosen (`style.txt` missing) everything is Windows 11 light or dark, as Windows is; the bar is 85% opaque with Windows' blur, its symbols 16 px. Start comes first; the gear and the power buttons are off (`common/src/style/fresh.rs`).
- **Height:** `48px` at 100% scale, never more than the native taskbar. The former "large" size (56px) is gone; a saved one reads as normal (`common/src/style/bar.rs`).
- **App buttons:** centered `40x40px` hitboxes, `4px` corner radius, hover wash `rgba(255,255,255,0.08)`.
- **Indicators:** `3px` tall: `16px` accent for the active window, `6px` for an open one, two dots for several windows, a wide progress bar while an app reports progress.
- **Start icon:** the four flat panes of Windows 11 in their own blue, not tinted by the accent.
- **Buttons beside Start:** chosen by the user (Search, Task View, Show desktop, Clipboard, Settings). Start, Search and Task View are drawn as Windows 11's own (`paint/logo.rs`). Done in `topbar`: `power/extra.rs`; the last three are off by default. Their order is fixed.
- **System button (done):** network, sound, battery and Bluetooth are one button that opens Quick Settings.
  - Icons only, no percentages; one tooltip lists network, volume, battery and every device's level.
  - Bluetooth shows its symbol while a device that reports its battery is connected. At 20% or less that device's own icon takes the place, with an amber level line under it.
  - The wheel changes the volume. A right click still opens the menu or list of the icon under the pointer.
- **Clock and bell:** time over date, then a bell with the unread count (crossed out in Do not disturb). One button; opens notifications and calendar.

### Quick Settings (`plugins/topbar/src/fly/`: `grid.rs`, `tiles.rs`, `tile_pick.rs`, `draw/pages/quick.rs`; the pages: `page.rs`, `sound.rs`, `draw/pages/{parts,wifi,bt,sound_page}.rs`)
Done, after seeing the concept on a real screen: calmer than concept-v2.html, and this text wins over it here.
- **Surface:** `360px` wide, `1px` border, light theme too. **No media player.** No inner lines, borders or strips: only soft fills.
- **Spacing:** `20px` margins, `12px` between columns, `14px` between rows, `6px` from a button to its label, `8px` corners.
- **Wi-Fi and Bluetooth:** two wide tiles (`60px` tall) with the connected network / device under the name and a chevron to their page. Accent only while something is connected; on without a connection is a light tint of it.
- **Other switches:** three per row, `44px` buttons, label underneath. Six by default: airplane mode, do not disturb, night light, energy saver, hotspot, light/dark. The pencil shows the rest and hides or brings back any (`%APPDATA%\WinRust\tiles-hidden.txt`); dragging reorders.
- **On:** white on the accent, deepened up to 20% until white reads (4.5:1); dark ink where the accent is too light for that.
- **Sliders:** brightness (laptops) and volume, `40px` rows straight on the panel; the mixer button at the end of the volume row.
- **Pages** (Wi-Fi, Bluetooth, sound) replace the content inside the same window, with an arrow back (Esc too). The window is never shorter than the switches and grows only for a longer list. The Oxid style keeps separate panels.
  - Wi-Fi: the current network on a light tint of the accent, with its standard and signal (speed under the pointer); the password field, Cancel and Connect open under the chosen network and the others step back.
  - Bluetooth: per-device icon, state and battery.
  - Sound: volume, the outputs with the current one tinted, a slider and mute per app. Apps there is no room for are not listed.
- **Footer:** battery, output device (opens the list), pencil, settings, on the same ground as the rest.

### Notifications and calendar
Done in `topbar`: `notif/local.rs`, `status/bell.rs`, `fly/notes.rs`, `fly/draw/pages/notes_page.rs`.
- **Bell:** part of the clock's button, with the number not looked at yet; crossed out in do not disturb. Not on the Oxid (it has its own), Windows 7 or second-screen bars. `topbar-no-bell.txt` hides it.
- `360px` wide. Notifications on top, then the month (it folds to its title), then reminders. The list takes the height it needs, as long as the rest fits on the screen, and scrolls.
- Grouped by app: icon and name, then a card with time, title and up to two lines of text; the time's arrow shows all of it. `+ N` unfolds the older ones.
- Screenshots taken by the bar are listed too, with the picture from the clipboard history (`hist/`) copied at that moment; so are the Snipping Tool's. Windows does not hand out the pictures of other toasts.
- The pop-up (`popups/toast.rs`): 360 px wide, 12 px from the corner by the clock, up to three cards, newest first. Each has the app with its icon, the title (two lines), the text (three lines), the Snipping Tool's picture and a ×. It stays 6 s and longer under the pointer; a click goes to the app, or opens the notifications when the app has no window; × only closes the card, the notification stays in the list. The bar's own screenshots keep their notice with buttons.

### Start (`plugins/topbar/src/fly/draw/pages/start.rs`)
Done in `topbar`; the Oxid and Windows 7 Starts keep their own layouts.
- **Button:** Windows 11's four panes in their own blue, whatever the accent (`paint/logo.rs`).
- Measured on Windows 11's own Start: `832 x 864`, 64 px darker strips behind the search field and the foot, tiles 32 px and headings and list icons 64 px from the edge; pinned (8 columns of 96 x 84 tiles as in Windows 11: 32 px icon 12 px down, two-line name from 48 px, groups open over the page), recent, all apps, in one scroll.
- **Foot** (`foot_rects`): user, up to six places from `START_LINKS` (`topbar-start-places.txt`), the mod store, one power button. Its menu, drawn in the panel, asks before restart, shut down and sign out; a right click has "Restart to…".
- **Customise:** no options window of our own. The bar follows Windows' settings within a second (`windows_option` in `common/src/style/fresh.rs`): light or dark, accent, transparency, Search, Task View, alignment, combining, bell, clock, monitors, and Start's folders, most used apps, list or grid, pins and power entries. The pencil opens Windows' Start page. Auto-hide is in the bar's right-click menu, as Windows cannot tell it while our bar covers its taskbar. The screenshot keys go to the Snipping Tool.
- `%APPDATA%\topbar-start.txt` keeps its format.
- "All" has a list or grid switch at its right; Pinned, past two rows, "Show less" / "Show more".
- Not done: putting the places in another order; recent apps are off until switched on, as before.

## 4. Repo Rules & Verification

- **ADR-0001 line ceiling:** keep modified/new `.rs` files ≤ 300 lines. Verify with:
  ```powershell
  python -X utf8 scripts/check-adr-lines.py
  ```
- **Build & test:**
  ```powershell
  cargo +1.100.0 test -p winrust-common
  powershell -ExecutionPolicy Bypass -File scripts\check.ps1
  powershell -ExecutionPolicy Bypass -File scripts\build-all.ps1
  ```
- **Release:** push a `v*` tag to `origin` (`KurosagiStar/WinRust-RustyFiles`) to build and publish `WinRust-RustyFiles-Setup.exe` (Windows x64).
