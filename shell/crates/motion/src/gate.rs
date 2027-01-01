//! How something opens out of what was clicked and goes back into it, in the way of each look, and how the arrow of
//! the tray swings.
use crate::{Animated, Motion, Spring};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// It grows from a point and comes along a curve.
    Orbit,
    /// Four brackets fly to its corners, and it opens between them.
    Cockpit,
    /// A line of light grows long, and it unrolls from there.
    Eclipse,
    /// As Orbit, and softer: a sheet that is laid down, while petals or leaves fall over it.
    Seasons,
}
impl Way {
    pub const ALL: [Way; 4] = [Way::Orbit, Way::Cockpit, Way::Eclipse, Way::Seasons];
    /// `kind`: as in `vitral_shapes::skin`.
    pub fn of(kind: u8) -> Way {
        Way::ALL.get(kind as usize).copied().unwrap_or(Way::Orbit)
    }
}
/// A spring, and when it sets out.
pub type Leg = (Spring, Duration);

impl Motion {
    /// One for each number of a shape: the two of its place, width, height and corners.
    pub fn open(&self, way: Way) -> Option<[Leg; 5]> {
        let leg = |omega, ms| Some((self.spring(omega, 0.9)?, self.time(ms)));
        let (x, y, w, h) = match way {
            Way::Orbit => (leg(42.0, 0.0)?, leg(25.0, 0.0)?, leg(27.0, 0.0)?, leg(27.0, 0.0)?),
            Way::Cockpit => (leg(52.0, 0.0)?, leg(52.0, 0.0)?, leg(52.0, 0.0)?, leg(37.0, 45.0)?),
            Way::Eclipse => (leg(56.0, 0.0)?, leg(60.0, 0.0)?, leg(52.0, 0.0)?, leg(36.0, 42.0)?),
            Way::Seasons => (leg(40.0, 0.0)?, leg(30.0, 0.0)?, leg(36.0, 0.0)?, leg(26.0, 0.0)?),
        };
        Some([x, y, w, h, h])
    }
    pub fn shut(&self, way: Way) -> Option<[Leg; 5]> {
        let leg = |omega, ms| Some((self.spring(omega, 1.0)?, self.time(ms)));
        let (x, y, w, h) = match way {
            Way::Orbit => (leg(38.0, 0.0)?, leg(48.0, 0.0)?, leg(44.0, 0.0)?, leg(44.0, 0.0)?),
            Way::Cockpit => (leg(70.0, 45.0)?, leg(70.0, 45.0)?, leg(70.0, 45.0)?, leg(66.0, 0.0)?),
            Way::Eclipse => (leg(70.0, 40.0)?, leg(70.0, 40.0)?, leg(70.0, 40.0)?, leg(62.0, 0.0)?),
            Way::Seasons => (leg(44.0, 0.0)?, leg(46.0, 0.0)?, leg(44.0, 0.0)?, leg(48.0, 0.0)?),
        };
        Some([x, y, w, h, h])
    }
    /// After this it is gone.
    pub fn shut_time(&self) -> Duration {
        self.time(150.0)
    }
    /// How long the light goes with it that it opens with. It settles after the rest.
    pub fn glow(&self, way: Way) -> Duration {
        self.time(match way {
            Way::Orbit => 330.0,
            Way::Cockpit => 300.0,
            Way::Eclipse => 420.0,
            Way::Seasons => 900.0,
        })
    }
    /// Its content is there early, so that it can be read while the last of the glass still comes.
    pub fn told(&self, way: Way) -> (Duration, Duration) {
        let (ms, after) = match way {
            Way::Orbit => (110.0, 25.0),
            Way::Cockpit => (90.0, 60.0),
            Way::Eclipse => (110.0, 60.0),
            Way::Seasons => (120.0, 30.0),
        };
        (self.time(ms), self.time(after))
    }
    /// The brackets, before the glass and a little too far.
    pub fn brackets(&self) -> Option<Spring> {
        self.spring(48.0, 0.68)
    }
    /// The `n`th of `all` small things that come after another.
    pub fn file(&self, way: Way, n: usize, all: usize) -> Duration {
        let first = if way == Way::Orbit { 25.0 } else { 45.0 };
        self.time(first + 50.0 * n as f32 / all.max(8) as f32)
    }
    /// The arrow of the tray, from the one state to the other.
    pub fn latch(&self, way: Way) -> Option<Spring> {
        match way {
            Way::Orbit => self.spring(20.0, 0.82),
            Way::Cockpit => self.spring(34.0, 0.5),
            Way::Eclipse => self.spring(23.0, 1.0),
            Way::Seasons => self.spring(19.0, 0.8),
        }
    }
}

