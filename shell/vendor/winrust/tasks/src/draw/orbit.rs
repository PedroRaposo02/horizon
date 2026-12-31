//! Orbit: a black hole and what circles it. The load of each part of the PC is how far it has come on its way around;
//! programs are bodies, nearer and brighter the busier they are.
use super::{sprite, art::{Ink, Pieces, Places, add, cloud, mix, noise, pixel}, sprite::Sprite, strip::Readings};
use crate::ui::{light::P, plate::Plate, *};

/// How flat the orbits are seen, and how far they lean.
const FLAT: f32 = 0.31;
const LEAN: f32 = -0.12;
const HOLE: f32 = 17.0;
const DISC: f32 = 60.0;

fn centre(r: R) -> P {
    ((r.l as f32 + r.w() as f32 * 0.69).round(), ((r.t + r.b) / 2) as f32)
}

fn on(c: P, r: f32, turn: f32) -> P {
    let (x, y) = (r * turn.cos(), r * FLAT * turn.sin());
    (c.0 + x * LEAN.cos() - y * LEAN.sin(), c.1 + x * LEAN.sin() + y * LEAN.cos())
}

fn ring(i: usize, s: f32) -> f32 {
    (DISC + 26.0 + i as f32 * 24.0) * s
}

fn way(c: P, r: f32, from: f32, to: f32) -> Vec<P> {
    let n = ((to - from).abs() * 14.0).ceil().max(2.0) as usize;
    (0..=n).map(|i| on(c, r, from + (to - from) * i as f32 / n as f32)).collect()
}

/// How high the clouds reach.
const CLOUDS: f32 = 260.0;

pub fn sky(g: &G, p: &Plate, at: &Places, pieces: &mut Pieces) {
    let (th, s) = (g.th, g.s as f32);
    let (w, h) = at.size;
    let ground = [th.bg.0 as f32, th.bg.1 as f32, th.bg.2 as f32];
    let clouds = (CLOUDS * s) as i32;
    g.fill(R::new(0, clouds, w, h), th.bg);
    // as wide as this window or somewhat wider: the next step of its size needs no other
    let wide = (w as u32).next_multiple_of(256) as i32;
    pieces.get("clouds", wide, || {
        // they are soft: one point of every eight is enough, and between them the way is straight
        const STEP: i32 = 8;
        let line = |j: i32| -> Vec<[f32; 3]> {
            (0..=wide / STEP + 1).map(|i| {
                let mut c = [ground[0], ground[1], ground[2], 1.0];
                haze(&mut c, (i * STEP) as f32 / s, (j * STEP) as f32 / s, &th);
                [c[0], c[1], c[2]]
            }).collect()
        };
        let (mut above, mut below) = (vec![], line(0));
        Sprite::solid(wide, clouds, |y, row| {
            if y % STEP == 0 {
                above = std::mem::replace(&mut below, line(y / STEP + 1));
            }
            let v = (y % STEP) as f32 / STEP as f32;
            let mix = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) };
            for (i, cell) in row.chunks_mut(STEP as usize).enumerate() {
                let (a, b) = (mix(above[i], below[i], v), mix(above[i + 1], below[i + 1], v));
                for (k, px) in cell.iter_mut().enumerate() {
                    *px = pixel(mix(a, b, k as f32 / STEP as f32), i as i32 * STEP + k as i32, y);
                }
            }
        })
    }).put(p, 0, 0, R::new(0, 0, w, h));
    if th.dark {
        if pieces.stars.0.0 < w || pieces.stars.0.1 < h {
            let room = (wide, (h as u32).next_multiple_of(256) as i32);
            pieces.stars = (room, stars(room, s, &th));
        }
        p.points(&pieces.stars.1, sprite::lay);
    }
    let nav = at.nav.w() as f32 / s;
    // the world is as large as ever, and rises from the lower edge
    let (tall, wide) = ((308.0 * s).ceil() as i32, ((nav * 0.18 + 472.0) * s) as i32);
    let world = pieces.get("world", at.nav.w(), || Sprite::new(wide, tall, |c, x, y| planet(c, x as f32 / s, (y - tall) as f32 / s, 0.0, nav, &th)));
    world.put(p, 0, h - tall, R::new(0, 0, w, h));
    if at.strip.h() > 0 && g.shown(at.strip) {
        let (m, half) = (centre(at.strip), (140.0 * s) as i32);
        let up = at.strip.h() / 2;
        let one = pieces.get("hole", at.strip.h(), || Sprite::new(half * 2, at.strip.h(), |c, x, y| hole(c, (x - half) as f32 / s, (y - up) as f32 / s, &th)));
        one.put(p, m.0 as i32 - half, at.strip.t, at.strip);
        g.with_clip(at.strip, || g.light(|l| (0..5).for_each(|i| l.lines(&way(m, ring(i, s), 0.0, std::f32::consts::PI * 2.0), crate::draw::series_color(i), 0.20, s))));
    }
}

