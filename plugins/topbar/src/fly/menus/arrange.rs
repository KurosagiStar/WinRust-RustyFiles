//! The rows of Start's right click menus that place a pin: a step to either side, to the front, into a folder and out of it.

use super::*;
use super::app::{Mark, Popup};
use crate::start_pins::{PinLayout, StartItem};

// Ids of the rows; the folders and the apps to make one with count up from theirs.
const FRONT: usize = 20;
const LEFT: usize = 21;
const RIGHT: usize = 22;
const OUT: usize = 23;
const INTO: usize = 1000;
const WITH: usize = 2000;

pub(super) struct Arrange { before: PinLayout, item: usize, member: Option<usize> }

impl Arrange {
    /// None: the app is not among the pins.
    pub(super) fn of_app(path: &str) -> Option<Self> {
        let before = lock_pins().clone();
        let (item, member) = before.items.iter().enumerate().find_map(|(i, it)| match it {
            StartItem::App(p) => same_start_app(p, path).then_some((i, None)),
            StartItem::Group { apps, .. } => apps.iter().position(|p| same_start_app(p, path)).map(|m| (i, Some(m))),
        })?;
        Some(Self { before, item, member })
    }

    pub(super) unsafe fn add(&self, m: &mut Popup) {
        let (at, len) = match (self.member, self.before.items.get(self.item)) {
            (Some(at), Some(StartItem::Group { apps, .. })) => (at, apps.len()),
            _ => (self.item, self.before.items.len()),
        };
        let app = matches!(self.before.items.get(self.item), Some(StartItem::App(_)));
        if app && at > 0 { m.add(FRONT, t!("Переместить в начало", "Move to front", ar: "نقل إلى المقدمة", ja: "先頭に移動", pt: "Mover para o início", zh: "移到最前面", es: "Mover al principio", de: "An den Anfang", fr: "Déplacer au début", tr: "Başa taşı", tw: "移到最前面", uk: "Перемістити на початок"), Mark::Glyph("\u{E74A}")); }
        if at > 0 { m.add(LEFT, t!("Переместить влево", "Move left", ar: "نقل إلى اليسار", ja: "左に移動", pt: "Mover para a esquerda", zh: "左移", es: "Mover a la izquierda", de: "Nach links", fr: "Déplacer à gauche", tr: "Sola taşı", tw: "左移", ko: "왼쪽으로 이동", uk: "Перемістити ліворуч"), Mark::Glyph("\u{E72B}")); }
        if at + 1 < len { m.add(RIGHT, t!("Переместить вправо", "Move right", ar: "نقل إلى اليمين", ja: "右に移動", pt: "Mover para a direita", zh: "右移", es: "Mover a la derecha", de: "Nach rechts", fr: "Déplacer à droite", tr: "Sağa taşı", tw: "右移", ko: "오른쪽으로 이동", uk: "Перемістити праворуч"), Mark::Glyph("\u{E72A}")); }
        if self.member.is_some() {
            m.add(OUT, t!("Убрать из папки", "Remove from folder", ar: "إزالة من المجلد", ja: "フォルダーから削除", pt: "Remover da pasta", zh: "从文件夹中移除", es: "Quitar de la carpeta", de: "Aus Ordner entfernen", fr: "Retirer du dossier", tr: "Klasörden çıkar", tw: "從資料夾移除", ko: "폴더에서 제거", uk: "Прибрати з папки"), Mark::Glyph("\u{E8DE}"));
        }
        if !app { return; }
        // a folder holds two apps or more (the file of pins drops a folder of one), so a new one starts with another pin
        let (mut folders, mut apps) = (vec![], vec![]);
        let known = lock_apps();
        for (i, it) in self.before.items.iter().enumerate() {
            match it {
                StartItem::Group { name, .. } => folders.push((INTO + i, name.clone())),
                StartItem::App(p) if i != self.item => apps.push((WITH + i, app_name_for_path(&known, p))),
                StartItem::App(_) => {}
            }
        }
        drop(known);
        m.sub(&apps, t!("Создать папку с", "New folder with", ar: "مجلد جديد مع", ja: "新しいフォルダーを作成", pt: "Nova pasta com", zh: "新建文件夹，包含", es: "Crear una carpeta con", de: "Neuer Ordner mit", fr: "Nouveau dossier avec", tr: "Şununla yeni klasör", tw: "新增資料夾，包含", ko: "함께 새 폴더 만들기", uk: "Створити папку з"), Mark::Glyph("\u{E8F4}"));
        m.sub(&folders, t!("Переместить в папку", "Move to folder", ar: "نقل إلى مجلد", ja: "フォルダーに移動", pt: "Mover para a pasta", zh: "移到文件夹", es: "Mover a la carpeta", de: "In Ordner verschieben", fr: "Déplacer vers le dossier", tr: "Klasöre taşı", tw: "移至資料夾", ko: "폴더로 이동", uk: "Перемістити до папки"), Mark::Glyph("\u{E8DE}"));
    }

    /// Does what row `id` says. False: the row is not one of these.
    pub(super) unsafe fn run(&self, hw: HWND, id: usize) -> bool {
        if !(FRONT..=OUT).contains(&id) && id < INTO { return false; }
        let mut open_new = None;
        {
            let mut pins = lock_pins();
            if *pins != self.before { return true; } // they changed under the open menu: the places it named are gone
            let changed = match id {
                FRONT => pins.reorder_top(self.item, 0),
                LEFT => pins.step(self.item, self.member, -1),
                RIGHT => pins.step(self.item, self.member, 1),
                OUT => self.member.is_some_and(|m| pins.ungroup_item(self.item, m, None)),
                _ => {
                    let to = if id >= WITH { id - WITH } else { id - INTO };
                    let made = pins.drop_on_top(self.item, to, default_group_name());
                    if id >= WITH { open_new = made; }
                    made.is_some()
                }
            };
            if changed { save_pins(&pins); }
        }
        settle_open_group(hw);
        if let Some(i) = open_new { open_pin_group_at(i); } // so that it can be named
        clamp_start_scroll(size(Kind::Start).0);
        InvalidateRect(hw, null(), 0);
        true
    }
}

/// The right click menu of a folder of pins.
pub(in crate::fly) unsafe fn pin_group_menu(hw: HWND, item: usize, x: i32, y: i32) {
    let place = Arrange { before: lock_pins().clone(), item, member: None };
    let Some(mut m) = Popup::new() else { return };
    place.add(&mut m);
    let id = m.track(hw, x, y);
    drop(m);
    place.run(hw, id);
}
