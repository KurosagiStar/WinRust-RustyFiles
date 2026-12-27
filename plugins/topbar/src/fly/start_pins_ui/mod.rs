//! topbar flyouts: Start pinned-page layout, drag-and-drop sorting, open Pinned Group overlay, and inline rename.
//! (split out of fly.rs and start.rs to keep module boundaries clean).

use super::*;

pub(super) const START_HEADER_H: i32 = 64; // its text is centred 39 down
pub(super) const PIN_H: i32 = 84; // with Start 832 wide a tile is 96 x 84, as in Windows 11
pub(super) const LIST_H: i32 = 40;
const RECENT_H: i32 = 64;
pub(super) const LETTER_H: i32 = 52;
pub(super) const SECTION_GAP: i32 = 8;
/// Tiles across, the margin beside them, and the one beside the list's rows (their icons stand under the headings).
pub(super) const PIN_COLS: usize = 8;
pub(super) const GRID_X: i32 = 32;
pub(super) const ROW_X: i32 = 51;
pub(super) const GROUP_COLS: usize = 4;
pub(super) const GROUP_CARD_W: i32 = 448;
pub(super) const GROUP_TITLE_H: i32 = 92;
pub(super) const GROUP_PAD: i32 = 32;
const GROUP_ROWS: i32 = 3; // as many as Windows' card shows, however few the apps
pub(super) const TILE_GLIDE_MS: f32 = 220.0;
pub(super) const CARET_TIMER_ID: usize = 9;

#[derive(Clone, Copy)]
pub(super) struct OpenPinGroup {
    pub(super) idx: usize,
    pub(super) scroll_row: usize,
    pub(super) sel: usize,
    pub(super) marked: bool, // an arrow was pressed: until then `sel` (what Enter opens) is not shown
}

#[derive(Clone)]
pub(super) struct GroupRename {
    pub(super) buf: String,
    pub(super) cursor: usize,
    pub(super) anchor: usize,
    pub(super) dragging: bool,
}

impl GroupRename {
    pub(super) fn sel_range(&self) -> (usize, usize) {
        let len = self.buf.chars().count();
        let (a, c) = (self.anchor.min(len), self.cursor.min(len));
        (a.min(c), a.max(c))
    }

    pub(super) fn has_sel(&self) -> bool {
        let (lo, hi) = self.sel_range();
        lo < hi
    }

    pub(super) fn delete_sel(&mut self) -> bool {
        let (lo, hi) = self.sel_range();
        if lo >= hi {
            return false;
        }
        let (lb, hb) = (char_byte_idx(&self.buf, lo), char_byte_idx(&self.buf, hi));
        self.buf.drain(lb..hb);
        self.cursor = lo;
        self.anchor = lo;
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PinDragSrc {
    Top(usize),
    Member { group: usize, member: usize },
}

#[derive(Clone, Copy)]
pub(super) struct PinDrag {
    pub(super) src: PinDragSrc,
    pub(super) down: (i32, i32),
    pub(super) cur: (i32, i32),
    pub(super) active: bool,
    pub(super) dirty: bool,
}

thread_local! {
    pub(super) static SCROLL_Y: Cell<i32> = const { Cell::new(0) };
    pub(super) static OPEN_PIN_GROUP: Cell<Option<OpenPinGroup>> = const { Cell::new(None) };
    pub(super) static GROUP_RENAME: RefCell<Option<GroupRename>> = const { RefCell::new(None) };
    pub(super) static PIN_DRAG: Cell<Option<PinDrag>> = const { Cell::new(None) };
    pub(super) static TILE_GLIDE: RefCell<HashMap<String, (f32, f32, std::time::Instant)>> = RefCell::new(HashMap::new());
    pub(super) static CARET_ON: Cell<bool> = const { Cell::new(true) };
}

pub(super) fn lock_pins() -> std::sync::MutexGuard<'static, crate::start_pins::PinLayout> {
    PIN_LAYOUT.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn lock_apps() -> std::sync::MutexGuard<'static, Vec<AppEntry>> {
    APPS.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn lock_open_group() -> std::sync::MutexGuard<'static, String> {
    OPEN_GROUP.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn default_group_name() -> &'static str {
    t!(
        "Новая папка",
        "New folder", ar: "مجلد جديد",
        ja: "新しいフォルダー",
        pt: "Nova pasta",
        zh: "新建文件夹",
        cs: "Nová složka",
        es: "Nueva carpeta",
        de: "Neuer Ordner",
        fr: "Nouveau dossier",
        tr: "Yeni klasör",
        tw: "新增資料夾",
        ko: "새 폴더", uk: "Нова папка"
    )
}

#[derive(Clone)]
pub(super) enum StartNode {
    SectionHeader { text: &'static str, top: i32 },
    LetterHeader { label: String, top: i32, bottom: i32 },
    PinTile { idx: usize, left: i32, top: i32, right: i32, bottom: i32 },
    AppRow { idx: usize, left: i32, top: i32, right: i32, bottom: i32, tile: bool },
}

pub(super) struct StartLayout {
    pub(super) nodes: Vec<StartNode>,
    pub(super) filtered: Vec<usize>,
    pub(super) content_h: i32,
    pub(super) pin_count: usize,
    pub(super) recent_count: usize,
    pub(super) horizontal_recent: bool,
    pub(super) app_count: usize,
    pub(super) all_grid: bool,
}


mod drag;
mod drag_drop;
mod group;
mod layout;
mod letters;
mod nav;
mod rename;

pub(in crate::fly) use letters::{INDEX, close_letters, go_letter, letter_rects, letters_open, paint_letters};
use layout::{all_heading, start_vp_h};
pub(in crate::fly) use layout::{visible_pin_count, clamp_start_scroll, clip_to_vp, edit_rect, head_rects, max_scroll_y, start_layout, start_node_rect, start_vp_bottom};
pub(in crate::fly) use nav::{activate_start_sel, app_name_for_path, launch_path, move_start_sel, open_pin_group_at};
pub(in crate::fly) use group::{group_title_font, settle_open_group, activate_pin_group_sel, char_byte_idx, close_pin_group, end_group_rename_drag, group_card_rect, group_member_rect, group_title_rect, group_visible_rows, move_pin_group_sel, open_group_snapshot, reset_caret_timer, scroll_pin_group};
pub(in crate::fly) use rename::{commit_group_rename, handle_group_rename_char, handle_group_rename_key, handle_group_rename_move, start_group_rename};
pub(in crate::fly) use drag::{cancel_pin_drag, clear_tile_glide, drag_crossed, group_member_glide_key, live_pin_drag, pin_drop_preview, pin_item_glide_key, tile_glide_offset};
pub(in crate::fly) use drag_drop::{finish_pin_drag};
pub(in crate::fly) use drag::sync_start_after_pin_change;
