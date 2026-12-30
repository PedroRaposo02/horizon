//! Whether another window lies over one of ours. Windows draws the screen once more for the liquid glass, without our
//! window; a window in front that blurs what is behind it, such as a terminal, keeps that picture and shows it on the
//! real screen too, and flickers. So ours is left out only while nothing lies over it.
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::*;

/// `part` is what can be seen of ours, on the desktop. Our other windows do not count, nor those that let the mouse through.
pub(crate) fn covered(own: isize, part: &RECT) -> bool {
    let mut h = HWND(own as _);
    unsafe {
        let (me, mut all) = (GetCurrentProcessId(), RECT::default());
        let _ = GetWindowRect(h, &mut all);
        // The order may change while we walk through it.
        for _ in 0..1000 {
            h = match GetWindow(h, GW_HWNDPREV) {
                Ok(n) if !n.is_invalid() => n,
                _ => return false,
            };
            let style = GetWindowLongW(h, GWL_EXSTYLE) as u32;
            if !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() || style & WS_EX_TRANSPARENT.0 != 0 {
                continue;
            }
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            let (mut cloaked, mut r) = (0u32, RECT::default());
            if pid == me || DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut RECT as _, size_of::<RECT>() as u32).is_err() || common(&r, part).is_none() {
                continue;
            }
            let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut cloaked as *mut u32 as _, 4);
            // A layered one as large as the screen is somebody's overlay, with nothing on it most of the time.
            let overlay = style & WS_EX_LAYERED.0 != 0 && common(&r, &all) == Some(all);
            if cloaked == 0 && !overlay {
                return true;
            }
        }
    }
    false
}
pub(crate) fn common(a: &RECT, b: &RECT) -> Option<RECT> {
    let r = RECT { left: a.left.max(b.left), top: a.top.max(b.top), right: a.right.min(b.right), bottom: a.bottom.min(b.bottom) };
    (r.right > r.left && r.bottom > r.top).then_some(r)
}
/// What is left of `r` without the holes.
pub(crate) fn without(r: RECT, holes: &[RECT]) -> Vec<RECT> {
    let mut left = vec![r];
    for h in holes {
        left = left
            .into_iter()
            .flat_map(|r| match common(&r, h) {
                None => vec![r],
                Some(c) => [
                    RECT { bottom: c.top, ..r },
                    RECT { top: c.bottom, ..r },
                    RECT { top: c.top, bottom: c.bottom, right: c.left, ..r },
                    RECT { top: c.top, bottom: c.bottom, left: c.right, ..r },
                ]
                .into_iter()
                .filter(|r| r.right > r.left && r.bottom > r.top)
                .collect(),
            })
            .collect();
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;
    const fn r(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT { left, top, right, bottom }
    }
    #[test]
    fn holes_are_left_out_and_nothing_else() {
        let holes = [r(3, 3, 6, 6), r(5, 5, 20, 7), r(-4, 8, 1, 30)];
        let left = without(r(0, 0, 10, 10), &holes);
        for (x, y) in (0..10).flat_map(|x| (0..10).map(move |y| (x, y))) {
            let has = |q: &&RECT| x >= q.left && x < q.right && y >= q.top && y < q.bottom;
            let hole = holes.iter().any(|q| has(&q));
            assert_eq!(left.iter().filter(has).count(), !hole as usize, "{x},{y}");
        }
        assert!(without(r(3, 3, 6, 6), &holes).is_empty());
    }
}