/// Far clouds, warm at the top right.
fn haze(c: &mut Ink, px: f32, py: f32, th: &Theme) {
    let haze = cloud(px / 170.0 + 3.0, py / 110.0) * 0.6 + cloud(px / 60.0, py / 48.0 + 9.0) * 0.4;
    let up = (1.0 - py / CLOUDS).max(0.0);
    if th.dark {
        add(c, th.accent, 0.085 * haze * up * (px / 900.0).min(1.2));
        add(c, Rgb(60, 96, 210), 0.10 * (1.0 - haze) * up);
    } else {
        mix(c, Rgb(255, 255, 255), 0.5 * up);
        mix(c, th.accent, 0.16 * haze * up);
    }
}

fn stars((w, h): (i32, i32), s: f32, th: &Theme) -> Vec<(i32, i32, u32)> {
    let mut all = vec![];
    let reach = (1.8 * s).ceil() as i32;
    for j in 0..(h as f32 / s / 23.0) as i32 + 1 {
        for i in 0..(w as f32 / s / 23.0) as i32 + 1 {
            let n = noise(i * 7 + 1, j * 13 + 5);
            if n <= 0.72 {
                continue;
            }
            let (sx, sy) = ((i as f32 + 0.15 + 0.7 * noise(i, j + 99)) * 23.0, (j as f32 + 0.15 + 0.7 * noise(i + 77, j)) * 23.0);
            let light = if n > 0.93 { th.accent.lerp(Rgb(255, 255, 255), 0.5) } else { Rgb(190, 208, 255) };
            for (y, x) in (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| (y, x))) {
                let (x, y) = ((sx * s) as i32 + x, (sy * s) as i32 + y);
                let mut c = [0.0, 0.0, 0.0, 1.0];
                add(&mut c, light, (n - 0.66) * 2.1 * (-((x as f32 / s - sx).powi(2) + (y as f32 / s - sy).powi(2)) * 2.2).exp());
                let v = |c: f32| c.round().min(255.0) as u32;
                let c = v(c[0]) << 16 | v(c[1]) << 8 | v(c[2]);
                if c != 0 {
                    all.push((x, y, c));
                }
            }
        }
    }
    all
}

/// The night side of a world below, with the light coming up behind its edge.
fn planet(c: &mut Ink, x: f32, y: f32, h: f32, nav: f32, th: &Theme) {
    let r = 380.0;
    let (cx, cy) = (nav * 0.18 - 40.0, h + r - 178.0);
    let (dx, dy) = (x - cx, y - cy);
    let d = dx.hypot(dy) - r;
    if d > 130.0 {
        return;
    }
    let lit = (-((dx / r - 0.33) / 0.30).powi(2)).exp();
    let glow = th.accent.lerp(Rgb(255, 255, 255), 0.25);
    if d < -90.0 {
        mix(c, if th.dark { Rgb(3, 5, 13) } else { th.panel }, if th.dark { 0.96 } else { 0.7 });
    } else if d > 0.0 {
        let air = (-d / 6.0).exp() * 0.55 + (-d / 34.0).exp() * 0.22;
        if th.dark { add(c, th.accent, air * lit) } else { mix(c, th.accent, air * lit * 0.8) }
    } else {
        let deep = if th.dark { Rgb(3, 5, 13) } else { th.panel };
        mix(c, deep, (-d / 1.2).min(1.0) * if th.dark { 0.96 } else { 0.7 });
        let rim = (d / 1.6).exp() * 0.9 + (d / 16.0).exp() * 0.24 * (0.6 + 0.8 * cloud(x / 13.0, y / 5.0));
        if th.dark { add(c, glow, rim * lit) } else { mix(c, th.accent, rim * lit) }
    }
}

