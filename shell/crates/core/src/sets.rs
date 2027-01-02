//! The sets that wallpapers belong to, and the look of each: another set on the desktop brings its own look along.
//! A wallpaper names its set in `vitral.json`, see `theme`. One that names none changes nothing.
use crate::color::{rgb, Color};
use crate::config::{Edge, Look, Skin};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

macro_rules! named {
    ($(#[$m:meta])* $n:ident { $($v:ident = $s:literal),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { $($v),+ }
        impl $n {
            pub const ALL: &'static [$n] = &[$($n::$v),+];
            pub fn named(name: &str) -> Option<$n> {
                match name { $($s => Some($n::$v),)+ _ => None }
            }
        }
    };
}
named!(Set { Space = "space", Seasons = "seasons", Other = "other" });
named!(
    /// What time of the year a wallpaper of `Seasons` shows.
    Mood { Spring = "spring", Summer = "summer", Autumn = "autumn", Winter = "winter" }
);
/// The set a wallpaper belongs to, and its mood.
pub type Belongs = Option<(Set, Option<Mood>)>;

/// What a set remembers of its look: all that choosing a look changes, so that what was set by hand comes back too.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Worn {
    // Not `skin`: the scripts beside Horizon look for the first line of that name.
    pub look: Skin,
    pub corners: f32,
    pub edge: Edge,
    pub tint: f32,
}
impl Default for Worn {
    fn default() -> Self {
        Worn::new(Skin::default())
    }
}
impl Worn {
    /// As the look comes.
    pub fn new(skin: Skin) -> Worn {
        let (corners, edge, tint) = skin.values();
        Worn { look: skin, corners, edge, tint }
    }
    fn of(l: &Look) -> Worn {
        Worn { look: l.skin, corners: l.corners, edge: l.edge, tint: l.tint }
    }
    fn put_on(self, l: &mut Look) {
        if l.skin != self.look {
            self.look.put_on(l);
        }
        (l.corners, l.edge, l.tint) = (self.corners, self.edge, self.tint);
    }
}
pub fn usual() -> BTreeMap<Set, Worn> {
    Set::ALL.iter().map(|s| (*s, Worn::new(s.usual()))).collect()
}
impl Set {
    fn usual(self) -> Skin {
        match self {
            Set::Space => Skin::Orbit,
            Set::Seasons => Skin::Seasons,
            Set::Other => Skin::Orbit,
        }
    }
}

impl Look {
    /// A wallpaper is on the desktop. Returns whether anything looks different now.
    pub fn enter(&mut self, of: Belongs) -> bool {
        let Some((set, mood)) = of else {
            self.set = None;
            return false;
        };
        let was = self.clone();
        let other = self.set.replace(set) != Some(set);
        self.mood = mood;
        if other && self.follow {
            self.wear_set();
        }
        (Worn::of(&was), &was.font, was.mood) != (Worn::of(self), &self.font, self.mood)
    }
    fn wear_set(&mut self) {
        if let Some(w) = self.set.and_then(|s| self.sets.get(&s)) {
            w.put_on(self);
        }
    }
    pub fn follow_sets(&mut self, on: bool) {
        self.follow = on;
        if on {
            self.wear_set();
        }
    }
    /// The look of this set, which may be the one that is on.
    pub fn dress(&mut self, set: Set, skin: Skin) {
        self.sets.insert(set, Worn::new(skin));
        if self.follow && self.set == Some(set) {
            self.wear_set();
        }
    }
    /// After every change: a look chosen by hand is that of the set that is on. In an older file the sets are missing:
    /// then Space has the look of now.
    pub(crate) fn keep_sets(&mut self) {
        let now = Worn::of(self);
        for s in Set::ALL {
            self.sets.entry(*s).or_insert(if *s == Set::Space && self.skin != Skin::Seasons { now } else { Worn::new(s.usual()) });
        }
        if let (Some(s), true) = (self.set, self.follow) {
            self.sets.insert(s, now);
        }
        for w in self.sets.values_mut() {
            w.corners = if w.corners.is_finite() { w.corners.clamp(0.0, 1.0) } else { 1.0 };
            w.tint = if w.tint.is_finite() { w.tint.clamp(0.3, 0.95) } else { 0.5 };
        }
    }
}

