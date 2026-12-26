//! The pop-up of new notifications: a card for each, drawn in the tip's window. A click goes to the app, × only closes it.
use super::*;
use crate::notif::{self, Note, local};
use winrust_common::dwrite::{draw_text_clipped, measure_text};

const W: i32 = 360;
const PAD: i32 = 16;
const STAY: u64 = 6000;
const WRAP: u32 = DT_LEFT | DT_WORDBREAK | DT_END_ELLIPSIS | DT_NOPREFIX;
const ONE: u32 = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX;
const MID: u32 = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;

struct Card { note: Note, title: String, body: String, rc: RECT, title_h: i32, body_h: i32, pic: Option<(u64, i32)> }

thread_local! {
    static CARDS: RefCell<Vec<Card>> = const { RefCell::new(Vec::new()) };
    static UNTIL: Cell<u64> = const { Cell::new(0) };
    static HOT: Cell<Option<(usize, bool)>> = const { Cell::new(None) }; // the card under the pointer, and whether on its ×
}

pub(crate) fn on() -> bool { CARDS.with_borrow(|c| !c.is_empty()) }

/// Something else takes the tip's window, or nothing does.
pub(crate) fn clear() { CARDS.set(Vec::new()); HOT.set(None); }

/// What is said in bold and what under it: a note without a title of its own starts with it.
fn split(n: &Note) -> (String, String) {
    if !n.title.is_empty() { return (n.title.clone(), n.body.clone()); }
    let (title, body) = n.text.trim().split_once('\n').unwrap_or((n.text.trim(), ""));
    (title.trim().into(), body.trim().into())
}

struct Fonts { semi: HFONT, small: HFONT, glyph: HFONT }

impl Fonts {
    unsafe fn new() -> Self {
        let font = |face: &str, px: i32, weight: i32| CreateFontW(-sc(px), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, wide(face).as_ptr());
        Fonts { semi: font(ui_face(), 14, 600), small: font(ui_face(), 12, 400), glyph: font(winrust_common::style::icon_face(), 12, 400) }
    }
    unsafe fn drop(self, dc: HDC, old: HGDIOBJ) {
        SelectObject(dc, old);
        [self.semi, self.small, self.glyph].iter().for_each(|&f| { DeleteObject(f); });
    }
}

unsafe fn lay(dc: HDC, notes: Vec<Note>) -> (Vec<Card>, i32) {
    let f = Fonts::new();
    let old = SelectObject(dc, f.semi);
    let (line, text_w) = (measure_text(dc, "Ag", 0, DT_SINGLELINE).1, sc(W - 2 * PAD));
    SelectObject(dc, f.small);
    let small = measure_text(dc, "Ag", 0, DT_SINGLELINE).1;
    let mut y = 0;
    let cards = notes.into_iter().map(|note| {
        let (title, body) = split(&note);
        SelectObject(dc, f.semi);
        let title_h = measure_text(dc, &title, text_w, DT_WORDBREAK | DT_NOPREFIX).1.min(2 * line);
        SelectObject(dc, f.small);
        let body_h = if body.is_empty() { 0 } else { measure_text(dc, &body, text_w, DT_WORDBREAK | DT_NOPREFIX).1.min(3 * small) };
        // only the Snipping Tool's: another one has nothing to do with what was copied then
        let pic = note.aumid.contains("ScreenSketch").then(|| crate::hist::picture_near(note.at)).flatten()
            .map(|(order, w, h)| (order, (text_w * h / w.max(1)).clamp(sc(24), sc(170))));
        let h = sc(42) + title_h + if body_h > 0 { sc(4) + body_h } else { 0 } + pic.map_or(0, |p| sc(10) + p.1) + sc(PAD);
        let rc = RECT { left: 0, top: y, right: sc(W), bottom: y + h };
        y += h;
        Card { note, title, body, rc, title_h, body_h, pic }
    }).collect();
    f.drop(dc, old);
    (cards, y)
}

