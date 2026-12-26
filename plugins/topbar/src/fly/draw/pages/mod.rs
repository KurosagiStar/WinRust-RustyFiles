//! topbar flyouts: what each kind of flyout draws
//! (one submodule per flyout page; shares the parent's items through `super::*`).

use super::*;

mod bt;
mod cal;
mod menu;
mod notes_page;
mod parts;
mod quick;
mod sound_page;
mod start;
mod start_tiles;
mod wifi;

pub(in crate::fly::draw) use bt::paint_bt;
pub(in crate::fly::draw) use cal::paint_cal;
pub(in crate::fly::draw) use menu::{menu_two_lines, paint_menu};
pub(in crate::fly::draw) use notes_page::paint_notes;
pub(in crate::fly::draw) use parts::Fonts;
pub(in crate::fly::draw) use quick::paint_quick;
pub(in crate::fly::draw) use sound_page::paint_sound;
pub(in crate::fly) use sound_page::system_sounds;
pub(in crate::fly::draw) use start::{paint_open_group, paint_start};
pub(in crate::fly::draw) use start_tiles::cached_icon;
pub(in crate::fly::draw) use wifi::paint_wifi;
