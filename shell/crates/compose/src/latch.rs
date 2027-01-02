//! The arrow that leads to the icons in the background, in the way of each look. It always shows whether they are open:
//! every part is a formula of one number, 0 or 1 at rest, and the compositor runs that number.
use crate::gfx::{Gfx, Layer};
use crate::glass::drive;
use crate::painter::Painter;
use vitral_motion::gate::Way;
use vitral_motion::{Animated, Spring};
use vitral_shapes::color::{Color, Palette};
use vitral_shapes::{rect, season, Rect};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

/// Each part is painted on a square this wide, and turns around its middle.
const SIDE: f32 = 44.0;

/// Something that is `shut` or `open`, and has `between` more of it half way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Pose {
    shut: f32,
    open: f32,
    between: f32,
}
const fn pose(shut: f32, open: f32) -> Pose {
    Pose { shut, open, between: 0.0 }
}
impl Pose {
    #[cfg(test)]
    fn at(&self, t: f32) -> f32 {
        self.shut + (self.open - self.shut) * t + self.between * 4.0 * t * (1.0 - t)
    }
    fn formula(&self) -> String {
        format!("({}) + ({}) * l.t + ({}) * 4 * l.t * (1 - l.t)", self.shut, self.open - self.shut, self.between)
    }
}

struct Part {
    /// Around the point it is given, as bright as the last number.
    draw: fn(&Painter, &Palette, f32, f32, f32),
    y: Pose,
    turn: Pose,
    light: Pose,
}
const STILL: Pose = pose(0.0, 0.0);
const LIT: Pose = pose(1.0, 1.0);

fn hot(c: &Palette) -> Color {
    c.accent.mix(if c.dark { Color::WHITE } else { c.accent }, 0.35)
}
fn chevron(p: &Painter, x: f32, y: f32, (w, h): (f32, f32), thick: f32, col: Color) {
    p.beam((x - w, y + h), (x, y - h), thick, col);
    p.beam((x, y - h), (x + w, y + h), thick, col);
    for (x, y) in [(x - w, y + h), (x, y - h), (x + w, y + h)] {
        p.circle(x, y, thick / 2.0, col);
    }
}
fn wedge(p: &Painter, x: f32, y: f32, col: Color) {
    for i in 0..10 {
        let w = 0.4 + 0.9 * i as f32;
        p.fill(rect(x - w / 2.0, y - 2.6 + i as f32 * 0.5, w, 0.55), 0.0, col);
    }
}
fn jaw(p: &Painter, c: &Palette, x: f32, y: f32, up: f32, a: f32) {
    let col = c.text.alpha(a);
    let row = |from: f32, to: f32| if up > 0.0 { (y - to, to - from) } else { (y + from, to - from) };
    let (top, high) = row(6.6, 8.2);
    p.fill(rect(x - 8.0, top, 16.0, high), 0.0, col);
    let (top, high) = row(0.7, 8.2);
    for left in [x - 8.0, x + 6.4] {
        p.fill(rect(left, top, 1.6, high), 0.0, col);
    }
}
fn bead(p: &Painter, x: f32, y: f32, c: &Palette, a: f32) {
    p.glow(x, y, 6.5, hot(c).alpha(0.9 * a));
    p.circle(x, y, 1.3, if c.dark { Color::WHITE } else { c.accent }.alpha(a));
}

