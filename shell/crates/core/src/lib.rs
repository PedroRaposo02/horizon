//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod agents;
pub mod calc;
pub mod calm;
pub mod carousel;
pub mod codes;
pub mod config;
pub mod date;
pub mod desk;
pub mod discord;
pub mod edit;
pub mod fan;
pub mod feeds;
pub mod flow;
pub mod glaze;
pub mod groups;
pub mod heard;
pub mod i18n;
pub mod ics;
pub mod layout;
pub mod lyrics;
pub mod quickadd;
pub mod release;
pub mod removal;
pub mod scenes;
pub mod search;
pub mod seasons;
pub mod sender;
pub mod sets;
pub mod skin;
pub mod span;
pub mod spotify;
pub mod stained;
pub mod stash;
pub mod store;
pub mod tasks;
pub mod theme;
pub mod tiling;
pub mod toast;
pub mod tray_menu;
pub mod usage;
pub mod walls;
pub mod wheel;
pub mod widgets;

pub use vitral_shapes::{color, geom, rect, Rect};

/// The one place the product name lives.
pub const APP: &str = "Horizon";
/// The version of Horizon. That of the Vitral it is made from stays in Cargo.toml, so that merging it is easy.
pub const VERSION: &str = include!("../../../horizon.version");
pub const VITRAL: &str = env!("CARGO_PKG_VERSION");
/// What `--version` answers. An update asks the new program for it, so it says nothing that the old one cannot know.
pub fn version_line(v: impl std::fmt::Display) -> String {
    format!("{APP} {v}")
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_name_and_the_version() {
        assert_eq!(super::version_line(super::VERSION), format!("Horizon {}", super::release::Version::own()));
    }
}
