//! Pictures of the quick settings, without a window or a bar: `QUICK_BMP=dir cargo test -p topbar panel_picture -- --ignored`.
use super::*;

unsafe fn save(to: &std::path::Path, bits: *mut u32, w: i32, h: i32) {
    unsafe { GdiFlush() };
    let px = unsafe { std::slice::from_raw_parts(bits, (w * h) as usize) };
    let mut out = Vec::from(*b"BM");
    for v in [54 + 4 * (w * h) as u32, 0, 54, 40, w as u32, -h as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { out.extend(v.to_le_bytes()); }
    for p in px { out.extend((p | 0xFF00_0000).to_le_bytes()); }
    std::fs::write(to, out).unwrap();
}

/// Draws the panel `k` as it is now into a file.
unsafe fn shoot(to: &std::path::Path, k: Kind) {
    unsafe {
        let (w, h) = size(k);
        let (pw, ph) = (sc(w), sc(h));
        let scr = GetDC(null_mut());
        let (bmp, bits) = crate::mac::dib(scr, pw, ph);
        let dc = CreateCompatibleDC(scr);
        ReleaseDC(null_mut(), scr);
        let old = SelectObject(dc, bmp);
        SetBkMode(dc, TRANSPARENT as i32);
        fill(dc, RECT { left: 0, top: 0, right: pw, bottom: ph }, pal().bg, 0);
        let font = |face: &str, px: i32, weight: i32| CreateFontW(-sc(px), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, crate::wide(face).as_ptr());
        let (face, icons) = (ui_face(), winrust_common::style::icon_face());
        let [small, glyph, semi, gs, txt, title] = [font(face, 12, 400), font(icons, 16, 400), font(face, 13, 600), font(icons, 11, 400), font(face, 13, 400), font(face, 15, 600)];
        for _ in 0..2 {
            // the first frame starts the tiles' glide; a long gap puts them in their places
            TILE_T.set(0);
            match k {
                Kind::Wifi => paint_wifi(dc, k, w, txt, small, glyph, title, semi, gs),
                Kind::Bt => paint_bt(dc, k, w, txt, small, glyph, title, semi, gs),
                Kind::Sound => paint_sound(dc, k, w, parts::Fonts { txt, small, glyph, title, semi, gs }),
                Kind::Cal => {
                    paint_cal(dc, w, txt, small, glyph, title, semi, gs, small);
                    paint_notes(dc, w, &parts::Fonts { txt, small, glyph, title, semi, gs });
                }
                Kind::Start => paint_start(dc, k, w, h, txt, small, glyph, semi, small),
                _ => paint_quick(dc, k, [small, glyph, semi, gs]),
            }
            winrust_common::dwrite::flush_text_frame();
        }
        save(to, bits, pw, ph);
        SelectObject(dc, old);
        [small, glyph, semi, gs, txt, title].iter().for_each(|&f| { DeleteObject(f); });
        DeleteObject(bmp);
        DeleteDC(dc);
    }
}

/// The pages of the quick settings, with invented networks, devices and apps.
unsafe fn pages(dir: &std::path::Path, name: &str) {
    let shot = |page: &str, k: Kind| unsafe { shoot(&dir.join(format!("{page}-{name}.bmp")), k) };
    page::pretend(true);
    let g = windows_sys::core::GUID::from_u128(1);
    let net = |ssid: &str, q: i32, secure: bool, saved: bool, connected: bool| Net {
        ssid: ssid.into(), raw: ssid.as_bytes().to_vec(), q, secure, profile: saved.then(|| ssid.into()), connected, auth: 7, g, adapter: String::new(), ways: vec![],
        conn: connected.then(|| Conn { ssid: ssid.into(), raw: vec![], auth: 7, q, rx: 866, tx: 780, phy: "Wi‑Fi 6" }),
    };
    NET_READY.set(true);
    NETS.set(vec![net("Casa_5G", 92, true, true, true), net("Casa", 80, true, true, false), net("Vecino con un nombre muy largo de red", 55, true, false, false), net("Cafe Libre", 40, false, false, false), net("MOVISTAR_1A2B", 22, true, false, false)]);
    shot("wifi", Kind::Wifi);
    PASS.set(Some((2, "secreto123".into(), g)));
    shot("pass", Kind::Wifi);
    PASS.set(None);
    let dev = |id: &str, name: &str, connected: bool| BtDev { id: id.into(), name: name.into(), mac: String::new(), connected };
    crate::devbat::pretend(vec![crate::devbat::Dev { name: "WH-1000XM5".into(), pct: 64, glyph: "\u{E7F6}", bt: true }]);
    BT_ON.set(Some(true));
    BT_READY.set(true);
    BT_DEVS.set(vec![dev("1", "WH-1000XM5", true), dev("2", "MX Master 3S", false), dev("3", "Xbox Wireless Controller", false)]);
    shot("bt", Kind::Bt);
    crate::devbat::pretend(vec![]);
    let out = |name: &str, default: bool| winrust_common::audio::Dev { id: name.into(), name: name.into(), default };
    let app = |name: &str, vol: i32, muted: bool| sound::App { exe: name.into(), name: name.into(), vol, muted, icon: 0 };
    sound::SOUNDS.set(sound::Sounds { outs: vec![out("Altavoces (Realtek Audio)", true), out("WH-1000XM5", false)], apps: vec![app("Chrome", 100, false), app("Discord", 60, true), app("Spotify", 35, false)], ready: true });
    shot("sound", Kind::Sound);
    page::pretend(false);
}

#[test]
#[ignore = "draws pictures to look at; it changes the style and the radios of the whole process"]
fn panel_picture() {
    use crate::i18n::style::{OwnStyle, Style, set_own_style};
    let dir = std::path::PathBuf::from(std::env::var_os("QUICK_BMP").expect("QUICK_BMP: the folder for the pictures"));
    unsafe {
        let (mut tok, mut inp): (usize, GdiplusStartupInput) = (0, zeroed());
        inp.GdiplusVersion = 1;
        assert_eq!(GdiplusStartup(&mut tok, &inp, null_mut()), 0);
        SCALE.set(1.5);
        VOL.set((62, false));
        crate::status::OUTPUT_NAME.set("Altavoces (Realtek Audio)".into());
        OVER.set(None);
        for (name, style, laptop, radios) in [("edit", Style::Win11Dark, false, true), ("dark", Style::Win11Dark, true, true), ("light", Style::Win11Light, true, true), ("desktop", Style::Win11Dark, false, false)] {
            set_own_style(OwnStyle::Fixed(style));
            crate::quick::pretend(radios);
            tile_pick::set_editing(name == "edit");
            WIFI.set(if radios { 80 } else { -1 });
            BRIGHT.set(if laptop { 70 } else { -1 });
            BAT.set(if laptop { (81, false) } else { (-1, true) });
            BT_DEVS.set(vec![BtDev { id: "1".into(), name: "WH-1000XM5".into(), mac: String::new(), connected: true }]);
            shoot(&dir.join(format!("quick-{name}.bmp")), Kind::Quick);
            if name == "dark" || name == "light" { pages(&dir, name); calendar(&dir, name); start(&dir, name); }
        }
    }
}

#[test]
fn contrast_is_the_one_of_wcag() {
    let (black, white) = (rgb(0, 0, 0), rgb(255, 255, 255));
    assert!((contrast(black, white) - 21.0).abs() < 0.01 && contrast(white, white) == 1.0);
    // Windows' bright blue: white is not readable on it as it is, a little deeper it is
    let blue = rgb(10, 132, 255);
    assert!(contrast(blue, white) < 4.5 && contrast(mix(blue, 0, 0.2), white) >= 4.5);
}

/// The calendar's panel, with invented notifications: open, one app unfolded and read, folded, empty.
unsafe fn calendar(dir: &std::path::Path, name: &str) {
    use crate::notif::{LIST, Note};
    let shot = |page: &str| {
        refresh_calendar();
        unsafe { shoot(&dir.join(format!("{page}-{name}.bmp")), Kind::Cal) }
    };
    let now = crate::notif::local::now();
    let note = |id: u32, app: &str, title: &str, body: &str, ago: i64| Note { id, app: app.into(), title: title.into(), body: body.into(), text: format!("{title} {body}"), at: now - ago, ..Default::default() };
    let long = "Hemos cambiado la reunión del lunes a las 11:00 porque la sala grande está ocupada toda la mañana. Trae los números del trimestre y el borrador de la propuesta, por favor.";
    let t = display_now();
    CAL.set((t.wYear as i32, t.wMonth as i32));
    crate::hist::pretend_picture();
    let shot_note = Note { id: 0xF000_0000, ..note(0, "Capturas de pantalla", "Captura realizada", "Captura 2026-12-26 101500.png", 0) };
    *LIST.lock().unwrap() = Some(vec![shot_note, note(9, "Correo", "Marta Ruiz", long, 600), note(8, "Correo", "Banco", "Tu extracto está listo", 4000), note(7, "Discord", "#general", "¿Jugamos hoy?", 90_000), note(6, "Correo", "Tienda", "Tu pedido ha salido", 200_000)]);
    toasts(dir, name, &note, long);
    notes::reset();
    shot("cal");
    notes::act(Act::NoteMore(9));
    READING.set(Some(9));
    crate::opt_vals()[crate::Opt::CalFolded as usize].store(1, Relaxed);
    shot("calopen");
    crate::opt_vals()[crate::Opt::CalFolded as usize].store(0, Relaxed);
    *LIST.lock().unwrap() = Some(vec![]);
    shot("calempty");
}

/// Start with invented pins and Windows' own programs: the page, only pins and recent, the question, a search.
unsafe fn start(dir: &std::path::Path, name: &str) {
    use crate::start_pins::StartItem;
    let shot = |page: &str| unsafe { shoot(&dir.join(format!("{page}-{name}.bmp")), Kind::Start) };
    let path = |exe: &str| format!(r"C:\Windows\System32\{exe}.exe");
    let app = |name: &str, exe: &str| AppEntry::new(name.into(), crate::wide(&path(exe)), false);
    *lock_apps() = vec![app("Bloc de notas", "notepad"), app("Calculadora", "calc"), app("Conexión a Escritorio remoto", "mstsc"), app("VRChat Creator Companion", "charmap"), app("Paint", "mspaint"), app("Terminal", "cmd")];
    APPS_GEN.fetch_add(1, Release);
    let exes = ["notepad", "calc", "mstsc", "charmap", "mspaint", "cmd", "taskmgr"];
    let mut items: Vec<StartItem> = exes.iter().map(|e| StartItem::App(path(e))).collect();
    items.push(StartItem::Group { name: "Juegos".into(), apps: exes[..4].iter().map(|e| path(e)).collect() });
    items.extend(items.clone());
    items.extend(items[..5].to_vec());
    lock_pins().items = items;
    exes.iter().for_each(|e| ICONS.with_borrow_mut(|m| { let p = crate::wide(&path(e)); let mut ic = null_mut(); windows_sys::Win32::UI::Shell::ExtractIconExW(p.as_ptr(), 0, &mut ic, null_mut(), 1); m.insert(p, ic); }));
    let set = |o: crate::Opt, v: u32| crate::opt_vals()[o as usize].store(v, Relaxed);
    set(crate::Opt::StartRecent, 2);
    POWER_MENU.set(true);
    OVER.set(Some(Act::Power(3)));
    shot("startmenu");
    USER_CARD.set(true);
    OVER.set(Some(Act::Power(5)));
    shot("startuser");
    USER_CARD.set(false);
    POWER_MENU.set(false);
    OVER.set(Some(Act::PinItem(3)));
    SCALE.set(1.0);
    shot("start");
    set(crate::Opt::PinsFolded, 1);
    assert_eq!((visible_pin_count(true), visible_pin_count(false)), (16, 0));
    shot("startfold");
    set(crate::Opt::PinsFolded, 0);
    assert_eq!(visible_pin_count(true), 21);
    SCALE.set(1.5);
    OVER.set(None);
    POWER_MENU.set(false);
    set(crate::Opt::NoStartAll, 1);
    CONFIRM.set(3);
    shot("startask");
    CONFIRM.set(-1);
    set(crate::Opt::NoStartAll, 0);
    lock_pins().items.clear();
}

/// The pop-up: one, and the Snipping Tool's with two others.
unsafe fn toasts(dir: &std::path::Path, name: &str, note: &dyn Fn(u32, &str, &str, &str, i64) -> crate::notif::Note, long: &str) {
    let snip = crate::notif::Note { aumid: "Microsoft.ScreenSketch".into(), ..note(3, "Herramienta Recortes", "Captura copiada al portapapeles", "Selecciona aquí para marcar y compartir la imagen", 0) };
    let plain = crate::notif::Note { app: "Batería baja".into(), text: "Queda 20 %, conecta el cargador".into(), ..Default::default() };
    for (page, notes, hot) in [("toast", vec![note(1, "Correo", "Marta Ruiz", long, 0)], None), ("toasts", vec![snip, plain, note(2, "Discord", "#general", "¿Jugamos hoy?", 0)], Some((2, true)))] {
        unsafe {
            crate::popups::toast::pretend(notes, hot, |w, h, paint| {
                let scr = GetDC(null_mut());
                let (bmp, bits) = crate::mac::dib(scr, w, h);
                let dc = CreateCompatibleDC(scr);
                ReleaseDC(null_mut(), scr);
                let old = SelectObject(dc, bmp);
                paint(dc, RECT { left: 0, top: 0, right: w, bottom: h });
                save(&dir.join(format!("{page}-{name}.bmp")), bits, w, h);
                SelectObject(dc, old);
                DeleteObject(bmp);
                DeleteDC(dc);
            });
        }
    }
}
