//! How Seasons draws what each look draws in its own way, see `look`: paper, watercolour and the line of a pen, with what
//! falls in this mood. Petals, leaves, maple leaves or snow; the colours are in `season`.
use super::look::chance;
use crate::ui::*;
use vitral_compose::Painter;
use vitral_core::color::{rgb, Color, Palette};
use vitral_core::{rect, Rect};
use vitral_core::seasons::season::{self, AUTUMN, SPRING, SUMMER};

pub fn second(c: &Palette) -> Color {
    season::second(season::mood(), c.dark)
}
/// What grows and falls: the accent, but the leaves of summer are green.
fn leaf(c: &Palette) -> Color {
    if season::mood() == SUMMER { rgb(if c.dark { 0x7cc48a } else { 0x4f9d5f }) } else { paint(c) }
}
/// The accent as it is on paper: what is large has not to be as deep as letters.
fn paint(c: &Palette) -> Color {
    if c.dark { c.accent } else { c.accent.mix(c.glass, 0.45) }
}
pub fn emblem(p: &Painter, c: &Palette, at: (f32, f32), size: f32, part: f32) {
    let (one, two) = (paint(c), second(c));
    let colours = match season::mood() {
        SPRING => (one, if c.dark { Color::WHITE } else { two }),
        SUMMER => (two, two),
        _ => (one, two),
    };
    p.emblem(season::mood(), at, size, part, colours);
}

/// The paper of an island: a wash at one end, a line that was drawn in one go, and one petal on its edge.
pub fn small(p: &Painter, c: &Palette, a: Rect, seed: f32, dock: bool) {
    let by = if c.dark { 0.30 } else { 0.42 };
    let n = a.h.min(60.0);
    p.glow(a.x + n * 0.4, a.bottom(), n * 1.9, paint(c).alpha(by));
    p.glow(a.right() - n * 0.3, a.y, n * 1.7, second(c).alpha(by));
    let y = if dock { a.y + 2.5 } else { a.bottom() - 2.5 };
    let (l, r) = (a.x + n * 0.55, a.right() - n * 0.55);
    if r > l {
        let pts: Vec<_> = (0..=6).map(|i| (l + (r - l) * i as f32 / 6.0, y + 0.45 * (i as f32 * 2.1 + seed * 7.0).sin())).collect();
        p.pen(&pts, 1.0, c.text.alpha(if c.dark { 0.24 } else { 0.28 }));
    }
    p.motif(season::mood(), (a.right() - n * 0.24, a.y + n * 0.2), (n * 0.24).clamp(7.0, 9.5), 0.7 + seed, paint(c).alpha(0.95));
}

