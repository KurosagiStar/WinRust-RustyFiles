use super::*;
use super::parts::*;

fn title() -> &'static str {
    t!("Звук", "Sound", ja: "サウンド", pt: "Som", zh: "声音", es: "Sonido", fr: "Son", tr: "Ses", tw: "音效", ko: "소리", uk: "Звук", ar: "الصوت")
}

pub(in crate::fly) fn system_sounds() -> &'static str {
    t!("Системные звуки", "System sounds", ar: "أصوات النظام", ja: "システム サウンド", pt: "Sons do sistema", zh: "系统声音", es: "Sonidos del sistema", de: "Systemklänge", fr: "Sons système", tr: "Sistem sesleri", tw: "系統音效", uk: "Системні звуки")
}

/// The sound page: the volume, the outputs with the current one tinted, and a slider per app.
pub(in crate::fly::draw) unsafe fn paint_sound(dc: HDC, k: Kind, w: i32, f: Fonts) {
    let (bg, (rest, soft)) = (pal().bg, grounds());
    let over = mix(bg, pal().text, 0.08);
    let rs = rects(k);
    let at = |a: Act| rs.iter().find(|(_, x)| *x == a).unwrap().0;
    let note = NOTE.with_borrow(|n| n.clone());
    head(dc, w, &f, title(), (!note.is_empty()).then_some((note.as_str(), pal().dim)), None, None);
    let slider = |rc: RECT, pct: i32, ink: u32| {
        track(dc, rc, pct as f32 / 100.0);
        SelectObject(dc, f.small);
        text(dc, &format!("{pct}%"), RECT { left: rc.right - sc(SL_PCT_W), right: rc.right - sc(4), ..rc }, ink, DT_RIGHT);
    };
    let (vol, muted) = VOL.get();
    let m = at(Act::Mute);
    wash(dc, Act::Mute, m, bg, over, sc(16));
    SelectObject(dc, f.glyph);
    crate::status::themes::control(dc, if muted || vol <= 0 { "\u{E74F}" } else { "\u{E767}" }, m, if muted { BAD } else { pal().text }, DT_CENTER);
    slider(at(Act::VolSlide), if muted { 0 } else { vol.clamp(0, 100) }, pal().dim);

    let p = sound::layout();
    sound::SOUNDS.with_borrow(|s| {
        // two outputs of one name are numbered, as in the bar's menu
        for (i, item) in output_items(&s.outs).iter().enumerate() {
            let (rc, a) = (at(Act::SoundOut(i)), Act::SoundOut(i));
            if item.on { fill(dc, rc, soft, sc(16)); } else { wash(dc, a, RECT { top: rc.top + sc(1), bottom: rc.bottom - sc(1), ..rc }, bg, rest, sc(16)); }
            SelectObject(dc, f.glyph);
            text(dc, "\u{E7F5}", RECT { left: rc.left + sc(8), right: rc.left + sc(40), ..rc }, pal().text, DT_CENTER);
            lines(dc, &f, rc, (rc.left + sc(48), rc.right - sc(44)), (&item.label, pal().text), ("", 0), item.on);
            if item.on {
                SelectObject(dc, f.glyph);
                text(dc, "\u{E73E}", RECT { left: rc.right - sc(42), right: rc.right - sc(10), ..rc }, pal().text, DT_CENTER);
            }
        }
        if s.ready && s.outs.is_empty() {
            SelectObject(dc, f.txt);
            text(dc, t!("Нет доступных устройств вывода", "No audio outputs available", ar: "لا توجد مخارج صوت متاحة", ja: "使用可能な出力デバイスがありません", pt: "Nenhuma saída disponível", zh: "没有可用的音频输出设备", es: "No hay salidas de audio disponibles", tw: "沒有可用的音訊輸出裝置", uk: "Немає доступних пристроїв виведення", fr: "Aucune sortie audio disponible", de: "Keine Audioausgabe verfügbar", tr: "Kullanılabilir ses çıkışı yok"), r(20, p.outs, w - 20, p.outs + sound::OUT_H), pal().dim, DT_LEFT);
        }
        if p.shown > 0 { caption(dc, &f, mixer_title(), w, p.apps - 26); }
        for (i, a) in s.apps.iter().enumerate().take(p.shown) {
            let (icon, rc) = (at(Act::AppMute(i)), at(Act::AppVol(i)));
            wash(dc, Act::AppMute(i), icon, bg, over, sc(16));
            let (cx, cy) = ((icon.left + icon.right) / 2, (icon.top + icon.bottom) / 2);
            if a.muted || a.icon == 0 {
                SelectObject(dc, f.glyph);
                crate::status::themes::control(dc, if a.muted { "\u{E74F}" } else { "\u{E767}" }, icon, if a.muted { BAD } else { pal().text }, DT_CENTER);
            } else {
                winrust_common::dwrite::flush_text_frame();
                DrawIconEx(dc, cx - sc(12), cy - sc(12), a.icon as HICON, sc(24), sc(24), 0, null_mut(), DI_NORMAL);
            }
            SelectObject(dc, f.small);
            text(dc, &a.name, RECT { left: rc.left + sc(10), top: rc.top - sc(14), right: rc.right - sc(4), bottom: rc.top + sc(4) }, pal().text, DT_LEFT | DT_END_ELLIPSIS);
            slider(rc, if a.muted { 0 } else { a.vol }, pal().dim);
        }
    });
    page_link(dc, &f, sound_settings(), *rs.last().unwrap());
}
