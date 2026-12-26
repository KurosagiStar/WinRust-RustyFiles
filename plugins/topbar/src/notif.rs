//! The notifications under the calendar (#126): Windows keeps them, UserNotificationListener reads and dismisses them.
//! The calls wait, so they run in a thread; the flyout paints the last answer.
use std::collections::HashSet;
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering::{Acquire, Relaxed, Release}}};
use std::time::{Duration, Instant, SystemTime};
use windows::UI::Notifications::{KnownNotificationBindings, Management::UserNotificationListener, Management::UserNotificationListenerAccessStatus, NotificationKinds, UserNotification};

pub mod local; mod seen; use seen::*;

#[derive(Clone, Default, PartialEq)]
pub struct Note {
    pub id: u32,
    pub aumid: String,
    pub app: String,
    pub text: String, // all of it in one line, for the pop-up
    pub title: String,
    pub body: String,
    pub at: i64, // when it came, in seconds since 1970
    pub file: String, // of the bar's own ones: what a click opens
}

impl Note {
    /// For the pop-up: the title over the text.
    pub fn lines(&self) -> String {
        if self.title.is_empty() { self.text.clone() } else { format!("{}\n{}", self.title, self.body).trim_end().to_string() }
    }
}

/// How many come up at once.
pub const ROWS: usize = 3;

/// None: not read yet or Windows does not let us.
pub static LIST: Mutex<Option<Vec<Note>>> = Mutex::new(None);

/// How many notification jobs are in flight. Timer ticks start only when it is 0; forced actions (`opened`, `dismiss`,
/// `clear`) always add one, so a tick never runs beside a forced read and the last job to finish clears busy.
struct Busy(AtomicUsize);

