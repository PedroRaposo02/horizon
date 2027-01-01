//! Alt+Tab as a scene of the look: where every window stands in it, and how it moves there.
//! Orbit: on a ring round a black hole. Cockpit: targets that the ship turns to. Eclipse: shelves round a black sun.
//! Lengths on the screen are in its heights, from its middle. The camera is at 0 and looks along z; y goes down.
use crate::config::{EclipseScene, Skin};
use crate::scenes::{seasons, totality, walls, wheel, Sky, Way};
use crate::stained::ease;
use crate::{rect, Rect};
use std::f32::consts::{PI, TAU};

/// So many can be seen at once; the shader has room for as many.
pub const MOST: usize = 14;
/// How far away a screen would be that is one high.
pub const FOCUS: f32 = 1.3;
/// Windows of all shapes stand in frames of this one.
const LONG: f32 = 1.6;

pub type V3 = [f32; 3];

/// The black hole of Orbit: its place, and how far the camera looks down on the ring.
pub const HOLE: V3 = [0.0, -0.62, 4.6];
pub const PITCH: f32 = 0.40;
/// How far the ring is from it, and how wide the disk.
pub const RING: f32 = 2.3;
/// Between two posts of the shelves of Eclipse, from the front to the back.
pub const STEP: f32 = 0.56;
/// From the middle of the aisle to its walls.
pub const WALL: f32 = 1.46;
/// Where the first, the second and so on beside the chosen one of Eclipse stand, on the screen: how far from the middle to
/// the side, and up or down; how high half of it is, how far away, how light. The first is beside the chosen one, the next
/// two in the corners, the others deeper in, round the sun. Nobody hides anybody.
const SHELF: [(f32, f32, f32, f32, f32); 6] = [
    (0.583, 0.0, 0.141, 2.6, 0.97),
    (0.603, 0.331, 0.108, 3.1, 0.88),
    (0.596, 0.335, 0.104, 3.3, 0.84),
    (0.350, 0.411, 0.049, 4.8, 0.66),
    (0.346, 0.413, 0.045, 5.1, 0.60),
    (0.204, 0.441, 0.026, 7.0, 0.46),
];

/// How much it moves: what the user chose, or Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Pace {
    #[default]
    Lively,
    Calm,
    /// Everything is where it belongs at once.
    Still,
}

/// A window where it stands: its middle, and the way from there to its right and lower edge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Card {
    pub key: isize,
    pub at: V3,
    pub right: V3,
    pub down: V3,
    /// How much of it there is, how brightly it is lit, how much it is the chosen one, and pointed at.
    pub there: f32,
    pub light: f32,
    pub lit: f32,
    pub near: f32,
}
impl Card {
    pub fn on_screen(&self, a: f32, b: f32) -> (f32, f32) {
        let p: Vec<f32> = (0..3).map(|i| self.at[i] + a * self.right[i] + b * self.down[i]).collect();
        let k = FOCUS / p[2].max(0.05);
        (p[0] * k, p[1] * k)
    }
    /// What it covers on the screen.
    pub fn bounds(&self) -> Rect {
        let c = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| self.on_screen(a, b));
        let of = |f: fn(f32, f32) -> f32, s: f32, y: bool| c.iter().map(|p| if y { p.1 } else { p.0 }).fold(s, f);
        let (l, t) = (of(f32::min, 99.0, false), of(f32::min, 99.0, true));
        rect(l, t, of(f32::max, -99.0, false) - l, of(f32::max, -99.0, true) - t)
    }
    pub fn holds(&self, x: f32, y: f32) -> bool {
        let c = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| self.on_screen(a, b));
        let side = |i: usize| {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0)
        };
        let s = [side(0), side(1), side(2), side(3)];
        s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
    }
}

pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// The one in front hides what is behind it nearly from the first moment.
pub(crate) fn solid(open: f32) -> f32 {
    (open * 4.0).min(1.0)
}
/// So many stay to the right and to the left of the chosen one when nothing moves.
fn sides(n: usize, most: usize) -> (usize, usize) {
    ((n / 2).min(most), (n.saturating_sub(1) / 2).min(most))
}