/// The paper of a panel: two washes, a country far away along its foot, and something that hangs into the upper corner.
pub fn panel(p: &Painter, c: &Palette, a: Rect) {
    let (one, two) = (paint(c), second(c));
    let k = if c.dark { 0.55 } else { 0.8 };
    let big = a.w.max(a.h).min(900.0);
    p.glow(a.x + a.w * 0.1, a.y + a.h * 0.02, big * 0.62, one.alpha(0.24 * k));
    p.glow(a.right(), a.y + a.h * 0.55, big * 0.55, two.alpha(0.24 * k));
    p.wash((a.x + a.w * 0.16, a.y - 4.0), (a.w * 0.34, 54.0), 0.3, one.alpha(0.10 * k));
    p.wash((a.x + a.w * 0.08, a.y + 4.0), (a.w * 0.2, 42.0), 1.7, one.alpha(0.10 * k));
    land(p, c, a);
    bough(p, c, a);
}
/// Hills, clouds, mountains or snow. Only in the lowest part, where a panel has its edge.
fn land(p: &Painter, c: &Palette, a: Rect) {
    let (mood, one, two) = (season::mood(), paint(c), second(c));
    let high = (a.h * 0.09).clamp(16.0, 46.0);
    let k = if c.dark { 0.8 } else { 1.0 };
    for (i, (col, much)) in [(one, 0.15), (two, 0.20), (if mood >= AUTUMN { one.mix(two, 0.5) } else { two.mix(one, 0.3) }, 0.26)].into_iter().enumerate() {
        let s = i as f32;
        let n = match mood {
            SUMMER => 13,
            AUTUMN => 9,
            _ => 6,
        };
        let y = a.bottom() - high * (1.05 - 0.32 * s);
        let pts: Vec<_> = (0..=n)
            .map(|j| {
                let t = j as f32;
                let up = match mood {
                    // Heaps of cloud, and sharp mountains.
                    SUMMER => (t * 1.9 + s * 2.3).sin().abs() * 0.5 + (t * 0.5 + s).sin() * 0.3,
                    AUTUMN => if j % 2 == 0 { -0.35 } else { 0.25 + 0.3 * (t * 1.7 + s).sin() },
                    _ => 0.42 * (t * 1.15 + s * 2.2).sin(),
                };
                (a.x - 10.0 + (a.w + 20.0) * t / n as f32, y - up * high * 0.55)
            })
            .collect();
        p.hill(&pts, a.bottom(), col.alpha(much * k), col.alpha(much * k * 0.35));
        if i == 2 {
            p.pen(&pts, 1.0, c.text.alpha(0.16));
        }
    }
    if mood > AUTUMN {
        // A house somewhere, with light in its window.
        let (x, y) = (a.x + a.w * 0.76, a.bottom() - high * 0.26);
        p.glow(x, y, high * 1.1, two.alpha(0.55));
        p.fill(rect(x - 2.0, y - 2.5, 4.0, 5.0), 1.0, two.mix(Color::WHITE, 0.3));
    }
}
/// Where a twig that is `l` long and comes from this corner is after `t` of its way.
fn twig((x, y): (f32, f32), l: f32) -> impl Fn(f32) -> (f32, f32) {
    move |t| (x - l * t, y + l * (0.05 + 0.20 * t - 0.10 * t * t) + l * 0.02 * (t * 9.0).sin())
}
fn corner(a: Rect) -> ((f32, f32), f32) {
    // A search that is still empty has its count there: only the tip of the twig looks in.
    ((a.right() + 4.0, a.y - 2.0), if a.h < 125.0 { 44.0 } else { (a.w * 0.22).clamp(64.0, 120.0) })
}
fn bough(p: &Painter, c: &Palette, a: Rect) {
    let (from, l) = corner(a);
    let (at, k) = (twig(from, l), if c.dark { 0.42 } else { 0.55 });
    let wood = c.text.mix(paint(c), 0.35).alpha(k * 0.9);
    let pts: Vec<_> = (0..=8).map(|i| at(i as f32 / 8.0)).collect();
    p.pen(&pts[..5], 2.0, wood);
    p.pen(&pts, 1.2, wood);
    for (t, dx, dy) in [(0.34, 0.12, 0.13), (0.62, 0.12, 0.10), (0.50, 0.17, -0.06)] {
        let o = at(t);
        p.pen(&[o, (o.0 - l * dx * 0.6, o.1 + l * dy * 0.4), (o.0 - l * dx, o.1 + l * dy)], 1.0, wood);
    }
    if season::mood() > AUTUMN {
        // Snow lies on it.
        let snow = Color::WHITE.alpha(if c.dark { 0.55 } else { 0.95 });
        p.pen(&[at(0.0), (at(0.2).0, at(0.2).1 - 2.0), (at(0.42).0, at(0.42).1 - 2.0)], 3.0, snow);
        p.pen(&[(at(0.55).0, at(0.55).1 - 1.6), (at(0.82).0, at(0.82).1 - 1.6)], 2.4, snow);
    }
}
/// What grows on it, each only where it covers nothing: size and place in the length of the twig.
fn grows(p: &Painter, c: &Palette, a: Rect, free: &dyn Fn(Rect) -> bool) {
    let (from, l) = corner(a);
    let (mood, one, two, at, k) = (season::mood(), paint(c), second(c), twig(from, l), if c.dark { 0.46 } else { 0.6 });
    let on = |t: f32, dx: f32, dy: f32| (at(t).0 - l * dx, at(t).1 + l * dy);
    let all = |list: &[((f32, f32), f32)], draw: &dyn Fn(usize, (f32, f32), f32)| {
        for (i, (o, s)) in list.iter().enumerate().filter(|(_, (o, s))| free(rect(o.0, o.1, 0.0, 0.0).inset(-l * s / 2.0, -l * s / 2.0))) {
            draw(i, *o, l * s);
        }
    };
    match mood {
        SPRING => {
            all(&[(on(0.12, 0.02, 0.08), 0.11)], &|_, o, s| p.motif(SUMMER, o, s, 2.7, two.alpha(k)));
            all(&[(on(0.34, 0.12, 0.13), 0.165), (on(0.62, 0.12, 0.10), 0.145), (on(0.50, 0.17, -0.05), 0.12), (at(0.24), 0.14), (at(1.0), 0.10), (at(0.80), 0.085)], &|i, o, s| {
                p.emblem(mood, o, s, 1.0, (if i % 2 == 0 { one } else { one.mix(Color::WHITE, 0.35) }.alpha(k), two.alpha(0.9)));
            });
        }
        SUMMER => {
            // Light that falls through the leaves.
            all(&[(on(0.52, 0.0, 0.0), 0.15), (on(0.78, 0.0, 0.0), 0.11), (on(0.24, 0.0, 0.08), 0.12)], &|i, o, s| {
                p.glow(o.0, o.1, s * 1.1, two.alpha(0.5));
                p.wash(o, (s * 0.5, s * 0.43), i as f32, two.alpha(0.16));
            });
            let leaves: Vec<_> = (0..11).map(|i| (on(0.06 + 0.092 * i as f32, 0.0, if i % 2 == 0 { 0.055 } else { -0.045 }), 0.15 - 0.0046 * i as f32)).collect();
            all(&leaves, &|i, o, s| p.motif(mood, o, s, if i % 2 == 0 { 3.5 } else { -0.9 }, leaf(c).mix(two, 0.36 * (i % 3) as f32 / 2.0).alpha(k)));
        }
        AUTUMN => all(&[(on(0.34, 0.12, 0.17), 0.21), (on(0.62, 0.12, 0.14), 0.18), (at(1.0), 0.13), (on(0.18, 0.0, 0.10), 0.16), (on(0.50, 0.17, -0.05), 0.12)], &|i, o, s| {
            p.motif(mood, o, s, [2.9, 3.5, 4.1, 2.5, 5.0][i], if i % 2 == 0 { one } else { two }.alpha(k));
        }),
        _ => all(&[(on(0.70, 0.0, 0.17), 0.11), (on(0.20, 0.0, 0.17), 0.095), (on(1.06, 0.0, 0.05), 0.08)], &|i, o, s| p.motif(mood, o, s, i as f32, one.alpha(k))),
    }
}
/// What has fallen on a panel: a few, where nothing is written. `free`: whether that is so here.
pub fn fallen(p: &Painter, c: &Palette, a: Rect, free: impl Fn(Rect) -> bool) {
    let (n, mood) = (((a.w * a.h / 26_000.0) as usize).clamp(3, 9), season::mood());
    let mut left = n;
    grows(p, c, a, &free);
    for i in 0..n * 9 {
        let (x, y, s) = (a.x + 14.0 + (a.w - 28.0) * chance(i, 21), a.y + 12.0 + (a.h - 24.0) * chance(i, 22), chance(i, 23));
        let size = 7.0 + 5.0 * s;
        if left == 0 || !free(rect(x, y, 0.0, 0.0).inset(-size * 0.7, -size * 0.7)) {
            continue;
        }
        left -= 1;
        let col = if i % 3 == 0 && mood != 3 { second(c) } else { leaf(c) };
        p.motif(mood, (x, y), size, s * 6.28, col.alpha(0.34 + 0.2 * s));
    }
}

