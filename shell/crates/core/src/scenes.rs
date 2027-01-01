//! The other scenes Alt+Tab has in Eclipse. Each says in a file of its own where the windows stand; how they get from one
//! place to the next is here and in `carousel`. Lengths are those of `carousel`: on the screen, in its heights.
use crate::carousel::{mix, Pose, FOCUS};
use crate::stained::ease;

pub mod seasons;
pub mod totality;
pub mod walls;
pub mod wheel;

/// What the shader of a scene is told: where its black disc is and how large, and four numbers of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sky {
    pub disc: [f32; 3],
    pub more: [f32; 4],
}

/// A place on the right; on the left it is the same turned round. `far`: how far away, `turn`: how much it looks to the middle.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spot {
    pub x: f32,
    pub y: f32,
    pub half: f32,
    pub far: f32,
    pub turn: f32,
    pub light: f32,
}
pub(crate) const fn spot(x: f32, y: f32, half: f32, far: f32, turn: f32, light: f32) -> Spot {
    Spot { x, y, half, far, turn, light }
}
impl Spot {
    fn mix(self, b: Spot, t: f32) -> Spot {
        let of = |f: fn(Spot) -> f32| mix(f(self), f(b), t);
        Spot { x: of(|s| s.x), y: of(|s| s.y), half: of(|s| s.half), far: of(|s| s.far), turn: of(|s| s.turn), light: of(|s| s.light) }
    }
    pub(crate) fn pose(self, side: f32, lit: f32, there: f32) -> Pose {
        let k = self.far / FOCUS;
        Pose { at: [side * self.x * k, self.y * k, self.far], half: self.half * k, turn: -side * self.turn, lean: 0.0, there, light: self.light, lit }
    }
}
/// `s` places from the first of them. It slows down at each.
pub(crate) fn along(all: &[Spot], s: f32) -> Spot {
    let s = s.min(all.len() as f32 - 1.0);
    let i = s as usize;
    all[i].mix(all[(i + 1).min(all.len() - 1)], ease(s.fract()))
}

/// One window on its way: `s` places to the right (or left) of the chosen one, of `n`, and how far the scene has opened.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Way {
    pub s: f32,
    pub n: usize,
    pub seen: f32,
    pub open: f32,
}
/// So many have room beside and below the chosen one in large.
pub(crate) const FEW: usize = 7;

#[cfg(test)]
mod tests {
    use crate::carousel::{Card, Carousel, Pace};
    use crate::config::{EclipseScene, Skin};
    use crate::{rect, Rect};
    const NEW: [EclipseScene; 3] = [EclipseScene::Totality, EclipseScene::Wheel, EclipseScene::Walls];

