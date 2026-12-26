//! Start button navigation metrics and Start/Windows logo rendering.

use super::*;

/// Use the same scaled size on each bar without changing hit targets.
pub(crate) fn navigation_px(r: RECT) -> Option<i32> {
    app_icon::navigation_px(opt(Opt::NavigationIconPx), display_scale(), (r.right - r.left).min(r.bottom - r.top))
}

pub(crate) unsafe fn start_logo(dc: HDC, r: RECT, hover: f32, press: f32) {
    if win7() {
        if win7_aero() {
            // the round glass orb under the logo, brighter on hover
            let d = (r.bottom - r.top).min(r.right - r.left) as f32 * 0.94;
            let (x, y) = ((r.left + r.right) as f32 / 2.0 - d / 2.0, (r.top + r.bottom) as f32 / 2.0 - d / 2.0);
            crate::mac::fill_round(dc, x, y, d, d, d / 2.0, mix(rgb(24, 92, 168), pal().accent, 0.5 * hover), 1.0);
            crate::mac::fill_round(dc, x + d * 0.15, y + d * 0.05, d * 0.7, d * 0.42, d * 0.21, rgb(255, 255, 255), 0.25 + 0.15 * hover);
        }
        // the white four-pane Windows logo of #1422 (the orb above is Aero only)
        win10_logo(dc, r, hover, press);
        return;
    }
    let (cx, mid) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
    let g = sc(1).max(1);
    let size = navigation_px(r);
    let tile = app_icon::start_tile(size, g, icon_sc(11));
    let mut t = (tile as f32 * (1.0 + 0.09 * hover) * (1.0 - 0.2 * press)) as i32;
    if size.is_some() {
        t = t.clamp(1, ((r.right - r.left).min(r.bottom - r.top) / 2 - g).max(1));
    }
    win11_logo(dc, cx - (2 * t + g) / 2, mid - (2 * t + g) / 2, t, g);
}

/// The Windows 11 logo at x, y: four panes of `t` px, `g` apart, each fading from its top left in Windows' own blues
/// whatever the accent; only the logo's outer corners are round.
unsafe fn win11_logo(dc: HDC, x: i32, y: i32, t: i32, g: i32) {
    use windows_sys::Win32::Graphics::GdiPlus::{GdipAddPathLine, GdipCreateLineBrush, GpLineGradient, PointF, WrapModeTileFlipXY};
    const BLUES: [(u32, u32); 4] = [(0xFF4D_D4FF, 0xFF21_A3E6), (0xFF0D_ACF0, 0xFF06_82D8), (0xFF24_A3EE, 0xFF00_78D4), (0xFF0A_8AE0, 0xFF00_76D4)];
    let mut gr: *mut GpGraphics = null_mut();
    if GdipCreateFromHDC(dc, &mut gr) != 0 || gr.is_null() { return; }
    GdipSetSmoothingMode(gr, SmoothingModeAntiAlias);
    GdipSetPixelOffsetMode(gr, PixelOffsetModeHalf);
    let (side, d) = (t as f32, (2 * t + g) as f32 * 0.12); // d: the round corner's diameter
    for (k, (from, to)) in BLUES.into_iter().enumerate() {
        let (l, u) = ((x + (k as i32 % 2) * (t + g)) as f32, (y + (k as i32 / 2) * (t + g)) as f32);
        let mut path: *mut GpPath = null_mut();
        GdipCreatePath(FillModeAlternate, &mut path);
        // clockwise from the top left; the logo's corner `k` is this pane's own one
        for (corner, (cx, cy, start)) in [(l, u, 180.0), (l + side, u, 270.0), (l + side, u + side, 0.0), (l, u + side, 90.0)].into_iter().enumerate() {
            if corner == [0, 1, 3, 2][k] {
                GdipAddPathArc(path, if cx > l { cx - d } else { cx }, if cy > u { cy - d } else { cy }, d, d, start, 90.0);
            } else {
                GdipAddPathLine(path, cx, cy, cx, cy);
            }
        }
        GdipClosePathFigure(path);
        let mut brush: *mut GpLineGradient = null_mut();
        GdipCreateLineBrush(&PointF { X: l, Y: u }, &PointF { X: l + side, Y: u + side }, from, to, WrapModeTileFlipXY, &mut brush);
        if !brush.is_null() {
            GdipFillPath(gr, brush as *mut GpBrush, path);
            GdipDeleteBrush(brush as *mut GpBrush);
        }
        GdipDeletePath(path);
    }
    GdipDeleteGraphics(gr);
}