/// The knob of a slider and of a switch: the sign of the season on a disc of paper.
fn token(p: &Painter, c: &Palette, (x, y): (f32, f32), r: f32) {
    let sheet = if c.dark { c.solid.alpha(1.0) } else { Color::WHITE };
    p.circle(x, y + 0.8, r * 1.14, Color::BLACK.alpha(0.16));
    p.circle(x, y, r * 1.1, sheet);
    p.arc(x, y, r * 1.1, 1.0, 0.03, 0.96, paint(c));
    emblem(p, c, (x, y), r * 1.66, 1.0);
}
pub fn path(ui: &mut Ui, r: Rect, v: f32, knob: f32) {
    let (c, y) = (ui.c, r.cy());
    let x = r.x + knob + (r.w - 2.0 * knob) * v;
    let pts: Vec<_> = (0..=5).map(|i| (r.x + r.w * i as f32 / 5.0, y + 0.5 * (i as f32 * 2.3).sin())).collect();
    ui.p.pen(&pts, 1.2, c.text.alpha(0.3));
    ui.p.stroke_of((x, y), (r.x, y), (knob * 0.72).max(3.0), paint(&c).alpha(0.85));
    token(&ui.p, &c, (x, y), knob * 0.98);
}
pub fn switch(p: &Painter, c: &Palette, t: Rect, on: bool) {
    let (r, y) = (t.h / 2.0, t.cy());
    if on {
        p.fill(t.inset(1.0, 2.5), r, paint(c).alpha(0.5));
        p.stroke_of((t.right() - r, y + 1.0), (t.x + 3.0, y + 1.0), r * 0.7, paint(c).alpha(0.55));
        return token(p, c, (t.right() - r, y), r * 0.84);
    }
    p.stroke(t.inset(1.0, 2.5), r, 1.2, c.text.alpha(0.42));
    p.circle(t.x + r, y, r * 0.5, c.dim);
}
pub fn chosen(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    ui.p.fill(r, 9.5, c.raised);
    ui.p.fill(r, 9.5, paint(&c).alpha(0.16));
    let w = (r.w * 0.3).min(26.0);
    ui.p.stroke_of((r.cx() - w, r.bottom() - 2.6), (r.cx() + w, r.bottom() - 3.0), 2.6, paint(&c));
    ui.p.motif(season::mood(), (r.right() - r.h * 0.22, r.y + 1.5), (r.h * 0.3).clamp(7.0, 10.0), 0.6, paint(&c));
}
pub fn full(ui: &mut Ui, r: Rect, q: f32, v: f32) {
    let c = ui.c;
    let to = r.h + (r.w - r.h) * v;
    let one = paint(&c);
    ui.p.fill_gradient(rect(r.x, r.y, to, r.h), q, &[(0.0, one.alpha(0.10)), (0.8, one.alpha(0.26)), (1.0, one.alpha(0.42))], true);
    emblem(&ui.p, &c, (r.x + to - r.h * 0.36, r.y + r.h * 0.2), r.h * 0.34, 1.0);
}
/// A disc of colour, painted in two goes.
pub fn disc(p: &Painter, c: &Palette, (x, y): (f32, f32), r: f32) {
    p.wash((x + r * 0.05, y + r * 0.06), (r * 1.06, r * 1.03), x * 0.13, second(c).alpha(0.45));
    p.circle(x, y, r * 0.96, c.accent);
}
pub fn key(p: &Painter, c: &Palette, (x, y): (f32, f32), h: f32) {
    p.circle(x, y, h * 0.46, paint(c).alpha(0.10));
    p.sweep((x, y), h * 0.47, 2.2, (0.10, 1.04), c.text.alpha(0.42));
}
pub fn row(ui: &mut Ui, r: Rect, q: f32) {
    let c = ui.c;
    let one = paint(&c);
    ui.p.fill_gradient(r, q, &[(0.0, one.alpha(0.34)), (0.6, one.alpha(0.16)), (1.0, second(&c).alpha(0.16))], true);
    ui.p.stroke_of((r.x + 4.0, r.y + q.min(r.h * 0.3)), (r.x + 4.0, r.bottom() - 4.0), 3.0, one);
    emblem(&ui.p, &c, (r.right() - 11.0, r.y + 4.0), 15.0, 1.0);
}
pub fn gauge(p: &Painter, (x, y): (f32, f32), r: f32, width: f32, v: f32, (col, track): (Color, Color), bare: bool) {
    p.arc(x, y, r, 1.2, 0.0, 1.0, track.alpha((track.a * 1.5).min(1.0)));
    if v > 0.004 {
        // The brush is full where it is now.
        p.sweep((x, y), r, width * 1.25, (v, 0.0), col);
        p.arc(x, y, r, width * 0.34, 0.0, v, col);
    }
    if bare {
        p.motif(season::mood(), (x, y), r * 1.05, 0.25, col.alpha(0.9));
    }
}
/// The sign of the season beside the clock fills once an hour.
pub fn sky(p: &Painter, c: &Palette, at: (f32, f32), minute: i64) {
    emblem(p, c, at, 15.0, (minute as f32 + 1.0) / 60.0);
}
/// Behind an app that is open: a ring of the brush round the one in front, and a petal below it for every window.
pub fn around(p: &Painter, c: &Palette, (x, y): (f32, f32), windows: usize, front: bool, alert: bool) {
    let col = if alert { c.warn } else { paint(c) };
    if front {
        p.wash((x, y), (21.5, 20.5), 0.4, col.alpha(if c.dark { 0.26 } else { 0.30 }));
        p.sweep((x, y), 22.6, 3.4, (0.56, 1.50), col);
    }
    let n = windows.min(4);
    for i in 0..n {
        let (at, mid) = (i as f32, (n as f32 - 1.0) / 2.0);
        let (bx, by) = (x + (at - mid) * 8.6, y + 23.7 - (at - mid).abs() * 0.7);
        p.circle(bx, by, 4.2, c.solid.alpha(0.92));
        p.motif(season::mood(), (bx, by), 7.8, (at - mid) * 0.35 + 0.12, if front || alert { col } else { col.alpha(0.82) });
    }
}
pub fn mark(p: &Painter, c: &Palette, (x, y): (f32, f32)) {
    p.wash((x, y), (16.5, 15.5), 0.8, second(c).alpha(if c.dark { 0.22 } else { 0.34 }));
    p.sweep((x, y), 16.2, 2.0, (0.62, 1.42), c.text.alpha(0.5));
    emblem(p, c, (x, y), 24.0, 1.0);
}
