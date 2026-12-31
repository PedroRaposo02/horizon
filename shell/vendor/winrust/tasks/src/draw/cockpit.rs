//! Cockpit: a panel of painted metal with round instruments, scales and lamps that come on under heavy load.
use super::{art::{Ink, Pieces, Places, add, grain, mix, noise}, sprite::Sprite, strip::{HIGH, Readings}};
use crate::ui::{light::{Light, P, Shape, brackets}, plate::Plate, *};

/// Where a dial begins, and how far it goes. Degrees from three o'clock, clockwise.
const FROM: f32 = 140.0;
const SWEEP: f32 = 260.0;

fn round(c: P, r: f32, deg: f32) -> P {
    let a = deg.to_radians();
    (c.0 + r * a.cos(), c.1 + r * a.sin())
}

/// The cells of the instruments, and the middle and radius of the dial in each.
fn cells(r: R, s: f32) -> Vec<(R, P, f32)> {
    let gap = 8.0 * s;
    let w = (r.w() as f32 - gap * 4.0) / 5.0;
    let h = r.h() as f32 - 12.0 * s;
    (0..5).map(|i| {
        let l = r.l as f32 + i as f32 * (w + gap);
        let cell = R::new(l.round() as i32, r.t, (l + w).round() as i32, r.t + h as i32);
        let side = if w > 152.0 * s { 81.0 * s } else { 12.0 * s };
        let rad = (h / 2.0 - 8.0 * s).min((w - side) / 2.0);
        let x = if w > rad * 2.0 + 60.0 * s { l + rad + 9.0 * s } else { l + w / 2.0 };
        (cell, (x.round(), (r.t as f32 + h / 2.0 + 3.0 * s).round()), rad)
    }).collect()
}

pub fn metal(g: &G, p: &Plate, at: &Places, pieces: &mut Pieces) {
    let (th, s) = (g.th, g.s as f32);
    let (w, h) = at.size;
    let nav = if th.dark { 0.78 } else { 0.95 };
    let (sheen, brush) = if th.dark { (0.030 * 255.0, 0.012 * 255.0) } else { (0.28, 0.02 * 255.0) };
    // in 256ths from here on: this is every pixel of the window, at every step of its size
    const TILE: usize = 640;
    static MARKS: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    let marks = MARKS.get_or_init(|| (0..TILE * 128).map(|i| noise((i % TILE / 5) as i32, (i / TILE) as i32) * 0.4).collect());
    let marks: Vec<i32> = marks.iter().enumerate().map(|(i, m)| ((m * brush + grain((i % TILE) as i32, (i / TILE) as i32) + 0.5) * 256.0) as i32).collect();
    // the light falls off from a line a little right of the middle
    let across: Vec<i32> = (0..w).map(|x| ((1.0 - (x as f32 / w as f32 - 0.55).abs() * 0.5) * sheen * 256.0 * 16.0) as i32).collect();
    let takes = [th.bg.0, th.bg.1, th.bg.2].map(|c| if th.dark { 1 } else { 255 - c as i32 });
    let least = if th.dark { i32::MIN / 2 } else { 0 };
    p.rows(R::new(0, 0, w, h), |x0, y, row| {
        let down = (y as f32 / h as f32 * 0.9 * sheen * 256.0 * 16.0) as i32;
        let stripe = ((noise(y / 2, 3) * 0.6 - 0.5) * brush * 256.0) as i32;
        let base = [th.bg.0, th.bg.1, th.bg.2].map(|c| c as i32 * 256 + stripe);
        let marks = &marks[(y as usize & 127) * TILE..][..TILE];
        for (n, part) in row.chunks_mut(TILE).enumerate() {
            let across = &across[x0 as usize + n * TILE..][..part.len()];
            for ((px, a), m) in part.iter_mut().zip(across).zip(marks) {
                let lit = (a - down).max(least);
                let one = |i: usize| ((base[i] + (lit * takes[i] >> 4) + m) >> 8).clamp(0, 255) as u32;
                *px = one(0) << 16 | one(1) << 8 | one(2);
            }
        }
        for px in row.iter_mut().take((at.nav.r - x0).max(0) as usize) {
            let one = |by: u32| ((*px >> by & 255) as f32 * nav + 0.5) as u32;
            *px = one(16) << 16 | one(8) << 8 | one(0);
        }
    });
    if at.strip.h() > 0 {
        for (cell, m, r) in cells(at.strip, s) {
            let half = (r + 3.0 * s).ceil() as i32 + 1;
            let one = pieces.get("dial", (r * 16.0) as i32, || Sprite::new(half * 2 + 1, half * 2 + 1, |c, x, y| dial(c, (x - half) as f32, (y - half) as f32, r, s, &th)));
            one.put(p, m.0 as i32 - half, m.1 as i32 - half, cell);
        }
    }
    fittings(g, at);
}

