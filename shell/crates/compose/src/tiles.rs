//! The frames around windows that stand side by side. Each is one small picture whose corners stay as they are while its
//! edges are drawn out, so that a window of any size costs no more than another, and one that rests costs nothing.
use crate::gfx::Gfx;
use crate::glass::{fade, put};
use vitral_shapes::color::Color;
use vitral_shapes::season;
use vitral_shapes::skin::{COCKPIT, ECLIPSE, SEASONS};
use std::time::Duration;
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// How far it reaches beyond the window, in units of 1/96 inch. It lies under all windows, so this may be more than the gap.
const REACH: f32 = 26.0;
/// The line runs in the gap of 12, nearer to its own window.
const LINE: f32 = 5.0;

/// The picture for windows of every size: square, times its alpha, BGRA.
pub struct Sheet {
    pub side: u32,
    /// So much at each side is not drawn out.
    pub inset: f32,
    /// And so much lies outside the window.
    pub reach: f32,
    pub px: Vec<u8>,
}
impl Sheet {
    /// Is a window of this size large enough for it?
    pub fn fits(&self, w: f32, h: f32) -> bool {
        w.min(h) + 2.0 * self.reach >= 2.0 * self.inset
    }
}
/// How round Windows makes the corners that GlazeWM asks for with this look.
fn corner(look: u8) -> f32 {
    match look {
        COCKPIT => 0.0,
        ECLIPSE => 4.0,
        _ => 8.0,
    }
}
fn smooth(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// A little more and less light along the way, the same each time.
fn rays(t: f32) -> f32 {
    (t * 0.31).sin() * 0.5 + (t * 0.13 + 1.3).sin() * 0.3 + (t * 0.57 + 0.4).sin() * 0.2
}

/// How much of a petal, a leaf or a flake there is at this place from its middle, `r` large.
fn grown(mood: u8, x: f32, y: f32, r: f32, scale: f32) -> f32 {
    let (d, a) = (x.hypot(y), x.atan2(-y));
    let edge = match mood {
        season::SPRING => r * (0.42 + 0.58 * (2.5 * a).cos().abs().powf(0.55)),
        season::SUMMER => return ((r * 0.52 * (1.0 - ((x + y) / (1.42 * r)).powi(2)) - (x - y).abs() * 0.71) * scale + 0.5).clamp(0.0, 1.0),
        season::AUTUMN if a.abs() > 2.8 => return ((0.6 - x.abs()) * scale + 0.5).clamp(0.0, 1.0) * ((r - d) * scale + 0.5).clamp(0.0, 1.0),
        season::AUTUMN => r * (0.40 + 0.72 * (1.0 - ((a * 1.1 + 0.5).rem_euclid(1.0) * 2.0 - 1.0).abs()).powf(1.3)) * (0.76 + 0.24 * a.cos()),
        _ => return ((0.75 - (d * (3.0 * a).sin().abs() / 3.0).min((d - r * 0.62).abs() + 0.45)) * scale + 0.5).clamp(0.0, 1.0) * ((r - d) * scale + 0.5).clamp(0.0, 1.0),
    };
    ((edge - d) * scale + 0.5).clamp(0.0, 1.0)
}

/// `lit`: the window that has the keyboard.
pub fn sheet(look: u8, lit: bool, accent: Color, scale: f32) -> Sheet {
    // From the corner, along the edge: beyond this everything is the same.
    let far = match (look, lit) {
        (_, false) => 14.0,
        (COCKPIT, _) => 54.0,
        (ECLIPSE, _) => 150.0,
        _ => 110.0,
    };
    let reach = (REACH * scale).round();
    let inset = reach + (far * scale).round();
    let side = inset as usize * 2 + 2;
    let half = side as f32 / 2.0;
    let edge = half - reach;
    let q = corner(look) * scale;
    let (white, pale) = (Color::WHITE, accent.mix(Color::WHITE, 0.55));
    let mut px = Vec::with_capacity(side * side * 4);
    // Orbit: where the line goes round the upper right corner, there is the moon.
    let turn = (corner(look) + LINE) * std::f32::consts::FRAC_1_SQRT_2 - corner(look);
    for y in 0..side {
        for x in 0..side {
            let (x, y) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
            let (qx, qy) = (x.abs() - edge + q, y.abs() - edge + q);
            // The corners of brackets are square, however far out they are.
            let d = if look == COCKPIT { qx.max(qy) } else { qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - q } / scale;
            // Under the window nothing has to be drawn.
            let seen = ((d + 0.5) * scale).clamp(0.0, 1.0) * smooth(REACH, REACH - 8.0, d);
            if seen <= 0.0 {
                px.extend([0; 4]);
                continue;
            }
            // Right and up of the upper right corner; from the nearest corner along the edge.
            let (cx, cy) = ((x - edge) / scale, (-y - edge) / scale);
            let own = (-cx).max(-cy).max(0.0);
            let along = ((edge - x.abs()) / scale).max((edge - y.abs()) / scale);
            let mut c = [0f32; 4];
            let mut add = |col: Color, a: f32| {
                let a = a.clamp(0.0, 1.0);
                c = [col.b * a + c[0] * (1.0 - a), col.g * a + c[1] * (1.0 - a), col.r * a + c[2] * (1.0 - a), a + c[3] * (1.0 - a)];
            };
            let line = |at: f32, wide: f32| ((wide / 2.0 - (d - at).abs()) * scale + 0.5).clamp(0.0, 1.0);
            let soft = |at: f32, s: f32| (-((d - at) / s).powi(2) / 2.0).exp();
            // A narrow edge of glass between the window and the line: a little light in it, more where it breaks.
            let glass = |to: f32| ((to - d) * scale + 0.5).clamp(0.0, 1.0);
            // Darker below, or the light would be lost on a bright wallpaper.
            add(Color::BLACK, if lit { 0.62 } else { 0.4 } * smooth(18.0, 3.0, d));
            match (look, lit) {
                (COCKPIT, false) => {
                    add(accent, 0.28 * line(LINE, 1.0));
                    add(accent, 0.55 * line(LINE, 1.0) * smooth(9.0, 8.0, along));
                }
                (COCKPIT, true) => {
                    add(pale, 0.07 * glass(LINE));
                    add(accent, 0.10 * soft(LINE, 3.0));
                    add(accent, 0.34 * line(LINE, 1.0));
                    let bracket = smooth(27.0, 26.2, along);
                    add(accent, 0.30 * soft(LINE + 0.5, 3.2) * bracket);
                    add(accent, line(LINE + 0.5, 2.6) * bracket);
                    let tick = [33.0, 39.0, 45.0].iter().map(|t| ((0.6 - (along - t).abs()) * scale + 0.5).clamp(0.0, 1.0)).fold(0.0, f32::max);
                    add(accent, 0.75 * tick * smooth(LINE - 0.5, LINE, d) * smooth(LINE + 4.6, LINE + 4.0, d));
                }
                (ECLIPSE, false) => {
                    add(accent, 0.16 * (-d / 4.0).exp());
                    add(pale, 0.34 * line(1.0, 1.0));
                }
                (ECLIPSE, true) => {
                    let near = smooth(far, 0.0, own);
                    let m = 0.42 + 0.58 * near.powi(2) + 0.16 * near * rays(own);
                    add(accent, m * (0.7 * (-d / 4.2).exp() + 0.5 * (-d / 11.0).exp()));
                    add(pale, (0.72 + 0.28 * near) * line(1.0, 1.8));
                    // The last light at the edge of the moon.
                    let r = (cx + 0.5).hypot(cy + 0.5);
                    add(pale, 0.7 * (-(r / 10.0).powi(2)).exp());
                    add(white, (-(r / 4.2).powi(2)).exp());
                }
                (SEASONS, false) => add(pale, 0.40 * line(LINE, 1.0)),
                (SEASONS, true) => {
                    // A strip of paper with the line of a brush on it, washed in the second colour towards the sign.
                    let near = smooth(far, 0.0, own);
                    let two = season::second(season::mood(), true);
                    add(pale, 0.16 * glass(LINE));
                    add(accent, 0.20 * soft(LINE, 5.0));
                    add(two, 0.34 * near * soft(LINE + 1.0, 4.5));
                    add(accent.mix(two, 0.75 * near), 0.95 * line(LINE, 2.0 + 1.3 * near * near));
                    let (mx, my) = (cx - turn, cy - turn);
                    add(Color::BLACK, 0.5 * (-((mx.hypot(my)) / 7.0).powi(4)).exp());
                    add(pale, grown(season::mood(), mx, -my, 6.6, scale));
                }
                (_, false) => add(accent, 0.42 * line(LINE, 1.0)),
                (_, true) => {
                    let near = smooth(far, 0.0, own);
                    add(pale, (0.08 + 0.10 * soft(0.5, 0.8)) * glass(LINE));
                    add(accent, (0.13 + 0.12 * near) * soft(LINE, 7.0));
                    add(accent, (0.24 + 0.22 * near) * soft(LINE, 2.4));
                    add(accent.mix(Color::WHITE, 0.45 * near), (0.8 + 0.2 * near) * line(LINE, 1.5));
                    let (mx, my) = (cx - turn, cy - turn);
                    let r = mx.hypot(my);
                    add(pale, 0.4 * (-(r / 6.5).powi(2)).exp());
                    // Lit from the upper left.
                    let day = (0.62 + 0.38 * ((my - mx) / 4.6)).clamp(0.12, 1.0);
                    let ball = Color::BLACK.mix(accent.mix(Color::WHITE, 0.72), day);
                    add(ball.alpha(1.0), ((4.4 - r) * scale + 0.5).clamp(0.0, 1.0));
                }
            }
            px.extend(c.map(|v| (v * seen * 255.0).round() as u8));
        }
    }
    Sheet { side: side as u32, inset, reach, px }
}

/// Both pictures of a look, ready to be used by any number of windows.
pub struct Sheets([(Sheet, CompositionNineGridBrush); 2]);
impl Sheets {
    pub fn new(gfx: &std::rc::Rc<Gfx>, look: u8, accent: Color, scale: f32) -> Result<Sheets> {
        let one = |lit| {
            let mut s = sheet(look, lit, accent, scale);
            let n = s.side;
            let layer = gfx.layer()?;
            layer.paint(n as f32, n as f32, 1.0, |p| p.raw(n, n, &s.px))?;
            s.px = vec![];
            layer.stretch()?;
            let nine = gfx.compositor.CreateNineGridBrush()?;
            nine.SetInsets(s.inset)?;
            nine.SetIsCenterHollow(true)?;
            nine.SetSource(layer.brush())?;
            Result::Ok((s, nine))
        };
        Ok(Sheets([one(false)?, one(true)?]))
    }
}

/// The frame around one window.
pub struct Edging {
    pub root: ContainerVisual,
    /// The faint one, and over it the one that is lit.
    two: [SpriteVisual; 2],
    lit: bool,
}
const COME: Duration = Duration::from_millis(130);
const TURN: Duration = Duration::from_millis(170);

impl Edging {
    /// `at`: left, top, width, height, in pixels of the display. `moves`: may anything be animated?
    pub fn new(gfx: &Gfx, sheets: &Sheets, at: (f32, f32, f32, f32), lit: bool, moves: bool) -> Result<Edging> {
        let c = &gfx.compositor;
        let root = c.CreateContainerVisual()?;
        root.SetOffset(Vector3 { X: at.0, Y: at.1, Z: 0.0 })?;
        let two = [c.CreateSpriteVisual()?, c.CreateSpriteVisual()?];
        for (v, (s, brush)) in two.iter().zip(&sheets.0) {
            if s.fits(at.2, at.3) {
                v.SetOffset(Vector3 { X: -s.reach, Y: -s.reach, Z: 0.0 })?;
                v.SetSize(Vector2 { X: at.2 + 2.0 * s.reach, Y: at.3 + 2.0 * s.reach })?;
                v.SetBrush(brush)?;
            }
            root.Children()?.InsertAtTop(v)?;
        }
        two[1].SetOpacity(lit as u8 as f32)?;
        if moves {
            fade(&root, Some(0.0), 1.0, COME, Duration::ZERO)?;
        }
        Ok(Edging { root, two, lit })
    }
    pub fn light(&mut self, lit: bool, moves: bool) -> Result<()> {
        if std::mem::replace(&mut self.lit, lit) == lit {
            return Ok(());
        }
        let to = lit as u8 as f32;
        match moves {
            true => fade(&self.two[1], None, to, TURN, Duration::ZERO),
            false => {
                self.two[1].SetOpacity(to)?;
                put(&self.two[1], h!("Opacity"), to)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vitral_shapes::color::rgb;
    /// Whatever is drawn out must be the same all along, or it would be seen as stripes.
    #[test]
    fn what_is_drawn_out_is_even() {
        for (look, lit, scale) in [0, COCKPIT, ECLIPSE, SEASONS].into_iter().flat_map(|l| [(l, true, 1.0), (l, false, 1.25), (l, true, 1.25)]) {
            let s = sheet(look, lit, rgb(0xf0a24c), scale);
            let n = s.side as usize;
            let at = |x: usize, y: usize| &s.px[(y * n + x) * 4..][..4];
            let i = s.inset as usize;
            for k in 0..n {
                assert_eq!((at(i, k), at(k, i)), (at(i + 1, k), at(k, i + 1)), "{look} {lit} {k}");
                let near = |a: &[u8], b: &[u8]| a.iter().zip(b).all(|(a, b)| a.abs_diff(*b) <= 3);
                assert!(near(at(i - 1, k), at(i, k)) && near(at(k, i - 1), at(k, i)), "a step at {look} {lit} {k}");
            }
            assert!(at(n / 2, n / 2)[3] == 0 && at(n / 2, 0)[3] == 0, "nothing on the window or at the end");
            assert!(s.px.chunks_exact(4).all(|c| c[..3].iter().all(|v| *v <= c[3])));
            let light = |y: std::ops::Range<usize>| y.map(|y| at(n / 2, y)[3] as u32).sum::<u32>();
            assert!(light(0..n / 2) > 40);
            assert!(s.fits(2.0 * s.inset, 2.0 * s.inset) && !s.fits(20.0, 900.0));
        }
    }
    #[test]
    fn the_one_in_front_is_clearly_lit() {
        for look in [0, COCKPIT, ECLIPSE, SEASONS] {
            let most = |lit| {
                let s = sheet(look, lit, rgb(0x6aa0ff), 1.0);
                let n = s.side as usize;
                // Its light, without the shade below it.
                (0..n / 2).map(|y| s.px[(y * n + n / 2) * 4..][..3].iter().map(|v| *v as u32).sum::<u32>()).sum::<u32>()
            };
            assert!(most(true) > 2 * most(false), "{look}");
        }
    }
}
