//! Lines and surfaces of light: half transparent, with gradients, at any place between two pixels. They are worked out here,
//! straight into the pixels: how far a pixel is from a line says how much of the line it gets.
use super::{G, R, Rgb, plate::{Plate, blend, code, lay_row}};
use std::cell::RefCell;

pub type P = (f32, f32);

/// What the edge of a surface is like in the look of now.
pub enum Shape {
    Round(f32),
    /// Two corners cut off, as of a metal plate.
    Cut(f32),
}

pub struct Light<'a> {
    on: &'a Plate,
}

thread_local! {
    /// Room to work in: how much of each pixel is inside of something.
    static ROOM: RefCell<Vec<f32>> = const { RefCell::new(vec![]) };
    /// How far each pixel is from a line. Between two lines all of it is `f32::MAX`.
    static FAR: RefCell<Vec<f32>> = const { RefCell::new(vec![]) };
}

fn span(p: &[P], by: f32) -> R {
    let (mut l, mut t, mut r, mut b) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &(x, y) in p {
        (l, t, r, b) = (l.min(x), t.min(y), r.max(x), b.max(y));
    }
    R::new((l - by).floor() as i32, (t - by).floor() as i32, (r + by).ceil() as i32, (b + by).ceil() as i32)
}

/// The points around a circle, near enough to each other to look round.
fn around(c: P, r: f32, from: f32, sweep: f32) -> Vec<P> {
    let n = (r * sweep.to_radians().abs() / 2.5).ceil().clamp(2.0, 400.0) as usize;
    (0..=n).map(|i| {
        let (s, k) = (from + sweep * i as f32 / n as f32).to_radians().sin_cos();
        (c.0 + r * k, c.1 + r * s)
    }).collect()
}

/// How much of the pixels between `from` and `to` is in a polygon: `out` has `w` + 2 numbers for each of `h` rows, and what
/// is in a pixel is the sum of its row up to there.
fn edge(out: &mut [f32], w: usize, h: usize, from: P, to: P) {
    if from.1 == to.1 {
        return;
    }
    let (sign, a, b) = if from.1 < to.1 { (1.0, from, to) } else { (-1.0, to, from) };
    let slope = (b.0 - a.0) / (b.1 - a.1);
    let mut x = a.0 + if a.1 < 0.0 { -a.1 * slope } else { 0.0 };
    for y in a.1.max(0.0) as usize..h.min(b.1.max(0.0).ceil() as usize) {
        let high = (y as f32 + 1.0).min(b.1) - (y as f32).max(a.1);
        let next = x + slope * high;
        let (l, r) = if x < next { (x, next) } else { (next, x) };
        let (l, r) = (l.clamp(0.0, w as f32), r.clamp(0.0, w as f32));
        let row = &mut out[y * (w + 2)..][..w + 2];
        let (first, d) = (l as usize, sign * high);
        if r <= first as f32 + 1.0 {
            let far = (l + r) / 2.0 - first as f32;
            row[first] += d * (1.0 - far);
            row[first + 1] += d * far;
        } else {
            // over several pixels: each gets the part of the height the edge has within it
            let per = d / (r - l);
            let (mut at, mut carry) = (l, 0.0);
            let mut i = first;
            while at < r {
                let end = (i as f32 + 1.0).min(r);
                let (part, far) = (per * (end - at), (at + end) / 2.0 - i as f32);
                row[i] += carry + part * (1.0 - far);
                carry = part * far;
                (at, i) = (end, i + 1);
            }
            row[i] += carry;
        }
        x = next;
    }
}

