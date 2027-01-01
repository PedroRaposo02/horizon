//! The looks to choose from. Each is a set of values that can then be changed one by one.
use crate::config::{Edge, Look, Skin};
use vitral_shapes::color::{rgb, Color, Palette};
use vitral_shapes::skin;
pub use vitral_shapes::skin::{kind, round, COCKPIT, ECLIPSE, SEASONS};

/// Every Windows 11 has it. Its letters are those of road signs and instruments.
const INSTRUMENTS: &str = "Bahnschrift";
pub const BEND_MOST: f32 = 1.6;

impl Skin {
    /// Corners, edge and tint.
    pub fn values(self) -> (f32, Edge, f32) {
        match self {
            Skin::Orbit => (1.0, Edge::None, 0.5),
            Skin::Cockpit => (0.1, Edge::Line, 0.55),
            Skin::Eclipse => (0.4, Edge::Glow, 0.42),
            Skin::Seasons => (1.0, Edge::None, crate::seasons::TINT),
        }
    }
    pub fn put_on(self, l: &mut Look) {
        l.skin = self;
        (l.corners, l.edge, l.tint) = self.values();
        // A typeface that the user chose stays.
        if self == Skin::Cockpit && l.font.is_empty() {
            l.font = INSTRUMENTS.into();
        } else if self != Skin::Cockpit && l.font == INSTRUMENTS {
            l.font.clear();
        }
    }
    /// Its own colours, where it has any.
    pub fn dye(self, mut p: Palette) -> Palette {
        if self == Skin::Seasons {
            return crate::seasons::dye(p);
        }
        // The sky at night, with the wallpaper only shining through.
        if self == Skin::Orbit && p.dark {
            let deep = |c: Color| c.mix(rgb(0x061a4a).alpha(c.a), 0.92);
            let ink = rgb(0xe6ecfb);
            (p.text, p.dim, p.faint, p.track, p.line) = (ink, ink.alpha(0.74), ink.alpha(0.52), ink.alpha(0.15), ink.alpha(0.18));
            p.rim = rgb(0xa9c0ff).alpha(0.4);
            (p.tint.0, p.tint.1, p.solid) = (deep(p.tint.0), deep(p.tint.1), deep(p.solid));
            (p.card, p.well, p.raised) = (Color::WHITE.alpha(0.065), rgb(0x02040c).alpha(0.42), p.accent.alpha(0.26));
        }
        if self == Skin::Eclipse && p.dark {
            let night = |c: Color| c.mix(Color::BLACK.alpha(c.a), 0.72);
            (p.tint.0, p.tint.1, p.solid) = (night(p.tint.0), night(p.tint.1), night(p.solid));
            (p.card, p.well, p.raised) = (Color::WHITE.alpha(0.055), Color::WHITE.alpha(0.03), Color::WHITE.alpha(0.12));
        }
        // Painted metal, whatever the wallpaper is; its colour is only in the lights.
        if self == Skin::Cockpit && p.dark {
            let steel = |c: Color| c.mix(rgb(0x0d1217).alpha(c.a), 0.86);
            let ink = rgb(0xdce5ea);
            (p.tint.0, p.tint.1, p.solid) = (steel(p.tint.0), steel(p.tint.1), steel(p.solid));
            (p.text, p.dim, p.faint, p.track) = (ink, ink.alpha(0.7), ink.alpha(0.5), ink.alpha(0.15));
            (p.card, p.well, p.raised, p.line) = (ink.alpha(0.06), Color::BLACK.alpha(0.3), ink.alpha(0.18), ink.alpha(0.22));
        }
        if !p.dark {
            self.dawn(&mut p);
        }
        p
    }
    /// By day the letters are darker than ever, and the glass takes what colour the look has.
    fn dawn(self, p: &mut Palette) {
        let (top, bottom, ink, line, much) = match self {
            // The first light: blue above, warm at the horizon.
            Skin::Orbit => (0xc9daf8, 0xf7e9dd, 0x0d1b3a, 0.10, 0.88),
            // Enamel.
            Skin::Cockpit => (0xd3dade, 0xd3dade, 0x10181d, 0.24, 0.9),
            // Overexposed.
            Skin::Eclipse => (0xffffff, 0xfffdf8, 0x14110c, 0.10, 0.94),
            Skin::Seasons => return,
        };
        let of = |c: Color, to: u32| c.mix(rgb(to).alpha(c.a), much);
        let ink = rgb(ink);
        (p.tint.0, p.tint.1, p.solid) = (of(p.tint.0, top), of(p.tint.1, bottom), of(p.solid, top));
        (p.text, p.dim, p.faint, p.line) = (ink, ink.alpha(0.72), ink.alpha(0.56), ink.alpha(line));
        if self == Skin::Eclipse {
            (p.card, p.well, p.raised) = (ink.alpha(0.04), ink.alpha(0.03), ink.alpha(0.08));
        }
    }
}
impl Look {
    pub fn wear(&self) {
        skin::wear(self.skin as u8, self.corners, match self.edge {
            Edge::None => skin::Edge::None,
            Edge::Line => skin::Edge::Line,
            Edge::Glow => skin::Edge::Glow,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_look_goes_as_it_came() {
        let mut l = Look::default();
        Skin::Cockpit.put_on(&mut l);
        assert_eq!((l.skin, l.edge, l.font.as_str()), (Skin::Cockpit, Edge::Line, INSTRUMENTS));
        Skin::Orbit.put_on(&mut l);
        assert_eq!((l.corners, l.edge, l.font.as_str()), (1.0, Edge::None, ""));
        l.font = "Mine".into();
        for s in Skin::ALL {
            s.put_on(&mut l);
            assert_eq!(l.font, "Mine");
        }
    }
    #[test]
    fn a_look_dyes_the_glass_and_stays_readable() {
        let p = Palette::new(true, vitral_shapes::color::rgb(0xf2a65a), 0.8);
        assert!(Skin::ALL.iter().all(|s| s.dye(p).accent == p.accent && s.dye(p).tint.0.a == p.tint.0.a));
        let day = Palette::new(false, p.accent, 0.8);
        for (p, s) in [p, day].into_iter().flat_map(|p| Skin::ALL.iter().map(move |s| (s.dye(p), s))) {
            for t in [p.tint.0, p.tint.1, p.solid] {
                assert!(p.text.contrast(t.alpha(1.0)) > 10.0, "{s:?} {}", p.dark);
                assert!(p.accent.contrast(t.alpha(1.0)) > 3.0, "{s:?} {}", p.dark);
            }
        }
        let o = Skin::Orbit.dye(p).tint.0;
        assert!(o.b > 2.0 * o.r, "the night of Orbit is blue");
        assert_eq!([Skin::Orbit as u8, Skin::Cockpit as u8, Skin::Eclipse as u8, Skin::Seasons as u8], [0, COCKPIT, ECLIPSE, SEASONS]);
        let e = Skin::Eclipse.dye(p);
        assert!(e.tint.0.luminance() < p.tint.0.luminance() && e.tint.0.a == p.tint.0.a && e.text == p.text);
    }
}