/// Releases one in-flight slot when the job ends or is dropped because the thread could not start.
struct BusyGuard(&'static AtomicUsize);

impl Busy {
    const fn new() -> Self { Self(AtomicUsize::new(0)) }

    /// For a timer tick: `None` while any job is in flight, without changing the count.
    fn try_enter(&'static self) -> Option<BusyGuard> {
        self.0.compare_exchange(0, 1, Acquire, Relaxed).ok()?;
        Some(BusyGuard(&self.0))
    }

    /// For a forced read, even while another job is still running.
    fn enter(&'static self) -> BusyGuard {
        self.0.fetch_add(1, Acquire);
        BusyGuard(&self.0)
    }
}

impl Drop for BusyGuard {
    fn drop(&mut self) { self.0.fetch_sub(1, Release); }
}

static BUSY: Busy = Busy::new();

/// One line out of a toast's text elements.
fn one_line(parts: &[String]) -> String {
    parts.iter().flat_map(|p| p.split_whitespace()).collect::<Vec<_>>().join(" ")
}

fn note(n: &UserNotification) -> windows::core::Result<Note> {
    let texts = n.Notification()?.Visual()?.GetBinding(&KnownNotificationBindings::ToastGeneric()?)?.GetTextElements()?;
    let parts: Vec<String> = texts.into_iter().filter_map(|t| t.Text().ok().map(|s| s.to_string())).collect();
    let app = n.AppInfo().and_then(|a| a.DisplayInfo()).and_then(|d| d.DisplayName()).map(|s| s.to_string()).unwrap_or_default();
    let aumid = n.AppInfo().and_then(|a| a.AppUserModelId()).map(|s| s.to_string()).unwrap_or_default();
    let title = parts.first().map(|t| one_line(std::slice::from_ref(t))).unwrap_or_default();
    let body = parts.iter().skip(1).map(|p| p.trim()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("\n");
    let at = n.CreationTime().map_or(0, |t| t.UniversalTime / 10_000_000 - 11_644_473_600);
    Ok(Note { id: n.Id()?, aumid, app, text: one_line(&parts), title, body, at, file: String::new() })
}

fn read() -> windows::core::Result<Option<Vec<Note>>> {
    let l = UserNotificationListener::Current()?;
    if l.GetAccessStatus()? != UserNotificationListenerAccessStatus::Allowed {
        return Ok(None);
    }
    let all = l.GetNotificationsAsync(NotificationKinds::Toast)?.join()?;
    let mut v: Vec<Note> = all.into_iter().filter_map(|n| note(&n).ok()).collect();
    v.reverse(); // newest first
    Ok(Some(v))
}

// GetNotificationsAsync can make WpnUserService rewrite hundreds of MiB even
// when no toast changed. Use timestamps and sizes as hints only, never read the DB.
type Stamp = [Option<(SystemTime, u64)>; 2];

fn stamp() -> Stamp {
    let Some(root) = std::env::var_os("LOCALAPPDATA") else { return [None; 2] };
    let dir = std::path::PathBuf::from(root).join(r"Microsoft\Windows\Notifications");
    ["wpndatabase.db", "wpndatabase.db-wal"].map(|name| {
        let file = dir.join(name).metadata().ok()?;
        Some((file.modified().ok()?, file.len()))
    })
}

struct Snapshot {
    files: Stamp,
    at: Instant,
    delay: Duration,
}

impl Snapshot {
    fn due(&self, files: Stamp, age: Duration) -> bool {
        age >= Duration::from_secs(600) || (files != self.files && age >= self.delay)
    }

    fn next_delay(last: Option<&Self>, unchanged: bool) -> Duration {
        match last {
            Some(s) if unchanged => (s.delay * 2).min(Duration::from_secs(30)),
            _ => Duration::from_secs(4),
        }
    }
}

fn refresh_list(force: bool) {
    static LAST: Mutex<Option<Snapshot>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap();
    if !force && last.as_ref().is_some_and(|s| !s.due(stamp(), s.at.elapsed())) {
        return;
    }
    let next = local::merge(read().ok().flatten());
    let mut list = LIST.lock().unwrap();
    // Back off unrelated writes. Sample after enumeration to ignore our own writes.
    let delay = Snapshot::next_delay(last.as_ref(), *list == next);
    *list = next;
    local::count(list.as_deref());
    *last = Some(Snapshot { files: stamp(), at: Instant::now(), delay });
}

/// Timer ticks share a cache. Opening the calendar and user actions force a read.
fn run(f: Option<Box<dyn FnOnce(&UserNotificationListener) + Send>>, force: bool) {
    let guard = if force {
        BUSY.enter()
    } else {
        let Some(guard) = BUSY.try_enter() else { return };
        guard
    };
    crate::shared::spawn(move || {
        let _busy = guard;
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        if let Some(f) = f {
            if let Ok(l) = UserNotificationListener::Current() {
                f(&l);
            }
        }
        refresh_list(force);
        remember_list();
        local::load_icons();
    });
}

pub fn refresh() { run(None, false); }

pub fn opened() {
    remember_list();
    run(None, true);
}

/// Notifications that came since the last look, for the bar's pop-up.
pub static FRESH: Mutex<Vec<Note>> = Mutex::new(Vec::new());
static SEEN: Mutex<Option<Seen>> = Mutex::new(None);

fn record_seen(seen: &mut Option<Seen>, ids: &[u32]) {
    if let Some(s) = seen.as_mut() {
        for &id in ids {
            s.remember_recent(id);
        }
    }
}

/// Records every notification currently listed in Calendar as seen so a later poll does not re-pop them.
fn remember_listed(seen: &mut Option<Seen>, now: &[Note]) { let _ = fresh(seen, now); }

fn remember_list() {
    if let Some(v) = LIST.lock().unwrap().as_ref() { remember_listed(&mut SEEN.lock().unwrap(), v); }
}

/// Records an opened notification as seen immediately, initializing from the listed panel items if needed.
fn mark_seen_in(seen: &mut Option<Seen>, listed: Option<&[Note]>, id: u32) {
    if seen.is_none() && let Some(now) = listed { remember_listed(seen, now); }
    seen.get_or_insert_with(Seen::default).remember_recent(id);
}

pub fn mark_seen(id: u32) {
    let list = LIST.lock().unwrap();
    mark_seen_in(&mut SEEN.lock().unwrap(), list.as_deref(), id);
}

/// What is new in `now`; the first look only remembers.
/// Live IDs stay tracked in full, and vanished IDs stay remembered up to `MAX_SEEN`
/// (in last-seen order) so transient gaps or disappear/reappear cycles do not re-toast.
fn fresh(seen: &mut Option<Seen>, now: &[Note]) -> Vec<Note> {
    let new_live: HashSet<u32> = now.iter().map(|n| n.id).collect();
    match seen.as_mut() {
        None => {
            *seen = Some(Seen { live: new_live, ..Seen::default() });
            Vec::new()
        }
        Some(s) => {
            let new: Vec<Note> = now.iter().filter(|n| !s.live.contains(&n.id) && !s.recent_set.contains(&n.id)).cloned().collect();
            for n in now {
                s.take_recent(n.id);
            }
            let old_live = std::mem::replace(&mut s.live, new_live);
            for id in old_live {
                if !s.live.contains(&id) {
                    s.remember_recent(id);
                }
            }
            new
        }
    }
}

/// Whether a pop-up may show now: not over a game, a presentation, in quiet hours or under "Do not disturb".
pub fn welcome() -> bool {
    let mut quns = 0;
    !crate::quiet::on() && unsafe { windows_sys::Win32::UI::Shell::SHQueryUserNotificationState(&mut quns) < 0 || quns == 5 } // QUNS_ACCEPTS_NOTIFICATIONS
}

/// Looks for new notifications and, with `pop`, tells the bar; nothing pops up over a game, a presentation, in quiet hours
/// or with "Do not disturb" on: the list has it all the same.
// shortcut: asked every 4 s; Windows gives its own event only to packaged apps
pub fn poll(pop: bool) {
    let Some(guard) = BUSY.try_enter() else { return };
    crate::shared::spawn(move || {
        let _busy = guard;
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        refresh_list(false);
        let new = LIST.lock().unwrap().as_ref().map(|v| fresh(&mut SEEN.lock().unwrap(), v)); // also without `pop`: what came meanwhile is no news later
        if let Some(new) = new {
            let new: Vec<Note> = new.into_iter().filter(|n| !local::is(n.id)).collect(); // the bar said those itself
            if pop && !new.is_empty() && welcome() {
                FRESH.lock().unwrap().extend(new.into_iter().take(ROWS));
                unsafe { windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(super::BAR.load(Relaxed) as _, super::TOAST, 0, 0) };
            }
        }
    });
}

// UserNotificationListener exposes the source app ID, not a toast activation callback.
// Only a confirmed match to an existing taskbar window may take focus.
fn same_app(source: &str, window: &str) -> bool {
    !source.is_empty() && source.eq_ignore_ascii_case(window)
}

pub fn activate(id: u32) -> bool {
    // a notification of the bar itself opens what it is about
    if let Some(file) = LIST.lock().unwrap().iter().flatten().find(|n| n.id == id && !n.file.is_empty()).map(|n| n.file.clone()) {
        unsafe { crate::open(&crate::wide(&file)) };
        return true;
    }
    let source = LIST.lock().unwrap().iter().flatten().find(|n| n.id == id).map(|n| n.aumid.clone());
    let Some(source) = source.filter(|s| !s.is_empty()) else { return false };
    let wins: Vec<_> = crate::BTNS.with_borrow(|b| b.iter().flat_map(|b| b.wins.iter().copied()).collect());
    for w in wins {
        unsafe {
            if windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(w) != 0
                && same_app(&source, &crate::buttons::win_meta(w).0) {
                winrust_common::fg::force_restore(w);
                return windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() == w;
            }
        }
    }
    false
}

pub fn dismiss(ids: Vec<u32>) {
    if let Some(v) = LIST.lock().unwrap().as_mut() {
        v.retain(|n| !ids.contains(&n.id)); // the rows go at once; the read after corrects it
        local::count(Some(v));
    }
    local::forget(&ids);
    record_seen(&mut SEEN.lock().unwrap(), &ids);
    run(Some(Box::new(move |l| ids.into_iter().filter(|&id| !local::is(id)).for_each(|id| _ = l.RemoveNotification(id)))), true);
}

pub fn clear() {
    let ids: Vec<u32> = LIST.lock().unwrap().as_mut().map(|v| v.drain(..).map(|n| n.id).collect()).unwrap_or_default();
    local::count(None);
    local::forget(&ids);
    record_seen(&mut SEEN.lock().unwrap(), &ids);
    run(Some(Box::new(move |l| {
        let _ = l.ClearNotifications(); // fails for an unpackaged app like this one: they came back on the next look (#315)
        for id in ids {
            let _ = l.RemoveNotification(id);
        }
    })), true);
}

#[cfg(test)]
mod tests;