impl Animated {
    /// On its way already.
    pub fn moving(value: f32, velocity: f32) -> Self {
        Self { from: value, velocity, instant: false, ..Self::new(value) }
    }
    /// Head for `target` after a while; what is moving cannot wait. Returns the starting velocity and that while.
    pub fn go_after(&mut self, now: Instant, target: f32, (spring, after): Leg) -> (f32, Duration) {
        let v = self.go(now, target, Some(spring));
        let after = if v.abs() > 1.0 || self.instant { Duration::ZERO } else { after };
        self.start = now + after;
        (v, after)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Speed, Style};

    const START: [f32; 5] = [1500.0, 20.0, 24.0, 3.0, 3.0];
    const REST: [f32; 5] = [1300.0, 70.0, 384.0, 420.0, 28.0];
    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }
    /// Where each number is, `n` milliseconds after all set out from `from`.
    fn run(from: [f32; 5], to: [f32; 5], legs: [Leg; 5], n: u64) -> [f32; 5] {
        let t = Instant::now();
        std::array::from_fn(|i| {
            let mut a = Animated::new(from[i]);
            a.go_after(t, to[i], legs[i]);
            a.value(t + ms(n))
        })
    }

    #[test]
    fn open_in_a_fifth_of_a_second_and_shut_sooner() {
        for style in [Style::Springy, Style::Calm] {
            let m = Motion { style, ..Default::default() };
            for way in Way::ALL {
                let far = |v: [f32; 5], to: [f32; 5]| (0..5).map(|i| (v[i] - to[i]).abs() / (REST[i] - START[i]).abs()).fold(0.0, f32::max);
                let open = |n| far(run(START, REST, m.open(way).unwrap(), n), REST);
                assert!(open(240) < 0.03 && open(90) > 0.05, "{way:?} {style:?} {} {}", open(240), open(90));
                let end = m.shut_time().as_millis() as u64;
                assert!(end < 160);
                let left = far(run(REST, START, m.shut(way).unwrap(), end), START);
                assert!(left < 0.06, "{way:?} {left}");
            }
        }
    }
    /// The liquid glass is only painted where it ends, so nothing may go further than a pixel or two.
    #[test]
    fn the_glass_stays_within_its_place() {
        for way in Way::ALL {
            for n in 0..400 {
                let v = run(START, REST, Motion::default().open(way).unwrap(), n);
                assert!(v[2] < REST[2] + 1.0 && v[3] < REST[3] + 1.0, "{way:?} {v:?}");
            }
        }
    }
    #[test]
    fn a_second_click_turns_it_round_where_it_is() {
        for way in Way::ALL {
            let m = Motion::default();
            for at in [20, 70, 130] {
                let (t, mid) = (Instant::now(), ms(at));
                for i in 0..5 {
                    let mut a = Animated::new(START[i]);
                    a.go_after(t, REST[i], m.open(way).unwrap()[i]);
                    let was = a.at(t + mid);
                    let (_, after) = a.go_after(t + mid, START[i], m.shut(way).unwrap()[i]);
                    let is = a.at(t + mid);
                    assert!((was.0 - is.0).abs() < 1e-2 && (was.1 - is.1).abs() < 1.0, "{way:?} {i} {was:?} {is:?}");
                    assert!(after.is_zero() || was.1.abs() <= 1.0, "what moves does not stop to wait");
                }
            }
        }
    }
    #[test]
    fn it_waits_and_then_goes() {
        let (t, mut a) = (Instant::now(), Animated::new(0.0));
        a.go_after(t, 10.0, (Spring::new(40.0, 1.0), ms(50)));
        assert!(a.value(t + ms(49)) == 0.0 && !a.settled(t + ms(49)) && a.value(t + ms(70)) > 0.5);
        assert!((a.value(t + ms(600)) - 10.0).abs() < 1e-3);
        assert_eq!(Animated::moving(3.0, 50.0).at(Instant::now()).0.round(), 3.0);
    }
    #[test]
    fn the_settings_are_kept() {
        let still = Motion { reduced: true, ..Default::default() };
        assert!(Way::ALL.iter().all(|w| still.open(*w).is_none() && still.shut(*w).is_none() && still.latch(*w).is_none()));
        assert!(still.shut_time().is_zero() && still.file(Way::Orbit, 3, 8).is_zero());
        let calm = Motion { style: Style::Calm, ..Default::default() };
        assert!(Way::ALL.iter().all(|w| calm.latch(*w).unwrap().overshoot() == 0.0));
        assert!(calm.brackets().unwrap().overshoot() == 0.0 && Motion::default().latch(Way::Cockpit).unwrap().overshoot() > 0.1);
        let quick = Motion { speed: Speed::Snappy, ..Default::default() };
        assert!(quick.shut_time() < Motion::default().shut_time());
        assert_eq!([Way::of(0), Way::of(1), Way::of(2), Way::of(9)], [Way::Orbit, Way::Cockpit, Way::Eclipse, Way::Orbit]);
    }
}