fn parts(way: Way) -> Vec<Part> {
    match way {
        // The arrow turns over while a moon swings round it, the other way, with its light behind it.
        Way::Orbit => vec![
            Part { draw: |p, c, x, y, a| p.arc(x, y, 10.0, 1.0, 0.0, 1.0, c.text.alpha(0.3 * a)), y: STILL, turn: STILL, light: LIT },
            Part { draw: |p, c, x, y, a| p.arc(x, y, 10.0, 1.3, 0.0, 1.0, c.accent.alpha(0.9 * a)), y: STILL, turn: STILL, light: pose(0.0, 1.0) },
            Part {
                draw: |p, c, x, y, a| {
                    for i in 0..14 {
                        let at = 0.125 - 0.03 * i as f32;
                        p.arc(x, y, 10.0, 2.6 - 0.12 * i as f32, 1.0 + at - 0.032, 1.0 + at, hot(c).alpha(a * (1.0 - i as f32 / 14.0)));
                    }
                },
                y: STILL,
                turn: pose(0.0, 180.0),
                light: Pose { shut: 0.0, open: 0.0, between: 1.0 },
            },
            Part {
                draw: |p, c, x, y, a| {
                    let far = 10.0 * std::f32::consts::FRAC_1_SQRT_2;
                    p.glow(x + far, y - far, 7.0, c.accent.alpha(0.75 * a));
                    p.circle(x + far, y - far, 2.5, hot(c).alpha(a));
                },
                y: STILL,
                turn: pose(0.0, 180.0),
                light: LIT,
            },
            Part { draw: |p, c, x, y, a| chevron(p, x, y, (4.0, 2.1), 1.9, c.text.alpha(a)), y: STILL, turn: pose(0.0, -180.0), light: LIT },
        ],
        // Two jaws click apart and leave the lamps between them free.
        Way::Cockpit => vec![
            Part { draw: |p, c, x, y, a| jaw(p, c, x, y, 1.0, 0.85 * a), y: pose(0.0, -3.4), turn: STILL, light: LIT },
            Part { draw: |p, c, x, y, a| jaw(p, c, x, y, -1.0, 0.85 * a), y: pose(0.0, 3.4), turn: STILL, light: LIT },
            Part {
                draw: |p, c, x, y, a| {
                    for left in [x - 8.0, x + 6.4] {
                        p.glow(left + 0.8, y, 5.0, c.accent.alpha(0.5 * a));
                        p.fill(rect(left, y - 1.8, 1.6, 3.6), 0.0, c.accent.alpha(a));
                    }
                },
                y: STILL,
                turn: STILL,
                light: pose(0.0, 1.0),
            },
            Part { draw: |p, c, x, y, a| wedge(p, x, y, c.text.alpha(a)), y: STILL, turn: pose(0.0, 180.0), light: pose(1.0, 0.0) },
            Part { draw: |p, c, x, y, a| wedge(p, x, y, c.accent.alpha(a)), y: STILL, turn: pose(0.0, 180.0), light: pose(0.0, 1.0) },
        ],
        // The ring of a brush, and something falls from the twig to the ground while the arrow turns over.
        Way::Seasons => vec![
            Part { draw: |p, c, x, y, a| p.circle(x, y, 10.5, c.accent.alpha(0.16 * a)), y: STILL, turn: STILL, light: pose(0.35, 1.0) },
            Part { draw: |p, c, x, y, a| p.sweep((x, y), 10.4, 2.4, (0.12, 1.02), c.text.alpha(0.5 * a)), y: STILL, turn: pose(0.0, 180.0), light: LIT },
            Part {
                draw: |p, c, x, y, a| {
                    let far = 10.4 * std::f32::consts::FRAC_1_SQRT_2;
                    p.motif(season::mood(), (x + far, y - far), 8.5, 0.6, c.accent.alpha(a));
                },
                y: STILL,
                turn: pose(0.0, 180.0),
                light: LIT,
            },
            Part { draw: |p, c, x, y, a| chevron(p, x, y, (4.0, 2.1), 1.9, c.text.alpha(a)), y: STILL, turn: pose(0.0, -180.0), light: LIT },
        ],
        // The sun stands still, and the moon goes over it: the light is on the upper edge, all around, on the lower edge.
        Way::Eclipse => vec![
            Part { draw: |p, c, x, y, a| p.glow(x, y, 19.0, c.accent.alpha(a)), y: pose(-2.0, 2.0), turn: STILL, light: Pose { shut: 0.34, open: 0.6, between: 0.5 } },
            Part { draw: |p, c, x, y, a| p.circle(x, y, 8.6, hot(c).alpha(a)), y: STILL, turn: STILL, light: LIT },
            Part { draw: |p, _, x, y, a| p.circle(x, y, 8.5, Color::BLACK.alpha(a)), y: pose(2.5, -2.5), turn: STILL, light: LIT },
            Part { draw: |p, c, x, y, a| bead(p, x, y - 7.6, c, a), y: STILL, turn: STILL, light: Pose { shut: 0.8, open: 0.0, between: -0.3 } },
            Part { draw: |p, c, x, y, a| bead(p, x, y + 7.6, c, a), y: STILL, turn: STILL, light: Pose { shut: 0.0, open: 1.0, between: -0.3 } },
        ],
    }
}

