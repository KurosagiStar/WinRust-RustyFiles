//! Secondary bar painting.

use super::*;
use super::HOT;
use super::layout::*;

thread_local! {
    static FADES: RefCell<HashMap<isize, HashMap<i32, (f32, u64)>>> = RefCell::new(HashMap::new()); // each bar's hover fades
}

pub(super) unsafe fn paint(hwnd: HWND) {
    if crate::mac_dock() {
        return dock::paint(hwnd);
    }
    let mut ps: PAINTSTRUCT = zeroed();
    let wdc = BeginPaint(hwnd, &mut ps);
    let mut cr: RECT = zeroed();
    GetClientRect(hwnd, &mut cr);
    if cr.right <= 0 || cr.bottom <= 0 {
        EndPaint(hwnd, &ps);
        return;
    }
    let alpha = bar_alpha();
    let per_pixel = alpha < 255;
    let dib = per_pixel || crate::dim::enabled();
    let (dc, bits) = FRAMES.with_borrow_mut(|frames| {
        let slot = frames.entry(hwnd).or_insert_with(|| Cell::new(FrameBuf::EMPTY));
        frame_buffer(slot, wdc, cr.right, cr.bottom, dib)
    });
    if dc.is_null() {
        EndPaint(hwnd, &ps);
        return;
    }
    let _pm = winrust_common::dwrite::premultiplied_scope(per_pixel); // as the main bar: `present` reads the alpha
    SetBkMode(dc, TRANSPARENT as i32);
    let [f_txt, f_small, f_glyph, f_bold] = bar_fonts();
    let of = SelectObject(dc, f_txt);
    let p = pal();
    if crate::win7() {
        crate::paint::win7_layer(dc, cr); // the same Windows 7 pane as the main bar's, hairline included
    } else {
        fill(dc, cr, p.bg, 0);
        if crate::opt(crate::Opt::FlatBar) == 0 {
            let line = match current_edge() {
                workarea::Edge::Top => RECT { left: 0, top: cr.bottom - 1, right: cr.right, bottom: cr.bottom },
                workarea::Edge::Bottom => RECT { left: 0, top: 0, right: cr.right, bottom: 1 },
                workarea::Edge::Left => RECT { left: cr.right - 1, top: 0, right: cr.right, bottom: cr.bottom },
                workarea::Edge::Right => RECT { left: 0, top: 0, right: 1, bottom: cr.bottom },
            };
            fill(dc, line, p.line, 0);
        }
    }
    winrust_common::dwrite::begin_text_frame(dc, cr.right, cr.bottom);
    if per_pixel { BG_SNAP.with(|s| background(bits, cr.right, cr.bottom, &mut s.borrow_mut())); }

    // this bar's own fades take the place of the main bar's while it is drawn
    let main = (HV.replace(FADES.with_borrow_mut(|f| f.remove(&(hwnd as isize))).unwrap_or_default()), crate::BUSY.replace(false));
    fly::painting(hwnd, || if vert() {
        vertical::paint_vert(hwnd, dc, cr, [f_txt, f_small, f_glyph, f_bold]);
    } else {
        paint_horiz(hwnd, dc, cr, [f_txt, f_small, f_glyph, f_bold]);
    });
    FADES.with_borrow_mut(|f| f.insert(hwnd as isize, HV.replace(main.0)));
    if crate::BUSY.replace(main.1) { winrust_common::frames::next(hwnd, super::dock::FRAME_TIMER); }

    winrust_common::dwrite::finish_text_frame();
    if per_pixel {
        BG_SNAP.with(|s| present(hwnd, wdc, dc, bits, s.borrow().as_slice(), cr, alpha, per_pixel, crate::dim::amount(hwnd)));
    } else {
        present(hwnd, wdc, dc, bits, &[], cr, alpha, per_pixel, crate::dim::amount(hwnd));
    }
    SelectObject(dc, of);
    EndPaint(hwnd, &ps);
}

