//! Corona wheel. The windows stand on the edge of a black sun that is larger than the screen. A step turns it by one.
use super::{along, spot, Sky, Spot, Way, FEW};
use crate::carousel::{mix, solid, Pose};
use crate::stained::ease;

pub const SUN: [f32; 3] = [0.0, 1.315, 1.15];
/// The name of the chosen one is on the dark of the sun.
pub const FOOT: f32 = 0.185;
/// How much of its way round the sun a window leans; the rest it stays upright, to be read.
const LEAN: f32 = 0.16;

const FRONT: Spot = spot(0.0, -0.080, 0.225, 2.35, 0.0, 1.0);
/// Two on the edge, and one in the corona over them.
const LARGE: [Spot; 4] = [FRONT, spot(0.600, 0.150, 0.107, 2.70, 0.0, 0.94), spot(0.748, 0.373, 0.055, 2.95, 0.0, 0.86), spot(0.655, -0.165, 0.092, 3.20, 0.0, 0.84)];
/// Two on the edge, and over them a second ring that goes up outside and comes back inside.
const MANY: [Spot; 7] = [
    FRONT,
    spot(0.590, 0.170, 0.085, 2.70, 0.0, 0.94),
    spot(0.748, 0.373, 0.055, 2.95, 0.0, 0.88),
    spot(0.738, -0.035, 0.066, 3.10, 0.0, 0.86),
    spot(0.745, -0.245, 0.060, 3.25, 0.0, 0.82),
    spot(0.540, -0.340, 0.052, 3.40, 0.0, 0.78),
    spot(0.525, -0.130, 0.054, 3.55, 0.0, 0.76),
];

pub(crate) fn pose(w: Way) -> Pose {
    let (side, far) = (w.s.signum(), w.s.abs());
    let lit = ease(1.0 - far.min(1.0));
    let all: &[Spot] = if w.n <= FEW { &LARGE } else { &MANY };
    let mut p = along(all, far);
    let round = |s: &Spot| (s.x.atan2(SUN[1] - s.y), s.x.hypot(SUN[1] - s.y));
    if far < 1.0 {
        // On its rim, and not straight across.
        let ((a, r), (b, q)) = (round(&all[0]), round(&all[1]));
        let (a, r) = (mix(a, b, far), mix(r, q, ease(far)));
        (p.x, p.y) = (r * a.sin(), SUN[1] - r * a.cos());
    }
    // It comes in turning.
    let (a, r) = round(&p);
    let a = side * a + (1.0 - w.open) * 0.42;
    (p.x, p.y) = (r * a.sin(), SUN[1] - r * a.cos());
    let mut out = p.pose(1.0, lit, w.seen * mix(w.open, solid(w.open), lit));
    out.lean = a * mix(LEAN, 0.0, ((far - 2.0).clamp(0.0, 1.0)) * (p.half < 0.2) as u8 as f32) * far.min(1.0) + (1.0 - w.open) * 0.3;
    out
}
pub(crate) fn sky(at: f32, open: f32) -> Sky {
    Sky { disc: SUN, more: [at, (1.0 - open) * 0.42, 0.0, 0.0] }
}
