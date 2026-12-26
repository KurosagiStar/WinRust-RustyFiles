//! topbar flyouts: the sound page: the outputs, and the volume of every app that plays sound. Windows is asked on a thread
//! of its own; the changes go there too, the last one of a drag wins.

use super::*;
use std::sync::mpsc;
use windows::Win32::Media::Audio::{
    AudioSessionStateExpired, DEVICE_STATE_ACTIVE, IAudioSessionControl2, IAudioSessionManager2, ISimpleAudioVolume,
};
use winrust_common::audio;

/// One app: all its processes and sessions under one slider. `exe` is empty for Windows' own sounds.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct App {
    pub exe: String,
    pub name: String,
    pub vol: i32,
    pub muted: bool,
    pub icon: isize,
}

#[derive(Default)]
pub(super) struct Sounds {
    pub outs: Vec<audio::Dev>,
    pub apps: Vec<App>,
    pub ready: bool,
}

thread_local! {
    pub(super) static SOUNDS: RefCell<Sounds> = RefCell::default();
    pub(super) static READ: RefCell<ReadSlot<Sounds>> = const { RefCell::new(ReadSlot::new()) };
    pub(super) static HELD: Cell<usize> = const { Cell::new(0) }; // the app whose slider is dragged (DRAG == 3)
}

/// The icons read so far, by exe: a page opened again does not make them anew.
static ICONS_OF: Mutex<Vec<(String, isize)>> = Mutex::new(Vec::new());

pub(super) fn forget() {
    SOUNDS.take();
}

pub(super) fn apply(s: Sounds) {
    SOUNDS.set(s);
}

// ---- Windows ----

unsafe fn sessions() -> Vec<IAudioSessionControl2> {
    let Ok(all) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL).and_then(|e| e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)) else { return vec![] };
    let mut v = vec![];
    for d in (0..all.GetCount().unwrap_or(0)).filter_map(|i| all.Item(i).ok()) {
        let Ok(list) = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None).and_then(|m| m.GetSessionEnumerator()) else { continue };
        v.extend((0..list.GetCount().unwrap_or(0)).filter_map(|i| list.GetSession(i).ok()?.cast::<IAudioSessionControl2>().ok()));
    }
    v.retain(|s| s.GetState().is_ok_and(|s| s != AudioSessionStateExpired));
    v
}

/// The program of a session, "" for the system sounds. None: it cannot be asked (gone, or a protected process).
unsafe fn exe_of_session(s: &IAudioSessionControl2) -> Option<String> {
    if s.IsSystemSoundsSession().0 == 0 {
        return Some(String::new());
    }
    let p = OpenProcess(0x1000, 0, s.GetProcessId().ok()?); // PROCESS_QUERY_LIMITED_INFORMATION
    if p.is_null() {
        return None;
    }
    let (mut b, mut n) = ([0u16; 520], 520u32);
    let ok = QueryFullProcessImageNameW(p, 0, b.as_mut_ptr(), &mut n);
    CloseHandle(p);
    (ok != 0).then(|| String::from_utf16_lossy(&b[..n as usize]))
}

unsafe fn icon_of_exe(exe: &str) -> isize {
    if exe.is_empty() {
        return 0;
    }
    let known = |v: &Vec<(String, isize)>| v.iter().find(|i| i.0 == exe).map(|i| i.1);
    if let Some(i) = ICONS_OF.lock().ok().and_then(|v| known(&v)) {
        return i;
    }
    let icon = crate::apps::item_icon(exe, 48) as isize;
    if let Ok(mut v) = ICONS_OF.lock() { v.push((exe.to_string(), icon)); }
    icon
}

pub(super) fn read() -> Sounds {
    unsafe {
        let _ = CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
        let mut apps: Vec<App> = vec![];
        for s in sessions() {
            let (Some(exe), Ok(v)) = (exe_of_session(&s), s.cast::<ISimpleAudioVolume>()) else { continue };
            if apps.iter().any(|a| a.exe.eq_ignore_ascii_case(&exe)) {
                continue;
            }
            let name = if exe.is_empty() { draw::system_sounds().to_string() } else { crate::mac::app_name(&exe) };
            let vol = (v.GetMasterVolume().unwrap_or(1.0) * 100.0).round() as i32;
            apps.push(App { name, vol, muted: v.GetMute().is_ok_and(|m| m.as_bool()), icon: icon_of_exe(&exe), exe });
        }
        sorted(&mut apps);
        Sounds { outs: audio::devices(false), apps, ready: true }
    }
}

/// By name, Windows' own sounds last.
fn sorted(apps: &mut [App]) {
    apps.sort_by_key(|a| (a.exe.is_empty(), a.name.to_lowercase()));
}

enum Change { Volume(i32), Mute(bool) }

/// Sends a change of the app to the thread that makes them. A newer volume of the same app replaces the one waiting.
fn send(exe: &str, change: Change) {
    static TO: OnceLock<Mutex<mpsc::Sender<(String, Change)>>> = OnceLock::new();
    let to = TO.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<(String, Change)>();
        _ = crate::shared::spawn(move || unsafe {
            let _ = CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
            let mut next = rx.recv().ok();
            while let Some((exe, change)) = next.take() {
                let after = rx.try_recv().ok();
                let old = matches!((&change, &after), (Change::Volume(_), Some((e, Change::Volume(_)))) if *e == exe);
                if !old {
                    for s in sessions().iter().filter(|s| exe_of_session(s).is_some_and(|e| e.eq_ignore_ascii_case(&exe))) {
                        let Ok(v) = s.cast::<ISimpleAudioVolume>() else { continue };
                        let _ = match change {
                            Change::Volume(p) => v.SetMasterVolume(p as f32 / 100.0, null()),
                            Change::Mute(m) => v.SetMute(m, null()),
                        };
                    }
                }
                next = after.or_else(|| rx.recv().ok());
            }
        });
        Mutex::new(tx)
    });
    if let Ok(tx) = to.lock() { _ = tx.send((exe.to_string(), change)); }
}

