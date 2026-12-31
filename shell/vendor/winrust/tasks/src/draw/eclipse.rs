//! Eclipse: a black disc before its own light. The last minute of each part of the PC is a strand that runs over the
//! shelves of a lattice into the disc, where now is.
use super::{art::{Ink, Pieces, Places, add, cloud, mix}, sprite::Sprite, strip::Readings};
use crate::ui::{light::{Light, P}, plate::Plate, *};

const MOON: f32 = 38.0;
/// The room of the names and numbers.
const FIGURES: f32 = 156.0;

fn moon(r: R, s: f32) -> P {
    ((r.r as f32 - (r.w() as f32 * 0.13).clamp(70.0 * s, 150.0 * s)).round(), ((r.t + r.b) as f32 / 2.0 - 2.0 * s).round())
}

fn warm(th: &Theme) -> Rgb {
    if th.dark { th.accent.lerp(Rgb(255, 250, 240), 0.45) } else { th.accent }
}

fn shine(c: &mut Ink, light: Rgb, much: f32, th: &Theme) {
    if th.dark { add(c, light, much) } else { mix(c, light, much) }
}

pub fn dark(g: &G, p: &Plate, at: &Places, pieces: &mut Pieces) {
    let (th, s) = (g.th, g.s as f32);
    let all = R::new(0, 0, at.size.0, at.size.1);
    g.fill(all, th.bg);
    let q = at.hollow;
    if q.h() as f32 > 110.0 * s && at.nav.w() as f32 > 120.0 * s {
        // light from far down the lattice in the bar at the left
        let (hw, hh) = ((155.0 * s) as i32, (170.0 * s) as i32);
        let deep = pieces.get("deep", 0, || Sprite::new(hw * 2, hh * 2, |c, x, y| {
            let (dx, dy) = ((x - hw) as f32 / s, (y - hh) as f32 / s);
            shine(c, th.accent, 0.15 * (-(dx * dx / 5200.0 + dy * dy / 6400.0)).exp(), &th);
            if dx * dx + dy * dy < 200.0 {
                shine(c, warm(&th), 0.6 * (-(dx * dx + dy * dy) / 22.0).exp(), &th);
            }
        }));
        deep.put(p, at.nav.w() / 2 - hw, (q.t + q.b) / 2 - hh, all);
    }
    if at.strip.h() > 0 {
        let m = moon(at.strip, s);
        let (left, right, tall) = ((470.0 * s) as i32, (190.0 * s) as i32, at.strip.b + (20.0 * s) as i32);
        let below = (at.strip.b as f32 - m.1) / s;
        // how far the rays reach, all around
        let one = pieces.get("corona", tall, || {
            let rays: Vec<f32> = (0..=2048).map(|i| {
                let turn = (i as f32 / 1024.0 - 1.0) * std::f32::consts::PI;
                cloud(turn * 9.0 + 31.0, 1.0) * 0.6 + cloud(turn * 23.0 + 70.0, 5.0) * 0.4
            }).collect();
            Sprite::new(left + right, tall, |c, x, y| corona(c, (x - left) as f32 / s, (y as f32 - m.1) / s, below, &rays, &th))
        });
        one.put(p, m.0 as i32 - left, 0, all);
    }
    lattice(g, at);
}

fn corona(c: &mut Ink, dx: f32, dy: f32, below: f32, rays: &[f32], th: &Theme) {
    let white = Rgb(255, 252, 245);
    let d = dx.hypot(dy);
    let out = d - MOON;
    let soft = ((below + 20.0 - dy) / 24.0).clamp(0.0, 1.0);
    if out > 0.0 {
        if out < 330.0 {
            // long rays at its sides, short ones above and below
            let turn = (dy.atan2(dx) / std::f32::consts::PI + 1.0) * 1024.0;
            let i = (turn as usize).min(rays.len() - 2);
            let ray = rays[i] + (rays[i + 1] - rays[i]) * (turn - i as f32);
            let reach = 14.0 + 26.0 * ray + 20.0 * (dx / d).powi(2);
            let near = if out < 24.0 { (-out / 3.2).exp() * 0.75 } else { 0.0 };
            let light = (-out / reach).exp() * (0.25 + 0.55 * ray) + near;
            let warmth = if out < 60.0 { (-out / 9.0).exp() } else { 0.0 };
            shine(c, th.accent.lerp(warm(th), warmth), light * soft, th);
        }
        shine(c, th.accent, 0.10 * (-(out / 120.0)).exp() * soft, th);
    } else {
        mix(c, if th.dark { Rgb(0, 0, 0) } else { Rgb(22, 19, 16) }, (-out).min(1.0));
    }
    if out.abs() < 4.0 {
        shine(c, white, 0.9 * (-(out / 0.9).powi(2)).exp() * soft, th);
    }
    // where the light first breaks through
    let a = (-0.72f32).sin_cos();
    let e = (dx - MOON * a.1).powi(2) + (dy - MOON * a.0).powi(2);
    if e < 1000.0 {
        shine(c, white, 1.1 * (-e / 14.0).exp() + 0.4 * (-e / 150.0).exp(), th);
    }
}

