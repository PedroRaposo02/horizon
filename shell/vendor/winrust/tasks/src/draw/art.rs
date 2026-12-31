//! What is behind everything in the window: drawn once for a size and a look, then only copied.
use super::{cockpit, eclipse, orbit};
use crate::ui::*;
use std::{hash::{DefaultHasher, Hash, Hasher}, ptr::null_mut};
use winapi::um::wingdi::*;
use winapi::shared::windef::{HBITMAP, HDC};

/// Where the art has to go around something. In pixels of the window.
#[derive(Clone, Copy, PartialEq)]
pub struct Places {
    pub size: (i32, i32),
    pub nav: R,
    /// Free of pages, in the lower half of the bar at the left.
    pub hollow: R,
    /// The instruments, if they are shown.
    pub strip: R,
}

#[derive(Default)]
pub struct Art {
    kept: Option<(Places, Theme, HDC, HBITMAP)>,
}

pub fn noise(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    n = (n ^ n >> 15).wrapping_mul(0x2C1B_3C6D);
    ((n ^ n >> 13) & 0xffff) as f32 / 65535.0
}

/// Noise without edges, 0 to 1.
pub fn cloud(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - i), ease(y - j));
    let at = |a: i32, b: i32| noise(i as i32 + a, j as i32 + b);
    let (p, q) = (at(0, 0) + (at(1, 0) - at(0, 0)) * u, at(0, 1) + (at(1, 1) - at(0, 1)) * u);
    p + (q - p) * v
}

pub fn seed(name: &str) -> f32 {
    let mut h = DefaultHasher::new();
    name.hash(&mut h);
    (h.finish() & 0xffff) as f32 / 65536.0
}

impl Art {
    /// Copies `r` of it, drawing it anew if the window is not what it was.
    pub fn lay(&mut self, g: &G, at: Places, r: R) {
        if self.kept.as_ref().is_none_or(|k| k.0 != at || k.1 != g.th) {
            self.clear();
            self.kept = draw(g, at).map(|(dc, bmp)| (at, g.th, dc, bmp));
        }
        match &self.kept {
            Some((_, _, dc, _)) => unsafe { BitBlt(g.dc, r.l, r.t, r.w(), r.h(), *dc, r.l, r.t, SRCCOPY); },
            None => g.fill(r, g.th.bg),
        }
    }
    /// The same, over what has been drawn since.
    pub fn again(&self, g: &G, r: R) {
        match &self.kept {
            Some((_, _, dc, _)) => unsafe { BitBlt(g.dc, r.l, r.t, r.w(), r.h(), *dc, r.l, r.t, SRCCOPY); },
            None => g.fill(r, g.th.bg),
        }
    }
    pub fn clear(&mut self) {
        if let Some((_, _, dc, bmp)) = self.kept.take() {
            unsafe {
                DeleteDC(dc);
                DeleteObject(bmp as _);
            }
        }
    }
}

impl Drop for Art {
    fn drop(&mut self) {
        self.clear();
    }
}

thread_local! {
    static GROUNDS: std::cell::RefCell<(Option<Theme>, Vec<((i32, i32, bool), HDC, HBITMAP)>)> = const { std::cell::RefCell::new((None, vec![])) };
}

/// The ground of a graph: `draw` makes it once for each size, then it is copied.
pub fn ground(g: &G, r: R, percent: bool, draw: impl FnOnce(&G, R)) {
    let (w, h) = (r.w(), r.h());
    if w <= 0 || h <= 0 {
        return;
    }
    GROUNDS.with_borrow_mut(|(th, all)| {
        // a window that changes its size would leave one behind for every size
        if *th != Some(g.th) || all.len() > 8 {
            for (_, dc, bmp) in all.drain(..) {
                unsafe {
                    DeleteDC(dc);
                    DeleteObject(bmp as _);
                }
            }
            *th = Some(g.th);
        }
        let i = all.iter().position(|a| a.0 == (w, h, percent)).unwrap_or_else(|| {
            let (dc, bmp) = unsafe {
                let (dc, bmp) = (CreateCompatibleDC(g.dc), CreateCompatibleBitmap(g.dc, w, h));
                SelectObject(dc, bmp as _);
                (dc, bmp)
            };
            let on = G { dc, seen: null_mut(), s: g.s, th: g.th, fonts: g.fonts };
            let at = R::new(0, 0, w, h);
            on.fill(at, g.th.card);
            draw(&on, at);
            all.push(((w, h, percent), dc, bmp));
            all.len() - 1
        });
        unsafe { BitBlt(g.dc, r.l, r.t, w, h, all[i].1, 0, 0, SRCCOPY) };
    });
}

fn draw(g: &G, at: Places) -> Option<(HDC, HBITMAP)> {
    let (w, h) = at.size;
    let (th, s) = (g.th, g.s as f32);
    let (dc, bmp, bits) = unsafe {
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
        let (dc, mut bits) = (CreateCompatibleDC(g.dc), null_mut());
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bmp.is_null() {
            DeleteDC(dc);
            return None;
        }
        SelectObject(dc, bmp as _);
        (dc, bmp, std::slice::from_raw_parts_mut(bits as *mut u32, (w * h) as usize))
    };
    let base = [th.bg.0 as f32, th.bg.1 as f32, th.bg.2 as f32];
    let rows = (h as usize).div_ceil(4);
    std::thread::scope(|sc| {
        for (n, part) in bits.chunks_mut(rows * w as usize).enumerate() {
            sc.spawn(move || {
                for (i, px) in part.iter_mut().enumerate() {
                    let (x, y) = ((i % w as usize) as i32, (n * rows + i / w as usize) as i32);
                    let mut c = base;
                    match th.skin {
                        Skin::Orbit => orbit::sky(&mut c, x, y, s, &at, &th),
                        Skin::Cockpit => cockpit::metal(&mut c, x, y, s, &at, &th),
                        Skin::Eclipse => eclipse::dark(&mut c, x, y, s, &at, &th),
                    }
                    let d = noise(x, y) - 0.5; // or the gradients would show steps
                    let v = |c: f32| (c + d).round().clamp(0.0, 255.0) as u32;
                    *px = v(c[0]) << 16 | v(c[1]) << 8 | v(c[2]);
                }
            });
        }
    });
    let on = G { dc, seen: null_mut(), s: g.s, th, fonts: g.fonts };
    match th.skin {
        Skin::Orbit => {}
        Skin::Cockpit => cockpit::fittings(&on, &at),
        Skin::Eclipse => eclipse::lattice(&on, &at),
    }
    unsafe { GdiFlush() };
    Some((dc, bmp))
}

pub fn add(c: &mut [f32; 3], light: Rgb, much: f32) {
    c[0] += light.0 as f32 * much;
    c[1] += light.1 as f32 * much;
    c[2] += light.2 as f32 * much;
}

pub fn mix(c: &mut [f32; 3], to: Rgb, much: f32) {
    let m = much.clamp(0.0, 1.0);
    c[0] += (to.0 as f32 - c[0]) * m;
    c[1] += (to.1 as f32 - c[1]) * m;
    c[2] += (to.2 as f32 - c[2]) * m;
}
