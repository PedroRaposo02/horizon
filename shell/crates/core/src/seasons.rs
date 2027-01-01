//! The look Seasons: paper and watercolour, in the mood of the wallpaper or of the time of the year.
use crate::color::{Color, Palette};
use crate::config::Config;
use crate::sets::Mood;
pub use vitral_shapes::season::{self, mood, second};

/// The season of this month, 1 to 12, where it is summer in July or, `south`, in January.
fn of_month(month: u32, south: bool) -> Mood {
    Mood::ALL[((month + if south { 6 } else { 0 }) % 12 / 3 + 3) as usize % 4]
}
/// From here on everything is drawn in this mood.
pub fn bring(c: &Config, month: u32) {
    let south = c.weather.town.as_ref().is_some_and(|t| t.lat < 0.0);
    season::bring(c.look.mood.unwrap_or(of_month(month, south)) as u8);
}
pub fn dye(p: Palette) -> Palette {
    dyed(p, season::mood())
}
fn dyed(mut p: Palette, mood: u8) -> Palette {
    let [top, bottom, ink] = season::paper(mood, p.dark);
    let of = |c: Color, to: Color| c.mix(to.alpha(c.a), 0.93);
    (p.tint.0, p.tint.1, p.solid) = (of(p.tint.0, top), of(p.tint.1, bottom), of(p.solid, top));
    (p.text, p.dim, p.faint) = (ink, ink.alpha(0.8), ink.alpha(0.64));
    (p.track, p.line) = (ink.alpha(0.14), ink.alpha(0.16));
    if p.dark {
        (p.card, p.well, p.raised) = (Color::WHITE.alpha(0.06), Color::BLACK.alpha(0.2), p.accent.alpha(0.24));
        p.rim = ink.alpha(0.3);
    } else {
        // Another sheet on the first one.
        (p.card, p.well, p.raised) = (Color::WHITE.alpha(0.5), ink.alpha(0.06), Color::WHITE.alpha(0.86));
        p.accent = season::daylight(p.glass, bottom.mix(top, 0.5), 4.6);
        p.on_accent = Color::WHITE;
    }
    p
}
/// More paper than glass.
pub const TINT: f32 = 0.72;

/// For pictures: as if it were spring, summer, autumn or winter.
pub fn pose(mood: Option<&str>) {
    season::bring(mood.and_then(Mood::named).unwrap_or(Mood::Spring) as u8);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::vivid;

    #[test]
    fn a_month_has_its_season() {
        let all = |south| (1..=12).map(|m| of_month(m, south) as u8).collect::<Vec<_>>();
        assert_eq!(all(false), [3, 3, 0, 0, 0, 1, 1, 1, 2, 2, 2, 3]);
        assert_eq!(all(true), [1, 1, 2, 2, 2, 3, 3, 3, 0, 0, 0, 1]);
    }
    /// Whatever the wallpaper is like, in every mood, by day and at night. What is see-through is seen on its paper.
    #[test]
    fn letters_are_readable_everywhere() {
        for mood in 0..4 {
            for dark in [true, false] {
                for h in (0..360).step_by(15) {
                    let p = dyed(Palette::new(dark, vivid(Color::from_hsl(h as f32, 0.9, 0.45)), TINT), mood);
                    for paper in [p.tint.0.alpha(1.0), p.tint.1.alpha(1.0), p.solid] {
                        let laid = |c: Color, on: Color| on.mix(c.alpha(1.0), c.a);
                        for on in [paper, laid(p.card, paper), laid(p.well, paper)] {
                            let of = |c: Color| laid(c, on).contrast(on);
                            let who = format!("mood {mood} dark {dark} hue {h}");
                            assert!(of(p.text) > 9.0 && of(p.dim) > 5.0 && of(p.faint) > 3.4, "{who}: {} {} {}", of(p.text), of(p.dim), of(p.faint));
                            assert!(of(p.accent) > 3.9, "{who}: {}", of(p.accent));
                        }
                        // What is chosen lies on `raised`.
                        let up = laid(p.raised, paper);
                        assert!(p.text.contrast(up) > 6.0, "mood {mood} dark {dark} hue {h}: {}", p.text.contrast(up));
                    }
                    assert!(p.on_accent.contrast(p.accent) > 4.5, "{}", p.on_accent.contrast(p.accent));
                }
            }
        }
    }
}
