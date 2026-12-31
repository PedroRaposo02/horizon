//! Fourth wall. The windows are walls of a hypercube, and in it stands a sun that stays covered. A step turns the cube: the
//! one in front swings aside and becomes a wall, and the furthest goes behind the sun.
use super::{along, spot, Sky, Spot, Way, FEW};
use crate::carousel::{mix, solid, Pose};
use crate::stained::ease;

pub const SUN: [f32; 3] = [0.0, -0.135, 0.335];
/// The lower edge of the chosen one.
pub const FOOT: f32 = 0.340;

const FRONT: Spot = spot(0.0, 0.125, 0.215, 2.35, 0.0, 1.0);
/// Along the wall and up, then in to the sun.
const LARGE: [Spot; 4] = [FRONT, spot(0.624, 0.165, 0.118, 2.70, 0.66, 0.95), spot(0.650, -0.170, 0.098, 3.00, 0.70, 0.88), spot(0.520, -0.400, 0.056, 3.60, 0.52, 0.80)];
/// Up the outer row and down the inner one.
const MANY: [Spot; 7] = [
    FRONT,
    spot(0.684, 0.290, 0.085, 2.70, 0.66, 0.95),
    spot(0.692, 0.035, 0.081, 2.85, 0.68, 0.90),
    spot(0.694, -0.215, 0.080, 3.00, 0.68, 0.86),
    spot(0.460, -0.395, 0.056, 3.40, 0.50, 0.80),
    spot(0.464, -0.200, 0.052, 3.55, 0.50, 0.76),
    spot(0.460, -0.015, 0.050, 3.70, 0.50, 0.72),
];

pub(crate) fn pose(w: Way) -> Pose {
    let (side, far) = (w.s.signum(), w.s.abs());
    let lit = ease(1.0 - far.min(1.0));
    let mut p = along(if w.n <= FEW { &LARGE } else { &MANY }, far);
    // Aside at one speed, so that the two never meet.
    if far < 1.0 {
        p.x = far * if w.n <= FEW { LARGE[1].x } else { MANY[1].x };
    }
    p.x *= mix(0.62, 1.0, w.open);
    p.half *= mix(0.94, 1.0, w.open);
    p.pose(side, lit, w.seen * mix(w.open, solid(w.open), lit))
}
/// `at`: how many steps it has turned.
pub(crate) fn sky(at: f32, open: f32) -> Sky {
    Sky { disc: SUN, more: [at, (1.0 - open) * 0.9, 0.0, 0.0] }
}
