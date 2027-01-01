//! Seasons: a page of a sketchbook. The load of each part of the PC is a stroke of the brush around the sign of the season;
//! the programs are what the wind carries over the hills, larger the busier they are.
use super::{art::{Ink, Pieces, Places, cloud, mix}, sprite::Sprite, strip::Readings};
use crate::ui::{light::{Light, P, Shape}, plate::Plate, *};
use std::f32::consts::PI;
use vitral_shapes::season;

/// Petal, leaf, maple leaf or flake, `r` from its middle to its tip.
fn motif(l: &Light, mood: u8, (x, y): P, r: f32, turn: f32, c: Rgb, a: f32) {
    let (s, k) = turn.sin_cos();
    let at = |p: P| (x + (p.0 * k - p.1 * s) * r, y + (p.0 * s + p.1 * k) * r);
    if mood == season::WINTER {
        let w = (r * 0.16).max(0.9);
        for i in 0..3 {
            let (s, k) = (i as f32 * PI / 3.0 + 0.26).sin_cos();
            l.lines(&[at((-k, -s)), at((k, s))], c, a, w);
            if r > 5.0 {
                for d in [-1.0f32, 1.0] {
                    for to in [-0.5f32, 0.5] {
                        let (s2, k2) = (i as f32 * PI / 3.0 + 0.26 + to).sin_cos();
                        l.lines(&[at((k * d * 0.5, s * d * 0.5)), at((k2 * d * 0.86, s2 * d * 0.86))], c, a, w * 0.8);
                    }
                }
            }
        }
        return;
    }
    let edge: Vec<P> = match mood {
        // wide above, with its notch, and narrow where it was held
        season::SPRING => vec![(0.0, -0.78), (0.24, -1.0), (0.54, -0.66), (0.64, -0.18), (0.48, 0.36), (0.16, 0.86), (0.0, 1.0), (-0.16, 0.86), (-0.48, 0.36), (-0.64, -0.18), (-0.54, -0.66), (-0.24, -1.0)],
        season::SUMMER => vec![(0.0, -1.0), (0.24, -0.62), (0.38, -0.16), (0.32, 0.34), (0.0, 1.0), (-0.32, 0.34), (-0.38, -0.16), (-0.24, -0.62)],
        _ => {
            let lobes = [(-2.35f32, 0.5f32), (-1.6, 0.82), (-0.8, 0.94), (0.0, 1.0), (0.8, 0.94), (1.6, 0.82), (2.35, 0.5)];
            let mut all = vec![];
            for (i, (to, long)) in lobes.into_iter().enumerate() {
                let p = |a: f32, r: f32| (r * a.sin(), -r * a.cos());
                all.extend([p(to - 0.13, long * 0.66), p(to, long), p(to + 0.13, long * 0.66)]);
                all.push(if i < 6 { p((to + lobes[i + 1].0) / 2.0, 0.36) } else { (0.06, 0.3) });
            }
            all.extend([(0.05, 0.95), (-0.05, 0.95), (-0.06, 0.3)]);
            all
        }
    };
    l.fill(&edge.into_iter().map(at).collect::<Vec<_>>(), c, a);
}

/// A stroke of the brush around `c`, from the top on: full in the middle, thin at its ends.
fn brush(l: &Light, c: P, r: f32, much: f32, w: f32, col: Rgb, a: f32) {
    let n = (much * 40.0).ceil().max(3.0) as usize;
    let side = |d: f32| (0..=n).map(move |i| {
        let t = i as f32 / n as f32;
        let (s, k) = ((t * much - 0.25) * PI * 2.0).sin_cos();
        let r = r + d * w * (0.22 + 0.78 * (PI * t.powf(0.7)).sin().max(0.0)) - t * w * 0.3;
        (c.0 + r * k, c.1 + r * s)
    });
    l.fill(&side(0.5).chain(side(-0.5).collect::<Vec<_>>().into_iter().rev()).collect::<Vec<_>>(), col, a);
}

