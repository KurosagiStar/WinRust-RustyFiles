#![allow(unsafe_op_in_unsafe_fn)]

use super::*;
use super::parts::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fly) enum EmptyWifi {
    Loading,
    NoAccess,
    NoNetworks,
    RadioOff,
}

pub(in crate::fly) fn empty_wifi_kind(ready: bool, denied: bool, on: bool) -> EmptyWifi {
    if !ready {
        EmptyWifi::Loading
    } else if denied {
        EmptyWifi::NoAccess
    } else if on {
        EmptyWifi::NoNetworks
    } else {
        EmptyWifi::RadioOff
    }
}

pub(in crate::fly::draw) unsafe fn paint_wifi(dc: HDC, k: Kind, w: i32, f_txt: HFONT, f_small: HFONT, f_glyph: HFONT, f_title: HFONT, f_semi: HFONT, f_gs: HFONT) {
    let f = Fonts { txt: f_txt, small: f_small, glyph: f_glyph, title: f_title, semi: f_semi, gs: f_gs };
    let (bg, (rest, soft)) = (pal().bg, grounds());
    let card = card();
    let hot = |a: Act| OVER.get() == Some(a);
    let g = |a: Act, rc: RECT, from: u32, to: u32, rad: i32| wash(dc, a, rc, from, to, rad);
        let on = wifi_on();
        let state = net();
        // header: the title, and a status line only when it says something the list does not
        let note = NOTE.with_borrow(|n| n.clone());
        let sub = if !note.is_empty() {
            Some((note, pal().dim))
        } else if !NET_READY.get() {
            None
        } else if NO_ACCESS.get() {
            Some((t!("Включите геолокацию для приложений", "Turn on location for desktop apps", ar: "تشغيل الموقع لتطبيقات سطح المكتب", ja: "デスクトップ アプリの位置情報をオンにしてください", pt: "Ative a localização para apps de área de trabalho", zh: "请为桌面应用开启定位", cs: "Zapněte polohu pro desktopové aplikace", es: "Activa la ubicación para apps de escritorio", de: "Standort für Desktop-Apps aktivieren", fr: "Activez la localisation pour les applications de bureau", tr: "Masaüstü uygulamaları için konumu açın", tw: "請為桌面應用程式開啟位置權限", ko: "데스크톱 앱의 위치 권한을 켜세요", uk: "Увімкніть геолокацію для програм").into(), pal().dim))
        } else {
            match state {
                Link::Wifi(_) => None,
                Link::NoInternet(_) => Some((t!("Подключено, но интернета нет", "Connected, no internet", ar: "متصل، لا يوجد إنترنت", ja: "接続済み、インターネットなし", pt: "Conectado, sem internet", zh: "已连接，无 Internet", es: "Conectado, sin internet", de: "Verbunden, kein Internet", fr: "Connecté, sans accès à Internet", tr: "Bağlı, internet yok", tw: "已連線，沒有網際網路", uk: "Підключено, але інтернету немає").to_string(), warn())),
                Link::Cable => Some((t!("Интернет по кабелю", "Online over a cable", ar: "متصل عبر كبل", ja: "有線でオンライン", pt: "Online por cabo", zh: "有线联网", es: "En línea por cable", de: "Online über Kabel", fr: "Connecté par câble", tr: "Kablolu bağlantı çevrimiçi", tw: "有線網路連線", uk: "Інтернет через кабель").into(), pal().dim)),
                Link::Offline if on => Some((t!("Не подключено", "Not connected", ar: "غير متصل", ja: "未接続", pt: "Não conectado", zh: "未连接", es: "No conectado", de: "Nicht verbunden", fr: "Non connecté", tr: "Bağlı değil", tw: "未連線", uk: "Не підключено").into(), pal().dim)),
                Link::Offline => Some((t!("Выключен", "Turned off", ar: "متوقف", ja: "オフ", pt: "Desligado", zh: "已关闭", es: "Apagado", de: "Ausgeschaltet", fr: "Désactivé", tr: "Kapatıldı", tw: "已關閉", uk: "Вимкнено").into(), pal().dim)),
            }
        };
        let since = now_ms().saturating_sub(SCAN_SPIN.get());
        head(dc, w, &f, "Wi‑Fi", sub.as_ref().map(|(s, c)| (s.as_str(), *c)), on.then_some((Act::WifiScan, since, SCAN_MS)), Some((1_500_000, on)));
        let rs = rects(k);
        let at = |a: Act| rs.iter().find(|(_, x)| *x == a).map(|x| x.0);
        let pass = PASS.with_borrow(|p| p.clone());
        let (rows, label, _) = wifi_rows();
        let joining = CONNECTING.with_borrow(|c| c.as_ref().map(|c| c.0.clone()));
        let now = now_ms();
        NETS.with_borrow(|nets| {
                if nets.is_empty() {
                    SelectObject(dc, f_txt);
                    let label = match empty_wifi_kind(NET_READY.get(), NO_ACCESS.get(), on) {
                        EmptyWifi::Loading => t!("Поиск сетей…", "Looking for networks…", ar: "جارٍ البحث عن الشبكات…", ja: "ネットワークを検索中…", pt: "Procurando redes…", zh: "正在查找网络…", cs: "Hledání sítí…", es: "Buscando redes…", de: "Netzwerke werden gesucht…", fr: "Recherche de réseaux…", tr: "Ağlar aranıyor…", tw: "正在尋找網路…", ko: "네트워크 검색 중…", uk: "Пошук мереж…"),
                        EmptyWifi::NoAccess => t!("Геолокация для приложений выключена в Windows", "Location is off for desktop apps in Windows", ar: "الموقع متوقف لتطبيقات سطح المكتب في Windows", ja: "Windows でデスクトップ アプリの位置情報がオフです", pt: "A localização está desativada para apps de área de trabalho no Windows", zh: "Windows 中桌面应用的定位已关闭", cs: "Poloha pro desktopové aplikace je ve Windows vypnutá", es: "La ubicación está desactivada para apps de escritorio en Windows", de: "Standort für Desktop-Apps ist in Windows ausgeschaltet", fr: "La localisation des applications de bureau est désactivée dans Windows", tr: "Windows'ta masaüstü uygulamaları için konum kapalı", tw: "Windows 中桌面應用程式的位置權限已關閉", ko: "Windows에서 데스크톱 앱의 위치 권한이 꺼져 있습니다", uk: "Геолокацію для програм вимкнено у Windows"),
                        EmptyWifi::NoNetworks => t!("Рядом нет сетей", "No networks nearby", ar: "لا توجد شبكات قريبة", ja: "近くにネットワークがありません", pt: "Nenhuma rede por perto", zh: "附近没有网络", es: "No hay redes cerca", de: "Keine Netzwerke in der Nähe", fr: "Aucun réseau à proximité", tr: "Yakında ağ yok", tw: "附近沒有網路", uk: "Поблизу немає мереж"),
                        EmptyWifi::RadioOff => t!("Включите Wi‑Fi, чтобы увидеть сети", "Turn Wi‑Fi on to see networks", ar: "شغّل Wi‑Fi لرؤية الشبكات", ja: "ネットワークを表示するには Wi‑Fi をオンにしてください", pt: "Ative o Wi‑Fi para ver as redes", zh: "开启 Wi‑Fi 以查看网络", es: "Activa el Wi‑Fi para ver las redes", de: "Wi‑Fi einschalten, um Netzwerke zu sehen", fr: "Activez le Wi‑Fi pour voir les réseaux", tr: "Ağları görmek için Wi-Fi'yi aç", tw: "開啟 Wi‑Fi 以檢視網路", uk: "Увімкніть Wi‑Fi, щоб побачити мережі"),
                    };
                    text(dc, label, r(20, 70, w - 20, 110), pal().dim, DT_LEFT);
                }
                if let Some(ly) = label {
                    caption(dc, &f, t!("Другие сети", "Other networks", ar: "شبكات أخرى", ja: "その他のネットワーク", pt: "Outras redes", zh: "其他网络", es: "Otras redes", de: "Weitere Netzwerke", fr: "Autres réseaux", tr: "Diğer ağlar", tw: "其他網路", uk: "Інші мережі"), w, ly);
                }
                for (i, n) in nets.iter().enumerate() {
                    let rc = r(20, rows[i].0, w - 20, rows[i].1);
                    let t = appear(i);
                    let asked = pass.as_ref().is_some_and(|p| p.0 == i);
                    let busy = joining.as_deref() == Some(n.ssid.as_str());
                    // the connected network has a tint of the accent; the others are plain lines of the list
                    let ground = if n.connected { soft } else if asked { rest } else { bg };
                    if asked {
                        fill(dc, RECT { bottom: rc.bottom + sc(page::PASS_H - 6), ..rc }, rest, sc(16));
                    } else if n.connected {
                        fill(dc, rc, mix(bg, soft, t), sc(16));
                    }
                    // while one network asks for its password the others step back
                    let ink = |c: u32| mix(ground, c, if pass.is_some() && !asked { 0.45 } else { t });
                    let open = hot(Act::Net(i)) || (n.connected && hot(Act::NetOff(i)));
                    if !n.connected && !asked { g(Act::Net(i), RECT { top: rc.top + sc(1), bottom: rc.bottom - sc(1), ..rc }, bg, rest, sc(16)); }
                    // signal arcs; while joining they sweep up one after another
                    let lit = if busy { BUSY.set(true); (now / 230 % 4) as i32 } else { arcs_lit(n.q) };
                    let online = !matches!(state, Link::NoInternet(_));
                    let cy = (rc.top + rc.bottom) / 2;
                    let arc = if busy { pal().accent } else { pal().text };
                    wifi_glyph(dc, rc.left + sc(24), cy - sc(1), sc(16), lit, ink(arc), ink(mix(pal().dim, ground, 0.55)), if n.connected && !online { 2 } else { 0 });
                    let saved = n.profile.is_some();
                    let named = !n.adapter.is_empty() && !open;
                    let (sub, sub_c) = if busy {
                        (format!("{}{}", t!("Подключение", "Connecting", ar: "جارٍ الاتصال", ja: "接続中", pt: "Conectando", zh: "正在连接", es: "Conectando", de: "Verbindung wird hergestellt", fr: "Connexion en cours", tr: "Bağlanıyor", tw: "正在連線", uk: "Підключення"), &"...."[..(now / 400 % 4) as usize]), pal().accent)
                    } else if n.connected {
                        let conn = n.conn.as_ref().map(|c| (c.q, c.phy, c.rx, c.tx));
                        let q = conn.map(|c| c.0).unwrap_or(n.q);
                        match conn {
                            // several Wi-Fi adapters: the line names the one that is connected (#1572)
                            _ if named => (n.adapter.clone(), if online { pal().dim } else { warn() }),
                            _ if !online => (t!("Подключено, без интернета", "Connected, no internet", ar: "متصل، لا يوجد إنترنت", ja: "接続済み、インターネットなし", pt: "Conectado, sem internet", zh: "已连接，无 Internet", es: "Conectado, sin internet", de: "Verbunden, kein Internet", fr: "Connecté, sans accès à Internet", tr: "Bağlı, internet yok", tw: "已連線，沒有網際網路", uk: "Підключено, без інтернету").into(), warn()),
                            // under the pointer the line shows the link details instead
                            Some((_, _, rx, tx)) if open => (format!("↓{rx} ↑{tx} {} · {}", t!("Мбит/с", "Mbps", ar: "Mbps", ja: "Mbps", pt: "Mbps", zh: "Mbps", es: "Mbps", de: "Mbit/s", fr: "Mbit/s", tw: "Mbps", uk: "Мбіт/с"), auth_name(n.auth)), pal().dim),
                            Some((_, phy, ..)) => (format!("{} · {phy} · {q}%", t!("Подключено", "Connected", ar: "متصل", ja: "接続済み", pt: "Conectado", zh: "已连接", es: "Conectado", de: "Verbunden", fr: "Connecté", tr: "Bağlı", tw: "已連線", uk: "Підключено")), pal().dim),
                            None => (format!("{} · {q}%", t!("Подключено", "Connected", ar: "متصل", ja: "接続済み", pt: "Conectado", zh: "已连接", es: "Conectado", de: "Verbunden", fr: "Connecté", tr: "Bağlı", tw: "已連線", uk: "Підключено")), pal().dim),
                        }
                    } else if !n.secure {
                        (t!("Открытая сеть", "Open network", ar: "شبكة مفتوحة", ja: "オープン ネットワーク", pt: "Rede aberta", zh: "开放网络", es: "Red abierta", de: "Offenes Netzwerk", fr: "Réseau ouvert", tr: "Açık ağ", tw: "開放式網路", uk: "Відкрита мережа").into(), pal().dim)
                    } else if saved {
                        (t!("Сохранена", "Saved", ar: "محفوظة", ja: "保存済み", pt: "Salva", zh: "已保存", es: "Guardada", de: "Gespeichert", fr: "Enregistré", tr: "Kaydedildi", tw: "已儲存", uk: "Збережено").into(), pal().dim)
                    } else {
                        (String::new(), pal().dim)
                    };
                    let right = rc.right - sc(if open && !asked { 118 } else { 44 });
                    lines(dc, &f, rc, (rc.left + sc(48), right), (&n.ssid, ink(pal().text)), (&sub, ink(sub_c)), n.connected);
                    if busy {
                        busy_bar(dc, rc);
                    }
                    if asked || busy {
                    } else if n.connected {
                        if let Some(ob) = at(Act::NetOff(i)).filter(|_| open) { leave(dc, &f, Act::NetOff(i), ob, soft); }
                    } else if open {
                        SelectObject(dc, f_semi);
                        text(dc, connect(), RECT { left: rc.right - sc(130), right: rc.right - sc(14), ..rc }, pal().accent, DT_RIGHT);
                    } else if n.secure {
                        SelectObject(dc, f_gs);
                        text(dc, "\u{E72E}", RECT { left: rc.right - sc(40), right: rc.right - sc(10), ..rc }, ink(mix(pal().dim, bg, 0.35)), DT_CENTER); // lock
                    }
                }
        });
        if let Some((i, p, _)) = &pass && let Some(&(_, b)) = rows.get(*i) {
            password(dc, &f, page::pass_field(w, b), p);
            for (a, label) in [(Act::PassNo, cancel()), (Act::PassGo, connect())] {
                let Some(rc) = at(a) else { continue };
                let (base, ink) = if a == Act::PassGo { super::quick::solid() } else { (mix(rest, pal().text, 0.08), pal().text) };
                fill(dc, rc, base, sc(16));
                g(a, rc, base, mix(base, ink, 0.08), sc(16));
                SelectObject(dc, f_semi);
                text(dc, label, rc, ink, DT_CENTER);
            }
        }
        if let Some(&link) = rs.iter().find(|(_, a)| matches!(a, Act::Settings(_))) {
            page_link(dc, &f, t!("Параметры сети", "Network settings", ar: "إعدادات الشبكة", ja: "ネットワーク設定", pt: "Configurações de rede", zh: "网络设置", es: "Configuración de red", de: "Netzwerkeinstellungen", fr: "Paramètres réseau", tr: "Ağ ayarları", tw: "網路設定", uk: "Параметри мережі"), link);
        }
        if let Some(&(vr, va)) = rs.iter().find(|(_, a)| matches!(a, Act::Settings("ms-settings:network-vpn"))) {
            g(va, vr, bg, mix(bg, pal().text, 0.08), sc(16));
            SelectObject(dc, f_txt);
            text(dc, "VPN", vr, pal().dim, DT_CENTER);
        }
        // the right-click menu unfolds downward from where it was opened (drawn whole with animation effects off)
        if let Some((ssid, ag, mx, my, t0)) = CTX.with_borrow(|c| c.clone()) {
            let items = ctx_items(&ssid, &ag);
            let t = if winrust_common::motion::enabled() { ease((now_ms().saturating_sub(t0) as f32 / 150.0).min(1.0)) } else { 1.0 };
            if t < 1.0 {
                BUSY.set(true);
            }
            winrust_common::dwrite::flush_text_frame();
            let full = sc(12 + CTX_ROW * items.len() as i32);
            let mr = RECT { left: mx, top: my, right: mx + sc(ctx_w(&items)), bottom: my + (full as f32 * (0.4 + 0.6 * t)) as i32 };
            fill(dc, RECT { left: mr.left - 1, top: mr.top + sc(2), right: mr.right + 1, bottom: mr.bottom + sc(4) }, mix(pal().bg, 0, if style().light() { 0.12 } else { 0.5 }), sc(14));
            surface(dc, mr, card, sc(12));
            for ((ir, a), (label, what)) in ctx_rects().iter().zip(&items) {
                if ir.bottom > mr.bottom - sc(4) {
                    break; // still unfolding
                }
                g(*a, *ir, card, if *what == 2 { mix(card, BAD, 0.12) } else { mix(card, pal().text, 0.06) }, sc(8));
                SelectObject(dc, f_txt);
                text(dc, label, RECT { left: ir.left + sc(12), ..*ir }, if *what == 2 { BAD } else { pal().text }, DT_LEFT);
            }
        }
}

