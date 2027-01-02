//! The themes of Horizon for Flow Launcher (`flow/` in the repository): which goes with a look, and their colour.
use crate::color::Color;
use crate::config::Skin;

/// Beside the themes. Our plugin in Flow reads the look from it.
pub const MARK: &str = "horizon.look";

pub fn theme(skin: Skin) -> &'static str {
    match skin {
        Skin::Orbit => "Horizon Orbit",
        Skin::Cockpit => "Horizon Cockpit",
        Skin::Eclipse => "Horizon Eclipse",
        Skin::Seasons => "Horizon Seasons",
    }
}
/// The theme in this colour. `None` if it is already, or is not one of ours.
pub fn dyed(xaml: &str, accent: Color) -> Option<String> {
    let mut out = xaml.to_string();
    for (key, c) in [("x:Key=\"HzAccent", accent), ("x:Key=\"HzHot", accent.mix(Color::WHITE, 0.76))] {
        let hex = c.hex()[1..].to_uppercase();
        for (at, _) in xaml.match_indices(key) {
            // `">#AARRGGBB</Color>`: how much of it there is stays.
            let line = xaml[at..].lines().next().unwrap_or_default();
            let Some(from) = line.find("\">#").map(|i| at + i + 5) else { continue };
            if xaml.get(from..from + 14).is_some_and(|s| s.ends_with("</Color>") && s[..6].bytes().all(|b| b.is_ascii_hexdigit())) {
                out.replace_range(from..from + 6, &hex);
            }
        }
    }
    (out != xaml).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::rgb;
    #[test]
    fn only_our_colours_change() {
        let all = [
            (Skin::Orbit, include_str!("../../../../flow/themes/Horizon Orbit.xaml")),
            (Skin::Cockpit, include_str!("../../../../flow/themes/Horizon Cockpit.xaml")),
            (Skin::Eclipse, include_str!("../../../../flow/themes/Horizon Eclipse.xaml")),
            (Skin::Seasons, include_str!("../../../../flow/themes/Horizon Seasons.xaml")),
        ];
        for (skin, was) in all {
            assert!(was.contains(&format!("Name: {}\n", theme(skin))) || was.contains(&format!("Name: {}\r\n", theme(skin))));
            // A colour where a brush belongs ends Flow Launcher.
            for brush in ["Fill", "Stroke", "Background", "BorderBrush", "Foreground", "Brush"] {
                assert!(!["", "B0", "70", "40", "20", "00"].iter().any(|k| was.contains(&format!("{brush}=\"{{StaticResource HzAccent{k}}}\""))), "{skin:?} {brush}");
            }
            let new = dyed(was, rgb(0x3366cc)).unwrap();
            assert!(new.contains("<Color x:Key=\"HzAccent\">#FF3366CC</Color>") && new.contains("<Color x:Key=\"HzAccent20\">#203366CC</Color>"));
            assert!(!new.contains("F2A65A") && new.len() == was.len());
            assert_eq!(new.lines().zip(was.lines()).filter(|(a, b)| a != b).count(), 9);
            assert_eq!(dyed(&new, rgb(0x3366cc)), None);
        }
        assert_eq!(dyed("<Color x:Key=\"HzAccent\">#FF</Color>", rgb(0)), None);
        assert_eq!(dyed("<Color x:Key=\"HzHot\">#FFé", rgb(0)), None);
    }
}