/// It lies deep in the plate, and its glass takes some light from above.
fn dial(c: &mut Ink, x: f32, y: f32, r: f32, s: f32, th: &Theme) {
    let white = Rgb(255, 255, 255);
    let d = x.hypot(y) - r;
    mix(c, th.panel, (0.5 - d).clamp(0.0, 1.0));
    let up = y / r;
    if d < 0.0 {
        mix(c, Rgb(0, 0, 0), 0.55 * (1.0 + d / (7.0 * s)).clamp(0.0, 1.0) * (0.6 - up * 0.4));
        add(c, white, 0.045 * (-up - 0.1).max(0.0));
    } else if d < 3.0 * s {
        mix(c, white, if th.dark { 0.20 } else { 0.5 } * (0.5 - up * 0.5));
        mix(c, Rgb(0, 0, 0), 0.4 * (0.5 + up * 0.5));
    }
}

fn screw(l: &Light, c: P, s: f32, turn: f32, th: &Theme) {
    l.disc((c.0, c.1 + s), 4.2 * s, Rgb(0, 0, 0), 0.4);
    l.disc(c, 3.8 * s, th.card.lerp(th.text, 0.22), 1.0);
    l.arc(c, 3.6 * s, 180.0, 180.0, th.text, 0.35, 0.8 * s);
    let a = (turn.cos() * 2.6 * s, turn.sin() * 2.6 * s);
    l.lines(&[(c.0 - a.0, c.1 - a.1), (c.0 + a.0, c.1 + a.1)], Rgb(0, 0, 0), 0.75, 1.2 * s);
}

/// The lines, scales and screws that never change.
fn fittings(g: &G, at: &Places) {
    let (th, s) = (g.th, g.s as f32);
    let (nav, h) = (at.nav.r as f32, at.size.1 as f32);
    g.light(|l| {
        l.lines(&[(nav - s, 0.0), (nav - s, h)], Rgb(0, 0, 0), 0.6, 1.5 * s);
        l.lines(&[(nav + 0.5 * s, 0.0), (nav + 0.5 * s, h)], th.text, 0.16, s);
        screw(l, (nav - 11.0 * s, 11.0 * s), s, 0.6, &th);
        screw(l, (nav - 11.0 * s, h - 10.0 * s), s, 2.1, &th);
        screw(l, (at.size.0 as f32 - 10.0 * s, h - 9.0 * s), s, 1.2, &th);
        let q = at.hollow;
        if q.h() > g.px(90.0) && nav > 120.0 * s {
            // air comes out here
            let (x0, x1, b) = (22.0 * s, nav - 22.0 * s, q.b as f32 - 20.0 * s);
            let n = ((q.h() as f32 - 60.0 * s) / (11.0 * s)).min(9.0) as i32;
            for i in 0..n {
                let y = b - i as f32 * 11.0 * s;
                l.lines(&[(x0, y), (x1, y)], Rgb(0, 0, 0), 0.75, 4.0 * s);
                l.lines(&[(x0, y + 2.6 * s), (x1, y + 2.6 * s)], th.text, 0.13, s);
            }
            let y = b - n as f32 * 11.0 * s - 4.0 * s;
            for i in 0..((x1 - x0) / (12.0 * s)) as i32 {
                let x = x0 + i as f32 * 12.0 * s;
                l.fill(&[(x + 5.0 * s, y - 5.0 * s), (x + 11.0 * s, y - 5.0 * s), (x + 6.0 * s, y), (x, y)], th.accent, 0.55);
            }
        }
        if at.strip.h() == 0 {
            return;
        }
        for (cell, c, r) in cells(at.strip, s) {
            l.plate(cell, Shape::Cut(9.0 * s), th.text, 0.035);
            l.frame(cell, Shape::Cut(9.0 * s), th.border, 1.0, s);
            screw(l, (cell.r as f32 - 9.0 * s, cell.t as f32 + 9.0 * s), 0.8 * s, cell.l as f32, &th);
            l.arc(c, r - 3.0 * s, FROM + SWEEP * HIGH, SWEEP * (1.0 - HIGH), th.bad, 1.0, 4.0 * s);
            l.arc(c, r - 3.0 * s, FROM + SWEEP * 0.75, SWEEP * (HIGH - 0.75) - 1.5, th.warn, 0.9, 4.0 * s);
            for i in 0..=40 {
                let (deg, tall) = (FROM + SWEEP * i as f32 / 40.0, i % 10 == 0);
                let long = if tall { 11.0 } else if i % 5 == 0 { 8.0 } else { 5.0 };
                l.lines(&[round(c, r - 1.5 * s, deg), round(c, r - long * s, deg)], th.text, if tall { 0.95 } else { 0.5 }, if tall { 1.8 } else { 1.0 } * s);
            }
        }
    });
    if at.strip.h() > 0 {
        for (_, c, r) in cells(at.strip, s).into_iter().filter(|c| c.2 > 36.0 * s && c.1.0 + c.2 + 50.0 * s < c.0.r as f32) {
            for (i, t) in ["0", "", "50", "", "100"].into_iter().enumerate() {
                let p = round(c, r - 20.0 * s, FROM + SWEEP * i as f32 / 4.0);
                let (x, y) = (p.0 as i32, p.1 as i32);
                g.text_center(R::new(x - g.px(14.0), y - g.px(8.0), x + g.px(14.0), y + g.px(8.0)), t, Font::Group, th.dim);
            }
        }
    }
}

