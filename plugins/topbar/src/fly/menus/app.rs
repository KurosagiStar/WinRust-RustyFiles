//! The right click menu of an app of Start: what the app itself offers (its jump list), then Start's own actions. A popup
//! menu of Windows, so Start stays open under it and the keyboard and screen readers know it; the icons are ours.

use super::*;
use windows_sys::Win32::Graphics::Gdi::{BITMAPINFO, BITMAPINFOHEADER, CreateDIBSection, DIB_RGB_COLORS, HBITMAP};
use windows_sys::Win32::UI::WindowsAndMessaging::{MENUINFO, MENUITEMINFOW, MF_SEPARATOR, MIIM_BITMAP, MIM_STYLE, MNS_CHECKORBMP, SetMenuInfo, SetMenuItemInfoW};

const JUMP: usize = 100; // ids of the jump list's rows start here

pub(crate) fn bar_pin_label(pinned: bool) -> &'static str {
    if pinned {
        t!("Открепить от панели", "Unpin from the bar", ar: "إلغاء التثبيت من الشريط", ja: "バーから固定を外す", pt: "Desafixar da barra", zh: "从任务栏取消固定", es: "Desanclar de la barra", de: "Von Leiste lösen", fr: "Désépingler de la barre", tr: "Çubuktan kaldır", tw: "從工作列取消釘選", uk: "Відкріпити від панелі")
    } else {
        t!("Закрепить на панели", "Pin to the bar", ar: "تثبيت على الشريط", ja: "バーに固定する", pt: "Fixar na barra", zh: "固定到任务栏", es: "Anclar a la barra", de: "An Leiste anheften", fr: "Épingler à la barre", tr: "Çubuğa sabitle", tw: "釘選到工作列", uk: "Закріпити на панелі")
    }
}

pub(crate) fn tasks_label() -> String { t!("Задачи", "Tasks", ar: "المهام", ja: "タスク", pt: "Tarefas", zh: "任务", es: "Tareas", de: "Aufgaben", fr: "Tâches", tr: "Görevler", tw: "工作", ko: "작업", uk: "Завдання").into() }

/// What a row shows at its left.
#[derive(Clone, Copy)]
enum Mark { Glyph(&'static str), Icon(HICON) }

/// A 32-bit picture for a menu row. It is taller than its icon: that is what gives the row the height of Windows 11's.
unsafe fn picture(mark: Mark) -> HBITMAP {
    let (w, h, px) = (sc(20), sc(28), sc(16));
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..zeroed() };
    let dc = CreateCompatibleDC(null_mut());
    let mut bits = null_mut();
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bmp.is_null() || bits.is_null() {
        DeleteDC(dc);
        return null_mut();
    }
    let was = SelectObject(dc, bmp as _);
    let data = std::slice::from_raw_parts_mut(bits as *mut u32, (w * h) as usize);
    data.fill(0);
    match mark {
        Mark::Icon(icon) => {
            DrawIconEx(dc, 0, (h - px) / 2, icon, px, px, 0, null_mut(), DI_NORMAL);
            GdiFlush();
            if data.iter().all(|p| p >> 24 == 0) { data.iter_mut().filter(|p| **p != 0).for_each(|p| *p |= 0xFF00_0000); } // an old icon without alpha
        }
        Mark::Glyph(glyph) => {
            // white on black with grey edges: the brightness is the alpha
            let font = CreateFontW(-px, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 4 /* ANTIALIASED_QUALITY */, 0, wide(winrust_common::style::icon_face()).as_ptr());
            let old = SelectObject(dc, font as _);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, 0xFF_FF_FF);
            let mut rc = RECT { left: 0, top: 0, right: px, bottom: h };
            DrawTextW(dc, wide(glyph).as_ptr(), -1, &mut rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
            GdiFlush();
            let ink = if i18n::style::style().light() { 0x20 } else { 0xFF };
            for p in data.iter_mut() {
                let a = *p & 0xFF;
                *p = (a << 24) | ((ink * a / 255) * 0x01_01_01);
            }
            SelectObject(dc, old);
            DeleteObject(font as _);
        }
    }
    SelectObject(dc, was);
    DeleteDC(dc);
    bmp
}

/// A popup menu and the pictures its rows borrow.
struct Popup { menu: HMENU, pictures: Vec<HBITMAP> }

impl Popup {
    unsafe fn add(&mut self, id: usize, label: &str, mark: Mark) {
        if AppendMenuW(self.menu, MF_STRING, id, wide(&label.replace('&', "&&")).as_ptr()) == 0 { return; }
        let bmp = picture(mark);
        if bmp.is_null() { return; }
        let item = MENUITEMINFOW { cbSize: size_of::<MENUITEMINFOW>() as u32, fMask: MIIM_BITMAP, hbmpItem: bmp, ..zeroed() };
        SetMenuItemInfoW(self.menu, id as u32, 0, &item);
        self.pictures.push(bmp);
    }
    unsafe fn line(&self) { AppendMenuW(self.menu, MF_SEPARATOR, 0, null()); }
}

impl Drop for Popup {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.menu);
            self.pictures.iter().for_each(|&b| _ = DeleteObject(b as _));
        }
    }
}

