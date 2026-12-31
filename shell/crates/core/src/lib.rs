//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod agents;
pub mod calc;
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
pub mod skin;
pub mod span;
pub mod spotify;
pub mod stained;
pub mod stash;
pub mod store;
pub mod tasks;
pub mod theme;
pub mod toast;
pub mod tray_menu;
pub mod usage;
pub mod walls;
pub mod widgets;

pub use smooth_shapes::{color, geom, rect, Rect};

/// The one place the product name lives.
pub const APP: &str = "Horizon";
/// What `--version` answers. Horizon keeps the number of the Vitral it is made from.
pub fn version_line(v: impl std::fmt::Display) -> String {
    format!("{APP} {v} (based on Vitral {v})")
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_name_and_where_it_comes_from() {
        assert_eq!(super::version_line("2.3.3"), "Horizon 2.3.3 (based on Vitral 2.3.3)");
    }
}
