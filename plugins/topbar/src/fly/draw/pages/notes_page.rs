//! Draws the notifications over the month: see `fly/notes.rs`.
use super::parts::{Fonts, grounds, wash};
use super::*;
use crate::notif::local;
use notes::{Part, place};

/// Text of a row that may stand partly outside the list.
unsafe fn put(dc: HDC, s: &str, rc: RECT, see: RECT, color: u32, flags: u32) {
    let clip = RECT { top: rc.top.max(see.top), bottom: rc.bottom.min(see.bottom), ..rc };
    winrust_common::dwrite::draw_text_clipped(dc, s, rc, clip, color, flags | DT_NOPREFIX);
}

const ONE: u32 = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS;
const MID: u32 = DT_CENTER | DT_VCENTER | DT_SINGLELINE;

pub(in crate::fly::draw) unsafe fn paint_notes(dc: HDC, w: i32, f: &Fonts) {
    let page = calendar_page();
    let (bg, over) = (pal().bg, mix(pal().bg, pal().text, 0.08));
    let rows = page.notes.as_ref().map(|n| n.as_slice()).unwrap_or_default();
    let (quiet, any) = (crate::quiet::on(), !rows.is_empty());
    SelectObject(dc, f.title);
    let bell = notes::quiet_rect(w, any);
    text(dc, t!("Уведомления", "Notifications", ar: "الإشعارات", ja: "通知", pt: "Notificações", zh: "通知", es: "Notificaciones", de: "Benachrichtigungen", tr: "Bildirimler", tw: "通知", uk: "Сповіщення"), RECT { right: bell.left, ..r(20, 11, w, 41) }, pal().text, DT_LEFT);
    wash(dc, Act::NoteQuiet, bell, bg, over, sc(15));
    SelectObject(dc, f.glyph);
    crate::status::themes::control(dc, if quiet { "\u{E7ED}" } else { "\u{EA8F}" }, bell, if quiet { pal().accent } else { pal().dim }, DT_CENTER);
    let see = notes::view(w);
    if !any {
        SelectObject(dc, f.small);
        let msg = if page.notes.is_some() { t!("Новых уведомлений нет", "No new notifications", ar: "لا توجد إشعارات جديدة", ja: "新しい通知はありません", pt: "Nenhuma notificação nova", zh: "没有新通知", es: "No hay notificaciones nuevas", de: "Keine neuen Benachrichtigungen", fr: "Aucune nouvelle notification", tr: "Yeni bildirim yok", tw: "沒有新通知", uk: "Нових сповіщень немає") } else { t!("Windows не даёт доступа к уведомлениям", "Windows does not allow reading notifications", ar: "لا يسمح Windows بقراءة الإشعارات", ja: "Windows が通知の読み取りを許可していません", pt: "O Windows não permite ler as notificações", zh: "Windows 不允许读取通知", es: "Windows no permite leer las notificaciones", de: "Windows erlaubt das Lesen der Benachrichtigungen nicht", fr: "Windows n’autorise pas la lecture des notifications", tr: "Windows bildirimlerin okunmasına izin vermiyor", tw: "Windows 不允許讀取通知", uk: "Windows не дає доступу до сповіщень") };
        text(dc, msg, RECT { bottom: see.bottom - sc(12), ..see }, pal().dim, DT_CENTER);
        return;
    }
    let clear = notes::clear_rect(w);
    wash(dc, Act::NoteClear, clear, bg, over, sc(15));
    SelectObject(dc, f.small);
    text(dc, t!("Очистить", "Clear all", ar: "مسح الكل", ja: "すべて消去", pt: "Limpar tudo", zh: "全部清除", es: "Borrar todo", de: "Alle löschen", fr: "Tout effacer", tr: "Tümünü temizle", tw: "全部清除", uk: "Очистити"), clear, pal().accent, DT_CENTER);

    let soft = grounds().0;
    let saved = SaveDC(dc);
    IntersectClipRect(dc, see.left, see.top, see.right, see.bottom);
    for row in rows {
        let (rc, hits) = place(row, w, page.at);
        if rc.bottom <= see.top || rc.top >= see.bottom { continue; }
        let at = |y: i32, h: i32| RECT { left: sc(28), top: rc.top + sc(y), right: sc(w - 28), bottom: rc.top + sc(y + h) };
        let cross = |a: Act, from: u32| {
            let Some(x) = hits.iter().find(|h| h.1 == a).map(|h| h.0) else { return };
            wash(dc, a, x, from, mix(from, pal().text, 0.12), sc(14));
            SelectObject(dc, f.gs);
            put(dc, "\u{E711}", x, see, pal().dim, MID);
        };
        match &row.part {
            Part::App { name, aumid } => {
                let (x, y) = (sc(20), (rc.top + rc.bottom) / 2);
                match local::icon(aumid) {
                    0 => {
                        SelectObject(dc, f.glyph);
                        put(dc, if local::is(row.id) { "\u{E722}" } else { "\u{EA8F}" }, RECT { left: x, right: x + sc(20), ..rc }, see, pal().accent, MID);
                    }
                    icon => { DrawIconEx(dc, x, y - sc(10), icon as HICON, sc(20), sc(20), 0, null_mut(), DI_NORMAL); }
                }
                SelectObject(dc, f.semi);
                put(dc, name, RECT { left: sc(48), right: sc(w - 52), ..rc }, see, pal().text, ONE);
                cross(Act::NoteApp(row.id), bg);
            }
            Part::Card { note, when, full, cut, title_h, body_h, pic } => {
                fill(dc, rc, soft, sc(8)); // wash() only paints while hovered
                wash(dc, Act::NoteOpen(row.id), rc, soft, mix(soft, pal().text, 0.05), sc(8));
                if *cut { wash(dc, Act::NoteFull(row.id), hits[1].0, soft, mix(soft, pal().text, 0.1), sc(13)); }
                SelectObject(dc, f.small);
                let head = at(6, 20);
                put(dc, when, head, see, pal().dim, ONE);
                if *cut {
                    let x = head.left + winrust_common::dwrite::measure_text(dc, when, 0, DT_SINGLELINE).0 + sc(6);
                    SelectObject(dc, f.gs);
                    put(dc, if *full { "\u{E70E}" } else { "\u{E70D}" }, RECT { left: x, right: x + sc(14), ..head }, see, pal().dim, MID);
                }
                let wrap = DT_LEFT | DT_WORDBREAK | DT_END_ELLIPSIS;
                SelectObject(dc, f.semi);
                let mut y = 30;
                put(dc, if note.title.is_empty() { &note.text } else { &note.title }, at(y, *title_h), see, pal().text, if *full { wrap } else { ONE });
                y += title_h;
                if *body_h > 0 {
                    SelectObject(dc, f.small);
                    put(dc, &note.body, at(y + 2, *body_h), see, pal().dim, wrap);
                    y += 2 + body_h;
                }
                if let Some((order, h)) = pic { crate::hist::paint_picture(dc, *order, at(y + 8, *h)); }
                cross(Act::Note(row.id), soft);
            }
            Part::More { hidden, open } => {
                wash(dc, Act::NoteMore(row.id), rc, bg, over, sc(14));
                SelectObject(dc, f.small);
                let label = if *open {
                    t!("Свернуть", "Show less", ar: "عرض أقل", ja: "折りたたむ", pt: "Mostrar menos", zh: "收起", es: "Ver menos", de: "Weniger anzeigen", fr: "Afficher moins", tr: "Daha az göster", tw: "顯示較少", uk: "Згорнути").to_string()
                } else {
                    tf!("Ещё уведомлений: {hidden}", "+ {hidden} more", ar: "+ {hidden} أخرى", ja: "他 {hidden} 件", pt: "+ {hidden} notificações", zh: "还有 {hidden} 条通知", es: "+ {hidden} más", de: "+ {hidden} weitere", fr: "+ {hidden} de plus", tr: "+ {hidden} bildirim", tw: "還有 {hidden} 則通知", uk: "Ще сповіщень: {hidden}")
                };
                put(dc, &label, RECT { left: sc(28), ..rc }, see, pal().accent, ONE);
            }
        }
    }
    RestoreDC(dc, saved);
    let (high, all) = (see.bottom - see.top, rows.last().map_or(0, |x| sc(x.top + x.h + 8)));
    if all > high {
        let thumb = (high * high / all).max(sc(24));
        let y = see.top + (high - thumb) * sc(page.at) / (all - high).max(1);
        fill(dc, RECT { left: sc(w - 8), top: y, right: sc(w - 5), bottom: y + thumb }, mix(bg, pal().dim, 0.6), sc(2));
    }
}
