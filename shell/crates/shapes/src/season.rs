//! The four moods of the look Seasons. One for the whole program, as `skin` is: the wallpaper says it, or the date.
use crate::color::{rgb, Color};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

pub const SPRING: u8 = 0;
pub const SUMMER: u8 = 1;
pub const AUTUMN: u8 = 2;
pub const WINTER: u8 = 3;
static MOOD: AtomicU8 = AtomicU8::new(SPRING);

pub fn bring(mood: u8) {
    MOOD.store(mood & 3, Relaxed);
}
pub fn mood() -> u8 {
    MOOD.load(Relaxed)
}

/// What its paper is washed with: above, below and the letters.
pub fn paper(mood: u8, dark: bool) -> [Color; 3] {
    match (mood, dark) {
        (SPRING, false) => [0xfdeff1, 0xf2f6e6, 0x3a2430],
        (SUMMER, false) => [0xe3f1fb, 0xfaf7e2, 0x12304a],
        (AUTUMN, false) => [0xfdf0dc, 0xf9e2d0, 0x3c2018],
        (_, false) => [0xe9f1f8, 0xfbf3e6, 0x1e2c3c],
        (SPRING, true) => [0x35242e, 0x243026, 0xfbeef0],
        (SUMMER, true) => [0x12283f, 0x17352f, 0xeef6fa],
        (AUTUMN, true) => [0x38221a, 0x2a1a20, 0xfbeee0],
        (_, true) => [0x1a2738, 0x2e2622, 0xeef3f9],
    }
    .map(rgb)
}
/// The second colour, beside the accent: fresh green, sunlight, rust, the light of a lamp. Never for letters.
pub fn second(mood: u8, dark: bool) -> Color {
    rgb(match (mood, dark) {
        (SPRING, false) => 0x7fae5c,
        (SUMMER, false) => 0xeeb52e,
        (AUTUMN, false) => 0xd0562f,
        (_, false) => 0xeaa04a,
        (SPRING, true) => 0xa8cf8c,
        (SUMMER, true) => 0xf7d777,
        (AUTUMN, true) => 0xe58258,
        (_, true) => 0xffc57a,
    })
}
/// The accent by day, `least` against `on`. Yellow and orange that only get darker turn brown: they go over to red
/// instead, as the shadow of a yellow leaf does, and what is between yellow and green becomes green.
pub fn daylight(c: Color, on: Color, least: f32) -> Color {
    let (_, much, h) = c.oklch();
    let turn = h.to_degrees().rem_euclid(360.0);
    let turn = match turn {
        t if (40.0..105.0).contains(&t) => 36.0 + (t - 40.0) * 0.14,
        t if (105.0..138.0).contains(&t) => 138.0,
        t => t,
    };
    let (much, mut l) = ((much * 1.25).min(0.19), 0.74);
    loop {
        let out = Color::from_oklch(l, much, turn.to_radians());
        if out.contrast(on) >= least || l < 0.2 {
            return out;
        }
        l -= 0.01;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_warm_colour_stays_a_colour_by_day() {
        for h in (0..360).step_by(10) {
            let c = crate::color::vivid(Color::from_hsl(h as f32, 0.9, 0.5));
            let d = daylight(c, Color::WHITE, 4.6);
            let (l, much, turn) = d.oklch();
            assert!(d.contrast(Color::WHITE) >= 4.6 && l > 0.4, "{h}");
            // Brown is a dark orange or yellow of little colour.
            let turn = turn.to_degrees().rem_euclid(360.0);
            assert!(!(50.0..135.0).contains(&turn) && much > 0.08, "{h}: {} {turn} {much}", d.hex());
        }
        assert!(daylight(rgb(0x808080), Color::WHITE, 4.6).oklch().1 < 0.02, "grey stays grey");
    }
}
