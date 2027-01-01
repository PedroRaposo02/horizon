//! Alt+Tab in Seasons: pictures taped to the country of the season, the chosen one large in the middle and the others in
//! two rows beside it. Tab lays them one place on.
use super::{along, spot, Spot, Way, FEW};
use crate::carousel::{mix, solid, Pose};
use crate::stained::ease;
use std::f32::consts::PI;

const FRONT: Spot = spot(0.0, -0.045, 0.215, 2.35, 0.0, 1.0);
const LARGE: [Spot; 4] = [FRONT, spot(0.590, 0.075, 0.112, 2.70, 0.0, 0.99), spot(0.590, -0.205, 0.092, 2.90, 0.0, 0.97), spot(0.600, 0.326, 0.072, 3.10, 0.0, 0.95)];
/// Down beside it, and up again farther out.
const MANY: [Spot; 7] = [
    FRONT,
    spot(0.482, -0.040, 0.064, 2.70, 0.0, 0.99),
    spot(0.482, 0.190, 0.064, 2.80, 0.0, 0.98),
    spot(0.714, 0.190, 0.061, 2.90, 0.0, 0.97),
    spot(0.714, -0.040, 0.061, 3.00, 0.0, 0.96),
    spot(0.714, -0.270, 0.061, 3.10, 0.0, 0.95),
    spot(0.482, -0.270, 0.064, 3.20, 0.0, 0.94),
];

pub(crate) fn pose(w: Way) -> Pose {
    let (side, far) = (w.s.signum(), w.s.abs());
    let lit = ease(1.0 - far.min(1.0));
    let mut p = along(if w.n <= FEW { &LARGE } else { &MANY }, far);
    // They are laid down from above, a little askew.
    p.y -= (1.0 - w.open) * mix(0.16, 0.05, lit);
    let mut out = p.pose(side, lit, w.seen * mix(w.open, solid(w.open), lit));
    out.lean = side * ((far * PI).cos() * 0.032 + (1.0 - w.open) * 0.22) * (1.0 - lit);
    out
}

#[cfg(test)]
mod tests {
    use crate::carousel::{Carousel, Pace};
    use crate::config::Skin;
    use crate::{rect, Rect};
    #[test]
    fn everybody_has_room_for_a_frame_and_a_name() {
        for (n, wide) in (1..=16).flat_map(|n| [1.6, 1.78, 2.33].map(|w| (n, w))) {
            let mut c = Carousel::new(Skin::Seasons, Pace::Lively, wide);
            c.show(&(1..=n as isize).collect::<Vec<_>>(), n / 2);
            c.step(3.0, None);
            for long in [0.6, 1.6, 1.78, 2.6] {
                let named: Vec<Rect> = c.cards(|_| long).iter().map(|c| c.bounds().inset(-0.011, -0.011)).map(|b| rect(b.x, b.y, b.w, b.h + 0.030)).collect();
                assert_eq!(named.len(), n.min(12));
                for (i, a) in named.iter().enumerate() {
                    assert!(a.x > -wide / 2.0 && a.right() < wide / 2.0 && a.y > -0.5 && a.bottom() < 0.5, "{n} {wide}: {a:?}");
                    for b in &named[i + 1..] {
                        assert!(a.x >= b.right() || b.x >= a.right() || a.y >= b.bottom() || b.y >= a.bottom(), "{n} {wide} {long}: {a:?} and {b:?}");
                    }
                }
            }
        }
    }
}
