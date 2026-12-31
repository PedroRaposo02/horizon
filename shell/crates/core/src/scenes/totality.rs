//! Totality. The chosen window is the sun, and to change it the moon goes over it: one is in front when it comes, and the
//! next when it has passed. The others stand along the horizon and move aside by one.
use super::{along, spot, Sky, Spot, Way, FEW};
use crate::carousel::Pose;
use crate::stained::ease;

pub const FOOT: f32 = 0.025;
/// Where the sun is; the moon is just large enough to hide a window there.
const SUN: (f32, f32) = (0.0, -0.200);
const MOON: f32 = 0.440;
const FRONT: Spot = spot(SUN.0, SUN.1, 0.225, 2.35, 0.0, 1.0);

/// Few, more, and so many that some stand at the other shore: how far apart, how low, how high half of one is.
const ROWS: [(f32, f32, f32); 3] = [(0.350, 0.310, 0.102), (0.285, 0.315, 0.084), (0.280, 0.345, 0.070)];
const SHORE: (f32, f32, f32) = (0.300, 0.150, 0.046);

/// A window that waits. `s`: see `Way`.
fn waits(w: Way) -> Pose {
    let (side, far) = (w.s.signum(), w.s.abs());
    let (gap, y, half) = ROWS[if w.n <= 5 { 0 } else { (w.n > FEW) as usize + 1 }];
    let near = |k: f32| spot(if k < 1.0 { k * 0.5 } else { k - 0.5 } * gap, y, half, 2.60, 0.0, 0.80);
    // The way back along the other shore, to the middle.
    let shore = |k: f32| spot(0.62 - (k - 4.0) * SHORE.0, SHORE.1, SHORE.2, 3.30, 0.0, 0.62);
    let mut p = if w.n <= FEW || far <= 3.0 {
        near(far)
    } else if far >= 4.0 {
        shore(far)
    } else {
        along(&[near(3.0), shore(4.0)], far - 3.0)
    };
    if w.n <= FEW {
        // One more to the right than to the left: the row stays in the middle all the same.
        let (r, l) = (w.n / 2, w.n.saturating_sub(1) / 2);
        p.x -= side * (r - l) as f32 * gap / 2.0;
    }
    p.y += (1.0 - w.open) * 0.05;
    let mut out = p.pose(1.0, 0.0, w.seen * w.open * ease((far - 0.35) / 0.55));
    out.at[0] *= side;
    out
}
pub(crate) fn pose(w: Way, front: bool) -> Pose {
    if front { FRONT.pose(1.0, 1.0, 1.0) } else { waits(w) }
}

/// The moon: 0 is right before the window, 1 to its right and -1 to its left, only touching it.
#[derive(Clone, Copy, Debug)]
pub struct Moon {
    pub x: f32,
    v: f32,
    side: f32,
    /// So long it still stays where it is, because Tab may come again.
    stay: f32,
    /// Whose picture is in front.
    pub shown: isize,
}
impl Moon {
    /// It begins in the dark.
    pub(crate) fn before(shown: isize) -> Moon {
        Moon { x: 0.0, v: 0.0, side: 1.0, stay: 0.03, shown }
    }
    /// Another one is chosen.
    pub(crate) fn turn(&mut self) {
        if self.x.abs() > 0.94 && self.stay <= 0.0 && self.x * self.side > 0.0 {
            self.side = -self.side;
        } else {
            // Whoever goes on quickly sees one eclipse, not many.
            self.stay = 0.13;
        }
    }
    pub(crate) fn at_once(&mut self, chosen: isize) {
        *self = Moon { x: self.side, v: 0.0, side: self.side, stay: 0.0, shown: chosen };
    }
    /// True when the next one is in front now.
    pub(crate) fn step(&mut self, d: f32, chosen: isize, calm: bool) -> bool {
        self.stay = (self.stay - d).max(0.0);
        let back = self.shown != chosen && self.x * self.side > 0.0;
        let to = if self.stay > 0.0 || back { 0.0 } else { self.side };
        let w = if calm { 13.0 } else { 21.0 };
        let was = self.x;
        self.v += ((to - self.x) * w * w - self.v * 2.0 * w) * d;
        self.x += self.v * d;
        let hides = self.x.abs() < 0.03 || was * self.x < 0.0;
        if hides && self.shown != chosen {
            self.shown = chosen;
            return true;
        }
        false
    }
    pub(crate) fn rests(&self) -> bool {
        self.stay <= 0.0 && (self.x - self.side).abs() < 0.002 && self.v.abs() < 0.02
    }
    /// `long`: how many times as wide as high the window in front is. `gone`: how much of the scene has already left.
    pub(crate) fn sky(&self, long: f32, going: bool) -> Sky {
        let half = (FRONT.half * long).min(FRONT.half * 1.6);
        let dark = 1.0 - ease(self.x.abs() / 0.55);
        Sky { disc: [self.x * (half + MOON - 0.010), SUN.1, MOON], more: [dark, half, FRONT.half.min(FRONT.half * 1.6 / long), going as u8 as f32] }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_step_is_short_and_the_window_is_soon_there_again() {
        let mut m = Moon::before(1);
        m.at_once(1);
        m.turn();
        let (mut t, mut hidden) = (0.0, 0.0);
        while !m.rests() || m.shown != 2 {
            m.step(0.006, 2, false);
            t += 0.006;
            hidden += if m.x.abs() < 0.3 { 0.006 } else { 0.0 };
            if (m.x + 0.97).abs() < 0.01 {
                assert!((0.2..0.36).contains(&t), "{t}");
            }
            assert!(t < 0.7);
        }
        assert!(hidden < 0.09, "{hidden}");
        assert!(m.x < -0.99);
    }
    #[test]
    fn while_tab_is_held_the_moon_stays() {
        let mut m = Moon::before(1);
        m.at_once(1);
        for k in 2..20 {
            m.turn();
            for _ in 0..16 {
                m.step(0.006, k, false);
            }
            assert!(k < 5 || m.x.abs() < 0.2 && m.shown == k, "{k}: {}", m.x);
        }
        for _ in 0..100 {
            m.step(0.006, 19, false);
        }
        assert!(m.rests() && m.shown == 19);
    }
    #[test]
    fn it_hides_a_window_of_any_shape() {
        for long in [0.45, 1.0, 1.6, 2.6f32] {
            let s = Moon::before(1).sky(long, false);
            assert!(s.more[1].hypot(s.more[2]) < MOON);
        }
    }
}
