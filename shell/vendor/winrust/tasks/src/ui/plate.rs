//! What the window is painted on before it is shown: its pixels are at hand, so that surfaces can be filled here many times
//! faster than GDI does it.
use super::{R, Rgb, light::Shape};
use std::{cell::RefCell, ptr::null_mut};
use winapi::{shared::{minwindef::HRGN, windef::{HBITMAP, HDC}}, um::wingdi::*};

pub struct Plate {
    pub dc: HDC,
    bmp: HBITMAP,
    bits: *mut u32,
    pub w: i32,
    pub h: i32,
    /// Where may be drawn now, inside where might be before.
    clips: RefCell<Vec<Clip>>,
}

#[derive(Clone, Default)]
struct Clip {
    parts: Vec<R>,
    /// And within these, which have corners this round.
    round: Vec<(R, i32)>,
}

/// These rectangles as Windows has them.
pub fn region(parts: &[R]) -> HRGN {
    unsafe {
        let all = CreateRectRgn(0, 0, 0, 0);
        for r in parts {
            let one = CreateRectRgn(r.l, r.t, r.r, r.b);
            CombineRgn(all, all, one, RGN_OR);
            DeleteObject(one as _);
        }
        all
    }
}

/// What a region is made of: rectangles that do not touch each other's pixels.
pub fn rects(rgn: HRGN) -> Vec<R> {
    unsafe {
        let n = GetRegionData(rgn, 0, null_mut()) as usize;
        let mut data = vec![0u32; n.div_ceil(4)];
        if n == 0 || GetRegionData(rgn, n as u32, data.as_mut_ptr().cast()) == 0 {
            return vec![];
        }
        let at = size_of::<RGNDATAHEADER>() / 4;
        data[at..].as_chunks::<4>().0.iter().map(|r| R::new(r[0] as i32, r[1] as i32, r[2] as i32, r[3] as i32)).filter(|r| r.w() > 0 && r.h() > 0).collect()
    }
}

/// `over` on `under`, `a` of 256.
fn lay(under: u32, over: u32, a: u32) -> u32 {
    let two = ((under & 0xff00ff) * (256 - a) + (over & 0xff00ff) * a + 0x800080) >> 8 & 0xff00ff;
    let one = ((under & 0xff00) * (256 - a) + (over & 0xff00) * a + 0x8000) >> 8 & 0xff00;
    two | one
}

/// The same on a whole row, four pixels at a time.
pub fn lay_row(row: &mut [u32], over: u32, a: u32) {
    use std::arch::x86_64::*;
    if a >= 256 {
        return row.fill(over);
    }
    let (four, rest) = row.as_chunks_mut::<4>();
    let pre: [i16; 4] = std::array::from_fn(|i| ((over >> (i * 8) & 255) * a + 128) as i16);
    // every x86-64 processor has these instructions
    unsafe {
        let zero = _mm_setzero_si128();
        let (keep, add) = (_mm_set1_epi16((256 - a) as i16), _mm_set_epi16(pre[3], pre[2], pre[1], pre[0], pre[3], pre[2], pre[1], pre[0]));
        for p in four {
            let v = _mm_loadu_si128(p.as_ptr().cast());
            let half = |v| _mm_srli_epi16(_mm_add_epi16(_mm_mullo_epi16(v, keep), add), 8);
            _mm_storeu_si128(p.as_mut_ptr().cast(), _mm_packus_epi16(half(_mm_unpacklo_epi8(v, zero)), half(_mm_unpackhi_epi8(v, zero))));
        }
    }
    rest.iter_mut().for_each(|p| *p = lay(*p, over, a));
}

/// So much of a colour on a pixel.
pub fn blend(under: u32, c: Rgb, a: f32) -> u32 {
    lay(under, code(c), (a * 256.0 + 0.5) as u32)
}

