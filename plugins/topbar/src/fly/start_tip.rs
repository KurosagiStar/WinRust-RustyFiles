//! The tooltip of the icon buttons at Start's foot: it opens over the button once the pointer has rested there.

use super::*;

pub(super) const TIMER: usize = 0x5449;

thread_local! { static SHOWN: Cell<bool> = const { Cell::new(false) }; }

fn name(a: Act) -> Option<&'static str> {
    match a {
        Act::Link(i) => Some(place_label(i as usize)),
        Act::Store => Some(t!("Магазин модов", "Mod store", ar: "متجر الإضافات", ja: "MOD ストア", pt: "Loja de mods", zh: "模组商店", es: "Tienda de mods", de: "Mod-Store", fr: "Boutique de mods", tr: "Mod mağazası", tw: "模組商店", uk: "Магазин модів")),
        Act::PowerMenu => Some(t!("Питание", "Power", ar: "الطاقة", ja: "電源", pt: "Energia", zh: "电源", es: "Energía", de: "Ein/Aus", fr: "Marche/Arrêt", tr: "Güç", tw: "電源", uk: "Живлення")),
        _ => None,
    }
}

/// The pointer is now on `over`.
pub(super) unsafe fn hover(hw: HWND, over: Option<Act>) {
    leave(hw);
    if crate::mac() || crate::start_win7() || over.and_then(name).is_none() { return; }
    let mut track = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 };
    TrackMouseEvent(&mut track); // off the panel's edge: no other button tells
    SetTimer(hw, TIMER, crate::bar_input::hover_ms(0, false).0, None);
}

pub(super) unsafe fn leave(hw: HWND) {
    KillTimer(hw, TIMER);
    if SHOWN.replace(false) { crate::hide_tip(crate::BAR.load(Relaxed) as HWND); }
}

/// The pointer went off the panel: coming back to the same button starts anew.
pub(super) unsafe fn left(hw: HWND) {
    if let Some(a) = OVER.get().filter(|&a| name(a).is_some()) {
        OVER.set(None);
        hover_changed(hw, Kind::Start, Some(a), None);
    }
}

/// The pointer has rested.
pub(super) unsafe fn show(hw: HWND) {
    KillTimer(hw, TIMER);
    let (w, h) = size(Kind::Start);
    if foot_menu(w, h).is_some() { return; } // the power menu stands where the tip would
    let Some((rc, a)) = foot_rects(w, h).into_iter().find(|&(_, a)| OVER.get() == Some(a)) else { return };
    if let (Some(text), Some(anchor)) = (name(a), crate::tray::hover::Anchor::over(hw, rc)) {
        SHOWN.set(crate::popups::show_tip_at(text.into(), 0, false, Some(anchor)));
    }
}

#[cfg(test)]
#[test]
fn every_icon_button_of_the_foot_has_its_own_name() {
    let acts = (0..i18n::style::START_LINKS.len()).map(|i| Act::Link(i as u8)).chain([Act::Store, Act::PowerMenu]);
    let names: std::collections::HashSet<_> = acts.map(|a| name(a).unwrap()).collect();
    assert_eq!(names.len(), i18n::style::START_LINKS.len() + 2);
    assert_eq!(name(Act::Settings("")), None);
}
