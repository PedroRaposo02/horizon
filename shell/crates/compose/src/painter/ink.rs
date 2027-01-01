//! What is drawn with a brush: washes, strokes of a pen, petals, leaves and snow. For the look Seasons.
use super::*;
use std::f32::consts::TAU;
use vitral_shapes::season::{AUTUMN, SPRING, SUMMER};

type At = (f32, f32);
/// Turned by `turn` around `o`, `k` times as large.
fn placed(o: At, k: f32, turn: f32) -> impl Fn(f32, f32) -> Vector2 {
    let (s, c) = turn.sin_cos();
    move |x, y| v2(o.0 + (x * c - y * s) * k, o.1 + (x * s + y * c) * k)
}
/// The seven points of a maple leaf: where they look, and how long they are.
const LOBES: [(f32, f32); 7] = [(-2.35, 0.52), (-1.55, 0.80), (-0.78, 0.95), (0.0, 1.0), (0.78, 0.95), (1.55, 0.80), (2.35, 0.52)];

impl Painter<'_> {
    fn filled(&self, col: Color, build: impl FnOnce(&ID2D1GeometrySink)) {
        if let (Some(g), Some(b)) = (self.path(build), self.brush(col)) {
            unsafe { self.dc.FillGeometry(&g, &b, None) }
        }
    }
    /// A soft line through these points.
    pub fn pen(&self, pts: &[At], width: f32, col: Color) {
        if pts.len() < 2 {
            return;
        }
        let at = |i: isize| pts[i.clamp(0, pts.len() as isize - 1) as usize];
        let g = self.path(|s| unsafe {
            s.BeginFigure(v2(pts[0].0, pts[0].1), D2D1_FIGURE_BEGIN_HOLLOW);
            curve(s, &at, pts.len() as isize - 1);
            s.EndFigure(D2D1_FIGURE_END_OPEN);
        });
        if let (Some(g), Some(b)) = (g, self.brush(col)) {
            unsafe { self.dc.DrawGeometry(&g, &b, width, &self.gfx.shared.round) }
        }
    }
    /// What is under a soft line, down to `floor`: a hill, a cloud, a drift of snow.
    pub fn hill(&self, pts: &[At], floor: f32, above: Color, below: Color) {
        let at = |i: isize| pts[i.clamp(0, pts.len() as isize - 1) as usize];
        let (first, last) = (at(0), at(pts.len() as isize - 1));
        let top = pts.iter().map(|p| p.1).fold(floor, f32::min);
        let g = self.path(|s| unsafe {
            s.BeginFigure(v2(first.0, floor), D2D1_FIGURE_BEGIN_FILLED);
            s.AddLine(v2(first.0, first.1));
            curve(s, &at, pts.len() as isize - 1);
            s.AddLine(v2(last.0, floor));
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
        });
        if let (Some(g), Some(b)) = (g, self.gradient(&[(0.0, above), (1.0, below)], (0.0, top), (0.0, floor))) {
            unsafe { self.dc.FillGeometry(&g, &b, None) }
        }
    }
    /// A drop of watercolour that has dried: not quite round, and darker where it ends.
    pub fn wash(&self, (x, y): At, (rx, ry): At, seed: f32, col: Color) {
        const N: isize = 9;
        let at = |i: isize| {
            let i = i.rem_euclid(N) as f32;
            let (s, c) = (i / N as f32 * TAU).sin_cos();
            let r = 1.0 + 0.10 * (i * 2.4 + seed * 9.0).sin() + 0.06 * (i * 4.1 + seed * 5.0).cos();
            (x + rx * r * c, y + ry * r * s)
        };
        let g = self.path(|s| unsafe {
            let p = at(0);
            s.BeginFigure(v2(p.0, p.1), D2D1_FIGURE_BEGIN_FILLED);
            curve(s, &at, N);
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
        });
        if let (Some(g), Some(b), Some(e)) = (g, self.brush(col), self.brush(col.alpha(col.a * 0.55))) {
            unsafe {
                self.dc.FillGeometry(&g, &b, None);
                self.dc.DrawGeometry(&g, &e, 1.2, None);
            }
        }
    }
    /// One stroke of a round brush, from twelve o'clock: it begins wide and runs out.
    pub fn sweep(&self, (x, y): At, r: f32, width: f32, (from, to): At, col: Color) {
        let n = ((to - from).abs() * 48.0).ceil().max(2.0) as i32;
        let edge = |i: i32, side: f32| {
            let t = i as f32 / n as f32;
            let (s, c) = ((from + (to - from) * t) * TAU).sin_cos();
            let q = r + side * width / 2.0 * (1.0 - 0.82 * t * t) * (t * 14.0).min(1.0).sqrt();
            v2(x + q * s, y - q * c)
        };
        self.filled(col, |s| unsafe {
            s.BeginFigure(edge(0, 1.0), D2D1_FIGURE_BEGIN_FILLED);
            (1..=n).for_each(|i| s.AddLine(edge(i, 1.0)));
            (0..=n).rev().for_each(|i| s.AddLine(edge(i, -1.0)));
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
        });
    }
    /// A straight stroke of the brush: thin, wide, and thin again.
    pub fn stroke_of(&self, a: At, b: At, width: f32, col: Color) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy).max(0.01);
        let at = |t: f32, side: f32| v2(a.0 + dx * t - dy / long * side * width, a.1 + dy * t + dx / long * side * width);
        self.filled(col, |s| unsafe {
            s.BeginFigure(at(0.0, 0.0), D2D1_FIGURE_BEGIN_FILLED);
            s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: at(0.06, -0.62), point2: at(0.5, -0.5), point3: at(1.0, 0.0) });
            s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: at(0.6, 0.62), point2: at(0.12, 0.7), point3: at(0.0, 0.0) });
            s.EndFigure(D2D1_FIGURE_END_CLOSED);
        });
    }
    /// What falls in this mood: a petal, a leaf, a maple leaf or a flake, `size` high and turned by `turn`.
    pub fn motif(&self, mood: u8, o: At, size: f32, turn: f32, col: Color) {
        let at = placed(o, size / 2.0, turn);
        let bend = |s: &ID2D1GeometrySink, a: Vector2, b: Vector2| unsafe { s.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: a, point2: b }) };
        match mood {
            SPRING => self.filled(col, |s| unsafe {
                s.BeginFigure(at(0.0, 1.0), D2D1_FIGURE_BEGIN_FILLED);
                bend(s, at(-0.78, 0.3), at(-0.66, -0.3));
                bend(s, at(-0.56, -0.86), at(-0.2, -1.0));
                s.AddLine(at(0.0, -0.66));
                s.AddLine(at(0.2, -1.0));
                bend(s, at(0.56, -0.86), at(0.66, -0.3));
                bend(s, at(0.78, 0.3), at(0.0, 1.0));
                s.EndFigure(D2D1_FIGURE_END_CLOSED);
            }),
            SUMMER => {
                self.filled(col, |s| unsafe {
                    s.BeginFigure(at(0.0, -1.0), D2D1_FIGURE_BEGIN_FILLED);
                    bend(s, at(0.78, 0.0), at(0.0, 0.8));
                    bend(s, at(-0.78, 0.0), at(0.0, -1.0));
                    s.EndFigure(D2D1_FIGURE_END_CLOSED);
                });
                let (a, b) = (at(0.0, 0.3), at(0.05, 1.05));
                self.line((a.X, a.Y), (b.X, b.Y), (size * 0.06).max(0.6), col);
            }
            AUTUMN => {
                self.filled(col, |s| unsafe {
                    let out = |a: f32, r: f32| at(a.sin() * r, 0.12 - a.cos() * r);
                    s.BeginFigure(out(-2.9, 0.2), D2D1_FIGURE_BEGIN_FILLED);
                    for (i, (a, r)) in LOBES.into_iter().enumerate() {
                        bend(s, out(a - 0.34, r * 0.72), out(a, r * 1.06));
                        let next = LOBES.get(i + 1).map_or(2.9, |n| (a + n.0) / 2.0);
                        bend(s, out(a + 0.34, r * 0.72), out(next, if i == 6 { 0.2 } else { 0.44 }));
                    }
                    s.EndFigure(D2D1_FIGURE_END_CLOSED);
                });
                let (a, b) = (at(0.0, 0.1), at(0.06, 1.0));
                self.line((a.X, a.Y), (b.X, b.Y), (size * 0.06).max(0.6), col);
            }
            _ => {
                let w = (size * 0.075).max(0.7);
                let line = |a: Vector2, b: Vector2| self.line((a.X, a.Y), (b.X, b.Y), w, col);
                for i in 0..6 {
                    let arm = placed(o, size / 2.0, turn + i as f32 * TAU / 6.0);
                    line(arm(0.0, 0.0), arm(0.0, -0.96));
                    if size > 9.0 {
                        line(arm(0.0, -0.52), arm(0.24, -0.78));
                        line(arm(0.0, -0.52), arm(-0.24, -0.78));
                    }
                }
            }
        }
    }
    /// The whole of it: a blossom, a sun, a leaf, a flake in its light. `part`: how much of it is there, petal by petal.
    pub fn emblem(&self, mood: u8, o: At, size: f32, part: f32, (col, heart): (Color, Color)) {
        match mood {
            SPRING => {
                for i in 0..5 {
                    let a = i as f32 * TAU / 5.0;
                    let (s, c) = a.sin_cos();
                    let on = part * 5.0 > i as f32 + 0.01;
                    self.motif(mood, (o.0 + s * size * 0.27, o.1 - c * size * 0.27), size * 0.50, a, col.alpha(col.a * if on { 1.0 } else { 0.28 }));
                }
                self.circle(o.0, o.1, size * 0.085, heart);
            }
            SUMMER => {
                self.circle(o.0, o.1, size * 0.24, col);
                for i in 0..10 {
                    let (s, c) = (i as f32 * TAU / 10.0).sin_cos();
                    let (a, b) = (size * 0.33, size * if i % 2 == 0 { 0.49 } else { 0.43 });
                    let on = part * 10.0 > i as f32 + 0.01;
                    self.line((o.0 + s * a, o.1 - c * a), (o.0 + s * b, o.1 - c * b), (size * 0.065).max(0.8), heart.alpha(heart.a * if on { 1.0 } else { 0.3 }));
                }
            }
            _ => {
                if part < 1.0 {
                    self.arc(o.0, o.1, size * 0.5, (size * 0.07).max(1.0), 0.0, part, heart);
                }
                self.motif(mood, o, size * if part < 1.0 { 0.66 } else { 0.94 }, if mood == AUTUMN { 0.18 } else { 0.0 }, col);
            }
        }
    }
}

/// From the first point through `n` more, each bend as the points beside it have it.
fn curve(s: &ID2D1GeometrySink, at: &dyn Fn(isize) -> At, n: isize) {
    for i in 0..n {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let (p, q) = ((b.0 + (c.0 - a.0) / 6.0, b.1 + (c.1 - a.1) / 6.0), (c.0 - (d.0 - b.0) / 6.0, c.1 - (d.1 - b.1) / 6.0));
        unsafe { s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: v2(p.0, p.1), point2: v2(q.0, q.1), point3: v2(c.0, c.1) }) }
    }
}