/// Where on the ring of Orbit somebody is who is `d` (0 to `n`) places after the chosen one: 0 in front, π behind the
/// hole. The way from the last on the right to the last on the left goes behind it, however few there are.
pub fn angle(d: f32, n: usize) -> (f32, f32) {
    const SPREAD: f32 = 2.75;
    let (r, l) = sides(n, 5);
    let (n, r, l) = (n as f32, r as f32, l as f32);
    let at = |k: f32| PI * (1.0 - (-k / SPREAD).exp());
    let slope = |k: f32| PI / SPREAD * (-k / SPREAD).exp();
    if d <= r {
        return (at(d), 1.0);
    }
    if d >= n - l {
        return (TAU - at(n - d), 1.0);
    }
    let long = n - l - r;
    let (t, a, b) = ((d - r) / long, at(r), TAU - at(l));
    let (t2, t3) = (t * t, t * t * t);
    let way = a * (2.0 * t3 - 3.0 * t2 + 1.0) + slope(r) * long * (t3 - 2.0 * t2 + t) + b * (3.0 * t2 - 2.0 * t3) + slope(l) * long * (t3 - t2);
    // Those there is no room for wait out of sight.
    let seen = if long > 1.01 { (1.0 - (d - r)).max(1.0 - (n - l - d)).clamp(0.0, 1.0) } else { 1.0 };
    (way, seen)
}
/// Which target of Cockpit that is, counted from the middle, and how much of it there is.
pub fn bearing(d: f32, n: usize) -> (f32, f32) {
    let (r, l) = sides(n, 3);
    let (n, r, l) = (n as f32, r as f32, l as f32);
    if d <= r {
        return (d, 1.0);
    }
    if d >= n - l {
        return (d - n, 1.0);
    }
    let (a, b) = (d - r, n - l - d);
    let seen = |a: f32| ((0.42 - a) * 5.0).clamp(0.0, 1.0);
    if a < b { (r + a, seen(a)) } else { (-l - b, seen(b)) }
}
/// The same in Eclipse, as if all stood in one line: to the right those that Tab brings, to the left those that were.
fn beside(d: f32, n: usize) -> (f32, f32) {
    if n == 2 {
        // Each has its own side, or one would have to go all the way round.
        return (d.min(2.0 - d), 1.0);
    }
    let r = (n / 2).min(6) as f32;
    let l = (n.saturating_sub(1) / 2).min(5) as f32;
    let n = n as f32;
    if d <= r {
        return (d, 1.0);
    }
    if d >= n - l {
        return (d - n, 1.0);
    }
    let (a, b) = (d - r, n - l - d);
    let seen = |a: f32| ((0.42 - a) * 5.0).clamp(0.0, 1.0);
    if a < b { (r + a, seen(a)) } else { (-l - b, seen(b)) }
}
/// Somewhere on the way from the middle to the right, through all the places there.
fn track(s: f32) -> (f32, f32) {
    const AT: [(f32, f32); 6] = [(-0.64, 0.25), (0.0, 0.0), (0.64, -0.25), (0.66, 0.17), (0.98, -0.05), (1.3, -0.2)];
    let (k, side) = (s.abs().min(3.999), s.signum());
    let (i, t) = (k as usize + 1, k.fract());
    let p = |i: usize| AT[i.min(AT.len() - 1)];
    let curve = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
    let (a, b, c, d) = (p(i - 1), p(i), p(i + 1), p(i + 2));
    (side * curve(a.0, b.0, c.0, d.0), side * curve(a.1, b.1, c.1, d.1))
}

/// A frame that a window of any shape can stand in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    pub at: V3,
    pub half: f32,
    pub turn: f32,
    /// As the hand of a clock.
    pub lean: f32,
    pub there: f32,
    pub light: f32,
    pub lit: f32,
}
impl Pose {
    fn mix(self, to: Pose, t: f32) -> Pose {
        let at = [0, 1, 2].map(|i| mix(self.at[i], to.at[i], t));
        Pose { at, half: mix(self.half, to.half, t), turn: mix(self.turn, to.turn, t), lean: mix(self.lean, to.lean, t), there: mix(self.there, to.there, t), light: mix(self.light, to.light, t), lit: mix(self.lit, to.lit, t) }
    }
    /// `long`: how many times as wide as high the window is.
    fn card(self, long: f32) -> Card {
        let long = long.max(0.1);
        // As high as the frame, or as wide.
        let h = self.half.min(self.half * LONG / long);
        let w = h * long;
        let (s, c) = self.turn.sin_cos();
        let (ls, lc) = self.lean.sin_cos();
        Card { key: 0, at: self.at, right: [w * c * lc, w * ls, w * s], down: [-h * ls, h * lc, 0.0], there: self.there, light: self.light, lit: self.lit, near: 0.0 }
    }
}