/// The height of hill `i` at `x`, 0 to 1.
fn hill(i: usize, x: f32) -> f32 {
    let t = x / 150.0 + i as f32 * 2.3;
    0.5 + 0.28 * t.sin() + 0.16 * (t * 2.3 + 1.0).sin() + 0.06 * (t * 5.1).sin()
}

/// What hill `i` of three is painted with, the last one nearest.
fn earth(th: &Theme, mood: u8, i: usize) -> Rgb {
    let green = match mood {
        season::SPRING => Rgb(122, 176, 96),
        season::SUMMER => Rgb(62, 146, 104),
        season::AUTUMN => Rgb(206, 104, 52),
        _ => if th.dark { Rgb(148, 172, 200) } else { Rgb(132, 166, 202) },
    };
    th.bg.lerp(th.accent.lerp(green, 0.3 + 0.35 * i as f32), (if th.dark { 0.1 } else { 0.16 }) + 0.1 * i as f32)
}

const WASH: f32 = 230.0;
const LAND: f32 = 190.0;

pub fn land(g: &G, p: &Plate, at: &Places, mood: u8, pieces: &mut Pieces) {
    let (th, s) = (g.th, g.s as f32);
    let (w, h) = at.size;
    let all = R::new(0, 0, w, h);
    g.fill(all, th.bg);
    let two = second(mood, th.dark);
    // washes of water colour, each with the darker rim it dries with
    let (ww, wh) = ((560.0 * s) as i32, (WASH * s) as i32);
    let wash = pieces.get("wash", 0, || Sprite::new(ww, wh, |c: &mut Ink, x, y| {
        let (x, y) = (x as f32 / s, y as f32 / s);
        let soft = cloud(x / 46.0, y / 30.0) * 0.7 + cloud(x / 13.0 + 7.0, y / 11.0) * 0.3;
        for (mx, my, rx, ry, col, much) in [(400.0, 0.0, 190.0, 150.0, th.accent, 0.20), (210.0, 10.0, 170.0, 90.0, two, 0.16)] {
            let d = ((x - mx) / rx).hypot((y - my) / ry) + (soft - 0.5) * 0.5;
            let fill = ((1.0 - d) / 0.35).clamp(0.0, 1.0);
            mix(c, col, much * fill * (0.55 + 0.5 * soft) * if th.dark { 0.8 } else { 1.0 });
        }
    }));
    wash.put(p, w - ww, 0, all);
    let (lw, lh) = (at.nav.w() + (260.0 * s) as i32, (LAND * s) as i32);
    let nav = at.nav.w() as f32 / s;
    let hills = pieces.get("hills", at.nav.w(), || Sprite::new(lw, lh, |c: &mut Ink, x, y| {
        let (x, y) = (x as f32 / s, y as f32 / s);
        let away = 1.0 - ((x - nav) / 250.0).clamp(0.0, 1.0);
        for i in 0..3 {
            let top = 30.0 + 46.0 * i as f32 + 44.0 * (1.0 - hill(i, x));
            let d = y - top;
            if d > -0.6 {
                // paper: a shadow above its edge is the one of the sheet before it
                let wet = 0.82 + 0.3 * (-d / 9.0).exp() + 0.12 * (cloud(x / 21.0, y / 15.0) - 0.5);
                mix(c, earth(&th, mood, i), (d + 0.6).min(1.0) * away * away * (3.0 - 2.0 * away) * wet.min(1.0));
            }
        }
    }));
    hills.put(p, 0, h - lh, all);
    if at.nav.w() as f32 > 120.0 * s && at.hollow.h() as f32 > 60.0 * s && g.shown(at.hollow) {
        g.light(|l| {
            let base = h as f32 - LAND * s;
            for (i, (x, y, r, turn)) in [(0.24, -28.0, 7.0, 0.7), (0.62, -6.0, 5.0, -0.5), (0.80, -52.0, 4.2, 1.9), (0.42, 26.0, 4.6, 2.5)].into_iter().enumerate() {
                let y = base + y * s;
                if y > at.hollow.t as f32 + 12.0 * s {
                    motif(l, mood, (nav * s * x, y), r * s, turn, if i == 2 { two } else { th.accent }, 0.62);
                }
            }
        });
    }
}