/// How it rests while they are not open, for pictures in which nothing moves.
pub fn still(p: &Painter, c: &Palette, r: Rect) {
    for part in parts(Way::of(vitral_shapes::skin::kind())) {
        if part.light.shut > 0.0 {
            (part.draw)(p, c, r.cx(), r.cy() + part.y.shut, part.light.shut);
        }
    }
}

pub struct Latch {
    pub visual: ContainerVisual,
    props: CompositionPropertySet,
    t: Cell<Animated>,
    _parts: Vec<Layer>,
}
impl Latch {
    pub fn new(gfx: &Rc<Gfx>, pal: &Palette, k: f32, open: bool) -> Result<Latch> {
        let c = &gfx.compositor;
        let t = open as u8 as f32;
        let props = c.CreatePropertySet()?;
        props.InsertScalar(h!("t"), t)?;
        let visual = c.CreateContainerVisual()?;
        let mut layers = vec![];
        for part in parts(Way::of(vitral_shapes::skin::kind())) {
            let l = gfx.layer()?;
            l.paint(SIDE, SIDE, k, |p| (part.draw)(p, pal, SIDE / 2.0, SIDE / 2.0, 1.0))?;
            let mid = SIDE / 2.0 * k;
            l.visual.SetCenterPoint(Vector3 { X: mid, Y: mid, Z: 0.0 })?;
            l.visual.SetOffset(Vector3 { X: -mid, Y: -mid, Z: 0.0 })?;
            for (name, p, much, plus) in [(h!("Offset.Y"), part.y, k, -mid), (h!("RotationAngleInDegrees"), part.turn, 1.0, 0.0)] {
                if p != STILL {
                    let e = c.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("({}) * {much} + ({plus})", p.formula())))?;
                    e.SetReferenceParameter(h!("l"), &props)?;
                    l.visual.StartAnimation(name, &e)?;
                }
            }
            if part.light != LIT {
                let e = c.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Clamp({}, 0, 1)", part.light.formula())))?;
                e.SetReferenceParameter(h!("l"), &props)?;
                l.visual.StartAnimation(h!("Opacity"), &e)?;
            }
            visual.Children()?.InsertAtTop(&l.visual)?;
            layers.push(l);
        }
        Ok(Latch { visual, props, t: Cell::new(Animated::new(t)), _parts: layers })
    }
    /// Its middle.
    pub fn place(&self, (x, y): (f32, f32)) -> Result<()> {
        self.visual.SetSize(Vector2 { X: 0.0, Y: 0.0 })?;
        self.visual.SetOffset(Vector3 { X: x.round(), Y: y.round(), Z: 0.0 })
    }
    pub fn go(&self, open: bool, on: Option<Spring>) -> Result<()> {
        let (mut t, to) = (self.t.get(), open as u8 as f32);
        if t.target() == to {
            return Ok(());
        }
        drive(&self.props.Compositor()?, &self.props, h!("t"), &mut t, to, on, Instant::now())?;
        self.t.set(t);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_can_be_told_whether_it_is_open() {
        for way in Way::ALL {
            let all = parts(way);
            assert!(all.iter().any(|p| p.turn.at(0.0) != p.turn.at(1.0) || p.y.at(0.0) != p.y.at(1.0)), "{way:?}");
            for p in &all {
                assert_eq!((p.turn.at(0.0), p.y.at(1.0), p.light.at(0.0)), (p.turn.shut, p.y.open, p.light.shut));
                assert!((0.0..=1.0).contains(&p.light.at(0.0)) && (0.0..=1.0).contains(&p.light.at(1.0)));
                // It is painted upright, which is how it is while they are not open.
                assert_eq!(p.turn.shut, 0.0);
            }
        }
        // Half way the sun of Eclipse is covered altogether.
        let e = parts(Way::Eclipse);
        assert!(e[2].y.at(0.5).abs() < 1e-6 && e[0].light.at(0.5) > e[0].light.at(1.0));
    }
}
