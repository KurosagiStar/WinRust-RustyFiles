//! Which bar's button an open panel lights: only the one on its own monitor.

use super::*;

thread_local! { static PAINTED: Cell<HWND> = const { Cell::new(null_mut()) }; } // the other monitor's bar being drawn, null: the main one

/// Draws another monitor's bar: `lit` answers for it.
pub(crate) fn painting<R>(bar: HWND, f: impl FnOnce() -> R) -> R {
    let was = PAINTED.replace(bar);
    let out = f();
    PAINTED.set(was);
    out
}

/// The panel `k` is open on the monitor of the bar being drawn, whose button it lights.
pub(crate) unsafe fn lit(k: Kind) -> bool {
    let bar = PAINTED.get();
    is_open(k) && super::open_on(if bar.is_null() { crate::barmon::hmon() } else { MonitorFromWindow(bar, MONITOR_DEFAULTTONEAREST) })
}
