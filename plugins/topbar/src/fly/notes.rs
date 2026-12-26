//! The notifications in the calendar's panel: grouped by app, the newest of each in view and the others one click away.
//! Rows are laid out once per change; drawing and hit testing share them.
use super::*;
use crate::notif::Note;

pub(super) const HEAD: i32 = 52; // the title over the list
const EMPTY: i32 = 64;
const FOLD_H: i32 = 48; // the month folded to its title
const LINE: i32 = 16;
const PIC_H: i32 = 150;

#[derive(PartialEq)]
pub(super) enum Part {
    App { name: String, aumid: String },
    Card { note: Note, when: String, full: bool, cut: bool, title_h: i32, body_h: i32, pic: Option<(u64, i32)> },
    More { hidden: usize, open: bool },
}

/// `id` is the notification's; for an app's title and its "more" link, the app's newest one's.
#[derive(PartialEq)]
pub(super) struct Row { pub id: u32, pub top: i32, pub h: i32, pub part: Part }

#[derive(Clone, PartialEq)]
struct Key { list: Vec<Note>, open: Vec<String>, reading: Option<u32>, scale: u32, face: &'static str, pics: Vec<Option<(u64, i32, i32)>>, day: (i32, i32, i32) }

thread_local! {
    static OPEN: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) }; // the apps whose notifications are all shown
    static LAST: RefCell<Option<(Key, Rc<Vec<Row>>)>> = const { RefCell::new(None) };
    static WHEEL: Cell<i32> = const { Cell::new(0) };
}

/// Whose it is: the app's id, or its name where Windows gives no id.
fn owner(n: &Note) -> &str { if n.aumid.is_empty() { &n.app } else { &n.aumid } }

/// The width of the text inside a card, logical px.
fn text_w() -> i32 { CAL_PW - 2 * 28 }

/// `measure(text, title)`: the wrapped height in logical px.
fn build(k: &Key, when: impl Fn(i64) -> String, mut measure: impl FnMut(&str, bool) -> i32) -> Vec<Row> {
    let mut groups: Vec<(&str, Vec<usize>)> = vec![];
    for (i, n) in k.list.iter().enumerate() {
        match groups.iter_mut().find(|g| g.0 == owner(n)) {
            Some(g) => g.1.push(i),
            None => groups.push((owner(n), vec![i])),
        }
    }
    let (mut rows, mut y) = (vec![], 0);
    let mut add = |id: u32, h: i32, gap: i32, part: Part| { rows.push(Row { id, top: y, h, part }); y += h + gap; };
    for (who, notes) in groups {
        let first = &k.list[notes[0]];
        let open = k.open.iter().any(|o| o == who);
        add(first.id, 30, 4, Part::App { name: first.app.clone(), aumid: first.aumid.clone() });
        for &i in notes.iter().take(if open { usize::MAX } else { 1 }) {
            let n = &k.list[i];
            // a toast without a title of its own: its text takes the place
            let (title, body) = if n.title.is_empty() { (&n.text, &n.body) } else { (&n.title, &n.body) };
            let (th, bh) = (measure(title, true), measure(body, false));
            let full = k.reading == Some(n.id);
            let (title_h, body_h) = if full { (th, bh) } else { (th.min(LINE + 2), bh.min(2 * LINE)) };
            let pic = k.pics[i].map(|(order, w, h)| (order, (text_w() * h / w.max(1)).clamp(24, PIC_H)));
            let h = 30 + title_h + if body_h > 0 { 2 + body_h } else { 0 } + pic.map_or(0, |p| 8 + p.1) + 12;
            add(n.id, h, 6, Part::Card { note: n.clone(), when: when(n.at), full, cut: full || th > title_h || bh > body_h, title_h, body_h, pic });
        }
        if notes.len() > 1 { add(first.id, 28, 4, Part::More { hidden: notes.len() - 1, open }); }
    }
    rows
}

/// The time of today's ones, the date of older ones, as Windows writes them.
fn when(at: i64) -> String {
    unsafe {
        let ticks = (at + 11_644_473_600) * 10_000_000;
        let ft = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
        let (mut utc, mut st): (SYSTEMTIME, SYSTEMTIME) = zeroed();
        if at <= 0 || FileTimeToSystemTime(&ft, &mut utc) == 0 || windows_sys::Win32::System::Time::SystemTimeToTzSpecificLocalTime(null(), &utc, &mut st) == 0 { return String::new(); }
        let n = crate::rem::now();
        let mut b = [0u16; 80];
        let len = if (st.wYear as i32, st.wMonth as i32, st.wDay as i32) == (n.0, n.1, n.2) {
            GetTimeFormatW(0x0400, 2, &st, null(), b.as_mut_ptr(), 80) // TIME_NOSECONDS
        } else {
            GetDateFormatW(0x0400, 1, &st, null(), b.as_mut_ptr(), 80) // DATE_SHORTDATE
        };
        String::from_utf16_lossy(&b[..len.max(1) as usize - 1])
    }
}