pub fn strip(g: &G, r: R, m: &Readings) {
    let (th, s) = (g.th, g.s as f32);
    for ((cell, c, rad), v) in cells(r, s).into_iter().zip(&m.of) {
        let high = v.load >= HIGH;
        let deg = FROM + SWEEP * v.load;
        let tip = round(c, rad - 7.0 * s, deg);
        let (a, b, back) = (round(c, 3.4 * s, deg + 90.0), round(c, 3.4 * s, deg - 90.0), round(c, 11.0 * s, deg + 180.0));
        let lamp = if high { th.bad } else { th.accent };
        g.light(|l| {
            l.arc(c, rad - 13.5 * s, FROM, SWEEP * v.load.max(0.004), lamp, 0.95, 2.5 * s);
            let under = |p: P| (p.0 + 1.5 * s, p.1 + 2.5 * s);
            l.fill(&[under(a), under(tip), under(b), under(back)], Rgb(0, 0, 0), 0.45);
            l.fill(&[a, tip, b, back], if high { th.bad } else { th.text }, 1.0);
            l.disc(c, 6.0 * s, th.card.lerp(th.text, 0.25), 1.0);
            l.arc(c, 5.5 * s, 180.0, 180.0, th.text, 0.5, s);
        });
        let wide = cell.r as f32 - (c.0 + rad) > 50.0 * s;
        let name = v.name.to_uppercase();
        if !wide {
            let y = c.1 as i32 + g.px(17.0);
            g.text_center(R::new(cell.l, y, cell.r, y + g.px(18.0)), &v.text, Font::Semibold, if high { th.bad } else { th.text });
            g.text_center(R::new(cell.l, y + g.px(16.0), cell.r, y + g.px(32.0)), &name, Font::Group, th.dim);
            continue;
        }
        let x = (c.0 + rad) as i32 + g.px(7.0);
        let end = cell.r - g.px(5.0);
        // the lamp with its name on it
        let box_r = R::new(x, cell.t + g.px(20.0), end, cell.t + g.px(40.0));
        g.light(|l| {
            if high {
                l.glow(((box_r.l + box_r.r) as f32 / 2.0, (box_r.t + box_r.b) as f32 / 2.0), box_r.w() as f32 * 0.8, th.bad, 0.5);
            }
            l.plate(box_r, Shape::Cut(0.0), if high { th.bad } else { th.panel }, 1.0);
            l.frame(box_r, Shape::Cut(0.0), if high { th.text } else { th.border }, 1.0, s);
        });
        g.text_center(box_r, &name, Font::Group, if high { th.bg } else { th.dim });
        let font = if g.text_w(&v.text, Font::Big) > end - x { Font::Small } else { Font::Big };
        g.text(R::new(x, cell.t + g.px(48.0), end + g.px(4.0), cell.t + g.px(74.0)), &v.text, font, if high { th.bad } else { th.text });
        // the last minute as a row of bars
        let (y0, y1) = (cell.b as f32 - 12.0 * s, cell.t as f32 + 82.0 * s);
        let n = ((end - x) as f32 / (4.0 * s)) as usize;
        g.light(|l| {
            for (i, v) in v.past.iter().rev().take(n).enumerate() {
                let bx = end as f32 - 2.0 * s - i as f32 * 4.0 * s;
                l.lines(&[(bx, y0), (bx, y0 - (y0 - y1) * v.max(0.04))], if *v >= HIGH { th.bad } else { th.accent }, 0.75, 2.4 * s);
            }
        });
    }
}

