# WinRust + RustyFiles — Windows 11 Fluent 2 UI Remaster Spec

## 1. Fork Overview

- **Repository:** `KurosagiStar/WinRust-RustyFiles` (fork of `HuhDept/WinRust`, target: **Windows x64 only**).
- **Bundled file manager:** `KurosagiStar/rustyfiles_legacy` (replaces `rust-explorer` for folder browsing; `rust-explorer.exe --desktop` is kept for desktop icons).
- **Interactive concept:** [concept.html](concept.html) (open in any browser to test toggles, slider, and tray interaction).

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

### Quick Settings Flyout (`plugins/topbar/src/fly/draw/pages/`, `layout.rs`, `tiles.rs`)
- **Surface:** `360px` wide, `12px` outer corner radius, dark Acrylic `#222222` @ ~82% opacity, `1px` border `rgba(255,255,255,0.08)`, soft drop shadow.
- **Media Card (top):** compact rounded card (`8px` radius, `rgba(255,255,255,0.04)` fill, `1px` `rgba(255,255,255,0.06)` border), album art thumbnail left, title/artist middle, minimal prev/play/next buttons right.
- **Quick Settings Grid (3 columns):**
  - Pill size: `~96×46px`, `6px` corner radius.
  - **Active pill:** solid soft Win11 accent `#60CDFF`, dark icon `#0B1020`, subtle split vertical divider (`rgba(0,0,0,0.20)`) + right chevron `>` for expandable items (`Wi-Fi`, `Bluetooth`, `Zona Wi-Fi`). **No circles around icons, no bright blue outer borders.**
  - **Inactive pill:** `rgba(255,255,255,0.06)` fill, `1px` `rgba(255,255,255,0.07)` border, clean white icon.
  - **Label:** short label centered **underneath** each pill (`12px`, `rgba(255,255,255,0.9)`).
- **Volume Slider:** speaker mute button left, `4px` thin track (`#60CDFF` active fill, `rgba(255,255,255,0.22)` inactive), `18px` circular thumb (`#60CDFF` dot with `#383838` ring), percentage readout + audio output `>` button right.
- **Footer:** `46px` darker strip (`rgba(0,0,0,0.25)`), `1px` top divider `rgba(255,255,255,0.06)`, active output summary left, Settings gear icon right.

### Taskbar (`plugins/topbar/src/paint/bar.rs`, `surface.rs`, `strip.rs`, `icons.rs`)
- **Surface:** `48px` tall, dark Acrylic `#1C1C1C` @ ~84% opacity, `1px` top highlight border `rgba(255,255,255,0.08)`.
- **App buttons:** centered `40×40px` hitboxes, `4px` corner radius, subtle hover wash `rgba(255,255,255,0.08)`.
- **Bottom indicator pills:** `3px` tall, rounded full — `16px` wide `#60CDFF` for active window, `6px` wide `rgba(255,255,255,0.52)` for open background window.
- **System tray:** clean hidden-icons chevron, grouped Wi-Fi + Volume pill (active wash when flyout is open), stacked two-line clock/date right.

### Start Menu (`plugins/topbar/src/fly/draw/`)
- Match the same `#222222` @ ~82% Acrylic surface, `12px` radius, `1px` subtle border, and clean hover states.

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
