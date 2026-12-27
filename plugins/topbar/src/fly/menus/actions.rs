use super::*;

pub(in crate::fly) unsafe fn app_menu(hw: HWND, i: usize, x: i32, y: i32) {
    if let Some(&ai) = filtered().get(i) {
        app_menu_of(hw, ai, x, y);
    }
}

/// Validates a path before allowing elevated `runas` from topbar: only paths that topbar itself discovered in the
/// Start menu catalog are eligible. A user-writable pin list (`topbar-start.txt`) is never trusted for elevation,
/// so a tampered pin cannot launch an arbitrary planted executable with the bar's high token.
pub(in crate::fly) fn safe_admin_target(path: &str) -> Option<(Vec<u16>, String)> {
    if lock_apps().iter().any(|a| a.path_str.eq_ignore_ascii_case(path)) {
        return Some((wide(path), path.to_string()));
    }
    None
}

/// The same menu for the app `ai` of APPS: a row of the list, or a tile of the favourites over it (macOS style).
pub(in crate::fly) unsafe fn app_menu_of(hw: HWND, ai: usize, x: i32, y: i32) {
    let Some(lnk) = lock_apps().get(ai).map(|a| a.path.clone()) else { return };
    let path = wstr(&lnk);
    if path.starts_with(GROUP) {
        return;
    }
    app::app_menu_path_inner(hw, &path, Some(ai), x, y);
}

/// Right-click menu for any Start app path (Pinned Start Apps or Pinned Group members).
pub(in crate::fly) unsafe fn app_menu_path(hw: HWND, path: &str, x: i32, y: i32) {
    if path.starts_with(GROUP) {
        return;
    }
    app::app_menu_path_inner(hw, path, None, x, y);
}

pub(in crate::fly) fn output_title() -> &'static str {
    t!("Вывод звука", "Audio output", ar: "إخراج الصوت", ja: "音声出力", pt: "Saída de áudio", zh: "音频输出", es: "Salida de audio", tw: "音訊輸出", uk: "Вивід звуку", fr: "Sortie audio", de: "Audioausgabe", tr: "Ses çıkışı")
}

pub(in crate::fly) fn output_failed() -> &'static str {
    t!("Не удалось сменить устройство вывода", "Could not switch audio output", ar: "تعذّر تبديل إخراج الصوت", ja: "音声出力を切り替えられませんでした", pt: "Não foi possível trocar a saída de áudio", zh: "切换音频输出失败，请检查设备连接", es: "No se pudo cambiar la salida de audio", tw: "無法切換音訊輸出裝置", uk: "Не вдалося змінити пристрій виведення", fr: "Impossible de changer la sortie audio", de: "Audioausgabe konnte nicht gewechselt werden", tr: "Ses çıkışı değiştirilemedi")
}

pub(in crate::fly) fn mixer_title() -> &'static str {
    t!("Микшер громкости", "Volume mixer", ar: "خالط مستوى الصوت", ja: "音量ミキサー", pt: "Mixer de volume", zh: "音量合成器", cs: "Směšovač hlasitosti", es: "Mezclador de volumen", de: "Lautstärkemixer", fr: "Mélangeur de volume", tr: "Ses düzeyi karıştırıcısı", tw: "音量混音器", ko: "볼륨 믹서", uk: "Мікшер гучності")
}

pub(in crate::fly) fn sound_settings() -> &'static str {
    t!("Параметры звука", "Sound settings", ar: "إعدادات الصوت", ja: "サウンド設定", pt: "Configurações de som", zh: "声音设置", cs: "Nastavení zvuku", es: "Configuración de sonido", de: "Soundeinstellungen", fr: "Paramètres audio", tr: "Ses ayarları", tw: "音效設定", ko: "소리 설정", uk: "Параметри звуку")
}

pub(in crate::fly) fn output_items(devices: &[winrust_common::audio::Dev]) -> Vec<MItem> {
    devices.iter().enumerate().map(|(i, dev)| {
        // Prefix duplicates so the number survives truncation on a narrow menu.
        let same = |d: &&winrust_common::audio::Dev| d.name == dev.name;
        let label = if devices.iter().filter(same).nth(1).is_some() {
            format!("{}. {}", devices[..i].iter().filter(same).count() + 1, dev.name)
        } else {
            dev.name.clone()
        };
        MItem::new(label).on(dev.default)
    }).collect()
}