pub fn field(g: &G, r: R, percent: bool) {
    let th = g.th;
    let (l0, t, r0, b, s) = (r.l as f32, r.t as f32, r.r as f32, r.b as f32, g.s as f32);
    let (w, h) = (r0 - l0, b - t);
    g.light(|l| {
        for i in 1..12 {
            let x = l0 + w * i as f32 / 12.0;
            l.lines(&[(x, t), (x, b)], th.text, if i % 3 == 0 { 0.15 } else { 0.06 }, 1.0);
        }
        for i in 1..8 {
            let y = t + h * i as f32 / 8.0;
            l.lines(&[(l0, y), (r0, y)], th.text, if i % 2 == 0 { 0.15 } else { 0.06 }, 1.0);
        }
        if percent {
            let y = b - h * HIGH;
            l.fill(&[(l0, t), (r0, t), (r0, y), (l0, y)], th.bad, 0.10);
            l.dashes(((l0, y), (r0, y)), th.bad, 0.8, s);
        }
        for i in 0..=40 {
            let (y, long) = (b - h * i as f32 / 40.0, if i % 10 == 0 { 10.0 } else if i % 5 == 0 { 7.0 } else { 4.0 });
            l.lines(&[(l0, y), (l0 + long * s, y)], th.text, 0.55, 1.0);
        }
        for i in 0..=60 {
            let (x, long) = (l0 + w * i as f32 / 60.0, if i % 15 == 0 { 9.0 } else if i % 5 == 0 { 6.0 } else { 3.0 });
            l.lines(&[(x, b), (x, b - long * s)], th.text, 0.4, 1.0);
        }
    });
}

pub fn line(g: &G, r: R, p: &[P], c: Rgb, big: bool) {
    let s = g.s as f32;
    let mut area = p.to_vec();
    area.extend([(p[p.len() - 1].0, r.b as f32), (p[0].0, r.b as f32)]);
    g.light(|l| {
        l.fill(&area, c, 0.15);
        if big {
            l.lines(p, c, 0.25, 4.5 * s);
        }
        l.lines(p, c, 1.0, if big { 1.8 } else { 1.4 } * s);
    });
}

/// The reading of now, on a flag at the right edge.
pub fn flag(g: &G, r: R, y: f32, text: &str, c: Rgb) {
    let s = g.s as f32;
    let (h, w) = (20.0 * s, g.text_w(text, Font::Semibold) as f32 + 14.0 * s);
    let (x, m) = (r.r as f32 - s, y.clamp(r.t as f32 + h / 2.0 + 2.0, r.b as f32 - h / 2.0 - 2.0));
    g.light(|l| {
        l.dashes(((r.l as f32, y), (x - w - 8.0 * s, y)), c, 0.6, s);
        l.fill(&[(x, m - h / 2.0), (x - w, m - h / 2.0), (x - w - 8.0 * s, m), (x - w, m + h / 2.0), (x, m + h / 2.0)], c, 1.0);
    });
    let ink = Rgb(0, 0, 0).readable_on(c, Rgb(255, 255, 255));
    g.text_center(R::new((x - w) as i32, (m - h / 2.0) as i32, x as i32, (m + h / 2.0) as i32), text, Font::Semibold, ink);
}

pub fn frame(g: &G, r: R) {
    let s = g.s as f32;
    g.light(|l| {
        l.frame(r, Shape::Cut(0.0), g.th.border, 1.0, s);
        brackets(l, r, 14.0 * s, g.th.text, 0.85, 2.0 * s);
    });
}

/// A small scope, with the load on a scale beside it.
pub fn thumb(g: &G, r: R, load: f32, c: Rgb, draw: impl FnOnce(R)) {
    let s = g.s as f32;
    let scope = R::new(r.l, r.t, r.r - g.px(9.0), r.b);
    g.fill(scope, g.th.panel);
    g.with_clip(scope, || draw(scope));
    let (x0, x1, h) = (r.r as f32 - 6.0 * s, r.r as f32, r.h() as f32);
    let c = if load >= HIGH { g.th.bad } else { c };
    g.light(|l| {
        l.frame(scope, Shape::Cut(0.0), g.th.border, 1.0, 1.0);
        brackets(l, scope, 5.0 * s, g.th.text, 0.7, s);
        let n = 9;
        for i in 0..n {
            let y = r.b as f32 - (i as f32 + 0.5) * h / n as f32;
            let lit = load * n as f32 > i as f32 && load > 0.01;
            l.lines(&[(x0, y), (x1, y)], if lit { c } else { g.th.text }, if lit { 1.0 } else { 0.14 }, h / n as f32 - 1.5 * s);
        }
    });
}
