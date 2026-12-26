//! The optional buttons beside Start: Show desktop, clipboard history and Windows Settings, all off by default.
use super::*;

pub(crate) const DESK_B: i32 = -43;
pub(crate) const CLIP_B: i32 = -44;
pub(crate) const CONF_B: i32 = -45;

/// In the order they stand on the bar: the button, its switch and its glyph.
pub(crate) const EXTRA: [(i32, Opt, &str); 3] = [
    (DESK_B, Opt::DesktopBtn, "\u{E737}"),
    (CLIP_B, Opt::ClipboardBtn, "\u{E77F}"),
    (CONF_B, Opt::SettingsBtn, "\u{E713}"),
];

pub(crate) fn extra_glyph(key: i32) -> Option<&'static str> {
    EXTRA.iter().find(|e| e.0 == key).map(|e| e.2)
}

/// The ones switched on.
pub(super) fn extra_keys() -> impl Iterator<Item = i32> {
    EXTRA.iter().filter(|e| opt(e.1) != 0).map(|e| e.0)
}

pub(crate) fn extra_name(key: i32) -> String {
    match key {
        DESK_B => t!("Показать рабочий стол", "Show desktop", ar: "إظهار سطح المكتب", ja: "デスクトップを表示", pt: "Mostrar a área de trabalho", zh: "显示桌面", es: "Mostrar escritorio", de: "Desktop anzeigen", fr: "Afficher le bureau", tr: "Masaüstünü göster", tw: "顯示桌面", uk: "Показати робочий стіл").into(),
        CLIP_B => t!("Журнал буфера обмена", "Clipboard history", ar: "محفوظات الحافظة", ja: "クリップボードの履歴", pt: "Histórico da área de transferência", zh: "剪贴板历史记录", es: "Historial del portapapeles", de: "Zwischenablageverlauf", fr: "Historique du presse-papiers", tr: "Pano geçmişi", tw: "剪貼簿歷程記錄", uk: "Журнал буфера обміну").into(),
        _ => t!("Параметры Windows", "Windows Settings", ar: "إعدادات Windows", ja: "Windows の設定", pt: "Configurações do Windows", zh: "Windows 设置", es: "Configuración de Windows", de: "Windows-Einstellungen", fr: "Paramètres Windows", tr: "Windows Ayarları", tw: "Windows 設定", uk: "Параметри Windows").into(),
    }
}

/// A left click on one of them.
pub(crate) unsafe fn extra_click(key: i32) {
    match key {
        DESK_B => winrust_common::desktop::toggle(),
        CLIP_B => {
            let bar = BAR.load(Relaxed) as HWND;
            PostMessageW(bar, WIN_V, 0, 0); // the same panel as Win+V
        }
        _ => { open(&wide("ms-settings:")); }
    }
}
