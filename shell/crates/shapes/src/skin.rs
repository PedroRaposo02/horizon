//! What a look changes in every drawing at once: how round things are, and what the edge of the glass is like.
//! One for the whole program, as its language is, so that no drawing has to be handed it.
use crate::color::Color;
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

pub fn wear(round: f32, edge: Edge) {
    ROUND.store(round.to_bits(), Relaxed);
    EDGE.store(edge as u8, Relaxed);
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
    fn light_comes_from_above_and_stays_within_its_alpha() {
        let mut px = [0, 0, 0, 100].repeat(9);
        shine(&mut px, 3, Color { r: 1.0, g: 0.5, b: 0.0, a: 1.0 });
        assert!(px[2] > 200 && px[2] <= px[3] && px[0] == 0, "{px:?}");
        assert_eq!(px[24..28], [0, 0, 0, 100], "below it is a shadow as before");
    }
}
