//! The looks to choose from. Each is a set of values that can then be changed one by one.
use crate::config::{Edge, Look, Skin};
use smooth_shapes::color::{Color, Palette};
use smooth_shapes::skin;
pub use smooth_shapes::skin::round;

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
        if self == Skin::Eclipse && p.dark {
            let night = |c: Color| c.mix(Color::BLACK.alpha(c.a), 0.72);
            (p.tint.0, p.tint.1, p.solid) = (night(p.tint.0), night(p.tint.1), night(p.solid));
        }
        p
    }
}
impl Look {
    pub fn wear(&self) {
        skin::wear(self.corners, match self.edge {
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
    fn only_eclipse_is_black() {
        let p = Palette::new(true, smooth_shapes::color::rgb(0xf2a65a), 0.8);
        assert!(Skin::Orbit.dye(p) == p && Skin::Cockpit.dye(p) == p);
        let e = Skin::Eclipse.dye(p);
        assert!(e.tint.0.luminance() < p.tint.0.luminance() && e.tint.0.a == p.tint.0.a && e.text == p.text);
    }
}
