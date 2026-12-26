#![allow(unsafe_op_in_unsafe_fn)]

use super::*;
use super::parts::*;

#[allow(clippy::too_many_arguments)]
pub(in crate::fly::draw) unsafe fn paint_bt(dc: HDC, k: Kind, w: i32, f_txt: HFONT, f_small: HFONT, f_glyph: HFONT, f_title: HFONT, f_semi: HFONT, f_gs: HFONT) {
    let f = Fonts { txt: f_txt, small: f_small, glyph: f_glyph, title: f_title, semi: f_semi, gs: f_gs };
    let (bg, (rest, soft)) = (pal().bg, grounds());
    let hot = |a: Act| OVER.get() == Some(a);
    let on = BT_ON.get() == Some(true);
    let ready = BT_READY.get();
    let note = NOTE.with_borrow(|n| n.clone());
    let sub = if !note.is_empty() {
        Some((note, pal().dim))
    } else if !ready {
        None
    } else if !on {
        Some((t!("Выключен", "Turned off", ar: "متوقف", ja: "オフ", pt: "Desligado", zh: "已关闭", es: "Apagado", de: "Ausgeschaltet", fr: "Désactivé", tr: "Kapatıldı", tw: "已關閉", uk: "Вимкнено").into(), pal().dim))
    } else {
        None
    };
    let since = now_ms().saturating_sub(BT_SCAN_SPIN.get());
    head(dc, w, &f, "Bluetooth", sub.as_ref().map(|(s, c)| (s.as_str(), *c)), on.then_some((Act::BtScan, since, 1500)), Some((1_500_001, on)));

    let rs = rects(k);
    let at = |a: Act| rs.iter().find(|(_, x)| *x == a).map(|x| x.0);
    let (_, label, _) = bt_rows();
    let busy_state = BT_BUSY.with_borrow(|b| b.clone());
    let now = now_ms();
    let known = crate::devbat::list(); // the kind of device and its battery, where Windows tells them
    BT_DEVS.with_borrow(|devs| {
        if devs.is_empty() {
            SelectObject(dc, f_txt);
            let msg = if !ready {
                t!("Поиск устройств…", "Looking for devices…", ar: "جارٍ البحث عن الأجهزة…", ja: "デバイスを検索中…", pt: "Procurando dispositivos…", zh: "正在查找设备…", es: "Buscando dispositivos…", de: "Suche nach Geräten…", fr: "Recherche d’appareils…", tr: "Cihazlar aranıyor…", tw: "正在尋找裝置…", uk: "Пошук пристроїв…")
            } else if on {
                t!("Нет сопряжённых устройств", "No paired devices", ar: "لا توجد أجهزة مقترنة", ja: "ペアリング済みデバイスはありません", pt: "Nenhum dispositivo pareado", zh: "没有已配对的设备", es: "No hay dispositivos emparejados", de: "Keine gekoppelten Geräte", fr: "Aucun appareil associé", tr: "Eşleştirilmiş cihaz yok", tw: "沒有已配對的裝置", uk: "Немає з'єднаних пристроїв")
            } else {
                t!("Включите Bluetooth, чтобы увидеть устройства", "Turn Bluetooth on to see devices", ar: "شغّل Bluetooth لرؤية الأجهزة", ja: "デバイスを表示するには Bluetooth をオンにしてください", pt: "Ative o Bluetooth para ver os dispositivos", zh: "开启 Bluetooth 以查看设备", es: "Activa el Bluetooth para ver los dispositivos", de: "Bluetooth einschalten, um Geräte zu sehen", fr: "Activez le Bluetooth pour voir les appareils", tr: "Cihazları görmek için Bluetooth'u aç", tw: "開啟藍牙以檢視裝置", uk: "Увімкніть Bluetooth, щоб побачити пристрої")
            };
            text(dc, msg, r(20, 70, w - 20, 110), pal().dim, DT_LEFT);
        }
        if let Some(ly) = label {
            caption(dc, &f, t!("Сопряжённые устройства", "Paired devices", ar: "الأجهزة المقترنة", ja: "ペアリング済みデバイス", pt: "Dispositivos pareados", zh: "已配对设备", es: "Dispositivos emparejados", de: "Gekoppelte Geräte", fr: "Appareils associés", tr: "Eşleştirilmiş cihazlar", tw: "已配對裝置", uk: "Сполучені пристрої"), w, ly);
        }
        for (i, d) in devs.iter().enumerate() {
            let Some(rc) = at(Act::BtDev(i)) else { continue };
            let t = appear(i);
            let battery = known.iter().find(|b| b.bt && b.name == d.name);
            let ground = if d.connected { soft } else { bg };
            let ink = |c: u32| mix(ground, c, t);
            let dev_busy = busy_state.as_ref().filter(|(id, _, _)| *id == d.id).map(|(_, want, _)| *want);
            let open = dev_busy.is_none() && (hot(Act::BtDev(i)) || (d.connected && hot(Act::BtOff(i))));
            if d.connected {
                fill(dc, rc, mix(bg, soft, t), sc(16));
            } else {
                wash(dc, Act::BtDev(i), RECT { top: rc.top + sc(1), bottom: rc.bottom - sc(1), ..rc }, bg, rest, sc(16));
            }
            SelectObject(dc, f_glyph);
            text(dc, battery.map_or("\u{E702}", |b| b.glyph), RECT { left: rc.left + sc(8), right: rc.left + sc(40), ..rc }, ink(if dev_busy.is_some() { pal().accent } else { pal().text }), DT_CENTER);
            let (st_text, st_col) = match dev_busy {
                Some(true) => {
                    BUSY.set(true);
                    (format!("{}{}", t!("Подключение", "Connecting", ar: "جارٍ الاتصال", ja: "接続中", pt: "Conectando", zh: "正在连接", es: "Conectando", de: "Verbindung wird hergestellt", fr: "Connexion en cours", tr: "Bağlanıyor", tw: "正在連線", uk: "Підключення"), &"...."[..(now / 400 % 4) as usize]), pal().accent)
                }
                Some(false) => {
                    BUSY.set(true);
                    (format!("{}{}", t!("Отключение", "Disconnecting", ar: "جارٍ قطع الاتصال", ja: "切断中", pt: "Desconectando", zh: "正在断开", es: "Desconectando", de: "Wird getrennt", fr: "Déconnexion en cours", tr: "Bağlantı kesiliyor", tw: "正在中斷連線", uk: "Відключення"), &"...."[..(now / 400 % 4) as usize]), pal().dim)
                }
                None if d.connected => (match battery {
                    Some(b) => format!("{} · {}%", t!("Подключено", "Connected", ar: "متصل", ja: "接続済み", pt: "Conectado", zh: "已连接", es: "Conectado", de: "Verbunden", fr: "Connecté", tr: "Bağlı", tw: "已連線", uk: "Підключено"), b.pct),
                    None => t!("Подключено", "Connected", ar: "متصل", ja: "接続済み", pt: "Conectado", zh: "已连接", es: "Conectado", de: "Verbunden", fr: "Connecté", tr: "Bağlı", tw: "已連線", uk: "Підключено").to_string(),
                }, mix(pal().dim, pal().text, 0.35)),
                None => (t!("Сопряжено", "Paired", ar: "مقترن", ja: "ペアリング済み", pt: "Pareado", zh: "已配对", es: "Emparejado", de: "Gekoppelt", fr: "Associé", tr: "Eşleştirildi", tw: "已配對", uk: "Сполучено").into(), pal().dim),
            };
            let right = rc.right - sc(if open { 118 } else { 16 });
            lines(dc, &f, rc, (rc.left + sc(48), right), (&d.name, ink(pal().text)), (&st_text, ink(st_col)), d.connected);
            if dev_busy.is_some() {
                busy_bar(dc, rc);
            } else if d.connected {
                if let Some(ob) = at(Act::BtOff(i)).filter(|_| open) { leave(dc, &f, Act::BtOff(i), ob, soft); }
            } else if open {
                SelectObject(dc, f_semi);
                text(dc, t!("Подключить", "Connect", ar: "اتصال", ja: "接続", pt: "Conectar", zh: "连接", es: "Conectar", de: "Verbinden", fr: "Connecter", tr: "Bağlan", tw: "連線", uk: "Підключити"), RECT { left: rc.right - sc(130), right: rc.right - sc(14), ..rc }, pal().accent, DT_RIGHT);
            }
        }
    });
    if let Some(&link) = rs.iter().find(|(_, a)| matches!(a, Act::Settings(_))) {
        page_link(dc, &f, t!("Параметры Bluetooth", "Bluetooth settings", ar: "إعدادات Bluetooth", ja: "Bluetooth 設定", pt: "Configurações de Bluetooth", zh: "蓝牙设置", es: "Configuración de Bluetooth", de: "Bluetooth-Einstellungen", fr: "Paramètres Bluetooth", tr: "Bluetooth ayarları", tw: "藍牙設定", uk: "Параметри Bluetooth"), link);
    }
}