/// What there is of one window in the scene.
#[derive(Clone, Debug)]
struct Item {
    key: isize,
    /// Which one it is, counted from the first.
    place: f32,
    /// Where it stood when the others changed, and how much of the way from there it has gone.
    from: Option<Pose>,
    way: f32,
    there: f32,
    near: f32,
    leaving: bool,
}

pub struct Carousel {
    pub skin: Skin,
    /// Which one, in Eclipse.
    pub scene: EclipseScene,
    moon: totality::Moon,
    pub pace: Pace,
    wide: f32,
    items: Vec<Item>,
    pub chosen: isize,
    /// The place in the middle, how fast that changes, and where it is going.
    pub at: f32,
    pub speed: f32,
    to: f32,
    pub age: f32,
    going: bool,
    grown: f32,
    /// Time that passes only while something moves; in Eclipse always.
    pub flow: f32,
}

/// Seconds until everything is there, and until the chosen one has taken the screen.
const COME: f32 = 0.30;
const GROW: f32 = 0.16;
/// And until the others have closed up when one is gone.
const CLOSE: f32 = 0.24;

impl Carousel {
    pub fn new(skin: Skin, pace: Pace, wide: f32) -> Carousel {
        Carousel { skin, scene: EclipseScene::Aisle, moon: totality::Moon::before(0), pace, wide, items: vec![], chosen: 0, at: 0.0, speed: 0.0, to: 0.0, age: 0.0, going: false, grown: 0.0, flow: 0.0 }
    }
    pub fn with(self, scene: EclipseScene) -> Carousel {
        Carousel { scene, ..self }
    }
    fn total(&self) -> bool {
        self.skin == Skin::Eclipse && self.scene == EclipseScene::Totality
    }
    /// The number of what is drawn: the look, and after the last one the other scenes of Eclipse.
    pub fn kind(skin: Skin, scene: EclipseScene) -> usize {
        match skin {
            Skin::Seasons => 6,
            Skin::Eclipse => skin as usize + scene as usize,
            _ => skin as usize,
        }
    }
    /// How low the window in front reaches, in Eclipse.
    pub fn foot(&self) -> f32 {
        let low = match self.scene {
            EclipseScene::Aisle => return 0.217,
            EclipseScene::Totality => totality::FOOT,
            EclipseScene::Wheel => wheel::FOOT,
            EclipseScene::Walls => walls::FOOT,
        };
        low * self.small()
    }
    /// What there is besides the windows. `long`: how many times as wide as high the one in front is.
    pub fn sky(&self, long: f32) -> Sky {
        let mut s = match self.scene {
            EclipseScene::Aisle => Sky::default(),
            EclipseScene::Totality => self.moon.sky(long, self.going),
            EclipseScene::Wheel => wheel::sky(self.at, self.open()),
            EclipseScene::Walls => walls::sky(self.at, self.open()),
        };
        s.disc = s.disc.map(|v| v * self.small());
        s
    }
    /// Whose picture is in front.
    pub fn shown(&self) -> isize {
        if self.total() { self.moon.shown } else { self.chosen }
    }
    /// On a narrow screen everything is smaller.
    pub fn small(&self) -> f32 {
        (self.wide / 1.7).min(1.0)
    }
    fn live(&self) -> usize {
        self.items.iter().filter(|i| !i.leaving).count()
    }
    /// How far after the chosen one, 0 to `n`.
    fn after(&self, i: usize) -> f32 {
        let n = self.live().max(1) as f32;
        (self.items[i].place - self.at).rem_euclid(n)
    }
    /// These windows, the one in front first. What is no longer among them fades.
    pub fn show(&mut self, keys: &[isize], chosen: usize) {
        if self.going {
            return;
        }
        let n = keys.len();
        let now: Vec<isize> = self.items.iter().filter(|i| !i.leaving).map(|i| i.key).collect();
        let Some(key) = keys.get(chosen) else {
            self.items.iter_mut().for_each(|i| i.leaving = true);
            return;
        };
        let other = self.chosen != *key;
        self.chosen = *key;
        if self.items.is_empty() {
            self.moon = totality::Moon::before(*key);
        } else if other {
            self.moon.turn();
        }
        if self.pace == Pace::Still {
            self.moon.at_once(*key);
        }
        if now == keys {
            // The short way round, and of two that are equally long the one Tab goes.
            let mut by = (chosen as f32 - self.to).rem_euclid(n as f32);
            if by > n as f32 / 2.0 {
                by -= n as f32;
            }
            self.to += by;
            if self.pace == Pace::Still {
                (self.at, self.speed) = (self.to, 0.0);
            }
            return;
        }
        let first = self.items.is_empty();
        let still = self.pace == Pace::Still;
        let was: Vec<(Pose, Item)> = (0..self.items.len()).map(|i| (self.pose(i), self.items[i].clone())).collect();
        let gone: Vec<Item> = was.iter().filter(|w| !still && !keys.contains(&w.1.key)).map(|(at, i)| Item { from: Some(*at), way: 0.0, leaving: true, ..i.clone() }).collect();
        self.items = keys
            .iter()
            .enumerate()
            .map(|(i, key)| match was.iter().find(|w| w.1.key == *key) {
                Some((at, item)) if !still => Item { place: i as f32, from: Some(*at), way: 0.0, leaving: false, ..item.clone() },
                _ => Item { key: *key, place: i as f32, from: None, way: 1.0, there: if first || still { 1.0 } else { 0.0 }, near: 0.0, leaving: false },
            })
            .chain(gone)
            .collect();
        (self.at, self.to, self.speed) = (chosen as f32, chosen as f32, 0.0);
        if first && n > 1 && chosen == 1 && self.pace != Pace::Still {
            // It comes in turning: the one that was in front goes, the next one takes its place.
            self.at = 0.35;
        }
    }
    /// This one it is: it grows until it is all there is.
    pub fn take(&mut self, key: isize) {
        if self.items.iter().any(|i| i.key == key) {
            self.chosen = key;
        }
        self.going = true;
        self.moon.shown = self.chosen;
        if self.pace == Pace::Still {
            self.grown = 1.0;
        }
    }
    pub fn going(&self) -> bool {
        self.going
    }
    pub fn over(&self) -> bool {
        self.grown >= 1.0
    }
    pub fn grown(&self) -> f32 {
        ease(self.grown)
    }
    /// At the end everything but the window goes.
    pub fn there(&self) -> f32 {
        ((1.0 - self.grown) / 0.4).min(1.0)
    }
    /// How far it has opened.
    pub fn open(&self) -> f32 {
        if self.pace == Pace::Still {
            return 1.0;
        }
        1.0 - (1.0 - (self.age / COME).min(1.0)).powi(3)
    }
    /// Nothing moves any more.
    pub fn rests(&self) -> bool {
        (!self.total() || self.moon.rests()) && !self.going && self.age > COME + 0.1 && self.speed.abs() < 0.004 && (self.at - self.to).abs() < 0.0008 && self.items.iter().all(|i| i.way >= 1.0 && i.there > 0.995 && !i.leaving && (i.near < 0.004 || i.near > 0.996))
    }
    /// The light of Eclipse runs as long as it is open.
    pub fn alive(&self) -> bool {
        matches!(self.skin, Skin::Eclipse | Skin::Seasons) && self.pace == Pace::Lively
    }
    pub fn step(&mut self, time: f32, near: Option<isize>) {
        // Large steps would throw the spring off.
        let n = (time / 0.006).ceil().max(1.0);
        for _ in 0..n as usize {
            self.tick(time / n, near);
        }
    }
    fn tick(&mut self, d: f32, near: Option<isize>) {
        self.age += d;
        if self.going {
            self.grown = (self.grown + d / GROW).min(1.0);
        }
        // How stiff, and how much it swings past.
        let (w, z) = if self.pace == Pace::Calm { (13.0, 1.0) } else { (14.5, 0.74) };
        // Whoever holds Tab is not left behind.
        let w = if matches!(self.skin, Skin::Eclipse | Skin::Seasons) { w * (1.0 + 2.0 * ((self.to - self.at).abs() - 1.0).max(0.0)) } else { w };
        self.speed += ((self.to - self.at) * w * w - self.speed * 2.0 * z * w) * d;
        self.at += self.speed * d;
        let come = 1.0 - (self.age / 0.9).min(1.0);
        if self.alive() {
            self.flow += d * 0.4;
        }
        self.flow += d * (self.speed.abs().min(9.0) * 0.22 + come * come * 0.9);
        let was = self.moon.shown;
        let next = !self.going && self.moon.step(d, self.chosen, self.pace == Pace::Calm);
        let (total, shown) = (self.total(), self.moon.shown);
        let soft = |v: &mut f32, to: f32, k: f32| *v += (to - *v) * (1.0 - (-k * d).exp());
        for i in 0..self.items.len() {
            let item = &mut self.items[i];
            item.way = (item.way + d / CLOSE).min(1.0);
            // Who is chosen leaves the row at once; it is in front as soon as the moon hides that.
            let off = total && item.key == self.chosen && item.key != shown;
            if total && next && !item.leaving {
                if item.key == shown {
                    (item.there, item.way) = (1.0, 1.0);
                } else if item.key == was {
                    item.there = 0.0;
                }
            }
            soft(&mut item.there, if item.leaving || off { 0.0 } else { 1.0 }, if off { 45.0 } else { 18.0 });
            soft(&mut item.near, (near == Some(item.key)) as u8 as f32, 20.0);
        }
        self.items.retain(|i| !i.leaving || i.there > 0.02);
    }

