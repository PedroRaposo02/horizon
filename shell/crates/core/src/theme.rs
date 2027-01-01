//! What a wallpaper of Wallpaper Engine brings along: `vitral.json` beside its project.json. Of its colours only the
//! accent is used so far; `set` and `mood` say where it belongs, see `sets`.
use crate::color::Color;
use crate::sets::{Belongs, Mood, Set};
use serde_json::Value;
use std::path::{Component, Path, PathBuf};

/// One that says more than this is something else.
const MOST: u64 = 64 << 10;

fn json(file: &Path) -> Option<Value> {
    if std::fs::metadata(file).ok()?.len() > MOST {
        return None;
    }
    serde_json::from_str(std::fs::read_to_string(file).ok()?.trim_start_matches('\u{feff}')).ok()
}
/// Exactly what this vitral.json says.
fn accent(v: &Value) -> Option<Color> {
    Color::parse(v["accent"].as_str().filter(|c| c.len() == 7)?)
}
/// `a/b/../c` is `a/c`, whether `b` is there or not.
fn plain(p: &Path) -> PathBuf {
    p.components().fold(PathBuf::new(), |mut to, c| {
        match c {
            Component::ParentDir => drop(to.pop()),
            Component::CurDir => {}
            c => to.push(c),
        }
        to
    })
}
/// Where the wallpaper in this folder comes from, the nearest first: a preset names what it depends on, and the wide
/// form of one of ours has its name.
fn origins(dir: &Path, workshop: Option<&Path>) -> Vec<PathBuf> {
    let name = dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut out = vec![];
    if let Some(from) = json(&dir.join("project.json")).and_then(|p| p["dependency"].as_str().map(String::from)) {
        // Those of the workshop only give a number.
        match workshop {
            Some(w) if from.bytes().all(|b| b.is_ascii_digit()) => out.push(w.join(from)),
            _ => {
                out.push(plain(&dir.join(&from)));
                out.extend(workshop.zip(from.rsplit(['/', '\\']).next()).map(|(w, id)| w.join(id)));
            }
        }
    }
    out.extend(workshop.zip(crate::span::id_of(&name)).map(|(w, id)| w.join(id)));
    out.extend(name.strip_suffix("-wide").map(|n| dir.with_file_name(n)));
    out
}
/// The accent for this file of a wallpaper: its own, or else that of its origin. `workshop`: where the ones from there are.
pub fn of(file: &Path, workshop: Option<&Path>) -> Option<Color> {
    find(file, workshop, accent)
}
/// The set it belongs to, found in the same way.
pub fn belongs(file: &Path, workshop: Option<&Path>) -> Belongs {
    let set = find(file, workshop, |v| Set::named(v["set"].as_str()?))?;
    Some((set, find(file, workshop, |v| Mood::named(v["mood"].as_str()?)).filter(|_| set == Set::Seasons)))
}
fn find<T>(file: &Path, workshop: Option<&Path>, said: impl Fn(&Value) -> Option<T>) -> Option<T> {
    let mut next = vec![file.parent()?.to_path_buf()];
    // Two that name each other lead nowhere.
    for _ in 0..4 {
        if let Some(c) = next.iter().find_map(|d| said(&json(&d.join("vitral.json"))?)) {
            return Some(c);
        }
        next = next.iter().flat_map(|d| origins(d, workshop)).collect();
    }
    None
}
/// The file that Wallpaper Engine shows at this place, one of those in `span::places`; of any if there is none like it.
pub fn shown(config: &str, user: &str, screens: &[String], main: usize) -> Option<String> {
    let v: Value = serde_json::from_str(config.trim_start_matches('\u{feff}')).ok()?;
    let own = || {
        let place = crate::span::places(&v, user, screens)?.into_iter().nth(main)?;
        let u = v.get(user).or_else(|| v.as_object()?.values().find(|u| u["general"]["wallpaperconfig"].is_object()))?;
        Some(u["general"]["wallpaperconfig"]["selectedwallpapers"][&place]["file"].as_str()?.replace('/', "\\"))
    };
    own().or_else(|| crate::walls::selected(config, user).1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::rgb;

    fn put(dir: &Path, files: &[(&str, &str)]) {
        for (name, text) in files {
            let f = dir.join(name);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, text).unwrap();
        }
    }
    #[test]
    fn a_wallpaper_says_its_colour_and_so_do_its_variants() {
        let dir = std::env::temp_dir().join(format!("horizon-theme-{}", std::process::id()));
        let (mine, shop) = (dir.join("common/engine/projects/myprojects"), dir.join("workshop/content/431960"));
        put(&mine, &[
            ("hole/vitral.json", "\u{feff}{\"accent\":\"#f0a24c\",\"second\":\"#7f9fd8\",\"set\":\"space\",\"mood\":\"spring\"}"),
            ("hole/project.json", "{}"),
            ("hole-wide/project.json", "{}"),
            ("own-wide/vitral.json", r##"{"accent":"#010203","set":"forest"}"##),
            ("vitral-77-Monitor1/project.json", r#"{"dependency":"../../../../../workshop/content/431960/77"}"#),
            ("vitral-77/project.json", "not json"),
            ("a/project.json", r#"{"dependency":"../b"}"#),
            ("b/project.json", r#"{"dependency":"../a"}"#),
            ("bad/vitral.json", r#"{"accent":"red"}"#),
            ("large/vitral.json", &format!(r##"{{"accent":"#f0a24c","x":"{}"}}"##, "x".repeat(MOST as usize))),
        ]);
        put(&shop, &[("77/vitral.json", r##"{"accent":"#3fe0a0","set":"seasons","mood":"autumn"}"##), ("78/project.json", r#"{"dependency":"77"}"#)]);
        let at = |d: &Path, n: &str| of(&d.join(n), Some(&shop)).map(|c| c.hex());
        assert_eq!(at(&mine, "hole/index.html"), Some("#f0a24c".into()));
        assert_eq!(at(&mine, "hole-wide/index.html"), Some("#f0a24c".into()));
        assert_eq!(at(&mine, "own-wide/index.html"), Some(rgb(0x010203).hex()));
        for p in ["vitral-77/project.json", "vitral-77-Monitor1/project.json"] {
            assert_eq!(at(&mine, p), Some("#3fe0a0".into()), "{p}");
        }
        assert_eq!(at(&shop, "78/scene.pkg"), Some("#3fe0a0".into()));
        for p in ["a/x", "bad/x", "large/x", "nowhere/x"] {
            assert_eq!(at(&mine, p), None, "{p}");
        }
        let set = |d: &Path, n: &str| belongs(&d.join(n), Some(&shop));
        assert_eq!((set(&mine, "hole/index.html"), set(&mine, "hole-wide/index.html")), (Some((Set::Space, None)), Some((Set::Space, None))));
        for (d, p) in [(&shop, "77/x"), (&mine, "vitral-77/project.json"), (&mine, "vitral-77-Monitor1/project.json"), (&shop, "78/scene.pkg")] {
            assert_eq!(set(d, p), Some((Set::Seasons, Some(Mood::Autumn))), "{p}");
        }
        assert_eq!((set(&mine, "own-wide/x"), set(&mine, "a/x"), set(&mine, "nowhere/x")), (None, None, None));
        let _ = std::fs::remove_dir_all(dir);
    }
    #[test]
    fn the_main_display_decides() {
        let c = r##"{"me":{"general":{"user":{"monitormap":{"//?/DISPLAY#A":{"location":1},"//?/DISPLAY#B":{"location":0}}},
            "wallpaperconfig":{"layout":0,"profile":null,"selectedwallpapers":{"Monitor0":{"file":"C:/left/index.html"},"Monitor1":{"file":"C:/main/index.html"}}}}}}"##;
        let screens = [r"\\?\DISPLAY#A".to_string(), r"\\?\DISPLAY#B".to_string()];
        assert_eq!(shown(c, "me", &screens, 0).as_deref(), Some(r"C:\main\index.html"));
        assert_eq!(shown(c, "somebody", &screens, 1).as_deref(), Some(r"C:\left\index.html"));
        assert_eq!(shown(c, "me", &["new".into()], 0).as_deref(), Some(r"C:\left\index.html"));
        assert_eq!(shown("no", "me", &screens, 0), None);
    }
}