impl Light<'_> {
    /// One straight line with square ends, its strength given along the way from 0 to 1.
    fn bar(&self, a: P, b: P, c: Rgb, w: f32, strength: impl Fn(f32) -> f32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = dx.hypot(dy);
        if len <= 0.0 {
            return;
        }
        let (ux, uy, half) = (dx / len, dy / len, w.max(1.0) / 2.0 + 0.5);
        self.on.rows(span(&[a, b], half), |x0, y, row| {
            let py = y as f32 + 0.5 - a.1;
            // only the pixels of this row that are near
            let (mut from, mut to) = (0, row.len());
            if uy.abs() > 1e-3 {
                let (mid, far) = (a.0 + py * ux / uy, half / uy.abs());
                from = ((mid - far).floor() as i32 - x0).clamp(0, to as i32) as usize;
                to = ((mid + far).ceil() as i32 + 1 - x0).clamp(from as i32, to as i32) as usize;
            }
            for (i, px) in row[from..to].iter_mut().enumerate() {
                let dx = (x0 + (from + i) as i32) as f32 + 0.5 - a.0;
                let (along, off) = (dx * ux + py * uy, (dy_across(dx, py, ux, uy)).abs());
                let much = (half - off).clamp(0.0, 1.0) * (along + 0.5).clamp(0.0, 1.0) * (len - along + 0.5).clamp(0.0, 1.0);
                if much > 0.0 {
                    *px = blend(*px, c, much * strength((along / len).clamp(0.0, 1.0)));
                }
            }
        });
    }

    /// A bent line. Each layer is a width and how strong it is; `strength` says how much of that there is at (x, y).
    fn stroke(&self, p: &[P], c: Rgb, layers: &[(f32, f32)], strength: impl Fn(f32, f32) -> f32) {
        let reach = layers.iter().map(|l| l.0.max(1.0)).fold(0.0, f32::max) / 2.0 + 0.5;
        let all = span(p, reach).and(self.on.seen());
        if p.len() < 2 || all.empty() {
            return;
        }
        let (w, h) = (all.w() as usize, all.h() as usize);
        let closed = p[0] == p[p.len() - 1];
        FAR.with_borrow_mut(|far| {
            if far.len() < w * h {
                far.resize(w * h, f32::MAX);
            }
            // where a line comes near, for every row of every piece this wide: most of the room is empty
            const PIECE: usize = 32;
            let pieces = w.div_ceil(PIECE);
            let mut touched = vec![(u16::MAX, 0u16); h * pieces];
            for (n, s) in p.windows(2).enumerate() {
                let (a, b) = (s[0], s[1]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let len = dx.hypot(dy);
                if len < 1e-4 {
                    continue;
                }
                let (ux, uy) = (dx / len, dy / len);
                let near = span(s, reach).and(all);
                let (first, last) = (!closed && n == 0, !closed && n + 2 == p.len());
                for y in near.t..near.b {
                    let py = y as f32 + 0.5 - a.1;
                    let (mut from, mut to) = (near.l, near.r);
                    if uy.abs() > 1e-3 {
                        let (mid, off) = (a.0 + py * ux / uy, reach / uy.abs());
                        from = from.max((mid - off - (reach * ux / uy).abs()).floor() as i32);
                        to = to.min((mid + off + (reach * ux / uy).abs()).ceil() as i32 + 1);
                    }
                    if from >= to {
                        continue;
                    }
                    let (row, l, r) = ((y - all.t) as usize, (from - all.l) as usize, (to - all.l) as usize);
                    for n in l / PIECE..=(r - 1) / PIECE {
                        let t = &mut touched[row * pieces + n];
                        *t = (t.0.min(l.max(n * PIECE) as u16), t.1.max(r.min((n + 1) * PIECE) as u16));
                    }
                    for (i, d) in far[row * w + l..row * w + r].iter_mut().enumerate() {
                        let px = (from + i as i32) as f32 + 0.5 - a.0;
                        let along = px * ux + py * uy;
                        if first && along < 0.0 || last && along > len {
                            continue; // the ends are square
                        }
                        let (ex, ey) = (px - along.clamp(0.0, len) * ux, py - along.clamp(0.0, len) * uy);
                        *d = d.min(ex * ex + ey * ey);
                    }
                }
            }
            self.on.rows(all, |x0, y, row| {
                let n = (y - all.t) as usize;
                let (l, r) = ((x0 - all.l) as usize, (x0 - all.l) as usize + row.len());
                for t in &touched[n * pieces + l / PIECE..=n * pieces + (r - 1) / PIECE] {
                    for i in (t.0 as usize).max(l)..(t.1 as usize).min(r) {
                        let d = far[n * w + i];
                        if d > reach * reach {
                            continue;
                        }
                        let d = d.sqrt();
                        let through: f32 = layers.iter().map(|(w, a)| 1.0 - a * (w.max(1.0) / 2.0 + 0.5 - d).clamp(0.0, 1.0)).product();
                        let px = &mut row[i - l];
                        *px = blend(*px, c, (1.0 - through) * strength((all.l + i as i32) as f32 + 0.5, y as f32 + 0.5));
                    }
                }
            });
            for (n, t) in touched.iter().enumerate().filter(|(_, t)| t.0 < t.1) {
                far[n / pieces * w..][t.0 as usize..t.1 as usize].fill(f32::MAX);
            }
        });
    }

    /// The inside of a polygon, as strong as `strength` says for the height.
    fn inside(&self, p: &[P], c: Rgb, strength: impl Fn(f32) -> f32) {
        // the same numbers whatever part of the window is painted
        let all = span(p, 0.0).and(R::new(0, 0, self.on.w, self.on.h));
        if p.len() < 3 || all.empty() || all.and(self.on.seen()).empty() {
            return;
        }
        let (w, h) = (all.w() as usize, all.h() as usize);
        ROOM.with_borrow_mut(|room| {
            room.clear();
            room.resize((w + 2) * h, 0.0);
            let at = |p: P| (p.0 - all.l as f32, p.1 - all.t as f32);
            for (i, &a) in p.iter().enumerate() {
                edge(room, w, h, at(a), at(p[(i + 1) % p.len()]));
            }
            self.on.rows(all, |x0, y, row| {
                let edges = &room[(y - all.t) as usize * (w + 2)..][..w];
                let a = strength(y as f32 + 0.5);
                let skip = (x0 - all.l) as usize;
                let mut sum: f32 = edges[..skip].iter().sum();
                let (mut i, end) = (0, row.len());
                while i < end {
                    // as far as no edge comes it is all the same
                    let same = edges[skip + i..skip + end].iter().position(|v| *v != 0.0).unwrap_or(end - i);
                    let much = |sum: f32| (sum.abs().min(1.0) * a * 256.0 + 0.5) as u32;
                    if same > 0 && much(sum) > 0 {
                        lay_row(&mut row[i..i + same], code(c), much(sum));
                    }
                    i += same;
                    while i < end && edges[skip + i] != 0.0 {
                        sum += edges[skip + i];
                        lay_row(&mut row[i..i + 1], code(c), much(sum));
                        i += 1;
                    }
                }
            });
        });
    }

    /// Everything nearer than `r`, as strong as `strength` says for the distance; so many pixels at a time are alike.
    fn spot(&self, m: P, r: f32, c: Rgb, even: usize, strength: impl Fn(f32) -> f32) {
        self.on.rows(span(&[m], r), |x0, y, row| {
            let dy = y as f32 + 0.5 - m.1;
            let half = (r * r - dy * dy).max(0.0).sqrt() + 1.0;
            let from = ((m.0 - half) as i32 - x0).clamp(0, row.len() as i32);
            let to = ((m.0 + half) as i32 + 1 - x0).clamp(from, row.len() as i32);
            for (i, some) in row[from as usize..to as usize].chunks_mut(even).enumerate() {
                let dx = (x0 + from + (i * even) as i32) as f32 + even as f32 / 2.0 - m.0;
                lay_row(some, code(c), (strength((dx * dx + dy * dy).sqrt()).max(0.0) * 256.0 + 0.5) as u32);
            }
        });
    }

    pub fn lines(&self, p: &[P], c: Rgb, a: f32, w: f32) {
        match p {
            _ if a <= 0.0 => {}
            [from, to] => self.bar(*from, *to, c, w, |_| a),
            _ => self.stroke(p, c, &[(w, a)], |_, _| 1.0),
        }
    }
    pub fn dashes(&self, (from, to): (P, P), c: Rgb, a: f32, w: f32) {
        let len = (to.0 - from.0).hypot(to.1 - from.1);
        let at = |d: f32| (from.0 + (to.0 - from.0) * d / len, from.1 + (to.1 - from.1) * d / len);
        // three long, one free
        for i in 0..(len / w / 4.0).ceil() as i32 {
            let d = i as f32 * w * 4.0;
            self.bar(at(d), at((d + w * 3.0).min(len)), c, w, |_| a);
        }
    }
    /// A glowing line that comes out of nothing at its left end.
    pub fn dawning(&self, p: &[P], c: Rgb, a: f32, w: f32) {
        if p.len() < 2 {
            return;
        }
        let (x0, x1) = (p[0].0, p[p.len() - 1].0.max(p[0].0 + 1.0));
        self.stroke(p, c, &[(w * 5.5, a * 0.10), (w * 2.8, a * 0.22), (w, a)], |x, _| {
            let t = ((x - x0) / (x1 - x0)).clamp(0.0, 1.0);
            if t < 0.3 { t * 2.5 } else { 0.75 + (t - 0.3) / 2.8 }
        });
    }
    /// A line that glows.
    pub fn strand(&self, p: &[P], c: Rgb, a: f32, w: f32) {
        self.stroke(p, c, &[(w * 5.5, a * 0.10), (w * 2.8, a * 0.22), (w, a)], |_, _| 1.0);
    }
    pub fn fill(&self, p: &[P], c: Rgb, a: f32) {
        self.inside(p, c, |_| a);
    }
    /// Filled from `a.1` at the height `a.0` to `b.1` at `b.0`.
    pub fn fade(&self, p: &[P], c: Rgb, a: (f32, f32), b: (f32, f32)) {
        let high = (b.0 - a.0).max(1.0);
        self.inside(p, c, |y| a.1 + (b.1 - a.1) * ((y - a.0) / high).clamp(0.0, 1.0));
    }
    /// A thin bar that fades along its length.
    pub fn beam(&self, from: P, to: P, c: Rgb, a: (f32, f32), w: f32) {
        self.bar(from, to, c, w, |t| a.0 + (a.1 - a.0) * t);
    }
    /// Degrees from three o'clock, clockwise.
    pub fn arc(&self, c: P, r: f32, from: f32, sweep: f32, col: Rgb, a: f32, w: f32) {
        if a <= 0.0 {
            return;
        }
        if sweep >= 360.0 {
            let half = w.max(1.0) / 2.0 + 0.5;
            return self.spot(c, r + half, col, 1, |d| a * (half - (d - r).abs()).clamp(0.0, 1.0));
        }
        self.stroke(&around(c, r, from, sweep), col, &[(w, a)], |_, _| 1.0);
    }
    pub fn disc(&self, c: P, r: f32, col: Rgb, a: f32) {
        self.spot(c, r + 0.5, col, 1, |d| a * (r + 0.5 - d).clamp(0.0, 1.0));
    }
    /// Light around a point, gone at `r`.
    pub fn glow(&self, c: P, r: f32, col: Rgb, a: f32) {
        // a wide one changes by less than a step from one pixel to the next
        self.spot(c, r, col, ((r / a.max(0.01) / 256.0) as usize).clamp(1, 16), |d| a * (1.0 - d / r).max(0.0));
    }
    pub fn plate(&self, r: R, shape: Shape, c: Rgb, a: f32) {
        self.on.fill(r, &shape, c, a);
    }
    pub fn frame(&self, r: R, shape: Shape, c: Rgb, a: f32, w: f32) {
        let (x0, y0, x1, y1) = (r.l as f32 + w / 2.0, r.t as f32 + w / 2.0, r.r as f32 - w / 2.0, r.b as f32 - w / 2.0);
        let side = |from: P, to: P| self.bar(from, to, c, w, |_| a);
        let half = (x1 - x0).min(y1 - y0) / 2.0;
        match shape {
            Shape::Round(k) if k > 0.5 => {
                let k = k.min(half);
                side((x0 + k, y0), (x1 - k, y0));
                side((x0 + k, y1), (x1 - k, y1));
                side((x0, y0 + k), (x0, y1 - k));
                side((x1, y0 + k), (x1, y1 - k));
                for (m, from) in [((x0 + k, y0 + k), 180.0), ((x1 - k, y0 + k), 270.0), ((x1 - k, y1 - k), 0.0), ((x0 + k, y1 - k), 90.0)] {
                    self.arc(m, k, from, 90.0, c, a, w);
                }
            }
            Shape::Round(_) => self.frame(r, Shape::Cut(0.0), c, a, w),
            Shape::Cut(k) => {
                let k = k.clamp(0.0, half);
                // the sides reach to the outer edge where there is a corner; the slanted ones lie between their ends
                let o = w / 2.0;
                side((x0 + k - if k > 0.0 { 0.0 } else { o }, y0), (x1 + o, y0));
                side((x0 - o, y1), (x1 - k + if k > 0.0 { 0.0 } else { o }, y1));
                side((x0, y0 + k.max(o)), (x0, y1 - o));
                side((x1, y0 + o), (x1, y1 - k.max(o)));
                if k > 0.0 {
                    side((x0, y0 + k), (x0 + k, y0));
                    side((x1, y1 - k), (x1 - k, y1));
                }
            }
        }
    }
}