fn hole(c: &mut Ink, x: f32, y: f32, th: &Theme) {
    let (u, v) = (x * LEAN.cos() + y * LEAN.sin(), -x * LEAN.sin() + y * LEAN.cos());
    let away = x.hypot(y);
    let white = Rgb(255, 246, 228);
    let burn = |c: &mut Ink, light: Rgb, much: f32| if th.dark { add(c, light, much) } else { mix(c, light, much) };
    burn(c, th.accent, 0.28 * (-(away / 62.0).powi(2)).exp());
    let disc = |c: &mut Ink| {
        let r = u.hypot(v / FLAT);
        if r > HOLE * 1.25 && r < DISC * 1.35 {
            let t = (r - HOLE * 1.25) / (DISC - HOLE * 1.25);
            let turn = (v / FLAT).atan2(u);
            let grain = 0.55 + 0.9 * cloud(r / 2.6, turn * 1.6 + r * 0.05 + 40.0) * cloud(r / 7.0 + 9.0, turn * 3.0 + 20.0).sqrt();
            let edge = ((r - HOLE * 1.25) / 3.0).min(1.0) * (1.0 - t.powi(3) * 0.8).max(0.0) * ((DISC * 1.35 - r) / 14.0).min(1.0);
            let near = 1.0 - 0.5 * u / r; // the side that comes towards us is brighter
            let hot = th.accent.lerp(white, (1.0 - t * 1.6).clamp(0.0, 0.85));
            burn(c, hot, edge * grain * near * (1.25 - t * 0.8).max(0.15));
        }
    };
    if v < 0.0 {
        disc(c);
    }
    // nothing comes back from here
    let dark = ((HOLE - away) / 1.0 + 0.5).clamp(0.0, 1.0);
    mix(c, Rgb(0, 0, 0), dark);
    // light from behind it, bent over its edge
    let ring = (-((away - HOLE * 1.13) / 1.1).powi(2)).exp() + 0.42 * (-((away - HOLE * 1.38) / 2.6).powi(2)).exp();
    burn(c, th.accent.lerp(white, 0.65), ring * (0.72 - 0.35 * u / (away + 1.0)));
    if v >= 0.0 {
        disc(c);
    }
}

pub fn strip(g: &G, r: R, m: &Readings) {
    let (th, s) = (g.th, g.s as f32);
    let c = centre(r);
    let half = std::f32::consts::PI;
    let ring = |i: usize| ring(i, s);
    // the figures at the left; each has a dot in the colour of its orbit
    let left = (c.0 - ring(4) - r.l as f32 - 8.0 * s).max(0.0);
    let cell = (left / 3.0).min(118.0 * s);
    g.light(|l| {
        // far out: the programs, each on a way of its own
        for b in &m.bodies {
            l.lines(&way(c, far(r, c, b, s), 0.0, half * 2.0), th.text, 0.055, 1.0);
        }
        for (i, v) in m.of.iter().enumerate() {
            let (rad, to) = (ring(i), v.load * half * 2.0);
            // it starts at the front, so that a low load is seen
            let from = half * 0.5;
            let lit = way(c, rad, from, from + to.max(0.03));
            // a trail: fainter the longer ago
            let n = lit.len();
            for k in 0..6 {
                let part = &lit[(n - 1) * k / 6..=(n - 1) * (k + 1) / 6];
                l.strand(part, v.colour, 0.12 + 0.88 * (k as f32 / 5.0).powi(2), (1.2 + 0.18 * k as f32) * s);
            }
            let (x, y) = lit[lit.len() - 1];
            l.glow((x, y), 11.0 * s, v.colour, 0.6);
            l.disc((x, y), 3.8 * s, v.colour.lerp(Rgb(255, 255, 255), 0.45), 1.0);
        }
        for b in m.bodies.iter().rev() {
            let p = body(r, c, b, s);
            let (size, warm) = ((1.6 + 3.4 * b.size) * s, th.accent.lerp(Rgb(255, 250, 240), if th.dark { 0.3 + 0.4 * b.load } else { 0.0 }));
            l.glow(p, size * (2.2 + 3.0 * b.load), th.accent, 0.25 + 0.6 * b.load);
            l.disc(p, size, warm, 0.55 + 0.45 * b.load);
        }
    });
    if cell >= 66.0 * s {
        for (i, v) in m.of.iter().enumerate() {
            let (x, y) = (r.l + ((i % 3) as f32 * cell) as i32 + g.px(6.0), r.t + g.px(12.0) + (i / 3) as i32 * g.px(58.0));
            let w = cell as i32 - g.px(8.0);
            g.text(R::new(x, y, x + w, y + g.px(26.0)), &v.text, Font::Big, th.text);
            g.light(|l| {
                l.glow((x as f32 + 4.0 * s, y as f32 + 36.0 * s), 8.0 * s, v.colour, 0.5);
                l.disc((x as f32 + 4.0 * s, y as f32 + 36.0 * s), 3.0 * s, v.colour, 1.0);
            });
            g.text(R::new(x + g.px(13.0), y + g.px(26.0), x + w, y + g.px(46.0)), v.name, Font::Small, th.dim);
        }
    }
    // the busiest one has its name with it
    if let Some(b) = m.bodies.first().filter(|b| b.load >= 0.05) {
        let (x, y) = body(r, c, b, s);
        let w = g.text_w(&b.name, Font::Small) + 2;
        let (x, y) = ((x as i32 - w / 2).min(r.r - w).max(r.l), y as i32 - g.px(30.0));
        g.text(R::new(x, y, x + w, y + g.px(18.0)), &b.name, Font::Small, th.text);
    }
}