fn close_rect(card: &RECT) -> RECT {
    RECT { left: card.right - sc(38), top: card.top + sc(8), right: card.right - sc(10), bottom: card.top + sc(36) }
}

/// New notifications wait in notif::FRESH.
pub(crate) unsafe fn arrived(bar: HWND) {
    let fresh: Vec<Note> = notif::FRESH.lock().unwrap().drain(..).collect();
    if fly::any_open() { return; }
    let Some(last) = fresh.last() else { return };
    island::note(&last.app, &last.text);
    let tw = TIPWND.get();
    if tw.is_null() || tip_suppressed() { return; }
    // the ones still up stay with the new ones, newest first
    let mut notes: Vec<Note> = fresh.into_iter().chain(CARDS.take().into_iter().map(|c| c.note)).collect();
    notes.truncate(notif::ROWS);
    liquid::forget(tw);
    TIP_OSD.set(None);
    set_tip_transparent(tw, false);
    shot::forget_notice(); // whatever is said now takes a screenshot's notice's place
    thumb_drop();
    TIP_BTNS.set(Vec::new());
    UNTIL.set(now_ms() + STAY);
    KillTimer(bar, 2); // a hover's tip that was about to come
    show(tw, notes);
    SetTimer(bar, 6, 250, None);
}

unsafe fn show(tw: HWND, notes: Vec<Note>) {
    let dc = GetDC(tw);
    let (cards, h) = lay(dc, notes);
    ReleaseDC(tw, dc);
    let w = sc(W);
    CARDS.set(cards);
    HOT.set(None);
    if mac() || vert() {
        place_tip(tw, w, h, tip_cx(&bar_layout(BAR.load(Relaxed) as HWND), CLOCK), 16);
    } else {
        // the corner by the clock, where the panel opens too
        SetWindowRgn(tw, CreateRoundRectRgn(0, 0, w + 1, h + 1, rr(16), rr(16)), 1);
        let x = crate::barmon::left() + crate::barmon::width() - w - sc(12);
        let y = if at_top() { crate::barmon::top() + bar_h() - bar_off() + sc(12) } else { bar_top() + bar_off() - h - sc(12) };
        SetWindowPos(tw, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
    InvalidateRect(tw, null(), 0);
}

unsafe fn close(bar: HWND) {
    clear();
    hide_tip(bar);
}

/// Timer 6 while the cards are up: they wait under the pointer and make way for a panel.
pub(crate) unsafe fn tick(bar: HWND) {
    let now = now_ms();
    if pointer_on_tip() { UNTIL.set(UNTIL.get().max(now + 1500)); } else { hover(None); }
    if fly::any_open() || now >= UNTIL.get() { close(bar); }
}

fn hover(at: Option<(i32, i32)>) {
    let inside = |r: &RECT, (x, y): (i32, i32)| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
    let hot = at.and_then(|p| CARDS.with_borrow(|c| c.iter().position(|c| inside(&c.rc, p)).map(|i| (i, inside(&close_rect(&c[i].rc), p)))));
    if HOT.replace(hot) != hot { repaint_tip(); }
}

pub(super) unsafe fn mouse(tw: HWND, msg: u32, lp: LPARAM) {
    hover(Some(super::notice::tip_xy(lp)));
    let Some((i, cross)) = HOT.get().filter(|_| msg == WM_LBUTTONUP) else { return };
    let bar = BAR.load(Relaxed) as HWND;
    let mut notes: Vec<Note> = CARDS.take().into_iter().map(|c| c.note).collect();
    let note = notes.remove(i);
    if cross && !notes.is_empty() { return show(tw, notes); }
    close(bar);
    // the bar's own ones (low battery, a tray icon's) have nothing to open
    if !cross && note.id != 0 && !notif::activate(note.id) { fly::toggle(fly::Kind::Cal); }
}

pub(super) unsafe fn paint(dc: HDC, r: RECT) {
    fill(dc, r, pal().line, sc(16));
    fill(dc, RECT { left: 1, top: 1, right: r.right - 1, bottom: r.bottom - 1 }, pal().bg, sc(16));
    SetBkMode(dc, TRANSPARENT as i32);
    let f = Fonts::new();
    let old = SelectObject(dc, f.semi);
    let put = |s: &str, rc: RECT, color: u32, flags: u32| { draw_text_clipped(dc, s, rc, rc, color, flags); };
    CARDS.with_borrow(|cards| for (i, c) in cards.iter().enumerate() {
        let hot = HOT.get().filter(|h| h.0 == i);
        let bg = if hot.is_some() { mix(pal().bg, pal().text, 0.05) } else { pal().bg };
        if hot.is_some() {
            fill(dc, RECT { left: sc(4), top: c.rc.top + sc(4), right: c.rc.right - sc(4), bottom: c.rc.bottom - sc(4) }, bg, sc(12));
        }
        let (x, right) = (sc(PAD), c.rc.right - sc(PAD));
        let head = RECT { left: x, top: c.rc.top + sc(12), right, bottom: c.rc.top + sc(32) };
        SelectObject(dc, f.glyph);
        match local::icon(&c.note.aumid) {
            0 => put("\u{EA8F}", RECT { right: x + sc(16), ..head }, pal().accent, MID),
            icon => { DrawIconEx(dc, x, head.top + sc(2), icon as HICON, sc(16), sc(16), 0, null_mut(), DI_NORMAL); }
        }
        let cross = close_rect(&c.rc);
        if hot.is_some_and(|h| h.1) { fill(dc, cross, mix(bg, pal().text, 0.1), sc(8)); }
        put("\u{E711}", cross, pal().dim, MID);
        SelectObject(dc, f.small);
        put(&c.note.app, RECT { left: x + sc(24), right: cross.left - sc(4), ..head }, pal().dim, ONE);
        let mut y = c.rc.top + sc(42);
        SelectObject(dc, f.semi);
        put(&c.title, RECT { left: x, top: y, right, bottom: y + c.title_h }, pal().text, WRAP);
        y += c.title_h;
        if c.body_h > 0 {
            SelectObject(dc, f.small);
            put(&c.body, RECT { left: x, top: y + sc(4), right, bottom: y + sc(4) + c.body_h }, pal().dim, WRAP);
            y += sc(4) + c.body_h;
        }
        if let Some((order, h)) = c.pic { crate::hist::paint_picture(dc, order, RECT { left: x, top: y + sc(10), right, bottom: y + sc(10) + h }); }
    });
    f.drop(dc, old);
}

/// For the pictures of the tests: the cards of `notes` drawn by `draw(w, h)`.
#[cfg(test)]
pub(crate) unsafe fn pretend(notes: Vec<Note>, hot: Option<(usize, bool)>, shoot: impl FnOnce(i32, i32, &dyn Fn(HDC, RECT))) {
    let dc = CreateCompatibleDC(null_mut());
    let (cards, h) = lay(dc, notes);
    DeleteDC(dc);
    CARDS.set(cards);
    HOT.set(hot);
    shoot(sc(W), h, &|dc, r| unsafe { paint(dc, r) });
    clear();
}

#[test]
fn a_note_without_a_title_starts_with_it() {
    let note = |title: &str, body: &str, text: &str| Note { title: title.into(), body: body.into(), text: text.into(), ..Default::default() };
    assert_eq!(split(&note("Marta", "Hola\n¿vienes?", "Marta Hola ¿vienes?")), ("Marta".into(), "Hola\n¿vienes?".into()));
    assert_eq!(split(&note("", "", "Sync\n3 files\nall fine")), ("Sync".into(), "3 files\nall fine".into()));
    assert_eq!(split(&note("", "", "20% left")), ("20% left".into(), String::new()));
}
