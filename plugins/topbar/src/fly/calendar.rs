//! topbar flyouts: the month grid and reminders.
//! (split out of fly.rs; shares its items through `super::*`).

use super::*;

/// January..December in the UI language; Japanese and Chinese name the month by its number (see `month_title`).
pub(super) fn month_name(m: i32) -> &'static str {
    [
        t!("Январь", "January", ar: "يناير", ja: "1月", pt: "Janeiro", zh: "1月", es: "Enero", de: "Januar", fr: "Janvier", tr: "Ocak", tw: "1月", uk: "Січень"),
        t!("Февраль", "February", ar: "فبراير", ja: "2月", pt: "Fevereiro", zh: "2月", es: "Febrero", de: "Februar", fr: "Février", tr: "Şubat", tw: "2月", uk: "Лютий"),
        t!("Март", "March", ar: "مارس", ja: "3月", pt: "Março", zh: "3月", es: "Marzo", de: "März", fr: "Mars", tr: "Mart", tw: "3月", uk: "Березень"),
        t!("Апрель", "April", ar: "أبريل", ja: "4月", pt: "Abril", zh: "4月", es: "Abril", fr: "Avril", tr: "Nisan", tw: "4月", uk: "Квітень"),
        t!("Май", "May", ar: "مايو", ja: "5月", pt: "Maio", zh: "5月", es: "Mayo", de: "Mai", fr: "Mai", tr: "Mayıs", tw: "5月", uk: "Травень"),
        t!("Июнь", "June", ar: "يونيو", ja: "6月", pt: "Junho", zh: "6月", es: "Junio", de: "Juni", fr: "Juin", tr: "Haziran", tw: "6月", uk: "Червень"),
        t!("Июль", "July", ar: "يوليو", ja: "7月", pt: "Julho", zh: "7月", es: "Julio", de: "Juli", fr: "Juillet", tr: "Temmuz", tw: "7月", uk: "Липень"),
        t!("Август", "August", ar: "أغسطس", ja: "8月", pt: "Agosto", zh: "8月", es: "Agosto", fr: "Août", tr: "Ağustos", tw: "8月", uk: "Серпень"),
        t!("Сентябрь", "September", ar: "سبتمبر", ja: "9月", pt: "Setembro", zh: "9月", es: "Septiembre", fr: "Septembre", tr: "Eylül", tw: "9月", uk: "Вересень"),
        t!("Октябрь", "October", ar: "أكتوبر", ja: "10月", pt: "Outubro", zh: "10月", es: "Octubre", de: "Oktober", fr: "Octobre", tr: "Ekim", tw: "10月", uk: "Жовтень"),
        t!("Ноябрь", "November", ar: "نوفمبر", ja: "11月", pt: "Novembro", zh: "11月", es: "Noviembre", fr: "Novembre", tr: "Kasım", tw: "11月", uk: "Листопад"),
        t!("Декабрь", "December", ar: "ديسمبر", ja: "12月", pt: "Dezembro", zh: "12月", es: "Diciembre", de: "Dezember", fr: "Décembre", tr: "Aralık", tw: "12月", uk: "Грудень"),
    ][(m.clamp(1, 12) - 1) as usize]
}

/// The calendar header: "Сентябрь 2026", "2026年9月".
pub(super) fn month_title(y: i32, m: i32) -> String {
    match winrust_common::lang!() {
        winrust_common::Lang::Ja | winrust_common::Lang::Zh | winrust_common::Lang::ZhTw => format!("{y}年{m}月"),
        _ => format!("{} {y}", month_name(m)),
    }
}

/// Weekday initials of the calendar's first row, Monday first.
pub(super) fn weekday_initials() -> [&'static str; 7] {
    [
        t!("Пн", "Mo", ar: "ا", ja: "月", pt: "seg", zh: "一", es: "Lu", fr: "Lu", tr: "Pt", tw: "一", uk: "Пн"),
        t!("Вт", "Tu", ar: "ث", ja: "火", pt: "ter", zh: "二", es: "Ma", de: "Di", fr: "Ma", tr: "Sa", tw: "二", uk: "Вт"),
        t!("Ср", "We", ar: "ر", ja: "水", pt: "qua", zh: "三", es: "Mi", de: "Mi", fr: "Me", tr: "Ça", tw: "三", uk: "Ср"),
        t!("Чт", "Th", ar: "خ", ja: "木", pt: "qui", zh: "四", es: "Ju", de: "Do", fr: "Je", tr: "Pe", tw: "四", uk: "Чт"),
        t!("Пт", "Fr", ar: "ج", ja: "金", pt: "sex", zh: "五", es: "Vi", fr: "Ve", tr: "Cu", tw: "五", uk: "Пт"),
        t!("Сб", "Sa", ar: "س", ja: "土", pt: "sáb", zh: "六", es: "Sá", tr: "Ct", tw: "六", uk: "Сб"),
        t!("Вс", "Su", ar: "أ", ja: "日", pt: "dom", zh: "日", es: "Do", de: "So", fr: "Di", tr: "Pz", tw: "日", uk: "Нд"),
    ]
}