/// The amber of a warning, deep enough to be read on a light panel.
fn warn() -> u32 {
    if style().light() { mix(WARN, 0, 0.5) } else { WARN }
}

fn connect() -> &'static str {
    t!("Подключить", "Connect", ja: "接続", pt: "Conectar", zh: "连接", es: "Conectar", de: "Verbinden", fr: "Connecter", tr: "Bağlan", tw: "連線", uk: "Підключити", ar: "اتصال")
}

fn cancel() -> &'static str {
    t!("Отмена", "Cancel", ar: "إلغاء الأمر", ja: "キャンセル", pt: "Cancelar", zh: "取消", es: "Cancelar", de: "Abbrechen", fr: "Annuler", tr: "İptal", tw: "取消", cs: "Zrušit", ko: "취소", uk: "Скасувати")
}

/// The field of the password: dots, a blinking caret after them, and what to type while it is empty.
unsafe fn password(dc: HDC, f: &Fonts, rc: RECT, typed: &str) {
    fill(dc, rc, pal().accent, sc(12));
    fill(dc, inset(rc, sc(1).max(1)), pal().bg, sc(11));
    SelectObject(dc, f.txt);
    let inner = RECT { left: rc.left + sc(12), right: rc.right - sc(12), ..rc };
    let dots = "•".repeat(typed.chars().count());
    if typed.is_empty() {
        text(dc, t!("Пароль", "Password", ar: "كلمة المرور", ja: "パスワード", pt: "Senha", zh: "密码", es: "Contraseña", de: "Kennwort", fr: "Mot de passe", tr: "Parola", tw: "密碼", cs: "Heslo", ko: "암호", uk: "Пароль"), RECT { left: inner.left + sc(6), ..inner }, pal().dim, DT_LEFT);
    }
    let long = winrust_common::dwrite::measure_text(dc, &dots, 0, DT_SINGLELINE | DT_NOPREFIX).0;
    let room = inner.right - inner.left - sc(4);
    text(dc, &dots, inner, pal().text, if long > room { DT_RIGHT } else { DT_LEFT });
    if (now_ms() / 530).is_multiple_of(2) {
        let x = inner.left + long.min(room) + sc(2);
        fill(dc, RECT { left: x, top: rc.top + sc(10), right: x + sc(1).max(1), bottom: rc.bottom - sc(10) }, pal().accent, 0);
    }
    BUSY.set(true);
}

#[cfg(test)]
mod tests {
    use super::{EmptyWifi, empty_wifi_kind, wifi_is_on};

    #[test]
    fn empty_wifi_reports_location_denied_before_empty_or_off() {
        assert_eq!(empty_wifi_kind(false, false, false), EmptyWifi::Loading);
        assert_eq!(empty_wifi_kind(false, true, true), EmptyWifi::Loading);
        assert_eq!(empty_wifi_kind(true, true, true), EmptyWifi::NoAccess);
        assert_eq!(empty_wifi_kind(true, true, false), EmptyWifi::NoAccess);
        assert_eq!(empty_wifi_kind(true, false, true), EmptyWifi::NoNetworks);
        assert_eq!(empty_wifi_kind(true, false, false), EmptyWifi::RadioOff);
        // ON-but-disconnected with empty list shows NoNetworks, not RadioOff (#2705)
        assert_eq!(empty_wifi_kind(true, false, wifi_is_on(false, -1, Some(true))), EmptyWifi::NoNetworks);
        assert_eq!(empty_wifi_kind(true, false, wifi_is_on(false, -1, Some(false))), EmptyWifi::RadioOff);
    }
}