/// A long title of a jump list, cut so that the menu keeps its width.
fn short(title: &str) -> String {
    if title.chars().count() <= 40 { title.to_string() } else { title.chars().take(39).chain(['…']).collect() }
}

fn has_shortcut(path: &str) -> bool { path.to_lowercase().ends_with(".lnk") }

/// The program behind an entry of Start (lower case), "" for a Store app or a document.
unsafe fn program_of(path: &str) -> String {
    let lower = path.to_lowercase();
    if lower.ends_with(".lnk") { crate::lnk_target(&wide(path)) } else if lower.ends_with(".exe") { lower } else { String::new() }
}

/// Whether the bar can hold the app, and the index of its pin there.
unsafe fn on_bar(path: &str, exe: &str) -> (bool, Option<usize>) {
    if let Some(id) = path.strip_prefix(r"shell:AppsFolder\") {
        return (id.contains('!'), PINS.with_borrow(|p| p.iter().position(|p| p.aumid.eq_ignore_ascii_case(id))));
    }
    if exe.is_empty() { return (false, None); }
    let args = if has_shortcut(path) { crate::pins::lnk_args(&wide(path)) } else { String::new() };
    (true, PINS.with_borrow(|p| p.iter().position(|p| p.target == exe && p.args == args)))
}

/// Where the app stands among Start's tiles, when it can move to the front.
fn movable(path: &str) -> Option<usize> {
    lock_pins().items.iter().position(|i| matches!(i, crate::start_pins::StartItem::App(p) if same_start_app(p, path))).filter(|&i| i > 0)
}

