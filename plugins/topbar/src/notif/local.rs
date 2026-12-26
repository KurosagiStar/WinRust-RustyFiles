//! Beside Windows' own list: the screenshots the bar took itself, which notifications have not been looked at yet, and the
//! icons of the apps they come from.
use super::{LIST, Note};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed}};
use std::time::{SystemTime, UNIX_EPOCH};
use winrust_common::t;

const FIRST: u32 = 0xF000_0000; // the bar's own ids; Windows counts its up from 1
const KEEP: usize = 8;

static OWN: Mutex<Vec<Note>> = Mutex::new(Vec::new());
static VIEWED: Mutex<Option<HashSet<u32>>> = Mutex::new(None);
static UNREAD: AtomicUsize = AtomicUsize::new(0);
static ICONS: Mutex<Option<HashMap<String, isize>>> = Mutex::new(None); // app id -> HICON, 0: it has none

pub fn is(id: u32) -> bool { id >= FIRST }

pub fn now() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }

/// A screenshot was taken: `path` is its file, empty when it is only on the clipboard.
pub fn shot(path: &str) {
    static NEXT: AtomicU32 = AtomicU32::new(FIRST);
    let title = t!("Скриншот сделан", "Screenshot taken", ar: "التُقطت لقطة الشاشة", ja: "スクリーンショットを撮りました", pt: "Captura de tela feita", tw: "已擷取螢幕畫面", zh: "已截图", es: "Captura realizada", uk: "Знімок екрана зроблено", fr: "Capture d’écran effectuée", de: "Bildschirmfoto aufgenommen", tr: "Ekran görüntüsü alındı").to_string();
    let body = std::path::Path::new(path).file_name().unwrap_or_default().to_string_lossy().into_owned();
    let note = Note {
        id: NEXT.fetch_add(1, Relaxed), aumid: String::new(),
        app: t!("Скриншоты", "Screenshots", ar: "لقطات الشاشة", ja: "スクリーンショット", pt: "Capturas de tela", tw: "螢幕擷取畫面", zh: "屏幕截图", es: "Capturas de pantalla", uk: "Знімки екрана", fr: "Captures d’écran", de: "Screenshots", tr: "Ekran görüntüleri").into(),
        text: title.clone(), title, body, at: now(), file: path.into(),
    };
    let mut list = LIST.lock().unwrap();
    {
        let mut own = OWN.lock().unwrap();
        own.insert(0, note.clone());
        own.truncate(KEEP);
    }
    list.get_or_insert_default().insert(0, note);
    count(list.as_deref());
}

/// Windows' list with the bar's own ones, newest first. None (not allowed to read) stays None without any.
pub(super) fn merge(read: Option<Vec<Note>>) -> Option<Vec<Note>> {
    let own = OWN.lock().unwrap();
    if own.is_empty() { return read; }
    let mut all = read.unwrap_or_default();
    all.extend(own.iter().cloned());
    all.sort_by_key(|n| std::cmp::Reverse(n.at)); // stable: Windows' own order within one second
    Some(all)
}

pub(super) fn forget(ids: &[u32]) { OWN.lock().unwrap().retain(|n| !ids.contains(&n.id)); }

fn unread_of(viewed: &mut HashSet<u32>, list: &[Note]) -> usize {
    viewed.retain(|id| list.iter().any(|n| n.id == *id));
    list.len() - viewed.len()
}

/// The list changed.
pub(super) fn count(list: Option<&[Note]>) {
    UNREAD.store(unread_of(VIEWED.lock().unwrap().get_or_insert_default(), list.unwrap_or_default()), Relaxed);
}

/// The panel shows the list: nothing in it is new any more.
pub fn looked() {
    let list = LIST.lock().unwrap();
    *VIEWED.lock().unwrap() = Some(list.iter().flatten().map(|n| n.id).collect());
    UNREAD.store(0, Relaxed);
}

/// The number on the bell.
pub fn unread() -> usize { UNREAD.load(Relaxed) }

/// Loads what is missing. Slow (the shell draws them), so only in the thread that reads for an open panel.
pub(super) fn load_icons() {
    let ids: HashSet<String> = LIST.lock().unwrap().iter().flatten().map(|n| n.aumid.clone()).filter(|a| !a.is_empty()).collect();
    for id in ids {
        if ICONS.lock().unwrap().as_ref().is_some_and(|m| m.contains_key(&id)) { continue; }
        let icon = unsafe { crate::apps::item_icon(&format!(r"shell:AppsFolder\{id}"), 48) } as isize;
        ICONS.lock().unwrap().get_or_insert_default().insert(id, icon);
    }
}

pub fn icon(aumid: &str) -> isize { ICONS.lock().unwrap().as_ref().and_then(|m| m.get(aumid).copied()).unwrap_or(0) }

#[test]
fn only_what_was_not_looked_at_counts() {
    let list = |ids: &[u32]| ids.iter().map(|&id| Note { id, ..Default::default() }).collect::<Vec<_>>();
    let mut viewed = HashSet::from([1, 2]);
    assert_eq!(unread_of(&mut viewed, &list(&[3, 2, 1])), 1);
    assert_eq!(unread_of(&mut viewed, &list(&[3, 2])), 1); // one that was looked at is gone
    assert_eq!(unread_of(&mut viewed, &[]), 0);
    assert!(viewed.is_empty() && is(FIRST) && !is(70_000));
}