/// Rooms within rooms, each smaller than the one before.
fn rooms(l: &Light, m: P, half: P, n: i32, th: &Theme, s: f32) {
    let c = warm(th);
    let at = |i: i32| 0.70f32.powi(i);
    let corners = |k: f32| [(m.0 - half.0 * k, m.1 - half.1 * k), (m.0 + half.0 * k, m.1 - half.1 * k), (m.0 + half.0 * k, m.1 + half.1 * k), (m.0 - half.0 * k, m.1 + half.1 * k)];
    for i in 0..n {
        let v = corners(at(i));
        let a = 0.10 + 0.32 * i as f32 / n as f32;
        l.lines(&[v[0], v[1], v[2], v[3], v[0]], c, a, s);
        // shelves
        for t in [0.33, 0.66] {
            let (p, q) = (corners(at(i)), corners(at(i + 1)));
            let y = |v: [P; 4]| v[0].1 + (v[3].1 - v[0].1) * t;
            l.lines(&[(p[0].0, y(p)), (q[0].0, y(q))], c, a * 0.8, s);
            l.lines(&[(p[1].0, y(p)), (q[1].0, y(q))], c, a * 0.8, s);
            l.lines(&[(q[0].0, y(q)), (q[0].0, y(q)), (p[0].0, y(p))], c, a * 0.4, s);
        }
    }
    let (a, b) = (corners(1.0), corners(at(n)));
    for i in 0..4 {
        l.beam(a[i], b[i], c, (0.10, 0.6), s);
    }
}

fn lattice(g: &G, at: &Places) {
    let (th, s) = (g.th, g.s as f32);
    let q = at.hollow;
    g.light(|l| {
        if q.h() > g.px(110.0) && at.nav.w() > g.px(120.0) && g.shown(q) {
            let m = (at.nav.w() as f32 / 2.0, (q.t + q.b) as f32 / 2.0);
            rooms(l, m, (at.nav.w() as f32 / 2.0 - 22.0 * s, (q.h() as f32 / 2.0 - 18.0 * s).min(140.0 * s)), 7, &th, s);
        }
        l.beam((at.nav.r as f32, 0.0), (at.nav.r as f32, at.size.1 as f32), th.text, (0.0, 0.16), s);
        if at.strip.h() == 0 || !g.shown(at.strip) {
            return;
        }
        // the shelves, seen from the front: closer to each other the farther they are
        let (r, m) = (at.strip, moon(at.strip, s));
        let (l0, h) = (r.l as f32 + FIGURES * s, r.h() as f32 / 2.0 - 4.0 * s);
        for i in -5i32..=5 {
            let y = m.1 + h * i as f32 / 5.0;
            l.beam((l0, y), (m.0, m.1 + (y - m.1) * 0.30), warm(&th), (0.10, 0.34), s);
        }
        let w = m.0 - l0;
        for i in 0..11 {
            let k = 0.76f32.powi(i);
            let (x, y) = (m.0 - w * k, h * (0.30 + 0.70 * k));
            l.lines(&[(x, m.1 - y), (x, m.1 + y)], warm(&th), 0.07 + 0.016 * i as f32, s);
        }
        l.disc(m, (MOON - 0.6) * s, if th.dark { Rgb(0, 0, 0) } else { Rgb(22, 19, 16) }, 1.0);
    });
}

pub fn strip(g: &G, r: R, m: &Readings, slide: f32) {
    let (th, s) = (g.th, g.s as f32);
    let c = moon(r, s);
    let from = r.l as f32 + FIGURES * s;
    let to = c.0 - (MOON + 1.0) * s;
    let row = r.h() as f32 / 5.0;
    let busy = m.of[0].load.max(m.of[4].load);
    g.light(|l| {
        for (i, v) in m.of.iter().enumerate() {
            let y0 = r.t as f32 + row * (i as f32 + 0.80);
            let n = v.past.len();
            if n < 2 {
                continue;
            }
            // from its shelf at the left into the light at the right
            let p: Vec<P> = v.past.iter().enumerate().map(|(k, load)| {
                let t = (1.0 - (n as f32 - 1.0 - k as f32 - slide) / (CAP - 1) as f32).min(1.0);
                let pull = t * t * (3.0 - 2.0 * t);
                (from + (to - from) * t, y0 + (c.1 - y0) * pull * 0.8 - load * row * 1.15 * (1.0 - 0.3 * pull))
            }).collect();
            for k in (1..4).rev() {
                let (dx, dy) = (-7.0 * k as f32 * s, 3.2 * k as f32 * s);
                let echo: Vec<P> = p[n / 6..].iter().map(|p| (p.0 + dx, p.1 + dy)).collect();
                l.lines(&echo, v.colour, 0.26 - 0.06 * k as f32, s);
            }
            l.dawning(&p, v.colour, 0.55 + 0.45 * v.load.sqrt(), 1.6 * s);
            l.glow(p[n - 1], (5.0 + 11.0 * v.load) * s, warm(&th), 0.4 + 0.6 * v.load);
        }
        // the busier the PC, the brighter it burns
        l.arc(c, (MOON + 1.2) * s, 0.0, 360.0, warm(&th), 0.75 * busy, 1.0 * s + 2.4 * busy * s);
        l.disc(c, (MOON - 0.4) * s, if th.dark { Rgb(0, 0, 0) } else { Rgb(22, 19, 16) }, 1.0);
    });
    let w = g.px(76.0);
    for (i, v) in m.of.iter().enumerate() {
        let y = r.t + (row * i as f32) as i32;
        let line = |l: i32, r: i32| R::new(l, y, r, y + row as i32);
        g.text(line(r.l + g.px(4.0), r.l + w), v.name, Font::Small, th.dim);
        g.text(line(r.l + w, r.l + g.px(160.0)), &v.text, Font::Big, th.text);
    }
}