/// How far out it is: nearer the busier, and never past the end of the strip.
fn far(r: R, c: P, b: &super::strip::Body, s: f32) -> f32 {
    ((330.0 - 118.0 * b.load.sqrt()) * s).min(r.r as f32 - c.0 - 14.0 * s)
}

/// At one of the two ends of its orbit, where the strip is high enough for it.
fn body(r: R, c: P, b: &super::strip::Body, s: f32) -> P {
    let turn = (b.at - 0.5) * 1.1;
    on(c, far(r, c, b, s), if b.at * 16.0 % 2.0 < 0.8 { turn + std::f32::consts::PI } else { turn })
}

/// Time falls towards now, at the lower right corner: each arc is a quarter of the graph.
pub fn field(g: &G, r: R) {
    let th = g.th;
    let (w, c) = (r.w() as f32, (r.r as f32, r.b as f32));
    g.light(|l| {
        for i in 1..=4 {
            l.arc(c, w * i as f32 / 4.0, 180.0, 90.0, th.text, 0.11, 1.0);
        }
        l.glow(c, w * 0.5, th.accent, 0.10);
    });
}

pub fn line(g: &G, r: R, p: &[P], c: Rgb, big: bool) {
    let s = g.s as f32;
    let top = p.iter().map(|p| p.1).fold(r.b as f32, f32::min);
    let mut area = p.to_vec();
    area.extend([(p[p.len() - 1].0, r.b as f32), (p[0].0, r.b as f32)]);
    g.light(|l| {
        l.fade(&area, c, (top, if big { 0.46 } else { 0.5 }), (r.b as f32, 0.03));
        if big { l.strand(p, c, 1.0, 2.0 * s) } else { l.lines(p, c, 1.0, 1.5 * s) }
        if big {
            let n = p[p.len() - 1];
            let n = (n.0 - 7.0 * s, n.1.clamp(r.t as f32 + 8.0 * s, r.b as f32 - 8.0 * s));
            l.glow(n, 20.0 * s, c, 0.75);
            l.arc(n, 8.0 * s, 0.0, 360.0, c, 0.6, s);
            l.disc(n, 4.0 * s, c.lerp(Rgb(255, 255, 255), 0.6), 1.0);
        }
    });
}

/// A porthole, with the load around it.
pub fn thumb(g: &G, r: R, load: f32, c: Rgb, draw: impl FnOnce(R)) {
    let s = g.s as f32;
    let rad = (r.h().min(r.w()) as f32 / 2.0) - 1.0;
    let m = ((r.l + r.r) as f32 / 2.0, (r.t + r.b) as f32 / 2.0);
    let k = rad - 5.0 * s;
    let hole = R::new((m.0 - k) as i32, (m.1 - k) as i32, (m.0 + k) as i32, (m.1 + k) as i32);
    g.light(|l| l.disc(m, k, g.th.panel, 1.0));
    g.with_round_clip(hole, k as i32, || draw(hole));
    let end = (90.0 + 360.0 * load).to_radians();
    g.light(|l| {
        l.arc(m, rad - 1.5 * s, 0.0, 360.0, c, 0.22, 2.0 * s);
        l.arc(m, rad - 1.5 * s, 90.0, 360.0 * load.max(0.01), c, 1.0, 2.0 * s);
        let e = (m.0 + (rad - 1.5 * s) * end.cos(), m.1 + (rad - 1.5 * s) * end.sin());
        l.glow(e, 6.0 * s, c, 0.6);
        l.disc(e, 2.6 * s, c.lerp(Rgb(255, 255, 255), 0.5), 1.0);
    });
}
