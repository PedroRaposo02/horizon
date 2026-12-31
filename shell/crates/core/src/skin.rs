//! The looks to choose from. Each is a set of values that can then be changed one by one.
use crate::config::{Edge, Look, Skin};
use smooth_shapes::color::{rgb, Color, Palette};
use smooth_shapes::skin;
pub use smooth_shapes::skin::{kind, round, COCKPIT, ECLIPSE};

/// Every Windows 11 has it. Its letters are those of road signs and instruments.
const INSTRUMENTS: &str = "Bahnschrift";
pub const BEND_MOST: f32 = 1.6;

impl Skin {
    pub fn put_on(self, l: &mut Look) {
        (l.skin, l.corners, l.edge, l.tint) = match self {
            Skin::Orbit => (self, 1.0, Edge::None, 0.65),
            Skin::Cockpit => (self, 0.1, Edge::Line, 0.75),
            Skin::Eclipse => (self, 0.4, Edge::Glow, 0.85),
        };
        // A typeface that the user chose stays.
        if self == Skin::Cockpit && l.font.is_empty() {
            l.font = INSTRUMENTS.into();
        } else if self != Skin::Cockpit && l.font == INSTRUMENTS {
            l.font.clear();
        }
    }
    /// Its own colours, where it has any.
    pub fn dye(self, mut p: Palette) -> Palette {
        // The sky at night, with the wallpaper only shining through.
        if self == Skin::Orbit && p.dark {
            let deep = |c: Color| c.mix(rgb(0x070b1c).alpha(c.a), 0.62);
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
        p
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
    fn a_look_dyes_the_night_and_not_the_day() {
        let p = Palette::new(true, smooth_shapes::color::rgb(0xf2a65a), 0.8);
        assert!(Skin::ALL.iter().all(|s| s.dye(p).accent == p.accent && s.dye(p).tint.0.a == p.tint.0.a));
        let day = Palette::new(false, p.accent, 0.8);
        assert!(Skin::ALL.iter().all(|s| s.dye(day) == day), "by day they only draw differently");
        assert_eq!([Skin::Orbit as u8, Skin::Cockpit as u8, Skin::Eclipse as u8], [0, COCKPIT, ECLIPSE]);
        let e = Skin::Eclipse.dye(p);
        assert!(e.tint.0.luminance() < p.tint.0.luminance() && e.tint.0.a == p.tint.0.a && e.text == p.text);
    }
}
