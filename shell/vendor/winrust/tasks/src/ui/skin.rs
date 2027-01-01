//! Horizon's looks, for a window without glass: each has grounds of its own, and only the lights take the user's colour.
use super::{Rgb, Theme};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Skin {
    #[default]
    Orbit,
    Cockpit,
    Eclipse,
}

impl Skin {
    pub const ALL: [Skin; 3] = [Skin::Orbit, Skin::Cockpit, Skin::Eclipse];

    /// The number Horizon knows it by.
    pub fn of(kind: u8) -> Skin {
        match kind {
            vitral_shapes::skin::COCKPIT => Skin::Cockpit,
            vitral_shapes::skin::ECLIPSE => Skin::Eclipse,
            _ => Skin::Orbit,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Skin::Orbit => "orbit",
            Skin::Cockpit => "cockpit",
            Skin::Eclipse => "eclipse",
        }
    }
    /// A file written before there were looks has none: the first one.
    pub fn named(name: &str) -> Skin {
        Skin::ALL.into_iter().find(|s| s.name() == name).unwrap_or_default()
    }
    pub(super) fn dye(self, mut th: Theme) -> Theme {
        let c = |n: u32| Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8);
        let [bg, card, panel, track, ink] = match (self, th.dark) {
            (Skin::Orbit, true) => [0x070b1c, 0x0f1632, 0x040713, 0x1c2548, 0xe9eefc],
            (Skin::Cockpit, true) => [0x11171c, 0x182026, 0x080b0e, 0x27323a, 0xe0e9ee],
            (Skin::Eclipse, true) => [0x040405, 0x0b0b0d, 0x000000, 0x1e1d1f, 0xf6f2ea],
            (Skin::Orbit, false) => [0xdde6f8, 0xf1f5fd, 0xd0dbf1, 0xc4d1ec, 0x0d1b3a],
            (Skin::Cockpit, false) => [0xcdd5d9, 0xdee4e7, 0xbfc9ce, 0xb3bfc5, 0x10181d],
            (Skin::Eclipse, false) => [0xf4f2ed, 0xfffefb, 0xeae7e0, 0xdedad1, 0x14110c],
        }
        .map(c);
        // a breath of the user's colour
        let tint = |x: Rgb| x.lerp(th.accent, if th.dark { 0.022 } else { 0.03 });
        (th.bg, th.card, th.panel, th.track) = (tint(bg), tint(card), tint(panel), tint(track));
        th.accent = (0..8).map(|i| th.accent.lerp(ink, i as f32 / 10.0)).find(|a| a.contrast(th.card) >= 3.0).unwrap_or(ink);
        (th.text, th.dim, th.faint) = (ink, th.card.lerp(ink, 0.74), th.card.lerp(ink, 0.56));
        th.border = th.card.lerp(ink, if self == Skin::Cockpit { 0.26 } else { 0.15 });
        th.hover = th.card.lerp(ink, 0.07);
        th.raised = th.card.lerp(th.accent, if th.dark { 0.24 } else { 0.2 });
        (th.heat0, th.heat1) = (th.card, th.card.lerp(th.accent, 0.34));
        (th.warn, th.bad) = (th.warn.readable_on(th.card, ink), th.bad.readable_on(th.card, ink));
        th.skin = self;
        th
    }
    /// The colour of graph `i`, from the one made of the accent.
    pub(super) fn series(self, c: Rgb, dark: bool, i: usize) -> Rgb {
        match self {
            // stars: from the warm one to the blue ones
            Skin::Orbit if dark => [c, Rgb(0xf3, 0xd3, 0x9b), Rgb(0x8f, 0xb8, 0xff), Rgb(0xc6, 0xd6, 0xff), Rgb(0xff, 0x8d, 0x6b)][i],
            // the screens of instruments
            Skin::Cockpit if dark => [c, Rgb(0x9e, 0xc7, 0xdb), Rgb(0x7f, 0xe0, 0xa8), Rgb(0xd9, 0xe5, 0xea), Rgb(0xff, 0xc4, 0x57)][i],
            // light that has hardly a colour
            Skin::Eclipse if dark => c.lerp(Rgb(0xff, 0xfa, 0xf0), 0.45),
            _ => c,
        }
    }
}
