#![allow(unsafe_op_in_unsafe_fn)]

use super::*;

pub(in crate::fly::draw) unsafe fn paint_quick(dc: HDC, k: Kind, [f_small, f_glyph, f_semi, f_gs]: [HFONT; 4]) {
    // no edges: a switch is a soft patch of the panel, and only what is on and in use has the accent
    let (rest, soft, solid) = (mix(pal().bg, if style().light() { 0 } else { pal().text }, 0.065), mix(pal().bg, pal().accent, 0.24), solid());
    let editing = tile_pick::editing();
    let linked = [WIFI.get() >= 0, BT_DEVS.with_borrow(|d| d.iter().any(|d| d.connected))];
    let over = OVER.get();
    let hot = |a: Act| over == Some(a);
    let g = |a: Act, rc: RECT, from: u32, to: u32, rad: i32| glow(dc, rc.top * 4096 + rc.left + 1_000_000, hot(a), rc, from, to, rad);
    let (vol, muted) = VOL.get();
        let rs = rects(k);
        let (q, states, tiles) = tile_faces();
        let vis = visible_tiles();
        let drawn = tiles_drawn();
        let lifted = TILE_GRAB.get().filter(|&g| dragging(g) && vis.contains(&g.0)).map(|g| g.0 as usize);
        // the dragged tile last, so it passes over the others
        let mut ids: Vec<usize> = vis.into_iter().map(|i| i as usize).filter(|&i| Some(i) != lifted).collect();
        ids.extend(lifted);
        for i in ids {
            let (glyph, label, sub) = &tiles[i];
            let (tl, tt) = drawn[i];
            let (tw, wide) = (slot_size(place_of(i as u8)).0, grid::is_wide(i as u8));
            let full = r(tl, tt, tl + tw, tt + if wide { 60 } else { grid::PILL_H });
            if lifted == Some(i) {
                winrust_common::dwrite::flush_text_frame();
                // lifted off the grid: a soft shadow under it
                fill(dc, RECT { left: full.left - sc(2), top: full.top + sc(4), right: full.right + sc(2), bottom: full.bottom + sc(8) }, mix(pal().bg, 0, if style().light() { 0.12 } else { 0.5 }), sc(16));
            }
            // Wi-Fi and Bluetooth switched on with nothing connected are only tinted
            let gone = tile_pick::is_hidden(i as u8);
            let (base, ink) = match (states[i], wide) {
                _ if editing && !wide => (if gone { mix(pal().bg, rest, 0.4) } else { rest }, if gone { pal().dim } else { pal().text }),
                (false, _) => (rest, pal().text),
                (true, true) if !linked[i] => (soft, pal().text),
                _ => solid,
            };
            fill(dc, full, base, sc(16));
            g(Act::Tile(i as u8), full, base, mix(base, ink, 0.07), sc(16));
            let cross = vpn_quit_rect(i as u8).filter(|_| lifted != Some(i));
            let arrow = more_rect(i as u8);
            let icon = if wide {
                r(tl + 4, tt + 12, tl + 36, tt + 48)
            } else {
                RECT { left: full.left + if cross.is_some() { sc(grid::CROSS_W) } else { 0 }, right: full.right - if arrow.is_some() { sc(grid::ARROW_W) } else { 0 }, ..full }
            };
            if !crate::status::themes::tile(dc, i, q, icon, ink) {
                if i == 0 {
                    // the same arcs as the bar: lit by the signal, a cross when not connected
                    wifi_glyph(dc, (icon.left + icon.right) / 2, (icon.top + icon.bottom) / 2 - sc(1), sc(16), if q >= 0 { arcs_lit(q) } else { 0 }, ink, mix(ink, base, 0.55), if q < 0 { 1 } else { 0 });
                } else {
                    SelectObject(dc, f_glyph);
                    text(dc, glyph, icon, ink, DT_CENTER);
                }
            }
            if let Some((_, m)) = arrow {
                // its own part of the button: the list or the page behind the switch
                let mr = if wide { r(tl + tw - 32, tt, tl + tw, tt + 60) } else { r(tl + tw - grid::ARROW_W, tt, tl + tw, tt + grid::PILL_H) };
                g(m, inset(mr, 3), base, mix(base, ink, 0.14), sc(10));
                SelectObject(dc, f_gs);
                crate::status::themes::control(dc, "\u{E76C}", mr, if over == Some(m) { ink } else { mix(ink, base, 0.4) }, DT_CENTER);
            }
            if let Some((qr, qa)) = cross {
                g(qa, inset(qr, 3), base, mix(base, ink, 0.14), sc(10));
                SelectObject(dc, f_gs);
                crate::status::themes::control(dc, "\u{E711}", qr, if over == Some(qa) { ink } else { mix(ink, base, 0.4) }, DT_CENTER);
            }
            if wide {
                let right = tl + tw - if arrow.is_some() { 36 } else { 10 };
                let two = !sub.is_empty();
                SelectObject(dc, f_semi);
                text(dc, label.as_str(), r(tl + 40, tt + if two { 11 } else { 20 }, right, tt + if two { 31 } else { 40 }), ink, DT_LEFT);
                SelectObject(dc, f_small);
                if two { text(dc, sub, r(tl + 40, tt + 31, right, tt + 47), mix(ink, base, 0.2), DT_LEFT); }
            } else {
                // the state is the colour; only what a colour cannot say (light or dark) takes the name's place
                let label = if i == 10 || i == 9 && crate::quick::vpn_connecting() { sub } else { label };
                SelectObject(dc, f_small);
                let (side, top) = ((grid::LABEL_W - tw) / 2, tt + grid::PILL_H + grid::LABEL_GAP);
                winrust_common::dwrite::draw_text(dc, label, r(tl - side, top, tl + tw + side, top + 16 * tile_names::lines() + 1), if editing && gone { pal().dim } else { pal().text }, DT_CENTER | DT_WORDBREAK | DT_NOPREFIX | DT_END_ELLIPSIS);
                if editing {
                    // what a click does: take it away, or bring it back
                    let mark = r(tl + tw - 22, tt + 6, tl + tw - 6, tt + 22);
                    fill(dc, mark, if gone { solid.0 } else { mix(base, ink, 0.18) }, sc(16));
                    SelectObject(dc, f_gs);
                    text(dc, if gone { "\u{E710}" } else { "\u{E738}" }, mark, if gone { solid.1 } else { ink }, DT_CENTER);
                }
            }
        }
        // the sliders, straight on the panel
        let (bg, wash) = (pal().bg, mix(pal().bg, pal().text, 0.08));
        let at = |a: Act| rs.iter().find(|(_, x)| *x == a).unwrap().0;
        let mut y = sl_top();
        let slider = |rc: RECT, pct: i32| {
            track(dc, rc, pct as f32 / 100.0);
            SelectObject(dc, f_small);
            text(dc, &format!("{pct}%"), RECT { left: rc.right - sc(SL_PCT_W), right: rc.right - sc(4), ..rc }, pal().dim, DT_RIGHT);
            SelectObject(dc, f_glyph);
        };
        SelectObject(dc, f_glyph);
        let b = BRIGHT.get();
        if b >= 0 {
            crate::status::themes::control(dc, "\u{E706}", r(12, y, 44, y + Q_ROW), pal().text, DT_CENTER);
            slider(at(Act::BrightSlide), b.clamp(0, 100));
            y += Q_ROW;
        }
        g(Act::Mute, at(Act::Mute), bg, wash, sc(8));
        crate::status::themes::control(dc, if muted || vol == 0 { "\u{E74F}" } else { "\u{E767}" }, r(12, y, 44, y + Q_ROW), if muted { BAD } else { pal().text }, DT_CENTER);
        slider(at(Act::VolSlide), if muted { 0 } else { vol.clamp(0, 100) });
        g(Act::Mixer, at(Act::Mixer), bg, wash, sc(8));
        // Windows 11's own Volume mixer icon (sliders and a speaker); Segoe MDL2 Assets has only the sliders
        let mixer = if winrust_common::style::icon_face() == "Segoe Fluent Icons" { "\u{F4C3}" } else { "\u{E9E9}" };
        crate::status::themes::control(dc, mixer, at(Act::Mixer), pal().text, DT_CENTER);
        // the foot: battery, where the sound goes, the pencil, settings
        let (pct, ac) = BAT.get();
        let row = at(Act::Outputs);
        if pct >= 0 {
            crate::status::themes::control(dc, if ac { "\u{E83E}" } else { "\u{E83F}" }, RECT { left: sc(20), right: sc(40), ..row }, battery_color(pct, ac, SAVER.load(Relaxed), pal().text), DT_CENTER);
            SelectObject(dc, f_small);
            text(dc, &format!("{pct}%"), RECT { left: sc(46), right: sc(86), ..row }, pal().text, DT_LEFT);
        }
        SelectObject(dc, f_small);
        OUTPUT_NAME.with_borrow(|name| {
            let label = if name.is_empty() { output_title() } else { name.as_str() };
            // the button is as wide as its name
            let len = winrust_common::dwrite::measure_text(dc, label, 0, DT_SINGLELINE | DT_NOPREFIX).0;
            let end = (row.left + len + sc(36)).min(row.right);
            g(Act::Outputs, RECT { right: end, ..row }, bg, wash, sc(8));
            text(dc, label, RECT { left: row.left + sc(8), right: end - sc(24), ..row }, pal().dim, DT_LEFT | DT_END_ELLIPSIS);
            SelectObject(dc, f_gs);
            crate::status::themes::control(dc, "\u{E76C}", RECT { left: end - sc(24), right: end, ..row }, pal().dim, DT_CENTER);
        });
        let pencil = at(Act::TilesEdit);
        g(Act::TilesEdit, pencil, if editing { solid.0 } else { bg }, if editing { mix(solid.0, solid.1, 0.07) } else { wash }, sc(8));
        SelectObject(dc, f_glyph);
        if editing && over != Some(Act::TilesEdit) { fill(dc, pencil, solid.0, sc(8)); }
        crate::status::themes::control(dc, if editing { "\u{E73E}" } else { "\u{E70F}" }, pencil, if editing { solid.1 } else { pal().text }, DT_CENTER);
        let gear = at(Act::Settings("ms-settings:"));
        g(Act::Settings("ms-settings:"), gear, bg, wash, sc(8));
        SelectObject(dc, f_glyph);
        crate::status::themes::control(dc, "\u{E713}", gear, pal().text, DT_CENTER);
}

/// The ground and the ink of a switch that is on: white on the accent, made a little deeper when that is all white needs
/// to be read; the style's own ink on an accent too light for white.
pub(super) fn solid() -> (u32, u32) {
    let (accent, white) = (pal().accent, rgb(255, 255, 255));
    if on_accent() == white { return (accent, white); }
    (0..=4).map(|i| mix(accent, 0, 0.05 * i as f32)).find(|&c| contrast(c, white) >= 4.5).map_or((accent, on_accent()), |c| (c, white))
}

fn contrast(a: u32, b: u32) -> f32 {
    let light = |c: u32| c.to_le_bytes()[..3].iter().zip([0.2126, 0.7152, 0.0722]).map(|(&v, part)| {
        let v = v as f32 / 255.0;
        part * if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    }).sum::<f32>() + 0.05;
    let (a, b) = (light(a), light(b));
    a.max(b) / a.min(b)
}

#[cfg(test)]
#[path = "quick_tests.rs"]
mod tests;