    /// Everything there is to see, the furthest first. `long`: how many times as wide as high a window is.
    pub fn cards(&self, long: impl Fn(isize) -> f32) -> Vec<Card> {
        // On a narrow screen everything is smaller, and further away.
        let k = self.small();
        let one = |i: usize| {
            let item = &self.items[i];
            let mut c = self.pose(i).card(long(item.key));
            (c.key, c.near) = (item.key, item.near);
            c.there *= item.there;
            c.at[2] /= k;
            c
        };
        let mut v: Vec<Card> = (0..self.items.len()).map(one).filter(|c| c.there > 0.004).collect();
        v.sort_by(|a, b| b.at[2].total_cmp(&a.at[2]));
        if self.going && self.skin == Skin::Eclipse {
            // Let go in the middle of a turn: nobody stays in front of it.
            v.sort_by_key(|c| c.key == self.chosen);
        } else if self.total() {
            // The moon goes between it and the others.
            v.sort_by_key(|c| c.key != self.moon.shown);
        }
        while v.len() > MOST {
            v.remove(0);
        }
        v
    }
    fn pose(&self, i: usize) -> Pose {
        let item = &self.items[i];
        if let (Some(at), true) = (item.from, item.leaving) {
            return at;
        }
        let (d, n) = (self.after(i), self.live().max(1));
        let to = match self.skin {
            Skin::Orbit => self.orbit(d, n),
            Skin::Cockpit => self.cockpit(d, n),
            Skin::Eclipse if self.scene == EclipseScene::Aisle => self.eclipse(d, n, item.place),
            Skin::Eclipse | Skin::Seasons => self.other(d, n, item),
        };
        item.from.filter(|_| item.way < 1.0).map_or(to, |from| from.mix(to, ease(item.way)))
    }
    fn orbit(&self, d: f32, n: usize) -> Pose {
        let o = self.open();
        let (a, seen) = angle(d, n);
        let near = d.min(n as f32 - d);
        let lit = ease(1.0 - near);
        let a = a - (1.0 - o) * 1.5;
        let r = RING * mix(0.3, 1.0, o);
        let (s, c) = a.sin_cos();
        let (ps, pc) = PITCH.sin_cos();
        // The ring lies flat in the world; the camera looks down on it.
        let at = [HOLE[0] + r * s, HOLE[1] + r * c * ps, HOLE[2] - r * c * pc];
        let light = mix(0.34, 0.86, (0.5 + 0.5 * c).powf(0.8)).max(lit);
        Pose { at, half: mix(0.27, 0.41, lit) * mix(0.4, 1.0, o), turn: 0.62 * s, lean: 0.0, there: seen * mix(o, solid(o), lit), light, lit }
    }
    fn cockpit(&self, d: f32, n: usize) -> Pose {
        let o = self.open();
        let (s, seen) = bearing(d, n);
        let lit = ease(1.0 - s.abs());
        let (x, y) = track(s);
        // On the inside of a ball round the ship.
        let far = mix(3.5, 2.38, lit) * mix(1.9, 1.0, o);
        let (x, y) = (x * mix(0.6, 1.0, o), y * mix(0.6, 1.0, o));
        let at = [x * far / FOCUS, (y - 0.03 * lit) * far / FOCUS, far];
        let light = mix(0.78, 1.0, lit) * mix(1.0, 0.7, (s.abs() - 2.0).clamp(0.0, 1.0));
        Pose { at, half: mix(0.29, 0.40, lit), turn: -0.62 * x, lean: 0.0, there: seen * mix(o, solid(o), lit), light, lit }
    }
    fn eclipse(&self, d: f32, n: usize, place: f32) -> Pose {
        const FRONT: (f32, f32, f32) = (0.004, 0.213, 2.35);
        let o = self.open();
        let (s, seen) = beside(d, n);
        let s = if n == 2 && place > 0.5 { -s } else { s };
        // Every other one goes up, and stays with it as long as it is on its way.
        let high = if ((self.at + s).round() as i64).rem_euclid(2) == 1 { -1.0 } else { 1.0 };
        let (side, far) = (s.signum(), s.abs());
        // To the middle everybody comes from the side, and leaves to the side, at one speed: they never meet.
        let lit = ease(1.0 - far.min(1.0));
        let k = (far.max(1.0) - 1.0).min(SHELF.len() as f32 - 1.0);
        let (a, b, t) = (SHELF[k as usize], SHELF[(k as usize + 1).min(SHELF.len() - 1)], ease(k.fract()));
        let of = |f: fn((f32, f32, f32, f32, f32)) -> f32, front: f32| mix(mix(f(a), f(b), t), front, lit);
        let x = side * mix(a.0, b.0, t) * far.min(1.0);
        let z = of(|s| s.3, FRONT.2);
        let at = [x * z / FOCUS, (high * of(|s| s.1, 0.0) + FRONT.0) * z / FOCUS, z + (1.0 - o) * mix(2.5, 9.0, lit)];
        Pose { at, half: of(|s| s.2, FRONT.1) * z / FOCUS, turn: -side * 0.80 * (1.0 - lit), lean: 0.0, there: seen * mix(o, solid(o), lit), light: of(|s| s.4, 1.0), lit }
    }
    fn other(&self, d: f32, n: usize, item: &Item) -> Pose {
        let (s, seen) = beside(d, n);
        let s = if n == 2 && item.place > 0.5 { -s } else { s };
        let w = Way { s, n, seen, open: self.open() };
        match self.scene {
            _ if self.skin == Skin::Seasons => seasons::pose(w),
            EclipseScene::Wheel => wheel::pose(w),
            EclipseScene::Walls => walls::pose(w),
            _ => totality::pose(w, item.key == self.moon.shown),
        }
    }
    /// Whether the moon of Totality is out of the way of the window in front.
    pub fn clear(&self) -> bool {
        !self.total() || self.moon.x.abs() > 0.9
    }
    /// What the pointer is on. `cards`: as they were drawn.
    pub fn under(&self, cards: &[Card], x: f32, y: f32) -> Option<isize> {
        cards.iter().rev().filter(|c| c.there > 0.3 && c.holds(x, y)).map(|c| c.key).find(|k| self.items.iter().any(|i| i.key == *k && !i.leaving))
    }
    /// The chosen one, on its way to where the window itself is.
    pub fn landed(&self, c: Card, to: Rect) -> Card {
        let t = self.grown();
        let k = c.at[2] / FOCUS;
        let of = |a: V3, b: V3| [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
        Card { at: of(c.at, [to.cx() * k, to.cy() * k, c.at[2]]), right: of(c.right, [to.w / 2.0 * k, 0.0, 0.0]), down: of(c.down, [0.0, to.h / 2.0 * k, 0.0]), ..c }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const SCREENS: [f32; 4] = [16.0 / 9.0, 21.0 / 9.0, 1.6, 9.0 / 16.0];

    fn open(skin: Skin, n: usize, chosen: usize, wide: f32) -> Carousel {
        let mut c = Carousel::new(skin, Pace::Lively, wide);
        c.show(&(1..=n as isize).collect::<Vec<_>>(), chosen);
        c.step(3.0, None);
        c
    }
    #[test]
    fn the_chosen_one_is_large_in_the_middle_and_on_the_screen() {
        for skin in Skin::ALL {
            for wide in SCREENS {
                for n in [1, 2, 3, 4, 7, 12, 16, 40] {
                    let c = open(*skin, n, 1 % n, wide);
                    assert!(c.rests(), "{skin:?} {n}");
                    let cards = c.cards(|_| 1.78);
                    let it = cards.iter().find(|k| k.key == c.chosen).unwrap();
                    let b = it.bounds();
                    assert!(b.cx().abs() < 0.01 && b.x > -wide / 2.0 && b.right() < wide / 2.0 && b.y > -0.5 && b.bottom() < 0.44, "{skin:?} {n} {wide}: {b:?}");
                    assert!(it.lit > 0.99 && it.there > 0.99 && cards.last().unwrap().key == it.key);
                    assert!(cards.iter().all(|k| k.key == it.key || k.on_screen(0.0, 1.0).1 - k.on_screen(0.0, -1.0).1 < b.h * 0.95), "{skin:?} {n}: nobody else is as large");
                    assert!(cards.len() <= MOST);
                    assert_eq!(c.under(&cards, b.cx(), b.cy()), Some(it.key));
                }
            }
        }
    }
    #[test]
    fn a_ring_goes_round_behind_the_hole_whoever_is_on_it() {
        for n in 2..30 {
            let mut was = angle(0.0, n).0;
            for i in 1..=1000 {
                let (a, seen) = angle((i as f32 / 1000.0 * n as f32).min(n as f32 - 1e-4), n);
                assert!(a > was - 1e-3 && (0.0..=1.0).contains(&seen), "{n} {i}: {was} {a}");
                assert!(a - was < 0.05, "{n} {i}: a jump from {was} to {a}");
                was = a;
            }
            assert!((was - TAU).abs() < 0.01);
        }
    }
    #[test]
    fn nobody_jumps_while_it_turns() {
        for skin in Skin::ALL {
            for n in [2, 3, 5, 6, 11, 12, 20] {
                let mut c = open(*skin, n, 1, 1.78);
                let keys: Vec<isize> = (1..=n as isize).collect();
                let mut was = c.cards(|_| 1.6);
                for t in 0..(n * 40) {
                    if t % 40 == 0 {
                        c.show(&keys, (2 + t / 40) % n);
                    }
                    c.step(1.0 / 120.0, None);
                    let now = c.cards(|_| 1.6);
                    for a in &now {
                        let Some(b) = was.iter().find(|b| b.key == a.key) else {
                            assert!(a.there < 0.25, "{skin:?} {n}: one came from nowhere, {}", a.there);
                            continue;
                        };
                        let ((x, y), (u, v)) = (a.on_screen(0.0, 0.0), b.on_screen(0.0, 0.0));
                        let far = (x - u).hypot(y - v) * a.there.min(b.there);
                        let most = 0.2;
                        assert!(far < most, "{skin:?} {n} {t}: {far}, from {u} {} to {x} {}, key {}", b.there, a.there, a.key);
                    }
                    was = now;
                }
            }
        }
    }
    #[test]
    fn tab_turns_by_one_and_shift_tab_back() {
        let mut c = open(Skin::Orbit, 5, 4, 1.78);
        let keys = [1, 2, 3, 4, 5];
        let at = c.to;
        c.show(&keys, 0);
        assert_eq!(c.to, at + 1.0);
        c.show(&keys, 4);
        assert_eq!(c.to, at);
        let mut two = open(Skin::Orbit, 2, 1, 1.78);
        let at = two.to;
        two.show(&[1, 2], 0);
        assert_eq!(two.to, at + 1.0, "with two it always goes on");
    }
    #[test]
    fn a_closed_window_fades_and_the_others_close_up() {
        for skin in Skin::ALL {
            let mut c = open(*skin, 6, 2, 1.78);
            let was = c.cards(|_| 1.6);
            c.show(&[1, 2, 4, 5, 6], 2);
            assert_eq!(c.chosen, 4);
            let now = c.cards(|_| 1.6);
            for a in &now {
                let b = was.iter().find(|b| b.key == a.key).unwrap();
                assert!((a.on_screen(0.0, 0.0).0 - b.on_screen(0.0, 0.0).0).abs() < 0.02, "{skin:?} {}", a.key);
            }
            c.step(2.0, None);
            assert!(c.rests() && c.cards(|_| 1.6).len() == 5);
            c.show(&[], 0);
            c.step(2.0, None);
            assert!(c.cards(|_| 1.6).is_empty());
            c.show(&[1, 2], 0);
            c.step(2.0, None);
            assert_eq!(c.cards(|_| 1.6).len(), 2);
        }
    }
    #[test]
    fn in_eclipse_everybody_is_to_be_seen() {
        for wide in [1.6, 1.78, 2.33] {
            for n in 1..=16 {
                for chosen in 0..n {
                    let c = open(Skin::Eclipse, n, chosen, wide);
                    let b: Vec<Rect> = c.cards(|_| 1.78).iter().map(|c| c.bounds()).collect();
                    assert_eq!(b.len(), n.min(12));
                    let left = c.cards(|_| 1.78).iter().filter(|c| c.at[0] < -0.01).count();
                    assert!(left.abs_diff(b.len() - 1 - left) <= 1, "{n}: {left} on the left");
                    for (i, r) in b.iter().enumerate() {
                        assert!(r.x > -wide / 2.0 && r.right() < wide / 2.0 && r.y > -0.5 && r.bottom() < 0.5, "{n}: {r:?}");
                        for o in &b[i + 1..] {
                            assert!(r.x > o.right() || o.x > r.right() || r.y > o.bottom() || o.y > r.bottom(), "{n}: {r:?} and {o:?}");
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn in_a_turn_of_eclipse_one_of_the_two_is_to_be_read() {
        for n in [2, 3, 5, 7, 16] {
            for by in [1, n - 1] {
                let mut c = open(Skin::Eclipse, n, 1, 1.78);
                let was = c.chosen;
                c.show(&(1..=n as isize).collect::<Vec<_>>(), (1 + by) % n);
                for i in 0..if n == 5 { 9 } else { 60 } {
                    c.step(1.0 / 120.0, None);
                    let read = c.cards(|_| 1.78).iter().filter(|k| k.key == was || k.key == c.chosen).any(|k| {
                        let b = k.bounds();
                        k.there > 0.99 && b.h > 0.24 && b.x > -0.89 && b.right() < 0.89
                    });
                    assert!(read, "{n} {by} {i}");
                    // Sideways, and never towards us.
                    assert!(c.cards(|_| 1.78).iter().all(|k| k.at[2] > 2.3), "{n} {by} {i}");
                    if n == 5 && i == 8 {
                        c.take(c.chosen);
                        assert_eq!(c.cards(|_| 1.78).last().unwrap().key, c.chosen, "let go in the middle of it");
                    }
                }
            }
        }
    }
    #[test]
    fn without_animations_everything_is_there_at_once() {
        for skin in Skin::ALL {
            let mut c = Carousel::new(*skin, Pace::Still, 1.78);
            c.show(&[1, 2, 3], 1);
            let first = c.cards(|_| 1.6);
            c.step(1.0, None);
            assert_eq!(first, c.cards(|_| 1.6));
            c.show(&[1, 2, 3], 2);
            let next = c.cards(|_| 1.6);
            assert!(next.last().unwrap().key == 3 && next.last().unwrap().lit > 0.99);
            c.take(3);
            assert!(c.over());
        }
    }
    #[test]
    fn the_chosen_one_ends_on_its_window() {
        let mut c = open(Skin::Eclipse, 4, 1, 1.78);
        let to = rect(-0.8, -0.45, 1.5, 0.9);
        c.take(2);
        c.step(0.5, None);
        let it = c.cards(|_| 1.6).into_iter().find(|k| k.key == 2).unwrap();
        let b = c.landed(it, to).bounds();
        assert!(c.over() && (b.x - to.x).abs() < 1e-3 && (b.bottom() - to.bottom()).abs() < 1e-3, "{b:?}");
    }
}
