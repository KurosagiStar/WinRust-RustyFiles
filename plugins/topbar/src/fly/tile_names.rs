//! The names of the quick settings' switches, and whether the small ones fit under their buttons in one line.
use super::*;

pub(super) fn names() -> [&'static str; TILES as usize] {
    [
        "Wi‑Fi",
        t!("Bluetooth", "Bluetooth", ar: "Bluetooth", ja: "Bluetooth", pt: "Bluetooth", zh: "蓝牙", es: "Bluetooth", tw: "藍牙", uk: "Bluetooth"),
        t!("Авиарежим", "Airplane mode", ar: "وضع الطيران", ja: "機内モード", pt: "Modo avião", zh: "飞行模式", es: "Modo avión", de: "Flugzeugmodus", fr: "Mode avion", tr: "Uçak modu", tw: "飛航模式", uk: "Режим польоту"),
        t!("Спец. возможности", "Accessibility", ar: "إمكانية الوصول", ja: "アクセシビリティ", pt: "Acessibilidade", zh: "辅助功能", es: "Accesibilidad", de: "Barrierefreiheit", fr: "Accessibilité", tr: "Erişilebilirlik", tw: "協助工具", uk: "Спец. можливості"),
        t!("Экономия энергии", "Energy saver", ar: "موفّر الطاقة", ja: "省エネ", pt: "Economia de energia", zh: "节能模式", es: "Modo ahorro", de: "Energiesparmodus", fr: "Économiseur d’énergie", tr: "Enerji tasarrufu", tw: "省電模式", uk: "Енергозбереження"),
        t!("Субтитры", "Live captions", ar: "التسميات التوضيحية المباشرة", ja: "ライブ キャプション", pt: "Legendas ao vivo", zh: "实时字幕", es: "Subtítulos", de: "Live-Untertitel", fr: "Sous-titres en direct", tr: "Canlı altyazılar", tw: "即時字幕", uk: "Субтитри наживо"),
        t!("Точка доступа", "Mobile hotspot", ar: "نقطة اتصال محمولة", ja: "モバイル ホットスポット", pt: "Hotspot móvel", zh: "移动热点", es: "Zona Wi-Fi", de: "Mobiler Hotspot", fr: "Point d’accès mobile", tr: "Mobil erişim noktası", tw: "行動熱點", uk: "Мобільна точка доступу"),
        t!("Ночной свет", "Night light", ar: "الإضاءة الليلية", ja: "夜間モード", pt: "Luz noturna", zh: "去蓝光模式", cs: "Noční osvětlení", es: "Luz nocturna", de: "Nachtlicht", fr: "Éclairage nocturne", tr: "Gece ışığı", tw: "夜間光線", ko: "야간 모드", uk: "Нічне світло"),
        t!("Проецировать", "Project", ar: "العرض", ja: "表示", pt: "Projetar", zh: "投影", es: "Proyectar", de: "Projizieren", fr: "Projeter", tr: "Yansıt", tw: "投影", uk: "Проєктувати"),
        "VPN",
        t!("Режим Windows", "Windows mode", ar: "وضع Windows", zh: "深浅色模式", tw: "深淺色模式", ja: "Windows のモード", pt: "Modo do Windows", cs: "Režim Windows", es: "Modo de Windows", de: "Windows-Modus", fr: "Mode Windows", tr: "Windows modu", ko: "Windows 모드", uk: "Режим Windows"),
        t!("Не беспокоить", "Do not disturb", ar: "عدم الإزعاج", ja: "応答不可", pt: "Não incomodar", zh: "勿扰", cs: "Nerušit", es: "No molestar", de: "Nicht stören", fr: "Ne pas déranger", tr: "Rahatsız etmeyin", tw: "勿擾模式", ko: "방해 금지", uk: "Не турбувати"),
    ]
}

thread_local! { static LINES: Cell<(u64, i32)> = const { Cell::new((0, 1)) }; } // for which panel, how many

/// Lines under the small buttons, the same in every row so that the rows stay evenly apart: one, or two when a name in
/// this language needs them.
pub(super) fn lines() -> i32 {
    use std::hash::{Hash, Hasher};
    let small: Vec<u8> = visible_tiles().into_iter().filter(|&id| !grid::is_wide(id) && id != 10).collect(); // 10 shows its short state
    let (names, face) = (names(), ui_face());
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (&small, names, face, crate::SCALE.get().to_bits()).hash(&mut h);
    let key = h.finish();
    if LINES.get().0 == key { return LINES.get().1; }
    let n = unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let font = CreateFontW(-sc(12), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide(face).as_ptr());
        let old = SelectObject(dc, font);
        let long = small.iter().any(|&id| winrust_common::dwrite::measure_text(dc, names[id as usize], 0, DT_SINGLELINE | DT_NOPREFIX).0 > sc(grid::LABEL_W));
        SelectObject(dc, old);
        DeleteObject(font);
        DeleteDC(dc);
        if long { 2 } else { 1 }
    };
    LINES.set((key, n));
    n
}
