use super::*;

fn dev(pct: u8, glyph: &'static str, bt: bool) -> Dev {
    Dev { name: "x".into(), pct, glyph, bt }
}

#[test]
fn every_point_of_the_button_belongs_to_an_icon() {
    let all = [(WIFI_I, 32), (VOL_I, 22), (BAT_I, 30), (DEV_I, 26)];
    assert_eq!([0, 31, 32, 53, 54, 83, 84, 109, 111].map(|d| under(&all, d)), [WIFI_I, WIFI_I, VOL_I, VOL_I, BAT_I, BAT_I, DEV_I, DEV_I, DEV_I]);
    let desktop = [(WIFI_I, 0), (VOL_I, 22), (BAT_I, 0), (DEV_I, 0)];
    assert_eq!([0, 23].map(|d| under(&desktop, d)), [VOL_I, VOL_I]);
    assert_eq!(under(&[(WIFI_I, 0), (VOL_I, 0)], 0), NONE);
    assert_eq!([WIFI_I, VOL_I, BAT_I, DEV_I].map(|k| middle(&all, k)), [16, 43, 69, 97]);
}

#[test]
fn a_low_device_takes_the_place_of_the_bluetooth_symbol() {
    let (mouse, pad, bluetooth) = ("\u{E962}", "\u{E7FC}", "\u{E702}");
    assert_eq!(device(&[]), None);
    assert_eq!(device(&[dev(80, mouse, true), dev(21, pad, true)]), Some((bluetooth, None)));
    assert_eq!(device(&[dev(80, mouse, true), dev(20, pad, false)]), Some((pad, Some(20))));
    assert_eq!(device(&[dev(14, mouse, true), dev(9, pad, true)]), Some((pad, Some(9)))); // the emptiest
    assert_eq!(device(&[dev(80, mouse, false)]), Some((mouse, None))); // a receiver is not Bluetooth
}

/// Draws the button on a laptop with a low mouse: each slot has ink and nothing leaves the bar's 40 px button height.
/// `GROUP_BMP=file.bmp` keeps the picture, to look at a change.
#[test]
fn each_slot_draws_inside_the_button() {
    unsafe {
        let (mut tok, mut inp): (usize, GdiplusStartupInput) = (0, zeroed());
        inp.GdiplusVersion = 1;
        assert_eq!(GdiplusStartup(&mut tok, &inp, null_mut()), 0);
        let _pm = winrust_common::dwrite::premultiplied_scope(false);
        let scale = SCALE.replace(2.0); // 0 on a test's thread, which makes fonts of 1 px
        let saved = (BAT.replace((81, false)), VOL.replace((62, false)));
        let slots = [(WIFI_I, net_slot()), (VOL_I, vol_slot()), (BAT_I, SYS_BAT), (DEV_I, SYS_DEV)];
        let (w, h) = (sc(slots.iter().map(|s| s.1).sum::<i32>() + SYS_END), sc(48));
        let scr = GetDC(null_mut());
        let (bmp, bits) = mac::dib(scr, w, h);
        let dc = CreateCompatibleDC(scr);
        ReleaseDC(null_mut(), scr);
        let old = SelectObject(dc, bmp);
        SetBkMode(dc, TRANSPARENT as i32);
        fill(dc, RECT { left: 0, top: 0, right: w, bottom: h }, pal().bg, 0);
        GdiFlush();
        let blank = *bits;
        let f_glyph = bar_fonts()[2];
        let button = RECT { left: sc(2), top: sc(4), right: w, bottom: h - sc(4) };
        let devs = [dev(68, "\u{E7F6}", true), dev(14, "\u{E962}", true)];
        paint(dc, (0.0, 0.0), f_glyph, button, &devs, |x, len| RECT { left: x, right: x + len, ..button });
        GdiFlush();
        let px = std::slice::from_raw_parts(bits, (w * h) as usize);
        let ink = |x0: i32, x1: i32, y0: i32, y1: i32| (y0..y1).any(|y| (x0..x1).any(|x| (px[(y * w + x) as usize] ^ blank) & 0xFF_FFFF != 0));
        let mut x = 0;
        for (key, len) in slots.into_iter().filter(|s| s.1 > 0) {
            assert!(ink(x, x + sc(len), button.top, button.bottom), "slot {key} is empty");
            x += sc(len);
        }
        assert!(!ink(0, w, 0, button.top) && !ink(0, w, button.bottom, h), "drawn outside the button");
        if let Some(file) = std::env::var_os("GROUP_BMP") {
            let mut out = Vec::from(*b"BM");
            for v in [54 + 4 * (w * h) as u32, 0, 54, 40, w as u32, -h as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { out.extend(v.to_le_bytes()); }
            for p in px { out.extend((p | 0xFF00_0000).to_le_bytes()); }
            std::fs::write(file, out).unwrap();
        }
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
        SCALE.set(scale);
        BAT.set(saved.0);
        VOL.set(saved.1);
    }
}
