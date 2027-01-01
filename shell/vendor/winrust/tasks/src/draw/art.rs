//! What is behind everything in the window. Its pieces are made once for a look; where something has to be painted they are
//! put together there, which costs little more than copying them.
use super::{cockpit, eclipse, orbit, seasons, sprite::Sprite};
use crate::ui::{plate::Plate, *};
use std::hash::{DefaultHasher, Hash, Hasher};
use winapi::um::wingdi::*;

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
    /// What is behind the instruments, which are painted again and again while they move.
    kept: Option<(Places, Theme, Plate)>,
    pieces: Pieces,
}

/// Red, green and blue, and how much of what is below still comes through.
pub type Ink = [f32; 4];

/// The pieces of the look of now, each by its name and what its size hangs on.
#[derive(Default)]
pub struct Pieces {
    of: Option<Theme>,
    all: Vec<((&'static str, i32), Sprite)>,
    /// Single points of light: where, and red, green and blue. With the size of the window they are enough for.
    pub stars: ((i32, i32), Vec<(i32, i32, u32)>),
}

impl Pieces {
    /// The piece of this name; `make` makes it if it is not there or `size` was another.
    pub fn get(&mut self, name: &'static str, size: i32, make: impl FnOnce() -> Sprite) -> &Sprite {
        if let Some(i) = self.all.iter().position(|p| p.0 == (name, size)) {
            return &self.all[i].1;
        }
        self.all.retain(|p| p.0.0 != name);
        self.all.push(((name, size), make()));
        &self.all[self.all.len() - 1].1
    }
}

/// Less than half a step up or down, from a small tile.
pub fn grain(x: i32, y: i32) -> f32 {
    static TILE: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    TILE.get_or_init(|| (0..128 * 128).map(|i| (noise(i % 128, i / 128) - 0.5) * 0.99).collect())[((y & 127) << 7 | x & 127) as usize]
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
    /// Lays it on `p`, as far as that is painted now.
    pub fn lay(&mut self, g: &G, p: &Plate, at: Places) {
        let (dirty, strip) = (p.seen(), at.strip);
        let inside = !strip.empty() && dirty.and(strip) == dirty;
        if let Some((_, _, kept)) = self.kept.as_ref().filter(|k| inside && k.0 == at && k.1 == g.th) {
            unsafe { BitBlt(g.dc, strip.l, strip.t, strip.w(), strip.h(), kept.dc, 0, 0, SRCCOPY) };
            return;
        }
        if self.pieces.of != Some(g.th) {
            self.pieces = Pieces { of: Some(g.th), ..Pieces::default() };
        }
        match g.th.skin {
            Skin::Orbit => orbit::sky(g, p, &at, &mut self.pieces),
            Skin::Cockpit => cockpit::metal(g, p, &at, &mut self.pieces),
            Skin::Eclipse => eclipse::dark(g, p, &at, &mut self.pieces),
            Skin::Seasons(mood) => seasons::land(g, p, &at, mood, &mut self.pieces),
        }
        if !strip.empty() && p.covers(strip) {
            let old = self.kept.take().map(|k| k.2).filter(|k| k.fits(strip.w(), strip.h()));
            self.kept = old.or_else(|| Plate::with_room(strip.w(), strip.h())).map(|k| {
                unsafe { BitBlt(k.dc, 0, 0, strip.w(), strip.h(), g.dc, strip.l, strip.t, SRCCOPY) };
                (at, g.th, k)
            });
        }
    }
    /// Nobody sees the window: its memory is better used elsewhere.
    pub fn clear(&mut self) {
        *self = Art::default();
        GROUNDS.set((None, vec![]));
    }
}

/// A look, and the grounds made for it: their size and kind.
type Grounds = (Option<Theme>, Vec<((i32, i32, bool), Plate)>);

thread_local! {
    static GROUNDS: std::cell::RefCell<Grounds> = const { std::cell::RefCell::new((None, vec![])) };
}

/// The ground of a graph: `draw` makes it once for each size, then it is copied.
pub fn ground(g: &G, r: R, percent: bool, draw: impl FnOnce(&G, R)) {
    let (w, h) = (r.w(), r.h());
    if w <= 0 || h <= 0 {
        return;
    }
    GROUNDS.with_borrow_mut(|(th, all)| {
        if *th != Some(g.th) {
            all.clear();
            *th = Some(g.th);
        }
        let i = all.iter().position(|a| a.0 == (w, h, percent)).unwrap_or_else(|| {
            // no page has more; a window that changes its size would leave one behind for every size
            let old = if all.len() > 3 { Some(all.remove(0).1).filter(|p| p.fits(w, h)) } else { None };
            if let Some(p) = old.or_else(|| Plate::with_room(w, h)) {
                p.only(&[R::new(0, 0, w, h)]);
                let on = G { dc: p.dc, on: Some(&p), s: g.s, th: g.th, fonts: g.fonts };
                let at = R::new(0, 0, w, h);
                on.fill(at, g.th.card);
                draw(&on, at);
                all.push(((w, h, percent), p));
            }
            all.len().max(1) - 1
        });
        if let Some((_, p)) = all.get(i) {
            unsafe { BitBlt(g.dc, r.l, r.t, w, h, p.dc, 0, 0, SRCCOPY) };
        }
    });
}

/// The colour of a pixel, with the noise that hides the steps.
pub fn pixel(c: [f32; 3], x: i32, y: i32) -> u32 {
    let d = grain(x, y) + 0.5;
    let v = |c: f32| (c + d).clamp(0.0, 255.0) as u32;
    v(c[0]) << 16 | v(c[1]) << 8 | v(c[2])
}

pub fn add(c: &mut Ink, light: Rgb, much: f32) {
    c[0] += light.0 as f32 * much;
    c[1] += light.1 as f32 * much;
    c[2] += light.2 as f32 * much;
}

pub fn mix(c: &mut Ink, to: Rgb, much: f32) {
    let m = much.clamp(0.0, 1.0);
    c[0] += (to.0 as f32 - c[0]) * m;
    c[1] += (to.1 as f32 - c[1]) * m;
    c[2] += (to.2 as f32 - c[2]) * m;
    c[3] *= 1.0 - m;
}