fn dy_across(dx: f32, dy: f32, ux: f32, uy: f32) -> f32 {
    dy * ux - dx * uy
}

/// The brackets at the corners of an instrument.
pub fn brackets(l: &Light, r: R, len: f32, c: Rgb, a: f32, w: f32) {
    let (x0, y0, x1, y1) = (r.l as f32 + w / 2.0, r.t as f32 + w / 2.0, r.r as f32 - w / 2.0, r.b as f32 - w / 2.0);
    for (x, y, dx, dy) in [(x0, y0, len, len), (x1, y0, -len, len), (x0, y1, len, -len), (x1, y1, -len, -len)] {
        l.lines(&[(x + dx, y), (x, y), (x, y + dy)], c, a, w);
    }
}

impl G<'_> {
    pub fn f(&self, v: f32) -> f32 {
        v * self.s as f32
    }
    pub fn light(&self, draw: impl FnOnce(&Light)) {
        if let Some(on) = self.on {
            draw(&Light { on });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: Rgb = Rgb(255, 255, 255);

    /// How much light there is on each pixel, 0 to 1.
    fn drawn(parts: &[R], draw: impl Fn(&Light)) -> Vec<f32> {
        let p = Plate::new(60, 40).unwrap();
        p.only(parts);
        draw(&Light { on: &p });
        p.only(&[R::new(0, 0, 60, 40)]);
        let mut out = vec![];
        p.rows(R::new(0, 0, 60, 40), |_, _, row| out.extend(row.iter().map(|p| (p & 255) as f32 / 255.0)));
        out
    }
    const ALL: R = R { l: 0, t: 0, r: 60, b: 40 };

    #[test]
    fn a_surface_has_the_light_of_its_size() {
        let sum = |draw: &dyn Fn(&Light)| drawn(&[ALL], draw).iter().sum::<f32>();
        let near = |got: f32, want: f32| assert!((got - want).abs() < want * 0.03, "{got} for {want}");
        near(sum(&|l| l.fill(&[(5.3, 5.2), (45.8, 9.1), (20.4, 33.7)], WHITE, 1.0)), 543.9);
        near(sum(&|l| l.fill(&[(5.3, 5.2), (20.4, 33.7), (45.8, 9.1)], WHITE, 1.0)), 543.9); // the other way round
        near(sum(&|l| l.fill(&[(10.5, 10.0), (20.0, 10.0), (20.0, 20.5), (10.5, 20.5)], WHITE, 0.5)), 49.9);
        near(sum(&|l| l.disc((30.2, 20.1), 10.0, WHITE, 1.0)), 314.2);
        near(sum(&|l| l.lines(&[(5.0, 5.0), (45.0, 35.0)], WHITE, 1.0, 2.0)), 100.0);
        near(sum(&|l| l.lines(&[(5.0, 10.5), (45.0, 10.5)], WHITE, 1.0, 1.0)), 40.0);
        near(sum(&|l| l.lines(&[(5.0, 10.0), (30.0, 10.0), (30.0, 30.0)], WHITE, 1.0, 2.0)), 90.0);
        near(sum(&|l| l.arc((30.0, 20.0), 12.0, 0.0, 360.0, WHITE, 1.0, 2.0)), 150.8);
        near(sum(&|l| l.arc((30.0, 20.0), 12.0, 40.0, 180.0, WHITE, 1.0, 2.0)), 75.4);
    }

    #[test]
    fn a_part_of_the_window_is_painted_as_the_whole_is() {
        let draw = |l: &Light| {
            let p: Vec<P> = (0..12).map(|i| (4.0 + i as f32 * 4.7, 20.0 + 11.0 * (i as f32 * 0.9).sin())).collect();
            l.strand(&p, WHITE, 0.9, 1.6);
            l.fade(&[&p[..], &[(56.0, 40.0), (4.0, 40.0)]].concat(), WHITE, (9.0, 0.5), (40.0, 0.0));
            l.glow((40.0, 12.0), 14.0, WHITE, 0.7);
            l.frame(ALL.inset(3), Shape::Round(9.0), WHITE, 0.5, 1.0);
            l.frame(ALL.inset(5), Shape::Cut(6.0), WHITE, 0.5, 1.5);
            l.beam((0.0, 3.0), (60.0, 37.0), WHITE, (0.0, 1.0), 1.0);
        };
        let whole = drawn(&[ALL], draw);
        let part = R::new(13, 7, 44, 31);
        let some = drawn(&[part], draw);
        for (i, (a, b)) in whole.iter().zip(&some).enumerate() {
            let inside = part.contains(i as i32 % 60, i as i32 / 60);
            assert_eq!(*b, if inside { *a } else { 0.0 }, "at {}, {}", i % 60, i / 60);
        }
    }
}