/// The sound outputs to pick from. `back`: opened from the quick settings, which return once a device is picked.
pub(crate) unsafe fn output_menu(back: bool) {
    use winrust_common::audio;
    let devices = audio::devices(false);
    if devices.is_empty() {
        let msg = t!("Нет доступных устройств вывода", "No audio outputs available", ar: "لا توجد مخارج صوت متاحة", ja: "使用可能な出力デバイスがありません", pt: "Nenhuma saída disponível", zh: "没有可用的音频输出设备", es: "No hay salidas de audio disponibles", tw: "沒有可用的音訊輸出裝置", uk: "Немає доступних пристроїв виведення", fr: "Aucune sortie audio disponible", de: "Keine Audioausgabe verfügbar", tr: "Kullanılabilir ses çıkışı yok");
        MessageBoxW(FH.get(), wide(msg).as_ptr(), wide(output_title()).as_ptr(), MB_OK | MB_ICONINFORMATION);
        return;
    }
    let bar = if back { second_bar() } else { None };
    MENU_ADD.set((if devices.iter().any(|d| d.name.chars().count() > 26) { 80 } else { 0 }, 0));
    let head = (null_mut(), "\u{E767}", output_title().into(), String::new());
    let rows = output_items(&devices);
    // Keep the original IDs even if a headset disconnects while the menu is open.
    let pick = move |i: usize| {
        let Some(dev) = devices.get(i) else { return };
        let current = audio::default_device(false).and_then(|d| audio::dev_id(&d));
        if current.as_ref() != Some(&dev.id) && !audio::set_default(&dev.id) {
            let msg = output_failed();
            MessageBoxW(null_mut(), wide(msg).as_ptr(), wide(output_title()).as_ptr(), MB_OK | MB_ICONWARNING);
        }
        if back {
            toggle_on(Kind::Quick, bar);
        }
    };
    if back {
        return tile_menu(Some(head), rows, pick);
    }
    let mut pt: POINT = zeroed();
    GetCursorPos(&mut pt);
    menu(if vert() { pt.y } else { pt.x }, Some(head), rows, pick);
}

/// SndVol can leave an existing mixer minimized when launched again.
pub(in crate::fly) unsafe fn open_mixer() {
    let windows = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()));
    let mixer = windows.join(r"System32\SndVol.exe");
    let existing = BTNS.with_borrow(|buttons| buttons.iter().flat_map(|b| &b.wins).copied().find(|&w| {
        IsWindowVisible(w) != 0 && GetWindow(w, GW_OWNER).is_null() && exe_of(w).eq_ignore_ascii_case(&mixer.to_string_lossy())
    }));
    if let Some(w) = existing {
        bring(w);
        return;
    }
    match Command::new(mixer).creation_flags(NO_WINDOW).spawn() {
        Ok(child) => _ = crate::shared::spawn(move || unsafe { place_mixer(child) }),
        Err(_) => open(&wide("ms-settings:apps-volume")),
    }
}

/// SndVol opens at the screen's top left corner whatever position its command line names (#2737): its window is moved
/// to the pointer, which has just clicked the button. Waits for the window, so not on the bar's thread.
unsafe fn place_mixer(mut child: std::process::Child) {
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint};
    use windows_sys::Win32::UI::HiDpi::SetThreadDpiAwarenessContext;
    SetThreadDpiAwarenessContext(-4isize as _); // PER_MONITOR_AWARE_V2: real pixels on every monitor
    let mut pt: POINT = zeroed();
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    if GetCursorPos(&mut pt) == 0 || GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 { return; }
    for _ in 0..400 {
        if !matches!(child.try_wait(), Ok(None)) { return; } // it handed over to a mixer that was already open
        let mut w = null_mut();
        loop {
            w = FindWindowExW(null_mut(), w, null(), null());
            if w.is_null() { break; }
            if crate::pid_of(w) != child.id() || IsWindowVisible(w) == 0 { continue; }
            let mut r: RECT = zeroed();
            if GetWindowRect(w, &mut r) == 0 { return; }
            let (x, y) = mixer_origin(pt, r.right - r.left, r.bottom - r.top, mi.rcWork);
            SetWindowPos(w, null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// Over the pointer and centered on it, inside the work area: next to the bar on whichever side it is.
fn mixer_origin(pt: POINT, w: i32, h: i32, work: RECT) -> (i32, i32) {
    crate::hist::clamp_to_work(pt.x - w / 2, pt.y - h, w, h, work)
}

#[test]
fn the_mixer_opens_by_the_pointer_and_clear_of_the_bar() {
    let at = |x, y, work| mixer_origin(POINT { x, y }, 500, 350, work);
    let bottom = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
    assert_eq!(at(1000, 900, bottom), (750, 550));
    assert_eq!(at(1850, 1060, bottom), (1412, 682)); // the tray of a bar at the bottom
    assert_eq!(at(1850, 20, RECT { left: 0, top: 40, right: 1920, bottom: 1080 }), (1412, 48)); // a bar at the top
    assert_eq!(at(-50, 1060, RECT { left: -1920, top: 0, right: 0, bottom: 1040 }), (-508, 682)); // a monitor on the left
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpeakerAction { Mixer, Output, Settings }

fn speaker_items() -> [(SpeakerAction, &'static str); 3] {
    [
        (SpeakerAction::Mixer, mixer_title()),
        (SpeakerAction::Output, output_title()),
        (SpeakerAction::Settings, sound_settings()),
    ]
}

pub(crate) unsafe fn speaker_menu(cx: i32) {
    let entries = speaker_items();
    let rows = entries.iter().map(|&(_, label)| MItem::new(label)).collect();
    menu(cx, None, rows, move |i| match entries[i].0 {
        SpeakerAction::Mixer => open_mixer(),
        SpeakerAction::Output => output_menu(false),
        SpeakerAction::Settings => open(&wide("ms-settings:sound")),
    });
}

#[test]
fn speaker_menu_keeps_mixer_first_and_links_the_output_picker() {
    let rows = speaker_items();
    assert_eq!(rows.map(|(action, _)| action), [SpeakerAction::Mixer, SpeakerAction::Output, SpeakerAction::Settings]);
    assert_eq!(rows[1].1, output_title());
    assert!(rows.iter().all(|(_, label)| !label.is_empty()));
}
