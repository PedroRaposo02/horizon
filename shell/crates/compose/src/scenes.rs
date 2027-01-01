//! What each scene of `carousel` is drawn with. The first three are looks, then there are more of Eclipse, and the last is Seasons.
use windows::core::{s, PCSTR};

pub struct Parts {
    pub source: &'static str,
    pub all: PCSTR,
    pub card: PCSTR,
    pub ground: PCSTR,
    pub face: PCSTR,
    /// The light of the windows, and how many sheets that is: so many for each, and so many once.
    pub light: Option<(PCSTR, PCSTR, u32, u32)>,
    /// Quads among the windows that are none.
    pub more: u32,
    /// Whether the back is drawn at half the size on a slow card.
    pub halves: bool,
}

macro_rules! other {
    ($file:literal) => {
        concat!(include_str!("carousel.hlsl"), include_str!("scenes/eclipse.hlsl"), include_str!($file))
    };
}

impl Parts {
    pub fn of(kind: usize) -> Parts {
        let look = |ground, face| Parts { source: include_str!("carousel.hlsl"), all: s!("vs_all"), card: s!("vs_card"), ground, face, light: None, more: 0, halves: false };
        let other = |source, card, each, once, more| Parts { source, all: s!("vs_whole"), card, ground: s!("ps_ground"), face: s!("ps_face"), light: (each > 0).then_some((s!("vs_throw"), s!("ps_throw"), each, once)), more, halves: true };
        match kind {
            1 => look(s!("ps_cockpit"), s!("ps_cockpit_card")),
            2 => Parts { light: Some((s!("vs_light"), s!("ps_light"), 4, 0)), halves: true, ..look(s!("ps_eclipse"), s!("ps_eclipse_card")) },
            3 => other(other!("scenes/totality.hlsl"), s!("vs_face"), 0, 0, 1),
            4 => other(other!("scenes/wheel.hlsl"), s!("vs_window"), 6, 0, 0),
            5 => other(other!("scenes/walls.hlsl"), s!("vs_window"), 3, 32, 0),
            6 => Parts { source: concat!(include_str!("carousel.hlsl"), include_str!("scenes/seasons.hlsl")), halves: true, ..look(s!("ps_seasons"), s!("ps_seasons_card")) },
            _ => look(s!("ps_orbit"), s!("ps_orbit_card")),
        }
    }
}
