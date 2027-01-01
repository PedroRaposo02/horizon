//! What a look changes in every drawing at once: how round things are, and what the edge of the glass is like.
//! One for the whole program, as its language is, so that no drawing has to be handed it.
use crate::color::Color;
use std::borrow::Cow;
use std::sync::atomic::{AtomicU32, AtomicU8, Ordering::Relaxed};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Edge {
    None,
    /// A thin line in the colour of the interface.
    Line,
    /// Light of that colour over the upper edge, as of a sun behind it.
    Glow,
}

static ROUND: AtomicU32 = AtomicU32::new(1f32.to_bits());
static EDGE: AtomicU8 = AtomicU8::new(Edge::None as u8);
static KIND: AtomicU8 = AtomicU8::new(0);
/// What `kind` can be, beside 0: Orbit.
pub const COCKPIT: u8 = 1;
pub const ECLIPSE: u8 = 2;
pub const SEASONS: u8 = 3;

pub fn wear(kind: u8, round: f32, edge: Edge) {
    KIND.store(kind, Relaxed);
    ROUND.store(round.to_bits(), Relaxed);
    EDGE.store(edge as u8, Relaxed);
}
pub fn kind() -> u8 {
    KIND.load(Relaxed)
}
/// The letters of instruments: what is written strongly is in capitals.
pub fn words(s: &str, weight: u16) -> Cow<'_, str> {
    if kind() == COCKPIT && weight >= 600 { s.to_uppercase().into() } else { s.into() }
}
/// Thin letters where there is only light. Small ones have to stay readable.
pub fn weight(size: f32, weight: u16) -> u16 {
    match kind() {
        ECLIPSE if size >= 14.0 => weight.saturating_sub(300).max(300),
        ECLIPSE => weight.saturating_sub(200).max(400),
        _ => weight,
    }
}
/// This corner, in the look of now.
pub fn round(radius: f32) -> f32 {
    radius * f32::from_bits(ROUND.load(Relaxed))
}
pub fn edge() -> Edge {
    match EDGE.load(Relaxed) {
        1 => Edge::Line,
        2 => Edge::Glow,
        _ => Edge::None,
    }
}
/// The colours of the drawn edge, above and below.
pub fn rim(accent: Color) -> Option<(Color, Color)> {
    match edge() {
        Edge::None => None,
        Edge::Line => Some((accent.alpha(0.5), accent.alpha(0.5))),
        Edge::Glow => Some((accent.alpha(0.9), accent.alpha(0.06))),
    }
}
/// Light the upper part of a shadow, `n` pixels square, in this colour. BGRA, times its alpha.
pub fn shine(px: &mut [u8], n: usize, c: Color) {
    for (y, row) in px.chunks_exact_mut(n * 4).enumerate() {
        let up = (1.0 - y as f32 / (n.max(2) - 1) as f32).powi(2);
        for p in row.chunks_exact_mut(4) {
            let a = (p[3] as f32 / 255.0 * (1.0 + 1.4 * up)).min(1.0);
            for (to, v) in p.iter_mut().zip([c.b * up, c.g * up, c.r * up, 1.0]) {
                *to = (v * a * 255.0).round() as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_look_has_its_letters() {
        wear(COCKPIT, 1.0, Edge::None);
        assert_eq!((&*words("Sound", 600), &*words("Sound", 400), weight(20.0, 600)), ("SOUND", "Sound", 600));
        wear(ECLIPSE, 1.0, Edge::None);
        assert_eq!((&*words("Sound", 600), weight(20.0, 600), weight(12.0, 600), weight(12.0, 400)), ("Sound", 300, 400, 400));
        wear(0, 1.0, Edge::None);
        assert_eq!((&*words("Sound", 600), weight(20.0, 600)), ("Sound", 600));
    }
    #[test]
    fn light_comes_from_above_and_stays_within_its_alpha() {
        let mut px = [0, 0, 0, 100].repeat(9);
        shine(&mut px, 3, Color { r: 1.0, g: 0.5, b: 0.0, a: 1.0 });
        assert!(px[2] > 200 && px[2] <= px[3] && px[0] == 0, "{px:?}");
        assert_eq!(px[24..28], [0, 0, 0, 100], "below it is a shadow as before");
    }
}