pub(super) fn code(c: Rgb) -> u32 {
    (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32
}

/// How much of the pixel (x, y) from the corner lies within the shape, for a corner this large.
fn within(shape: &Shape, x: i32, y: i32, cut: bool) -> f32 {
    let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
    match *shape {
        Shape::Round(r) => (r + 0.5 - (r - x).max(0.0).hypot((r - y).max(0.0))).clamp(0.0, 1.0),
        Shape::Cut(c) if cut => ((x + y - c) * std::f32::consts::FRAC_1_SQRT_2 + 0.5).clamp(0.0, 1.0),
        Shape::Cut(_) => 1.0,
    }
}

impl Plate {
    pub fn new(w: i32, h: i32) -> Option<Plate> {
        unsafe {
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let (dc, mut bits) = (CreateCompatibleDC(null_mut()), null_mut());
            let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bmp.is_null() {
                DeleteDC(dc);
                return None;
            }
            SelectObject(dc, bmp as _);
            Some(Plate { dc, bmp, bits: bits.cast(), w, h, clips: RefCell::new(vec![Clip { parts: vec![R::new(0, 0, w, h)], round: vec![] }]) })
        }
    }

    /// With room to grow, or the edge of the window would pull a new one after it at every step.
    pub fn with_room(w: i32, h: i32) -> Option<Plate> {
        let some = |v: i32| (v as u32).next_multiple_of(128) as i32;
        Plate::new(some(w), some(h))
    }
    /// Large enough, and not far too large.
    pub fn fits(&self, w: i32, h: i32) -> bool {
        self.w >= w && self.h >= h && self.w * self.h <= (w + 256) * (h + 256)
    }

    /// From now on only these parts are drawn.
    pub fn only(&self, parts: &[R]) {
        let all = R::new(0, 0, self.w, self.h);
        self.clips.replace(vec![Clip { parts: parts.iter().map(|r| r.and(all)).filter(|r| !r.empty()).collect(), round: vec![] }]);
        unsafe {
            let rgn = region(parts);
            SelectClipRgn(self.dc, rgn);
            DeleteObject(rgn as _);
        }
    }
    pub(super) fn narrow(&self, r: R) {
        let mut c = self.clips.borrow_mut();
        let mut now = c.last().cloned().unwrap_or_default();
        now.parts = now.parts.iter().map(|p| p.and(r)).filter(|p| !p.empty()).collect();
        c.push(now);
    }
    /// What `narrow` left has round corners too.
    pub(super) fn round(&self, r: R, k: i32) {
        if let Some(c) = self.clips.borrow_mut().last_mut() {
            c.round.push((r, k));
        }
    }
    pub(super) fn widen(&self) {
        self.clips.borrow_mut().pop();
    }
    /// A rectangle around everything that may be drawn now.
    pub fn seen(&self) -> R {
        let c = self.clips.borrow();
        let parts = c.last().map_or(&[][..], |c| &c.parts);
        parts.iter().copied().reduce(|a, b| R::new(a.l.min(b.l), a.t.min(b.t), a.r.max(b.r), a.b.max(b.b))).unwrap_or(R::new(0, 0, 0, 0))
    }

    pub fn covers(&self, r: R) -> bool {
        let area = |r: R| r.w() as i64 * r.h() as i64;
        self.clips.borrow().last().is_some_and(|c| c.parts.iter().map(|p| p.and(r)).filter(|p| !p.empty()).map(area).sum::<i64>() == area(r))
    }

    /// The pixels, once GDI is done with them. Each piece: where it begins (x, y), and its row.
    pub fn rows(&self, r: R, mut each: impl FnMut(i32, i32, &mut [u32])) {
        let clips = self.clips.borrow();
        let Some(Clip { parts, round }) = clips.last() else { return };
        let mut flushed = false;
        for p in parts.iter().map(|p| p.and(r)).filter(|p| !p.empty()) {
            if !flushed {
                unsafe { GdiFlush() };
                flushed = true;
            }
            for y in p.t..p.b {
                let (mut l, mut r) = (p.l, p.r);
                for (r0, k) in round {
                    let up = (y - r0.t).min(r0.b - 1 - y);
                    if up < *k {
                        let (k, off) = (*k as f32, *k as f32 - up as f32 - 0.5);
                        let gone = (k - (k * k - off * off).max(0.0).sqrt()).round() as i32;
                        (l, r) = (l.max(r0.l + gone), r.min(r0.r - gone));
                    }
                }
                if l < r {
                    each(l, y, unsafe { std::slice::from_raw_parts_mut(self.bits.add((y * self.w + l) as usize), (r - l) as usize) });
                }
            }
        }
    }

    /// Single pixels: `lay` puts the light on what is there.
    pub fn points(&self, all: &[(i32, i32, u32)], lay: impl Fn(u32, u32) -> u32) {
        unsafe { GdiFlush() };
        let clips = self.clips.borrow();
        for r in clips.last().map_or(&[][..], |c| &c.parts) {
            for &(x, y, c) in all.iter().filter(|p| r.contains(p.0, p.1)) {
                unsafe {
                    let px = self.bits.add((y * self.w + x) as usize);
                    *px = lay(*px, c);
                }
            }
        }
    }

    /// A surface with this outline.
    pub fn fill(&self, r: R, shape: &Shape, c: Rgb, a: f32) {
        let half = r.w().min(r.h()) as f32 / 2.0;
        let shape = match *shape {
            Shape::Round(k) => Shape::Round(k.min(half)),
            Shape::Cut(k) => Shape::Cut(k.clamp(0.0, half)),
        };
        let (Shape::Round(k) | Shape::Cut(k)) = shape;
        let k = k.ceil() as i32;
        let over = code(c);
        let much = (a.clamp(0.0, 1.0) * 256.0).round() as u32;
        self.rows(r, |x, y, row| {
            let (up, down) = (y - r.t, r.b - 1 - y);
            let end = x + row.len() as i32;
            let (mut from, mut to) = (x, end);
            if up < k || down < k {
                let corner = |px: &mut u32, x: i32| {
                    let (left, right) = (x - r.l, r.r - 1 - x);
                    let in_it = within(&shape, left.min(right), up.min(down), (left < right) == (up < down));
                    *px = lay(*px, over, (much as f32 * in_it + 0.5) as u32);
                };
                (from, to) = ((r.l + k).clamp(x, end), (r.r - k).clamp(x, end));
                to = to.max(from);
                for i in (x..from).chain(to..end) {
                    corner(&mut row[(i - x) as usize], i);
                }
            }
            let mid = &mut row[(from - x) as usize..(to - x) as usize];
            lay_row(mid, over, much);
        });
    }
}

impl Drop for Plate {
    fn drop(&mut self) {
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bmp as _);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixels(p: &Plate) -> Vec<u32> {
        let mut out = vec![];
        p.rows(R::new(0, 0, p.w, p.h), |_, _, row| out.extend_from_slice(row));
        out
    }

    #[test]
    fn a_surface_has_its_corners_and_keeps_to_its_place() {
        let p = Plate::new(40, 30).unwrap();
        p.fill(R::new(5, 5, 35, 25), &Shape::Round(8.0), Rgb(200, 100, 50), 1.0);
        let v = pixels(&p);
        let at = |x: usize, y: usize| v[y * 40 + x];
        assert_eq!((at(20, 15), at(5, 15), at(5, 5), at(34, 24), at(4, 15)), (0xc86432, 0xc86432, 0, 0, 0));
        assert_eq!(at(6, 9), at(33, 20), "the corners are alike");
        // half of it, and only in two places
        p.only(&[R::new(0, 0, 10, 30), R::new(20, 0, 30, 30)]);
        p.fill(R::new(0, 0, 40, 30), &Shape::Cut(6.0), Rgb(0, 0, 0), 0.5);
        p.only(&[R::new(0, 0, 40, 30)]);
        let w = pixels(&p);
        assert_eq!((w[15 * 40 + 8] >> 16, w[15 * 40 + 15] >> 16, w[15 * 40 + 25] >> 16), (100, 200, 100));
    }

    #[test]
    fn a_row_is_laid_as_its_pixels_are() {
        for (a, len) in [(0, 9), (14, 5), (128, 4), (237, 7), (256, 3)] {
            let was: Vec<u32> = (0..len).map(|i| i * 0x1d3b59).collect();
            let mut row = was.clone();
            lay_row(&mut row, 0xf2a65a, a);
            assert!(row.iter().zip(&was).all(|(r, w)| r & 0xffffff == lay(*w, 0xf2a65a, a)), "{a}");
        }
    }

    #[test]
    fn a_region_comes_back_as_its_rectangles() {
        let rgn = region(&[R::new(0, 0, 10, 10), R::new(10, 0, 20, 10), R::new(5, 30, 8, 40)]);
        let v = rects(rgn);
        unsafe { DeleteObject(rgn as _) };
        assert_eq!(v.iter().map(|r| (r.l, r.t, r.r, r.b)).collect::<Vec<_>>(), [(0, 0, 20, 10), (5, 30, 8, 40)]);
    }

    #[test]
    fn a_clip_may_have_round_corners() {
        let p = Plate::new(20, 20).unwrap();
        p.narrow(R::new(2, 2, 18, 18));
        p.round(R::new(2, 2, 18, 18), 6);
        p.fill(R::new(0, 0, 20, 20), &Shape::Round(0.0), Rgb(0, 0, 255), 1.0);
        p.widen();
        let v = pixels(&p);
        let of = |y: usize| v[y * 20..][..20].iter().filter(|p| **p != 0).count();
        assert_eq!((of(1), of(2), of(10), of(17)), (0, 8, 16, 8));
        assert_eq!(p.seen(), R::new(0, 0, 20, 20));
    }
}