unsafe fn paint_horiz(hwnd: HWND, dc: HDC, cr: RECT, fonts: [HFONT; 4]) {
    let [_, f_small, f_glyph, f_bold] = fonts;

    let (top, bot) = (bar_btn_inset(), cr.bottom - bar_btn_inset());
    let mid = (top + bot) / 2;
    let hot = if HOT.get().0 == hwnd { HOT.get().1 } else { NONE };
    let fg = GetForegroundWindow();
    let list = shown(hwnd);
    let (side, kept) = right(hwnd);
    let slots = slots(cr.right, &list, side.width());
    let rad = bar_btn_rad();
    BTNS.with_borrow(|btns| {
        for (slot, &i) in list.iter().enumerate() {
            let Some(b) = btns.get(i) else { continue };
            let (x, bw) = slots[slot];
            let r = RECT { left: x, top, right: x + bw, bottom: bot };
            let away = crate::opt(crate::Opt::OwnMonitor) != 0 && b.mon == 0;
            let labeled = (crate::uncombine() || crate::win7()) && i > 0 && !away && !b.wins.is_empty() && bw > sc(60);
            let act = !away && b.wins.contains(&fg);
            let att = !act && flash_phase() && flashing_in(&b.wins);
            let (th, ta) = (crate::hv(i as i32, hot == i as i32), crate::hv(2000 + i as i32, act)); // fades as on the main bar
            if att {
                fill(dc, r, mix(pal().bg, pal().accent, 0.4), rad);
            } else if th > 0.01 || ta > 0.01 {
                fill(dc, r, mix(mix(pal().bg, pal().hover, th), pal().active, ta), rad);
            } else if labeled {
                fill(dc, r, mix(pal().bg, pal().text, 0.05), rad);
            }
            if i == 0 {
                crate::paint::start_logo(dc, r, th, 0.0);
                continue;
            }
            let ic = match b.pin {
                Some(p) => PINS.with_borrow(|pins| pins.get(p).map_or(null_mut(), |p| p.icon)),
                None => b.icon,
            };
            let ic = if ic.is_null() { b.wins.first().map_or(ic, |&w| icon_of(w)) } else { ic };
            let ic = crisp_icon(b, ic);
            if labeled {
                let isz = icon_px().min(labeled_icon_cap()).min((bot - top - sc(8)).max(sc(12)));
                let (pl, gl) = bar_label_pad();
                let ix = x + pl;
                task_icon(dc, ic, ix, mid - isz / 2 - sc(1) - (sc(1) as f32 * th) as i32, isz, att, &b.wins);
                let min = b.wins.iter().all(|&w| IsIconic(w) != 0);
                let tc = if act || att { pal().text } else if min { mix(pal().dim, pal().text, 0.3) } else { mix(pal().text, pal().dim, 0.15) };
                text(dc, &b.title, RECT { left: ix + isz + gl, top, right: x + bw - pl, bottom: bot - sc(2) }, tc, DT_LEFT);
                let pw = sc(8) + (sc(16) as f32 * ta) as i32;
                let col = if act || att { pal().accent } else if min { mix(pal().dim, pal().bg, 0.45) } else { pal().dim };
                app_mark(dc, RECT { left: x + (bw - pw) / 2, top: bot - bar_mark_gap(), right: x + (bw + pw) / 2, bottom: bot - sc(1) }, bw, &b.wins, col, act || att, false);
            } else {
                let isz = bar_compact_icon().min(bw - sc(6));
                task_icon(dc, ic, x + (bw - isz) / 2, mid - isz / 2 - sc(2) - (sc(1) as f32 * th) as i32, isz, att, &b.wins);
                if !away && !b.wins.is_empty() {
                    let pw = sc(6) + (sc(12) as f32 * ta) as i32;
                    app_pill(dc, RECT { left: x + (bw - pw) / 2, top: bot - bar_mark_gap(), right: x + (bw + pw) / 2, bottom: bot - sc(1) }, bw, &b.wins, if act || att { pal().accent } else { pal().dim }, act || att);
                }
            }
        }
    });

    if side.tray {
        let cell = |k: usize| {
            let left = side.tray_x(cr.right, k);
            RECT { left, top, right: left + side.cell, bottom: bot }
        };
        if hot == CHEV {
            fill(dc, cell(0), tray::hover::color(), sc(8));
        }
        let turn = if crate::popups::tray_flyout_on_bar(hwnd) != at_top() { 180.0 } else { 0.0 };
        let c = cell(0);
        chevron(dc, (c.left + c.right) / 2, mid, icon_sc(5), turn, pal().text);
        let size = sc(crate::tray::tray_px());
        TAPPS.with_borrow(|t| {
            for (k, &i) in kept.iter().enumerate() {
                let Some(app) = t.get(i) else { continue };
                if hot == TAPP + k as i32 {
                    fill(dc, cell(k + 1), tray::hover::color(), sc(8));
                }
                let bounds = tray_icon_bounds(cr, &side, k, size);
                icon_contrast::draw_tray(dc, bounds.left, bounds.top, app.icon, size);
                tray_attention(dc, i, bounds.left, bounds.top, size);
            }
        });
    }

    system::paint(dc, &side, cr.right, hot, fonts, |s, len| RECT { left: s, top, right: s + len, bottom: bot });

    if side.clock {
        let cb = RECT { left: cr.right - side.clock_w, top, right: cr.right - sc(6), bottom: bot };
        if hot == CLOCK || fly::lit(fly::Kind::Cal) && !fly::month_only() {
            fill(dc, cb, tray::hover::color(), sc(8));
        }
        let (cb, bell) = crate::status::bell::split(cb);
        crate::status::bell::paint(dc, bell, f_glyph, f_small);
        crate::paint::paint_clock(dc, cb, f_bold, f_small);
    }

    if side.widgets_w > 0 {
        crate::widgets::paint(dc, side.widgets_x(cr.right), top, bot);
    }
}