    fn keys(n: usize) -> Vec<isize> {
        (1..=n as isize).collect()
    }
    fn open(scene: EclipseScene, pace: Pace, n: usize, chosen: usize, wide: f32) -> Carousel {
        let mut c = Carousel::new(Skin::Eclipse, pace, wide).with(scene);
        c.show(&keys(n), chosen);
        c.step(3.0, None);
        c
    }
    fn apart(a: &Rect, b: &Rect) -> bool {
        a.x >= b.right() || b.x >= a.right() || a.y >= b.bottom() || b.y >= a.bottom()
    }
    /// The window with the name below it, on a screen of 1080 lines at 125 %.
    fn named(c: &Card) -> Rect {
        let b = c.bounds();
        rect(b.x, b.y, b.w, b.h + 0.034)
    }
    #[test]
    fn everybody_is_to_be_seen_and_has_room_for_a_name() {
        for scene in NEW {
            for wide in [1.6, 1.78, 2.33] {
                for n in 1..=16 {
                    for chosen in [0, 1 % n, n / 2, n - 1] {
                        let c = open(scene, Pace::Lively, n, chosen, wide);
                        assert!(c.rests(), "{scene:?} {n}");
                        for long in [1.6, 1.78] {
                            let cards = c.cards(|_| long);
                            assert_eq!(cards.len(), n.min(12), "{scene:?}");
                            for (i, a) in cards.iter().enumerate() {
                                let r = named(a);
                                assert!(r.x > -wide / 2.0 && r.right() < wide / 2.0 && r.y > -0.5 && r.bottom() < 0.5, "{scene:?} {n} {wide}: {r:?}");
                                assert!(a.there > 0.98 && a.bounds().h > 0.075, "{scene:?} {n}: {:?}", a.bounds());
                                for b in &cards[i + 1..] {
                                    assert!(apart(&r, &named(b)), "{scene:?} {n} {wide}: {:?} and {:?}", r, named(b));
                                }
                            }
                            let it = cards.iter().find(|k| k.key == c.chosen).unwrap();
                            assert!(it.lit > 0.99 && it.bounds().h > 0.36 && it.bounds().cx().abs() < 0.01);
                            assert_eq!(c.under(&cards, it.bounds().cx(), it.bounds().cy()), Some(it.key));
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn nobody_jumps_and_nobody_comes_at_us() {
        for scene in NEW {
            for n in [2, 3, 5, 6, 7, 8, 12, 16] {
                for every in [10, 40] {
                    for by in [1, n - 1] {
                        let mut c = open(scene, Pace::Lively, n, 1, 1.78);
                        let front = c.cards(|_| 1.6).iter().map(|c| c.at[2]).fold(9.0, f32::min);
                        let mut was = c.cards(|_| 1.6);
                        for t in 0..n * every {
                            if t % every == 0 {
                                c.show(&keys(n), (1 + (1 + t / every) * by) % n);
                            }
                            c.step(1.0 / 120.0, None);
                            let now = c.cards(|_| 1.6);
                            for a in &now {
                                assert!(a.at[2] > front - 0.02, "{scene:?} {n} {t}: {} comes at us", a.key);
                                // With Tab held one goes round the back within a few pictures.
                                let Some(b) = was.iter().find(|b| b.key == a.key) else {
                                    assert!(a.there < 0.6 || scene == EclipseScene::Totality && a.lit > 0.5, "{scene:?} {n}: from nowhere, {}", a.there);
                                    continue;
                                };
                                let ((x, y), (u, v)) = (a.on_screen(0.0, 0.0), b.on_screen(0.0, 0.0));
                                // Behind the moon a window may change its place.
                                let hidden = scene == EclipseScene::Totality && (a.lit > 0.5) != (b.lit > 0.5);
                                let far = (x - u).hypot(y - v) * a.there.min(b.there);
                                assert!(hidden || far < 0.2, "{scene:?} {n} {t}: {far}, {} from {u} {v} to {x} {y}", a.key);
                            }
                            was = now;
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn let_go_in_the_middle_the_chosen_one_is_in_front_at_once() {
        for scene in NEW {
            for after in 0..40 {
                let mut c = open(scene, Pace::Lively, 6, 1, 1.78);
                c.show(&keys(6), 2);
                c.step(after as f32 / 120.0 + 0.001, None);
                c.take(3);
                let last = c.cards(|_| 1.6);
                assert_eq!(last.last().unwrap().key, 3, "{scene:?} {after}");
                c.step(0.17, None);
                assert!(c.over(), "{scene:?}");
                let to = rect(-0.8, -0.45, 1.5, 0.9);
                let it = c.landed(*c.cards(|_| 1.6).last().unwrap(), to);
                assert!((it.bounds().x - to.x).abs() < 1e-3 && it.there > 0.9);
            }
        }
    }
    #[test]
    fn without_animations_it_is_a_picture() {
        for scene in NEW {
            let mut c = Carousel::new(Skin::Eclipse, Pace::Still, 1.78).with(scene);
            c.show(&keys(6), 1);
            for chosen in [1, 2, 5] {
                c.show(&keys(6), chosen);
                let (cards, sky) = (c.cards(|_| 1.6), c.sky(1.6));
                assert!(cards.iter().find(|k| k.key == c.chosen).unwrap().lit > 0.99);
                c.step(1.0, None);
                assert_eq!((cards, sky), (c.cards(|_| 1.6), c.sky(1.6)), "{scene:?}");
                assert!(!c.alive() && c.rests());
            }
        }
    }
    #[test]
    fn a_closed_window_fades_and_the_others_close_up() {
        for scene in NEW {
            let mut c = open(scene, Pace::Lively, 6, 2, 1.78);
            c.show(&[1, 2, 4, 5, 6], 2);
            c.step(2.0, None);
            assert!(c.rests() && c.cards(|_| 1.6).len() == 5, "{scene:?}");
            assert!(c.cards(|_| 1.6).iter().find(|k| k.key == 4).unwrap().lit > 0.99);
            c.show(&[], 0);
            c.step(2.0, None);
            assert!(c.cards(|_| 1.6).is_empty());
        }
    }
}