/// Search and Task View as Windows 11's taskbar has them: solid shapes, not the line glyphs. False: not one of them, or a
/// style that keeps the glyphs.
pub(crate) unsafe fn windows_icon(dc: HDC, key: i32, r: RECT, hover: bool) -> bool {
    if !matches!(key, SEARCH | TASKVIEW) || win7() || style() == i18n::style::Style::Win98 { return false; }
    let s = navigation_px(r).unwrap_or_else(|| icon_sc(20)) as f32;
    let (cx, cy) = ((r.left + r.right) as f32 / 2.0, (r.top + r.bottom) as f32 / 2.0);
    let (x, y) = (cx - s / 2.0, cy - s / 2.0);
    let (bg, ink) = (if hover { pal().hover } else { pal().bg }, pal().text);
    let grey = mix(bg, ink, 0.5);
    if key == SEARCH {
        let lens = s * 0.68;
        crate::mac::fill_round(dc, x, y, lens, lens, lens / 2.0, mix(bg, ink, 0.3), 1.0);
        crate::mac::magnifier(dc, cx, cy, s, ink, 1.0);
    } else {
        let (side, rad, gap) = (s * 0.66, s * 0.11, s * 0.07);
        let front = x + s - side;
        crate::mac::fill_round(dc, x, y, side, side, rad, grey, 1.0);
        crate::mac::fill_round(dc, front - gap, front - x + y - gap, side + gap, side + gap, rad, bg, 1.0);
        crate::mac::fill_round(dc, front, front - x + y, side, side, rad, ink, 1.0);
    }
    true
}

/// The Windows 10 Start logo: four light panes in a gentle perspective (the right side a little taller), growing on
/// hover and squeezing on click. On the dark Windows 7 bar it is the classic white logo with a hint of the accent.
unsafe fn win10_logo(dc: HDC, r: RECT, hover: f32, press: f32) {
    use windows_sys::Win32::Graphics::GdiPlus::{GdipFillPolygonI, Point};
    let p = pal();
    let (cx, cy) = ((r.left + r.right) as f32 / 2.0, (r.top + r.bottom) as f32 / 2.0);
    let side = (((r.bottom - r.top) as f32 * 0.40) * (1.0 + 0.08 * hover) * (1.0 - 0.10 * press)).max(6.0);
    let col = mix(p.text, p.accent, (0.55 * hover).min(1.0));
    let (x0, x1) = (cx - side / 2.0, cx + side / 2.0);
    let (tl, bl) = (cy - side * 0.42, cy + side * 0.42);
    let (tr, br) = (cy - side * 0.50, cy + side * 0.50);
    let gap = (side * 0.085).max(1.0);
    let half = gap / 2.0;
    let xm = (x0 + x1) / 2.0;
    let edge = |x: f32| {
        let t = ((x - x0) / side).clamp(0.0, 1.0);
        (tl + (tr - tl) * t, bl + (br - bl) * t)
    };
    let mut g: *mut GpGraphics = null_mut();
    if GdipCreateFromHDC(dc, &mut g) != 0 || g.is_null() {
        // no GDI+: four plain panes, better than nothing
        let q = side * 0.42;
        for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let l = (cx + sx * (q + gap) / 2.0 - q / 2.0).round() as i32;
            let t = (cy + sy * (q + gap) / 2.0 - q / 2.0).round() as i32;
            fill(dc, RECT { left: l, top: t, right: l + q.round() as i32, bottom: t + q.round() as i32 }, col, 0);
        }
        return;
    }
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
    let mut br: *mut GpSolidFill = null_mut();
    let argb = 0xFF00_0000 | (col & 255) << 16 | (col & 0xFF00) | (col >> 16 & 255);
    GdipCreateSolidFill(argb, &mut br);
    let pane = |xa: f32, xb: f32, top: bool| {
        if br.is_null() {
            return;
        }
        let (ta, ba) = edge(xa);
        let (tb, bb) = edge(xb);
        let (ma, mb) = ((ta + ba) / 2.0, (tb + bb) / 2.0);
        let q = |x: f32, y: f32| Point { X: x.round() as i32, Y: y.round() as i32 };
        let pts = if top { [q(xa, ta), q(xb, tb), q(xb, mb - half), q(xa, ma - half)] } else { [q(xa, ma + half), q(xb, mb + half), q(xb, bb), q(xa, ba)] };
        GdipFillPolygonI(g, br as *mut GpBrush, pts.as_ptr(), 4, FillModeAlternate);
    };
    for (xa, xb) in [(x0, xm - half), (xm + half, x1)] {
        pane(xa, xb, true);
        pane(xa, xb, false);
    }
    if !br.is_null() {
        GdipDeleteBrush(br as *mut GpBrush);
    }
    GdipDeleteGraphics(g);
}