/// The rows of `list` as it is now.
pub(super) fn rows(list: &[Note]) -> Rc<Vec<Row>> {
    if READING.get().is_some_and(|id| !list.iter().any(|n| n.id == id)) { READING.set(None); }
    let n = crate::rem::now();
    // only a screenshot's: any other notification has nothing to do with what was copied then
    let pics = list.iter().map(|n| (crate::notif::local::is(n.id) || n.aumid.contains("ScreenSketch")).then(|| crate::hist::picture_near(n.at)).flatten()).collect();
    let key = Key { list: list.to_vec(), open: OPEN.with_borrow(Vec::clone), reading: READING.get(), scale: crate::SCALE.get().to_bits(), face: ui_face(), pics, day: (n.0, n.1, n.2) };
    if let Some(rows) = LAST.with_borrow(|l| l.as_ref().filter(|l| l.0 == key).map(|l| l.1.clone())) { return rows; }
    let rows = unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let font = |px: i32, weight: i32| CreateFontW(-sc(px), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, wide(key.face).as_ptr());
        let (semi, small) = (font(13, 600), font(12, 400));
        let old = SelectObject(dc, semi);
        let rows = build(&key, when, |s, title| {
            SelectObject(dc, if title { semi } else { small });
            let h = winrust_common::dwrite::measure_text(dc, s, sc(text_w()), DT_WORDBREAK | DT_NOPREFIX).1;
            (h as f32 / crate::SCALE.get()).ceil() as i32
        });
        SelectObject(dc, old);
        DeleteObject(semi);
        DeleteObject(small);
        DeleteDC(dc);
        Rc::new(rows)
    };
    LAST.set(Some((key, rows.clone())));
    rows
}

fn content(rows: &[Row]) -> i32 { rows.last().map_or(EMPTY, |r| r.top + r.h + 8) }

/// The height of the list in the panel: all of it, as long as the month and the reminders fit on the screen below it.
pub(super) fn list_h(rows: &[Row], rest: i32) -> i32 {
    let screen = match crate::barmon::height() { h if h > 0 => h, _ => 1080 };
    let room = ((screen - if crate::vert() { 0 } else { crate::bar_h() }) as f32 / crate::SCALE.get()) as i32 - 24;
    content(rows).min((room - HEAD - rest).clamp(EMPTY, 620))
}

pub(super) fn folded() -> bool { crate::opt(crate::Opt::CalFolded) != 0 }

/// The height of the month in the panel.
pub(super) fn month_h() -> i32 { if folded() { FOLD_H } else { CAL_H } }

/// Where the list is seen through.
pub(super) fn view(w: i32) -> RECT { r(0, HEAD, w, HEAD + calendar_page().list_h) }

/// How far the list is scrolled, logical px.
pub(super) fn scroll(rows: &[Row], list_h: i32) -> i32 {
    let at = NOTE_SCROLL.get().clamp(0, (content(rows) - list_h).max(0));
    NOTE_SCROLL.set(at);
    at
}

pub(super) fn reset() {
    NOTE_SCROLL.set(0);
    WHEEL.set(0);
    READING.set(None);
    OPEN.take();
}

pub(super) fn clear_rect(w: i32) -> RECT { r(w - 118, 11, w - 12, 41) }
pub(super) fn quiet_rect(w: i32, any: bool) -> RECT { if any { r(w - 152, 11, w - 120, 41) } else { r(w - 44, 11, w - 12, 41) } }

/// A row in the panel, and what a click does there: the ground first, the small buttons over it after.
pub(super) fn place(row: &Row, w: i32, at: i32) -> (RECT, Vec<(RECT, Act)>) {
    let (t, b) = (HEAD + row.top - at, HEAD + row.top - at + row.h);
    let id = row.id;
    match &row.part {
        Part::App { .. } => (r(16, t, w - 16, b), vec![(r(w - 48, t + 1, w - 20, t + 29), Act::NoteApp(id))]),
        Part::Card { cut, .. } => {
            let mut hits = vec![(r(16, t, w - 16, b), Act::NoteOpen(id))];
            if *cut { hits.push((r(20, t + 3, 130, t + 29), Act::NoteFull(id))); }
            hits.push((r(w - 48, t + 3, w - 20, t + 29), Act::Note(id)));
            (hits[0].0, hits)
        }
        Part::More { .. } => (r(16, t, 230, b), vec![(r(16, t, 230, b), Act::NoteMore(id))]),
    }
}