pub(super) unsafe fn app_menu_path_inner(hw: HWND, path: &str, app_idx: Option<usize>, x: i32, y: i32) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    let mut m = Popup { menu, pictures: vec![] };
    SetMenuInfo(menu, &MENUINFO { cbSize: size_of::<MENUINFO>() as u32, fMask: MIM_STYLE, dwStyle: MNS_CHECKORBMP, ..zeroed() });
    let file = !path.starts_with("shell:");
    let exe = program_of(path);
    let admin = safe_admin_target(path).and_then(|(w, s)| admin::Launcher::for_app(w, &s));
    // the app's own jump list first, as Windows' Start has it
    let mut jumps: Vec<crate::jump::Item> = vec![];
    for g in if exe.is_empty() { vec![] } else { crate::jump::for_exe(&exe) } {
        if g.items.is_empty() { continue; }
        let caption = g.name.unwrap_or_else(tasks_label);
        AppendMenuW(menu, MF_GRAYED, 0, wide(&short(&caption).replace('&', "&&")).as_ptr());
        for it in g.items.into_iter().take(5) {
            m.add(JUMP + jumps.len(), &short(&it.title), Mark::Icon(it.icon.0 as HICON));
            jumps.push(it);
        }
        m.line();
    }
    m.add(1, t!("Открыть", "Open", ar: "فتح", ja: "開く", pt: "Abrir", zh: "打开", es: "Abrir", de: "Öffnen", fr: "Ouvrir", tr: "Aç", tw: "開啟", ko: "열기", uk: "Відкрити"), Mark::Glyph("\u{E8A7}"));
    if admin.is_some() { m.add(2, admin_label(), Mark::Glyph("\u{E7EF}")); }
    if file { m.add(3, t!("Расположение файла", "Open file location", ar: "فتح موقع الملف", ja: "ファイルの場所を開く", pt: "Abrir local do arquivo", zh: "打开文件所在位置", es: "Abrir ubicación del archivo", de: "Dateispeicherort öffnen", fr: "Ouvrir l’emplacement du fichier", tr: "Dosya konumunu aç", tw: "開啟檔案位置", uk: "Розташування файлу"), Mark::Glyph("\u{E838}")); }
    m.line();
    let pinned = start_pinned(path);
    if movable(path).is_some() {
        m.add(7, t!("Переместить в начало", "Move to front", ar: "نقل إلى المقدمة", ja: "先頭に移動", pt: "Mover para o início", zh: "移到最前面", es: "Mover al principio", de: "An den Anfang", fr: "Déplacer au début", tr: "Başa taşı", tw: "移到最前面", uk: "Перемістити на початок"), Mark::Glyph("\u{E74A}"));
    }
    m.add(4, if pinned { t!("Убрать из Пуска", "Remove from Start", ar: "الإزالة من ابدأ", ja: "スタートから削除", pt: "Remover do Iniciar", zh: "从开始菜单移除", es: "Quitar de Inicio", de: "Aus Start entfernen", fr: "Retirer de Démarrer", tr: "Başlat'tan kaldır", tw: "從開始功能表移除", uk: "Прибрати з «Пуску»") } else { t!("Добавить в Пуск", "Add to Start", ar: "الإضافة إلى ابدأ", ja: "スタートに追加", pt: "Adicionar ao Iniciar", zh: "添加到开始菜单", es: "Agregar a Inicio", de: "Zu Start hinzufügen", fr: "Ajouter à Démarrer", tr: "Başlat'a ekle", tw: "新增至開始功能表", ko: "시작 메뉴에 추가", uk: "Додати до Пуску") }, Mark::Glyph(if pinned { "\u{E77A}" } else { "\u{E718}" }));
    let (holdable, pin) = on_bar(path, &exe);
    if holdable { m.add(8, bar_pin_label(pin.is_some()), Mark::Glyph(if pin.is_some() { "\u{E77A}" } else { "\u{E718}" })); }
    if app_idx.is_some() && is_windows_recent(path) {
        m.add(6, t!("Убрать из недавних", "Remove from Recent", ar: "الإزالة من الأخيرة", ja: "最近使ったアプリから削除", pt: "Remover dos recentes", zh: "从最近使用中移除", es: "Quitar de recientes", de: "Aus „Zuletzt verwendet“ entfernen", fr: "Retirer des récentes", tr: "Son kullanılanlardan kaldır", tw: "從最近使用中移除", uk: "Прибрати з нещодавніх"), Mark::Glyph("\u{E711}"));
    }
    // a Store app is removed here; an installed program's own uninstaller is found in Settings, as from Windows' Start (a
    // loose exe has none)
    let store = uninstall::removable(path);
    let windows = std::env::var("SystemRoot").unwrap_or_default().to_lowercase();
    if store || !exe.is_empty() && has_shortcut(path) && !exe.starts_with(&windows) {
        m.line();
        m.add(5, uninstall::label(), Mark::Glyph("\u{E74D}"));
    }
    let mut pt = POINT { x, y };
    ClientToScreen(hw, &mut pt);
    i18n::style::menus();
    let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hw, null());
    drop(m);
    match cmd {
        1 => {
            // by path: the app list may have been reloaded while the menu was open, so the old index can be another app
            let at = app_idx.and_then(|_| lock_apps().iter().position(|a| a.path_str.eq_ignore_ascii_case(path)));
            if let Some(ai) = at {
                run_act(Act::Fav(ai), zeroed(), 0); // opens it and closes Start
            } else {
                launch_path(path);
                close();
            }
            return;
        }
        2 => {
            if let Some(admin) = admin { admin.launch(); }
            return;
        }
        3 => {
            winrust_common::reveal(path);
        }
        4 => {
            start_toggle(path);
            return; // stay open, the list just changed
        }
        6 => {
            forget_windows_recent(path);
            clamp_start_scroll(size(Kind::Start).0);
            return; // stay open, the row just went
        }
        5 => {
            close();
            if store { uninstall::ask(path); } else { open(&wide("ms-settings:appsfeatures")); }
            return;
        }
        7 => {
            let mut layout = lock_pins();
            // by path again: the pins may have changed while the menu was open
            if let Some(i) = layout.items.iter().position(|i| matches!(i, crate::start_pins::StartItem::App(p) if same_start_app(p, path))) {
                layout.reorder_top(i, 0);
                save_pins(&layout);
            }
            drop(layout);
            InvalidateRect(hw, null(), 0);
            return; // stay open, the tile just moved
        }
        8 => {
            match on_bar(path, &exe).1 {
                Some(i) => crate::unpin(i),
                None => match path.strip_prefix(r"shell:AppsFolder\") {
                    Some(id) => crate::pin_store_app(id),
                    None => crate::pin_exe(path, ""),
                },
            }
            crate::refresh_buttons(); // the buttons hold indices into PINS
            repaint_bar();
            return; // stay open: the bar shows what changed
        }
        id => {
            let Some(it) = (id as usize).checked_sub(JUMP).and_then(|i| jumps.get(i)) else { return };
            AllowSetForegroundWindow(u32::MAX); // ASFW_ANY: the window it opens may come to the front
            if it.args.trim().is_empty() {
                open(&wide(&it.target));
            } else {
                winrust_common::launch::executable_cmdline(std::path::Path::new(&it.target), &it.args);
            }
        }
    }
    close();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_picture_has_a_premultiplied_glyph_on_nothing() {
        unsafe {
            let bmp = picture(Mark::Glyph("\u{E718}"));
            assert!(!bmp.is_null());
            let mut b: windows_sys::Win32::Graphics::Gdi::BITMAP = zeroed();
            GetObjectW(bmp as _, size_of_val(&b) as i32, (&raw mut b).cast());
            let data = std::slice::from_raw_parts(b.bmBits as *const u32, (b.bmWidth * b.bmHeight) as usize);
            assert_eq!(data[0], 0);
            assert!(data.iter().any(|p| p >> 24 > 128));
            assert!(data.iter().all(|p| (p & 0xFF) <= p >> 24));
            DeleteObject(bmp as _);
        }
    }

    #[test]
    fn long_titles_are_cut_by_letters() {
        assert_eq!(short("Notas"), "Notas");
        assert_eq!(short(&"ñ".repeat(60)).chars().count(), 40);
    }
}
