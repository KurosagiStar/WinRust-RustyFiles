//! Bar settings: section row dispatch and policy lock banner.

use super::*;

pub(super) unsafe fn rows(s: usize) -> Vec<Row> {
    let mut v = match s {
        0 => rows_look::theme_rows(),
        1 => rows_look::saved_looks_rows(),
        2 => rows_bar::position_rows(),
        3 => rows_bar::buttons_rows(),
        4 => rows_extra::windows_rows(),
        5 => rows_extra::island_rows(),
        6 => shot_rows(),
        7 => rows_extra::language_rows(),
        9 => rows_extra::barmenu_rows(),
        10 => clock_format::rows(),
        about::SECTION => about::rows(),
        _ => rows_extra::reset_rows(),
    };
    if s == 8 { v.splice(..0, snapshot::rows()); }
    if bar_settings_locked() && s != 7 && s != about::SECTION {
        v.insert(0, Row::new(t!("Настройки панели заблокированы политикой (NoSetTaskbar)", "Bar settings are locked by policy (NoSetTaskbar)", ar: "إعدادات الشريط مقفلة بموجب السياسة (NoSetTaskbar)", ja: "ポリシー (NoSetTaskbar) によりバー設定はロックされています", pt: "Configurações da barra bloqueadas pela política (NoSetTaskbar)", zh: "任务栏设置已被策略 (NoSetTaskbar) 锁定", es: "La configuración de la barra está bloqueada por directiva (NoSetTaskbar)", tw: "工作列設定已由原則 (NoSetTaskbar) 鎖定", uk: "Налаштування панелі заблоковано політикою (NoSetTaskbar)", fr: "Réglages de la barre verrouillés par une stratégie (NoSetTaskbar)", de: "Leisteneinstellungen sind per Richtlinie gesperrt (NoSetTaskbar)", tr: "Çubuk ayarları ilkeyle kilitli (NoSetTaskbar)"), Kind::Note, |_| {}));
    }
    v
}

/// What the plain Start lists and the places at its foot.
pub(super) fn start_place_rows() -> Vec<Row> {
    let mask = crate::fly::start_places_mask();
    let redraw = || { crate::fly::preview_start_settings(); unsafe { relook(false) }; };
    let mut v = vec![
        toggle(t!("Список всех приложений в Пуске", "List of all apps in Start", ar: "قائمة كل التطبيقات في ابدأ", ja: "スタートにすべてのアプリの一覧", pt: "Lista de todos os apps no Iniciar", zh: "开始菜单中的所有应用列表", es: "Lista de todas las aplicaciones en Inicio", de: "Liste aller Apps im Start", fr: "Liste de toutes les applications dans Démarrer", tr: "Başlat'ta tüm uygulamalar listesi", tw: "「開始」功能表中的所有應用程式清單", uk: "Список усіх програм у Пуску"), crate::opt(Opt::NoStartAll) == 0, move || { flip(Opt::NoStartAll); redraw(); }),
        head(t!("Кнопки внизу Пуска (до 6)", "Buttons at the foot of Start (up to 6)", ar: "أزرار أسفل قائمة ابدأ (حتى 6)", ja: "スタート下部のボタン (最大 6)", pt: "Botões na base do Iniciar (até 6)", zh: "开始菜单底部按钮（最多 6 个）", es: "Botones de abajo en Inicio (hasta 6)", de: "Schaltflächen unten im Start (bis zu 6)", fr: "Boutons en bas de Démarrer (6 au plus)", tr: "Başlat'ın altındaki düğmeler (en çok 6)", tw: "「開始」功能表底部按鈕（最多 6 個）", uk: "Кнопки внизу Пуску (до 6)")),
    ];
    v.extend((0..i18n::style::START_LINKS.len()).map(|i| toggle(crate::fly::place_label(i), mask & (1 << i) != 0, move || {
        crate::fly::toggle_start_place(i);
        redraw();
    })));
    v
}

/// Start menu power/session button visibility switches (backed by the `Opt::HideStartPower` bitmask).
pub(super) fn start_power_rows() -> Vec<Row> {
    let mask = crate::opt(Opt::HideStartPower);
    let mut v = vec![head(t!(
        "Кнопки питания в меню Пуск",
        "Start menu power buttons",
        ja: "スタートメニューの電源ボタン",
        pt: "Botões de energia no menu Iniciar",
        zh: "开始菜单电源按钮",
        cs: "Tlačítka napájení v nabídce Start",
        es: "Botones de energía en el menú Inicio",
        de: "Ein/Aus-Schaltflächen im Startmenü",
        fr: "Boutons d’alimentation du menu Démarrer",
        tr: "Başlat menüsü güç düğmeleri",
        tw: "開始功能表電源按鈕",
        ko: "시작 메뉴 전원 단추",
        uk: "Кнопки живлення в меню Пуск"
    ))];
    for &id in crate::fly::base_power_order() {
        let (_, label) = crate::fly::power_face(id);
        v.push(toggle(label, crate::start_power_shown(mask, id), move || {
            let next = crate::toggle_power_bit(crate::opt(Opt::HideStartPower), id);
            crate::set_opt(Opt::HideStartPower, next);
            crate::fly::preview_start_settings();
            unsafe { relook(false) };
        }));
    }
    v
}