pub fn strip(g: &G, r: R, m: &Readings, mood: u8) {
    let (th, s) = (g.th, g.s as f32);
    let cell = (r.w() as f32 * 0.66 / 5.0).clamp(74.0 * s, 124.0 * s);
    let rad = 29.0 * s;
    let y = r.t as f32 + 42.0 * s;
    let two = second(mood, th.dark);
    let open = r.l as f32 + cell * 5.0 + 12.0 * s;
    let (right, foot) = (r.r as f32 - 4.0 * s, r.b as f32 - 8.0 * s);
    let wide = right - open;
    g.light(|l| {
        for (i, v) in m.of.iter().enumerate() {
            let c = (r.l as f32 + cell * (i as f32 + 0.5), y);
            l.disc((c.0 + 2.0 * s, c.1 + 2.0 * s), rad * 0.82, v.colour, if th.dark { 0.12 } else { 0.10 });
            l.arc(c, rad, 0.0, 360.0, th.text, 0.13, s);
            brush(l, c, rad, v.load.clamp(0.03, 0.97), (4.0 + 3.0 * v.load) * s, if v.load >= super::strip::HIGH { th.bad } else { v.colour }, 1.0);
            motif(l, mood, c, 12.0 * s, 0.25 + i as f32 * 0.9, v.colour, 0.30 + 0.6 * v.load);
        }
        if wide < 110.0 * s {
            return;
        }
        // the last minute of the processor is the far hill
        for (k, v) in [(0usize, &m.of[1]), (1, &m.of[0])] {
            let n = v.past.len();
            if n < 2 {
                continue;
            }
            let high = [64.0, 46.0][k] * s;
            let mut p: Vec<P> = v.past.iter().enumerate().map(|(i, load)| (open + wide * i as f32 / (n - 1) as f32, foot - high * load - 3.0 * s)).collect();
            l.lines(&p, v.colour, 0.55, s);
            p.extend([(right, foot), (open, foot)]);
            l.fade(&p, v.colour, (foot - high, [0.20, 0.30][k]), (foot, 0.06));
        }
        l.beam((open, foot), (right, foot), th.text, (0.34, 0.08), s);
        for b in m.bodies.iter().rev() {
            motif(l, mood, place(b, open, wide, r, s), (3.6 + 8.0 * b.load.sqrt()) * s, b.at * 6.0, if b.at * 16.0 % 2.0 < 0.8 { two } else { th.accent }, 0.6 + 0.4 * b.load);
        }
    });
    for (i, v) in m.of.iter().enumerate() {
        let (a, b) = ((r.l as f32 + cell * i as f32) as i32, (r.l as f32 + cell * (i + 1) as f32) as i32);
        g.text_center(R::new(a, r.t + g.px(78.0), b, r.t + g.px(101.0)), &v.text, Font::Big, th.text);
        g.text_center(R::new(a, r.t + g.px(101.0), b, r.t + g.px(119.0)), v.name, Font::Small, th.dim);
    }
    if let Some(b) = m.bodies.first().filter(|b| b.load >= 0.05 && wide >= 110.0 * s) {
        let (x, y) = place(b, open, wide, r, s);
        let w = g.text_w(&b.name, Font::Small) + 2;
        let x = if x + 14.0 * s + w as f32 <= right { (x + 14.0 * s) as i32 } else { (x - 14.0 * s) as i32 - w };
        g.text(R::new(x, y as i32 - g.px(9.0), x + w, y as i32 + g.px(9.0)), &b.name, Font::Small, th.text);
    }
}