// ---- what the page does ----

fn set(i: usize, change: impl FnOnce(&mut App) -> Option<Change>) -> bool {
    READ.with_borrow_mut(ReadSlot::invalidate); // an answer from before this change would undo it on the screen
    let sent = SOUNDS.with_borrow_mut(|s| s.apps.get_mut(i).and_then(|a| Some((change(a)?, a.exe.clone()))));
    sent.map(|(c, exe)| send(&exe, c)).is_some()
}

fn volume(i: usize, to: impl FnOnce(i32) -> i32) -> bool {
    let mut unmute = false;
    let moved = set(i, |a| {
        let v = to(a.vol).clamp(0, 100);
        unmute = a.muted && v > 0;
        (v != a.vol).then(|| { a.vol = v; Change::Volume(v) })
    });
    if moved && unmute { mute(i); }
    moved
}

pub(super) fn slide(i: usize, x: i32, rect: RECT) -> bool {
    let (left, len) = (rect.left + sc(8), rect.right - rect.left - sc(16 + SL_PCT_W));
    volume(i, |_| crate::slider::volume_at(-1, x, left, len).0)
}

pub(super) fn step(i: usize, by: i32) {
    volume(i, |v| v + by);
}

pub(super) fn mute(i: usize) {
    set(i, |a| { a.muted = !a.muted; Some(Change::Mute(a.muted)) });
}

/// Makes output `i` the one Windows plays on.
pub(super) unsafe fn choose(i: usize) {
    let id = SOUNDS.with_borrow(|s| s.outs.get(i).filter(|d| !d.default).map(|d| d.id.clone()));
    let Some(id) = id else { return };
    if audio::set_default(&id) {
        SOUNDS.with_borrow_mut(|s| s.outs.iter_mut().for_each(|d| d.default = d.id == id));
        read_volume();
    } else {
        NOTE.set(output_failed().into());
    }
    READ.with_borrow_mut(ReadSlot::refresh);
    deliver_reads(FH.get(), Kind::Sound);
}

// ---- places ----

pub(super) const OUT_H: i32 = 44;
pub(super) const APP_H: i32 = 54;

/// Tops of the parts of the page, in logical px.
pub(super) struct Places {
    pub outs: i32,
    pub apps: i32, // the first app's row; its caption is 26 above
    pub shown: usize, // how many apps there is room for
    pub height: i32,
}

pub(super) fn layout() -> Places {
    let (outs, apps) = SOUNDS.with_borrow(|s| (s.outs.len(), s.apps.len()));
    let room = match BAR_ROOM.get() { 0 => unsafe { crate::pop_room() }, r => r };
    places(outs, apps, (room as f32 / sc(100).max(1) as f32 * 100.0) as i32)
}

fn places(outs: usize, apps: usize, room: i32) -> Places {
    let first = 64 + Q_ROW + 12;
    let list = first + OUT_H * outs.max(1) as i32 + 12 + 26;
    let shown = apps.min(((room - list - 56) / APP_H).max(1) as usize);
    Places { outs: first, apps: list, shown, height: list + APP_H * shown.max(1) as i32 + 8 + 48 }
}

pub(super) fn rects(w: i32, h: i32) -> Vec<(RECT, Act)> {
    let p = layout();
    let mut v = page::head(w, None, None);
    v.push((r(12, 64 + 4, 44, 64 + 36), Act::Mute));
    v.push((r(46, 64, w - 16, 64 + Q_ROW), Act::VolSlide));
    let outs = SOUNDS.with_borrow(|s| s.outs.len()) as i32;
    v.extend((0..outs).map(|i| (r(20, p.outs + OUT_H * i, w - 20, p.outs + OUT_H * (i + 1)), Act::SoundOut(i as usize))));
    for i in 0..p.shown as i32 {
        let t = p.apps + APP_H * i;
        v.push((r(20, t + 7, 60, t + 47), Act::AppMute(i as usize)));
        v.push((r(62, t + 20, w - 16, t + 50), Act::AppVol(i as usize)));
    }
    v.push((r(12, h - 44, w - 12, h - 8), Act::Settings("ms-settings:sound")));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_shows_the_apps_there_is_room_for() {
        let p = places(2, 3, 900);
        assert_eq!((p.outs, p.apps, p.shown), (116, 116 + 88 + 38, 3));
        assert_eq!(p.height, p.apps + 3 * APP_H + 56);
        let small = places(2, 30, 640);
        assert!(small.height <= 640 && small.height + APP_H > 640, "{}", small.height);
        // nothing read yet: room for one line in each list
        assert_eq!(places(0, 0, 900).height, places(1, 1, 900).height);
    }

    #[test]
    fn system_sounds_come_last() {
        let app = |exe: &str, name: &str| App { exe: exe.into(), name: name.into(), vol: 50, muted: false, icon: 0 };
        let mut v = vec![app("", "A system"), app("s.exe", "spotify"), app("c.exe", "Chrome")];
        sorted(&mut v);
        assert_eq!(v.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["Chrome", "spotify", "A system"]);
    }

    #[test]
    #[ignore = "reads the live sound devices"]
    fn reads_the_live_sound() {
        let s = read();
        println!("{:?} {:?}", s.outs.iter().map(|d| (&d.name, d.default)).collect::<Vec<_>>(), s.apps);
        assert!(s.ready);
    }
}
