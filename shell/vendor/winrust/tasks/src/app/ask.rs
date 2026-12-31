//! What has to be painted goes through here: to Windows, or to the stopwatch in `times.rs`, whose window is never shown.
use super::*;
use std::ptr::null;
use winapi::shared::windef::HWND;

thread_local! {
    static TIMED: RefCell<Option<Vec<Option<R>>>> = const { RefCell::new(None) };
}

/// Asks for this part of the window to be painted. None: all of it.
pub fn ask(h: HWND, part: Option<R>) {
    let timed = TIMED.with_borrow_mut(|t| t.as_mut().map(|t| t.push(part)).is_some());
    if !timed {
        unsafe { InvalidateRect(h, part.map(|r| r.rc()).as_ref().map_or(null(), |r| r), 0) };
    }
}

/// From now on nothing is asked of Windows.
pub fn time_it() {
    TIMED.set(Some(vec![]));
}

pub fn timed() -> bool {
    TIMED.with_borrow(|t| t.is_some())
}

/// What has been asked for since the last time.
pub fn taken() -> Vec<Option<R>> {
    TIMED.with_borrow_mut(|t| t.as_mut().map(std::mem::take).unwrap_or_default())
}