/// Monday-first column of the 1st, and the days in month `m` of year `y`.
pub(super) fn cal_grid(y: i32, m: i32) -> (i32, i32) {
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let yy = if m < 3 { y - 1 } else { y };
    let first = ((yy + yy / 4 - yy / 100 + yy / 400 + t[m as usize - 1] + 1) % 7 + 6) % 7;
    let dim = match m {
        2 => if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 29 } else { 28 },
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (first, dim)
}

/// Compare local calendar dates, not elapsed hours across a clock change.
pub(super) fn day_distance(today: (i32, i32, i32), picked: (i32, i32, i32)) -> Option<String> {
    let serial = |(y, m, d)| crate::lunar::days_from_civil(y, m as u32, d as u32);
    let delta = serial(picked) - serial(today);
    let n = delta.abs();
    match delta.cmp(&0) {
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Greater => Some(tf!("Дней до даты: {n}", "Days ahead: {n}", ar: "بعد أيام: {n}",
            ja: "あと{n}日", pt: "Dias restantes: {n}", zh: "距今天还有 {n} 天", tw: "距今天還有 {n} 天",
            cs: "Zbývá dní: {n}", es: "Días restantes: {n}", de: "Tage bis dahin: {n}", fr: "Jours restants : {n}",
            tr: "Kalan gün: {n}", ko: "오늘부터 {n}일 후", uk: "Днів до дати: {n}")),
        std::cmp::Ordering::Less => Some(tf!("Дней назад: {n}", "Days ago: {n}", ar: "قبل أيام: {n}",
            ja: "{n}日前", pt: "Dias atrás: {n}", zh: "距今天已过 {n} 天", tw: "距今天已過 {n} 天",
            cs: "Uplynulo dní: {n}", es: "Días transcurridos: {n}", de: "Tage zuvor: {n}", fr: "Jours écoulés : {n}",
            tr: "Geçen gün: {n}", ko: "오늘부터 {n}일 전", uk: "Днів тому: {n}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_distance_counts_civil_days_in_both_directions() {
        let leap = (2024, 2, 29);
        assert_eq!(day_distance(leap, leap), None);
        assert_eq!(day_distance((2024, 2, 28), (2024, 3, 1)).as_deref(), Some("Дней до даты: 2"));
        assert_eq!(day_distance((2024, 3, 1), leap).as_deref(), Some("Дней назад: 1"));
        assert_eq!(day_distance((2025, 1, 1), (2024, 12, 31)).as_deref(), Some("Дней назад: 1"));
        assert_eq!(day_distance((2023, 12, 31), (2024, 12, 31)).as_deref(), Some("Дней до даты: 366"));
    }
}

/// The day the reminders are for: the one clicked in the month, else today.
pub(super) fn pick_day() -> (i32, i32, i32) {
    let p = SELDAY.get();
    if p.0 == 0 { let n = crate::rem::now(); (n.0, n.1, n.2) } else { p }
}

/// The heading over the reminders: the picked day, with its name or kind when the user's file marks it. The name needs the
/// room of the word "Reminders".
pub(super) fn day_heading(picked: (i32, i32, i32), day: Option<&crate::days::Day>) -> String {
    let month = month_title(picked.0, picked.1);
    let date = match winrust_common::lang!() {
        winrust_common::Lang::Ja | winrust_common::Lang::Zh | winrust_common::Lang::ZhTw => format!("{month}{}日", picked.2),
        _ => format!("{} {month}", picked.2),
    };
    let Some(day) = day else {
        return format!("{} · {date}", t!("Напоминания", "Reminders", ar: "التذكيرات", ja: "リマインダー", pt: "Lembretes", zh: "提醒", es: "Recordatorios", tw: "提醒", uk: "Нагадування", fr: "Rappels", de: "Erinnerungen", tr: "Anımsatıcılar"));
    };
    let kind = if day.off {
        t!("Выходной", "Day off", ar: "يوم عطلة", ja: "休日", pt: "Dia de folga", zh: "休息日", es: "Día libre", de: "Freier Tag", fr: "Jour chômé", tr: "Tatil günü", tw: "休假日", ko: "쉬는 날", uk: "Вихідний")
    } else {
        t!("Рабочий день", "Working day", ar: "يوم عمل", ja: "出勤日", pt: "Dia útil", zh: "工作日", es: "Día laborable", de: "Arbeitstag", fr: "Jour travaillé", tr: "İş günü", tw: "上班日", ko: "근무일", uk: "Робочий день")
    };
    format!("{date} · {}", if day.label.is_empty() { kind } else { &day.label })
}

/// The input pill, its Add button, and the delete button of reminder row `i`.
pub(super) fn rem_input(w: i32) -> RECT { r(16, rem_y() + 38, w - 130, rem_y() + 68) }

pub(super) fn rem_add(w: i32) -> RECT { r(w - 90, rem_y() + 38, w - 16, rem_y() + 68) }

pub(super) fn rem_del(w: i32, i: i32) -> RECT { r(w - 44, rem_y() + 74 + 30 * i, w - 18, rem_y() + 100 + 30 * i) }

/// The repeat button at the right of the title: its glyph alone, or how the reminder being typed repeats.
pub(super) fn rem_every(w: i32) -> RECT { r(if every_label(REM_EVERY.get()).is_empty() { w - 44 } else { w - 122 }, rem_y() + 6, w - 16, rem_y() + 34) }

pub(super) fn every_label(e: crate::rem::Every) -> &'static str {
    use crate::rem::Every;
    match e {
        Every::Once => "",
        Every::Day => t!("Ежедневно", "Daily", ar: "يوميًا", ja: "毎日", pt: "Diário", zh: "每天", es: "Diario", de: "Täglich", fr: "Chaque jour", tr: "Her gün", tw: "每天", ko: "매일", uk: "Щодня"),
        Every::Week => t!("Еженедельно", "Weekly", ar: "أسبوعيًا", ja: "毎週", pt: "Semanal", zh: "每周", es: "Semanal", de: "Wöchentlich", fr: "Chaque semaine", tr: "Her hafta", tw: "每週", ko: "매주", uk: "Щотижня"),
        Every::Month(_) => t!("Ежемесячно", "Monthly", ar: "شهريًا", ja: "毎月", pt: "Mensal", zh: "每月", es: "Mensual", de: "Monatlich", fr: "Chaque mois", tr: "Her ay", tw: "每月", ko: "매월", uk: "Щомісяця"),
    }
}

/// Adds what is typed as a reminder for the picked day (Enter / the Add button).
pub(super) fn rem_commit() {
    let text = REM_TEXT.take();
    let now = crate::rem::now();
    match crate::rem::parse(&text, pick_day(), now).map(|r| crate::rem::repeating(r, REM_EVERY.get(), now)) {
        // a time already gone would fire at once and vanish: refuse it and say so
        Some(r) if r.at <= now => {
            REM_TEXT.set(text);
            REM_PAST.set(true);
        }
        Some(r) => {
            REM_EVERY.set(crate::rem::Every::Once);
            crate::rem::add(r);
        }
        None => {
            REM_PAST.set(crate::rem::bad_time(&text));
            REM_TEXT.set(text);
        }
    }
}

/// The lunar label locale: Some(false) for Simplified Chinese, Some(true) for
/// Traditional Chinese, None when the UI language should not show lunar dates.
pub(super) fn lunar_ui() -> Option<bool> {
    match winrust_common::lang!() {
        winrust_common::Lang::Zh => Some(false),
        winrust_common::Lang::ZhTw => Some(true),
        _ => None,
    }
}

/// The lunar label under solar day d of month (y, m): "十三", or "闰六月" on a lunar month's 1st.
pub(super) fn lunar_day(y: i32, m: i32, d: i32, traditional: bool) -> Option<String> {
    let l = crate::lunar::from_solar(y, m as u32, d as u32)?;
    Some(crate::lunar::cell_label(&l, traditional))
}

/// Today's full lunar date, shown in the header while the current month is open.
pub(super) fn lunar_today(y: i32, m: i32, traditional: bool) -> Option<String> {
    let n = crate::rem::now();
    if (n.0, n.1) != (y, m) { return None; }
    let l = crate::lunar::from_solar(n.0, n.1 as u32, n.2 as u32)?;
    Some(crate::lunar::full_label(&l, traditional))
}

// Match the buttons, reminder dots and notifications to the same visible page.
// A mouse move only searches the prepared hit list, even during the opening slide.
#[derive(Default, PartialEq)]
pub(super) struct CalendarPage {
    month: (i32, i32),
    today: (i32, i32, i32),
    picked: (i32, i32, i32),
    mini: bool,
    scale: i32,
    every: crate::rem::Every,
    pub(super) marks: u32,
    pub(super) days: Vec<crate::days::Day>, // the shown month's marked days (topbar-days.txt)
    pub(super) picked_day: Option<crate::days::Day>,
    pub(super) reminders: (Vec<crate::rem::Rem>, usize, usize), // `rem_rows::in_view`
    pub(super) notes: Option<Rc<Vec<notes::Row>>>,
    pub(super) list_h: i32, // of the notifications in view
    pub(super) at: i32, // how far they are scrolled
    pub(super) folded: bool,
    pub(super) rem_rows: i32, // room for the fullest day of the month, so that picking a day moves nothing
}

thread_local! {
    static PAGE: RefCell<Rc<CalendarPage>> = RefCell::default();
    static HITS: RefCell<Vec<(RECT, Act)>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn calendar_page() -> Rc<CalendarPage> {
    PAGE.with_borrow(Rc::clone)
}

pub(super) fn reset_notes() {
    notes::reset();
    rem_rows::reset();
}

/// Where the parts of the panel start, from its top: the notifications, the month, the reminders. The month alone has only itself.
pub(super) fn month_y() -> i32 { if CAL_MINI.get() { 0 } else { notes::HEAD + calendar_page().list_h + 8 } }
pub(super) fn rem_y() -> i32 { month_y() + if CAL_MINI.get() { CAL_H } else { notes::month_h() } }
fn rem_h(rows: i32) -> i32 { 80 + 30 * rows }
pub(super) fn cal_h() -> i32 { rem_y() + rem_h(calendar_page().rem_rows) }

/// The buttons at the right of the month's title, from the left: before, after, fold. Folded, only the last one.
pub(super) fn month_button(i: i32) -> RECT { r(CAL_PW - 120 + 36 * i, month_y() + 9, CAL_PW - 88 + 36 * i, month_y() + 41) }

/// The wheel message has screen coordinates. Only the reminders and the notifications take it.
pub(super) unsafe fn wheel_notes(hw: HWND, mut pt: POINT, delta: i16) {
    if !rem_rows::wheel(hw, pt, delta) && !CAL_MINI.get() && ScreenToClient(hw, &mut pt) != 0 {
        notes::wheel(hw, pt, delta);
    }
}

pub(super) fn refresh_calendar() -> bool {
    let n = crate::rem::now();
    let picked = pick_day();
    let month = CAL.get();
    let mini = CAL_MINI.get();
    let marks = crate::rem::marked_days(month);
    let most = (1..=31).filter(|d| marks & (1 << d) != 0).map(|d| (month.0, month.1, d)).chain([picked]).map(|d| crate::rem::on_day(d).len()).max();
    let rem_rows = most.unwrap_or(0).min(REM_ROWS) as i32;
    let notes = if mini { None } else {
        crate::notif::local::looked();
        crate::notif::LIST.lock().unwrap().as_ref().map(|list| notes::rows(list))
    };
    let shown = notes.as_ref().map(|n| n.as_slice()).unwrap_or_default();
    let list_h = notes::list_h(shown, 8 + notes::month_h() + rem_h(rem_rows));
    let at = notes::scroll(shown, list_h);
    let next = CalendarPage {
        month, today: (n.0, n.1, n.2), picked, mini, scale: sc(96),
        every: REM_EVERY.get(),
        marks,
        days: crate::days::of_month(month),
        picked_day: crate::days::on(picked),
        reminders: if mini { Default::default() } else { rem_rows::in_view(picked) },
        notes, list_h, at, rem_rows, folded: notes::folded(),
    };
    if *calendar_page() == next { return false; }
    PAGE.set(Rc::new(next));
    HITS.set(rects(Kind::Cal));
    true
}

pub(super) fn calendar_hit(x: i32, y: i32) -> Option<(RECT, Act)> {
    if !CAL_MINI.get() {
        let preset = quick_time::hit(x, y);
        if quick_time::open() || preset.is_some() { return preset; }
    }
    HITS.with_borrow(|v| v.iter().rev().copied().find(|(r, _)| x >= r.left && x < r.right && y >= r.top && y < r.bottom))
}

pub(super) unsafe fn hover_calendar(hw: HWND) {
    resize_state_panel(hw, Kind::Cal); // what came or went may have changed the height
    let mut pt = POINT::default();
    if GetCursorPos(&mut pt) != 0 && ScreenToClient(hw, &mut pt) != 0 {
        let item = calendar_hit(pt.x, pt.y).map(|hit| hit.1);
        if OVER.replace(item) != item {
            InvalidateRect(hw, null(), 0);
        }
    }
}

#[cfg(test)]
mod scroll_tests {
    use super::day_heading;

    #[test]
    fn heading_names_only_a_day_from_the_file() {
        let mut day = crate::days::Day { date: (2026, 10, 1), off: true, label: "National Day".into() };
        assert_eq!(day_heading(day.date, None), "Напоминания · 1 Октябрь 2026");
        assert_eq!(day_heading(day.date, Some(&day)), "1 Октябрь 2026 · National Day");
        day.label.clear();
        assert_eq!(day_heading(day.date, Some(&day)), "1 Октябрь 2026 · Выходной");
        day.off = false;
        assert_eq!(day_heading(day.date, Some(&day)), "1 Октябрь 2026 · Рабочий день");
    }
}