/// A colour and where the wallpaper belongs, in one number: so the picker tells it. 0xMSRRGGBB, and M or S are 0 if
/// nothing is known.
pub fn pack(c: Color, of: Belongs) -> u32 {
    let (s, m) = of.map_or((0, 0), |(s, m)| (s as u32 + 1, m.map_or(0, |m| m as u32 + 1)));
    u32::from_str_radix(&c.hex()[1..], 16).unwrap_or(0) | s << 24 | m << 28
}
pub fn unpack(v: u32) -> (Color, Belongs) {
    let nth = |at: u32| ((v >> at & 15) as usize).checked_sub(1);
    (rgb(v & 0xff_ffff), nth(24).and_then(|i| Set::ALL.get(i)).map(|s| (*s, nth(28).and_then(|i| Mood::ALL.get(i)).copied())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    const SPACE: Belongs = Some((Set::Space, None));
    const SPRING: Belongs = Some((Set::Seasons, Some(Mood::Spring)));

    #[test]
    fn a_look_follows_the_set_and_every_set_remembers_its_own() {
        let mut c = Config::parse("[look]\nskin = \"cockpit\"\ncorners = 0.3\ntint = 0.7");
        let mine = c.look.clone();
        assert_eq!((mine.skin, mine.corners, mine.tint, mine.follow), (Skin::Cockpit, 0.3, 0.7, true));
        // The first wallpaper of space finds the look he had.
        assert!(!c.look.enter(SPACE));
        assert!(c.look.enter(SPRING));
        assert_eq!(c.look.skin, Set::Seasons.usual());
        // Another look by hand, here and only here.
        Skin::Eclipse.put_on(&mut c.look);
        c.repair();
        c.look.enter(SPACE);
        assert_eq!((c.look.skin, c.look.corners, c.look.tint), (Skin::Cockpit, 0.3, 0.7));
        let mut c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        c.look.enter(SPRING);
        assert_eq!(c.look.skin, Skin::Eclipse);
        // Within a set it stays, and only the mood is news.
        assert!(!c.look.enter(SPRING) && c.look.enter(Some((Set::Seasons, Some(Mood::Winter)))));
        assert_eq!((c.look.skin, c.look.mood), (Skin::Eclipse, Some(Mood::Winter)));
    }
    #[test]
    fn a_wallpaper_without_a_set_changes_nothing() {
        let mut c = Config::parse("[look]\nskin = \"eclipse\"");
        c.look.enter(SPACE);
        assert!(!c.look.enter(None));
        Skin::Cockpit.put_on(&mut c.look);
        c.repair();
        assert_eq!((c.look.skin, c.look.sets[&Set::Space].look), (Skin::Cockpit, Skin::Eclipse), "no set is on");
        assert!(c.look.enter(SPACE) && c.look.skin == Skin::Eclipse);
    }
    #[test]
    fn it_can_be_switched_off_and_a_set_dressed_from_afar() {
        let mut l = Config::default().look;
        l.follow_sets(false);
        l.enter(SPACE);
        l.dress(Set::Space, Skin::Cockpit);
        assert_eq!(l.skin, Skin::Orbit);
        l.follow_sets(true);
        assert_eq!(l.skin, Skin::Cockpit);
        l.dress(Set::Seasons, Skin::Eclipse);
        assert_eq!(l.skin, Skin::Cockpit);
        l.dress(Set::Space, Skin::Eclipse);
        assert_eq!(l.skin, Skin::Eclipse);
    }
    #[test]
    fn the_picker_says_it_in_one_number() {
        let c = rgb(0xf0a24c);
        for of in [None, SPACE, SPRING, Some((Set::Seasons, None)), Some((Set::Seasons, Some(Mood::Winter))), Some((Set::Other, None))] {
            assert_eq!(unpack(pack(c, of)), (c, of));
        }
        assert_eq!(unpack(0xffff_ffff).1, None);
        for s in Set::ALL {
            assert_eq!(serde_json::to_value(s).unwrap().as_str().and_then(Set::named), Some(*s));
        }
    }
}