/// Everything in view that can be clicked.
pub(super) fn hits(w: i32) -> Vec<(RECT, Act)> {
    let page = calendar_page();
    let mut v = vec![];
    let any = page.notes.as_ref().is_some_and(|n| !n.is_empty());
    v.push((quiet_rect(w, any), Act::NoteQuiet));
    if let Some(rows) = page.notes.as_ref().filter(|_| any) {
        v.push((clear_rect(w), Act::NoteClear));
        let see = view(w);
        for (rc, a) in rows.iter().flat_map(|row| place(row, w, page.at).1) {
            let rc = RECT { top: rc.top.max(see.top), bottom: rc.bottom.min(see.bottom), ..rc };
            if rc.bottom > rc.top { v.push((rc, a)); }
        }
    }
    v
}

/// The ids of the app that `id` belongs to.
fn family(id: u32) -> (String, Vec<u32>) {
    let list = crate::notif::LIST.lock().unwrap();
    let who = list.iter().flatten().find(|n| n.id == id).map(|n| owner(n).to_string()).unwrap_or_default();
    let ids = list.iter().flatten().filter(|n| owner(n) == who).map(|n| n.id).collect();
    (who, ids)
}

pub(super) unsafe fn act(a: Act) {
    match a {
        Act::Note(id) => crate::notif::dismiss(vec![id]),
        Act::NoteApp(id) => crate::notif::dismiss(family(id).1),
        Act::NoteMore(id) => {
            let who = family(id).0;
            OPEN.with_borrow_mut(|o| match o.iter().position(|x| *x == who) {
                Some(i) => { o.remove(i); }
                None => o.push(who),
            });
        }
        Act::NoteFull(id) => READING.set((READING.get() != Some(id)).then_some(id)),
        Act::NoteOpen(id) => {
            crate::notif::mark_seen(id);
            if crate::notif::activate(id) {
                crate::notif::dismiss(vec![id]);
                close();
            } else {
                act(Act::NoteFull(id)); // no window to go to: at least all of its text
            }
        }
        Act::NoteClear => crate::notif::clear(),
        Act::NoteQuiet => crate::quiet::toggle(),
        _ => {}
    }
}

/// The wheel at a point of the panel.
pub(super) unsafe fn wheel(hw: HWND, pt: POINT, delta: i16) {
    let see = view(CAL_PW);
    if pt.x < see.left || pt.x >= see.right || pt.y < see.top || pt.y >= see.bottom { return; }
    let mut rem = WHEEL.get();
    let px = wheel_scroll_px(&mut rem, delta, 56);
    WHEEL.set(rem);
    if px == 0 { return; }
    NOTE_SCROLL.set(NOTE_SCROLL.get() - px);
    if refresh_calendar() {
        hover_calendar(hw);
        InvalidateRect(hw, null(), 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(list: Vec<Note>) -> Key {
        Key { pics: vec![None; list.len()], list, open: vec![], reading: None, scale: 0, face: "", day: (0, 0, 0) }
    }

    fn note(id: u32, app: &str) -> Note { Note { id, app: app.into(), title: "t".into(), body: "b".into(), ..Default::default() } }

    fn shape(k: &Key) -> Vec<(char, u32)> {
        let rows = build(k, |_| String::new(), |_, _| 100);
        assert!(rows.windows(2).all(|w| w[0].top + w[0].h <= w[1].top)); // nothing over another
        rows.iter().map(|r| (match r.part { Part::App { .. } => 'a', Part::Card { .. } => 'c', Part::More { .. } => 'm' }, r.id)).collect()
    }

    #[test]
    fn an_app_shows_its_newest_and_unfolds_the_rest() {
        let mut k = key(vec![note(9, "Mail"), note(8, "Chat"), note(7, "Mail")]);
        assert_eq!(shape(&k), [('a', 9), ('c', 9), ('m', 9), ('a', 8), ('c', 8)]);
        k.open = vec!["Mail".into()];
        assert_eq!(shape(&k), [('a', 9), ('c', 9), ('c', 7), ('m', 9), ('a', 8), ('c', 8)]);
    }

    #[test]
    fn a_long_text_is_cut_until_it_is_read() {
        let mut k = key(vec![note(1, "Mail")]);
        let h = |k: &Key| build(k, |_| String::new(), |_, _| 100)[1].h;
        let short = h(&k);
        k.reading = Some(1);
        assert!(h(&k) > short + 100);
        k.pics = vec![Some((1, 1920, 1080))];
        assert!(h(&k) > short + 200);
    }
}
