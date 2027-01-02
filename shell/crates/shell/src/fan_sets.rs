//! The fan shows the wallpapers of one set at a time, and nothing else: Tab goes on to the next set.
use vitral_core::fan::ROUND;
use vitral_core::i18n::tr;
use vitral_core::sets::{Belongs, Set};
use vitral_core::theme;
use vitral_core::walls::{Live, OURS};
use vitral_platform::wallpaper;
use std::path::Path;

fn of(project: &str) -> Belongs {
    theme::belongs(Path::new(project), None)
}
/// The sets that have a wallpaper on this computer.
pub fn known() -> Vec<Set> {
    let dirs = wallpaper::workshop().and_then(|w| std::fs::read_dir(w.1).ok()).into_iter().flatten().flatten();
    let ours = dirs.filter(|d| d.file_name().to_string_lossy().starts_with(OURS));
    let found: Vec<Set> = ours.filter_map(|d| Some(theme::belongs(&d.path().join("project.json"), None)?.0)).collect();
    Set::ALL.iter().copied().filter(|s| found.contains(s)).collect()
}
/// The set to open with: that of the wallpaper on the desktop, by the name of its folder.
pub fn first(all: &[Set], mine: &Path, shown: Option<&str>) -> Option<Set> {
    let now = shown.and_then(|n| of(&mine.join(n).join("project.json").to_string_lossy())).map(|b| b.0);
    now.filter(|s| all.contains(s)).or(all.first().copied())
}
pub fn next(all: &[Set], now: Set) -> Set {
    all[all.iter().position(|s| *s == now).map_or(0, |i| (i + 1) % all.len())]
}
/// Those of this set with these words. The seasons come one after another, each by name.
pub fn pick(all: Vec<Live>, words: &str, set: Set) -> Vec<Live> {
    let mut v: Vec<_> = all.into_iter().filter(|l| l.ours() && l.is(words)).filter_map(|l| of(&l.project).filter(|b| b.0 == set).map(|b| (b.1, l))).collect();
    v.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| if a.0.is_some() { a.1.title.cmp(&b.1.title) } else { std::cmp::Ordering::Equal }));
    v.into_iter().map(|x| x.1).collect()
}
/// Which one of so many is in the middle: a short row has two ends.
pub fn middle(count: usize) -> usize {
    if count < ROUND { count / 2 } else { 0 }
}
pub fn name(s: Set) -> &'static str {
    match s {
        Set::Space => tr("Space"),
        Set::Seasons => tr("Seasons"),
        Set::Other => tr("Other"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tab_goes_round_the_sets_there_are() {
        assert_eq!(Set::ALL.iter().map(|s| next(Set::ALL, *s)).collect::<Vec<_>>(), [Set::Seasons, Set::Other, Set::Space]);
        let two = [Set::Space, Set::Other];
        assert_eq!([next(&two, Set::Space), next(&two, Set::Other)], [Set::Other, Set::Space]);
        assert_eq!(next(&[Set::Space], Set::Space), Set::Space);
    }
    #[test]
    fn only_those_of_the_set_and_the_seasons_in_their_order() {
        let home = std::env::temp_dir().join(format!("horizon-sets-{}", std::process::id()));
        let all: Vec<Live> = [("horizon-w", "W", r#"{"set":"seasons","mood":"winter"}"#), ("horizon-s2", "S night", r#"{"set":"seasons","mood":"spring"}"#), ("horizon-s1", "S day", r#"{"set":"seasons","mood":"spring"}"#), ("horizon-hole", "Hole", r#"{"set":"space"}"#), ("horizon-none", "None", "{}"), ("123", "Stranger", r#"{"set":"space"}"#)]
            .iter()
            .map(|(dir, title, says)| {
                let d = home.join(dir);
                std::fs::create_dir_all(&d).unwrap();
                std::fs::write(d.join("vitral.json"), says).unwrap();
                Live::read(&d.to_string_lossy(), &format!(r#"{{"title":"{title}","type":"web","file":"index.html","preview":"preview.jpg"}}"#)).unwrap()
            })
            .collect();
        let names = |w, s| pick(all.clone(), w, s).into_iter().map(|l| l.title).collect::<Vec<_>>();
        assert_eq!(names("", Set::Seasons), ["S day", "S night", "W"]);
        assert_eq!(names("", Set::Space), ["Hole"]);
        assert_eq!(names("night", Set::Seasons), ["S night"]);
        assert!(names("", Set::Other).is_empty());
        let opens = |sets: &[Set], shown| first(sets, &home, shown);
        assert_eq!([Some("horizon-hole"), Some("horizon-s1"), Some("horizon-none"), Some("gone"), None].map(|n| opens(Set::ALL, n)), [Set::Space, Set::Seasons, Set::Space, Set::Space, Set::Space].map(Some));
        assert_eq!([opens(&[Set::Space], Some("horizon-s1")), opens(&[], Some("horizon-s1"))], [Some(Set::Space), None]);
        let _ = std::fs::remove_dir_all(home);
    }
    #[test]
    fn a_short_row_opens_in_its_middle() {
        assert_eq!([0, 1, 3, 12, 13, 20].map(middle), [0, 0, 1, 6, 0, 0]);
    }
}
