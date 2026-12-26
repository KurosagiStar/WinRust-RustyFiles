//! Which tray icons another monitor's bar shows: the main bar's until some are chosen for it.

use super::*;
use super::monitors::invalidate;

/// topbar-tray-monitors.txt: one "left,top<TAB>icon key" line per icon kept on a monitor.
pub(super) fn kept(file: &str, monitor: [i32; 4]) -> Vec<String> {
    let id = format!("{},{}\t", monitor[0], monitor[1]);
    file.lines().filter_map(|l| l.strip_prefix(&id)).map(str::to_string).collect()
}

pub(super) fn flipped(file: &str, monitor: [i32; 4], key: &str) -> String {
    let line = format!("{},{}\t{key}", monitor[0], monitor[1]);
    let mut v: Vec<&str> = file.lines().filter(|l| *l != line).collect();
    if v.len() == file.lines().count() {
        v.push(&line);
    }
    v.join("\n")
}

/// `file` with this monitor's own choice in it, beginning as the icons it shows (`keys`). The line without a key keeps the
/// choice when every icon is taken off.
pub(super) fn chosen(file: String, monitor: [i32; 4], keys: &[String]) -> String {
    if !kept(&file, monitor).is_empty() { return file; }
    let mut seen = vec![""];
    keys.iter().for_each(|k| if !seen.contains(&k.as_str()) { seen.push(k) });
    seen.iter().fold(file, |f, k| flipped(&f, monitor, k))
}

fn tray_file() -> PathBuf {
    appdata_file("topbar-tray-monitors.txt")
}

thread_local! {
    pub(super) static KEPT: RefCell<Option<String>> = const { RefCell::new(None) }; // the file, read once: paint asks all the time
}

fn kept_file() -> String {
    KEPT.with_borrow_mut(|k| k.get_or_insert_with(|| std::fs::read_to_string(tray_file()).unwrap_or_default()).clone())
}

pub(super) fn monitor_of(hwnd: HWND) -> [i32; 4] {
    bars().into_iter().find(|b| b.0 == hwnd).map_or([0; 4], |b| b.1)
}

/// Indices into TAPPS of the running icons this bar shows: the main bar's until some are chosen for this monitor.
pub(super) fn icons(hwnd: HWND) -> Vec<usize> {
    let monitor = monitor_of(hwnd);
    let keys = kept(&kept_file(), monitor);
    if keys.is_empty() { return crate::bar_idx(); }
    TAPPS.with_borrow(|t| (0..t.len()).filter(|&i| !t[i].hidden && keys.contains(&t[i].key)).collect())
}

pub(super) unsafe fn choose(hwnd: HWND) {
    let monitor = monitor_of(hwnd);
    let on = icons(hwnd);
    let keys: Vec<String> = TAPPS.with_borrow(|t| on.iter().map(|&i| t[i].key.clone()).collect());
    let all: Vec<(String, String)> = TAPPS.with_borrow(|t| t.iter().filter(|x| !x.hidden).map(|x| (x.key.clone(), x.tip.lines().next().unwrap_or("").trim().to_string())).collect());
    let items = all.iter().map(|(key, tip)| fly::MItem::new(if tip.is_empty() { key.clone() } else { tip.clone() }).on(keys.contains(key))).collect();
    let head = (null_mut(), "\u{E7F4}", t!("Значки на этом мониторе", "Icons on this monitor", ja: "このモニターのアイコン", pt: "Ícones neste monitor", zh: "此显示器上的图标", es: "Iconos en este monitor", de: "Symbole auf diesem Monitor", fr: "Icônes sur cet écran", tr: "Bu ekrandaki simgeler", tw: "此顯示器上的圖示", uk: "Значки на цьому моніторі", ar: "الأيقونات على هذه الشاشة").to_string(), t!("Нажмите, чтобы показать или убрать", "Click to show or hide", ja: "クリックで表示 / 非表示", pt: "Clique para mostrar ou ocultar", zh: "点击显示或隐藏", es: "Haz clic para mostrar u ocultar", de: "Klicken zum Ein- oder Ausblenden", fr: "Cliquez pour afficher ou masquer", tr: "Göstermek veya gizlemek için tıklayın", tw: "按一下以顯示或隱藏", uk: "Натисніть, щоб показати або сховати", ar: "انقر للإظهار أو الإخفاء").to_string());
    let mut b: RECT = zeroed();
    GetWindowRect(hwnd, &mut b);
    fly::menu(if vert() { (b.top + b.bottom) / 2 } else { (b.left + b.right) / 2 }, Some(head), items, move |i| {
        if let Some((key, _)) = all.get(i) {
            let new = flipped(&chosen(kept_file(), monitor, &keys), monitor, key);
            let _ = std::fs::write(tray_file(), &new);
            KEPT.set(Some(new));
            invalidate();
        }
    });
    fly::move_to_bar(fly::Kind::Menu, hwnd, at_top());
}