use crate::data::CAP;

pub fn field(g: &G, r: R) {
    let (th, s) = (g.th, g.s as f32);
    let (l0, t, r0, b) = (r.l as f32, r.t as f32, r.r as f32, r.b as f32);
    let m = (l0 + (r0 - l0) * 0.86, t + (b - t) * 0.42);
    let c = warm(&th);
    g.light(|l| {
        for i in 1..4 {
            let y = t + (b - t) * i as f32 / 4.0;
            l.lines(&[(l0, y), (r0, y)], th.text, 0.10, 1.0);
        }
        for i in 0..=8 {
            let y = t + (b - t) * i as f32 / 8.0;
            l.beam((l0, y), m, c, (0.17, 0.0), s);
        }
        for i in 0..9 {
            let k = 0.72f32.powi(i);
            let (x, up, down) = (m.0 - (m.0 - l0) * k, (m.1 - t) * k, (b - m.1) * k);
            l.lines(&[(x, m.1 - up), (x, m.1 + down)], c, 0.10 * (1.0 - i as f32 / 9.0), s);
        }
        l.glow(m, (b - t) * 0.5, th.accent, 0.12);
    });
}

pub fn line(g: &G, r: R, p: &[P], c: Rgb, big: bool) {
    let s = g.s as f32;
    if !big {
        return g.light(|l| {
            l.lines(p, c, 0.25, 4.0 * s);
            l.lines(p, c, 1.0, 1.4 * s);
        });
    }
    let top = p.iter().map(|p| p.1).fold(r.b as f32, f32::min);
    let mut area = p.to_vec();
    area.extend([(p[p.len() - 1].0, r.b as f32), (p[0].0, r.b as f32)]);
    let step = (r.h() as f32 * 0.055).min(11.0 * s);
    g.light(|l| {
        l.fade(&area, g.th.accent, (top, 0.20), (r.b as f32, 0.0));
        for k in (1..6).rev() {
            let k = k as f32;
            // where the strand has been, on the shelves behind it
            l.lines(&p.iter().map(|p| (p.0 - step * 0.9 * k, p.1 + step * k)).collect::<Vec<_>>(), c, 0.34 - 0.055 * k, s);
        }
        l.strand(p, c, 1.0, 2.0 * s);
        let n = p[p.len() - 1];
        let k = (r.h() as f32 / s / 200.0).clamp(0.65, 1.0) * s;
        let n = (n.0 - 8.0 * k, n.1.clamp(r.t as f32 + 9.0 * k, r.b as f32 - 9.0 * k));
        l.glow(n, 26.0 * k, g.th.accent, 0.8);
        l.disc(n, 7.0 * k, warm(&g.th), 1.0);
        l.disc(n, 5.6 * k, Rgb(0, 0, 0), 1.0);
    });
}

/// A small eclipse, brighter with the load, and the strand that runs across it.
pub fn thumb(g: &G, r: R, load: f32, _: Rgb, draw: impl FnOnce(R)) {
    let s = g.s as f32;
    let c = ((r.l + r.r) as f32 / 2.0, (r.t + r.b) as f32 / 2.0);
    let rad = (r.h().min(r.w()) as f32 / 2.0) * 0.66;
    g.with_clip(r, || {
        g.light(|l| {
            l.glow(c, rad * (1.35 + 0.75 * load), g.th.accent, 0.45 + 0.55 * load);
            l.disc(c, rad + (0.8 + 1.8 * load) * s, warm(&g.th), 0.35 + 0.65 * load);
            l.disc(c, rad, if g.th.dark { Rgb(0, 0, 0) } else { Rgb(22, 19, 16) }, 1.0);
        });
        draw(R::new(r.l, (c.1 - rad * 0.8) as i32, r.r, (c.1 + rad * 0.8) as i32));
    });
}