/// Always at the same place in the wind, the busy ones higher.
fn place(b: &super::strip::Body, open: f32, wide: f32, r: R, s: f32) -> P {
    (open + wide * (0.08 + 0.84 * b.at), r.t as f32 + (52.0 - 36.0 * b.load.sqrt() + 10.0 * (b.at * 40.0).sin()) * s)
}

pub fn field(g: &G, r: R, mood: u8) {
    let (th, s) = (g.th, g.s as f32);
    let (w, h) = (r.w() as f32, r.h() as f32);
    g.light(|l| {
        l.glow((r.r as f32 - w * 0.12, r.t as f32), h * 0.9, second(mood, th.dark), 0.16);
        l.glow((r.l as f32 + w * 0.2, r.b as f32), h * 0.8, th.accent, 0.12);
        for i in 1..4 {
            // drawn without a ruler
            let y = r.t as f32 + h * i as f32 / 4.0;
            let p: Vec<P> = (0..=24).map(|k| (r.l as f32 + w * k as f32 / 24.0, y + (k as f32 * 0.9 + i as f32 * 2.0).sin() * 0.7 * s)).collect();
            l.lines(&p, th.text, 0.13, s);
        }
    });
}

pub fn line(g: &G, r: R, p: &[P], c: Rgb, big: bool, mood: u8) {
    let s = g.s as f32;
    let top = p.iter().map(|p| p.1).fold(r.b as f32, f32::min);
    let mut area = p.to_vec();
    area.extend([(p[p.len() - 1].0, r.b as f32), (p[0].0, r.b as f32)]);
    g.light(|l| {
        l.fade(&area, c, (top, if g.th.dark { 0.42 } else { 0.36 }), (r.b as f32, 0.08));
        if !big {
            return l.lines(p, c, 1.0, 1.5 * s);
        }
        // the wet edge below the line
        l.lines(&p.iter().map(|p| (p.0, p.1 + 3.0 * s)).collect::<Vec<_>>(), c, 0.22, 5.0 * s);
        l.lines(p, c, 1.0, 2.0 * s);
        let k = (r.h() as f32 / s / 200.0).clamp(0.65, 1.0) * s;
        let n = p[p.len() - 1];
        let n = (n.0 - 12.0 * k, n.1.clamp(r.t as f32 + 12.0 * k, r.b as f32 - 12.0 * k));
        l.disc(n, 11.0 * k, g.th.card, 0.92);
        l.arc(n, 11.0 * k, 0.0, 360.0, c, 0.75, s);
        motif(l, mood, n, 7.6 * k, 0.35, c, 1.0);
    });
}

/// A small sheet; what lies on its corner comes out with the load.
pub fn thumb(g: &G, r: R, load: f32, c: Rgb, mood: u8, draw: impl FnOnce(R)) {
    let s = g.s as f32;
    let at = r.inset(g.px(2.0));
    let round = g.px(7.0);
    g.light(|l| {
        l.plate(at, Shape::Round(round as f32), g.th.panel, 1.0);
        l.frame(at, Shape::Round(round as f32), c, 0.35 + 0.5 * load, s);
    });
    g.with_round_clip(at, round, || draw(at));
    g.light(|l| motif(l, mood, (at.r as f32 - 6.0 * s, at.t as f32 + 6.0 * s), 4.6 * s, 0.6, c, 0.35 + 0.65 * load));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_wind_carries_stays_in_the_strip() {
        let r = R::new(0, 0, 900, 136);
        for i in 0..=20 {
            let t = i as f32 / 20.0;
            for load in [0.0, 0.5, 1.0] {
                let p = place(&super::super::strip::Body { name: String::new(), load, size: 0.0, at: t }, 600.0, 290.0, r, 1.0);
                let size = 3.6 + 8.0 * load.sqrt();
                assert!(p.0 - size >= 600.0 && p.0 + size <= 900.0 && p.1 - size >= -6.0 && p.1 + size < 76.0, "{p:?}");
            }
        }
    }
}
