//! One wallpaper of Wallpaper Engine over all displays: a preset of ours for each of them, which shows its part.
//! Nothing the user has set for the wallpaper itself is touched.
use crate::util;
use serde_json::{Map, Value};
use smooth_core::config::Config;
use smooth_core::span::{self, Display};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;
use windows::core::*;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::UI::Shell::PropertiesSystem::*;

/// What Wallpaper Engine is to open, and where.
type Opens = Vec<(String, String)>;

fn film(file: &Path) -> Option<(f32, f32)> {
    // System.Video.FrameWidth and FrameHeight.
    let key = |pid| PROPERTYKEY { fmtid: GUID::from_u128(0x64440491_4c8b_11d1_8b70_080036b11a03), pid };
    unsafe {
        let s: IPropertyStore = SHGetPropertyStoreFromParsingName(&HSTRING::from(file), None, GPS_DEFAULT).ok()?;
        let side = |pid| u32::try_from(&s.GetValue(&key(pid)).ok()?).ok().filter(|n| *n > 0).map(|n| n as f32);
        Some((side(3)?, side(4)?))
    }
}
fn read(project: &Path, scene: bool, film_file: Option<&str>) -> Option<(f32, f32)> {
    if !scene {
        return film(&project.with_file_name(film_file?));
    }
    let view = &crate::scene::inside(project)?["general"]["orthogonalprojection"];
    let side = |k: &str| view[k].as_f64().map(|n| n as f32).filter(|n| *n >= 16.0);
    Some((side("width")?, side("height")?))
}
/// How large a scene or film is, in its own units; pages of the web and scenes in depth have no size. Each is read once
/// and again when its file is another one.
pub fn size(project: &Path) -> Option<(f32, f32)> {
    type Known = HashMap<PathBuf, (Option<SystemTime>, Option<(f32, f32)>)>;
    static KNOWN: Mutex<Option<Known>> = Mutex::new(None);
    let v = json(project)?;
    let scene = v["type"].as_str()?.eq_ignore_ascii_case("scene");
    let file = if scene { "scene.pkg" } else { v["file"].as_str()? };
    let when = std::fs::metadata(project.with_file_name(file)).and_then(|m| m.modified()).ok();
    if let Some(k) = KNOWN.lock().unwrap().as_ref().and_then(|k| k.get(project)).filter(|k| k.0 == when) {
        return k.1;
    }
    let size = read(project, scene, v["file"].as_str());
    KNOWN.lock().unwrap().get_or_insert_default().insert(project.into(), (when, size));
    size
}
fn json(file: &Path) -> Option<Value> {
    serde_json::from_str(std::fs::read_to_string(file).ok()?.trim_start_matches('\u{feff}')).ok()
}

/// The displays with the names Windows has for them, from which their EDID is found too.
fn displays() -> Option<(Vec<String>, Vec<Display>)> {
    let all = crate::wallpaper::screens();
    let one = |(name, r): &(String, (i32, i32, i32, i32))| {
        let mut n = name.split('#');
        let (kind, port) = (n.nth(1)?, n.next()?);
        let mm = span::edid(&util::reg_bytes(HKEY_LOCAL_MACHINE, &format!(r"SYSTEM\CurrentControlSet\Enum\DISPLAY\{kind}\{port}\Device Parameters"), "EDID")?)?;
        // One that was turned on its side still says how it was made.
        let mm = if (r.2 > r.3) == (mm.0 > mm.1) { mm } else { (mm.1, mm.0) };
        Some(Display { x: r.0, px: (r.2 as u32, r.3 as u32), mm })
    };
    let d = all.iter().map(one).collect::<Option<_>>()?;
    Some((all.into_iter().map(|a| a.0).collect(), d))
}
/// How each display is to show its part of this one, if it is wide enough. Films are left out: whether Wallpaper Engine
/// places them the way it places scenes is not known.
fn spread(id: &str, project: &Path, gap: f32, config: &Value, user: &str) -> Option<Vec<(String, Map<String, Value>)>> {
    if !json(project)?["type"].as_str()?.eq_ignore_ascii_case("scene") {
        return None;
    }
    let size = size(project)?;
    let (names, displays) = displays()?;
    let places = span::places(config, user, &names)?;
    let parts = span::parts(&displays, gap, size)?;
    let mut out: Vec<_> = places.into_iter().zip(parts.iter().zip(&displays).map(|(p, d)| span::free(p, d.px, size))).collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    for (place, set) in &mut out {
        for (k, v) in span::own(config, user, id, place) {
            set.entry(k).or_insert(v);
        }
    }
    Some(out)
}

/// Pages that draw one scene over two displays want to know which one they are on: the number of each, and its name there.
pub fn sides(project: &str) -> Vec<(String, &'static str)> {
    let find = || {
        let page = json(Path::new(project))?;
        let known = page["general"]["properties"]["display"]["options"].as_array()?;
        if !["main", "left"].iter().all(|n| known.iter().any(|o| o["value"] == *n)) {
            return None;
        }
        let (config, user) = crate::wallpaper::engine_config();
        let (names, displays) = displays()?;
        let places = span::places(&serde_json::from_str(config.trim_start_matches('\u{feff}')).ok()?, &user, &names)?;
        let two = displays.len() == 2 && displays.iter().any(|d| d.x < 0);
        let side = |x: i32| if !two { "single" } else if x < 0 { "left" } else { "main" };
        Some(places.iter().zip(&displays).map(|(p, d)| (p.trim_start_matches("Monitor").to_string(), side(d.x))).collect())
    };
    find().unwrap_or_default()
}

/// What to open where for this project.json, which may be a preset of ours, and which of them stands for all: one part
/// for each display if the user wants that and it is wide enough, or else the same at each of `at`.
pub fn opens(file: &str, at: &[String]) -> (String, Opens) {
    let plain = |f: String| (f.clone(), at.iter().map(|a| (a.clone(), f.clone())).collect());
    let folder = crate::wallpaper::folder_of(file);
    let found = span::id_of(&folder).zip(crate::wallpaper::workshop());
    let Some((id, (workshop, mine))) = found else { return plain(file.into()) };
    let look = Config::load(&util::data_dir().join("config.toml")).look;
    let itself = workshop.join(id).join("project.json");
    // Parts of a time when they were wanted.
    let whole = if folder == id || folder == span::folder(id, None) { file.to_string() } else { crate::wallpaper::calm(&itself.to_string_lossy()) };
    if !look.across {
        return plain(whole);
    }
    parts(id, &itself, &mine, &whole, look.across_gap).unwrap_or_else(|| plain(whole))
}
fn parts(id: &str, itself: &Path, mine: &Path, whole: &str, gap: f32) -> Option<(String, Opens)> {
    let (config, user) = crate::wallpaper::engine_config();
    let config = serde_json::from_str(config.trim_start_matches('\u{feff}')).ok()?;
    let spread = spread(id, itself, gap, &config, &user)?;
    let mut project = json(itself)?;
    let title = project["title"].as_str().unwrap_or(id).to_string();
    let calm = json(Path::new(whole)).and_then(|p| p["preset"].as_object().cloned()).unwrap_or_default();
    let mut out = vec![];
    for (place, set) in spread {
        let mut all = calm.clone();
        // What the user has changed of the preset without clocks counts as well.
        all.extend(span::own(&config, &user, &span::folder(id, None), &place));
        all.extend(set);
        project["title"] = format!("{title} ({place})").into();
        let text = smooth_core::widgets::preset(&project, id, &all.into_iter().collect::<Vec<_>>());
        let to = mine.join(span::folder(id, Some(&place))).join("project.json");
        if std::fs::read_to_string(&to).ok().as_deref() != Some(&text) {
            std::fs::create_dir_all(to.parent()?).and_then(|_| std::fs::write(&to, &text)).inspect_err(|e| eprintln!("wallpaper: no part of it: {e}")).ok()?;
        }
        out.push((place, to.to_string_lossy().into_owned()));
    }
    Some((out.first()?.1.clone(), out))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "looks at this computer"]
    fn which_side_each_display_is() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        for l in crate::wallpaper::engine_has().iter().filter(|l| l.ours()) {
            println!("{} {:?}", l.title, sides(&l.project));
        }
    }
    /// `--ignored --nocapture`: the size of each one on this computer, and how the displays would share it. Writes nothing.
    #[test]
    #[ignore = "looks at this computer"]
    fn which_are_wide_enough() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        let (config, user) = crate::wallpaper::engine_config();
        let config: Value = serde_json::from_str(config.trim_start_matches('\u{feff}')).unwrap();
        println!("{:?}", displays().map(|d| (span::places(&config, &user, &d.0), d.1)));
        let all = crate::wallpaper::engine_has();
        let t = std::time::Instant::now();
        let sizes: Vec<_> = all.iter().map(|l| size(Path::new(&l.project))).collect();
        println!("{} read in {:?}", all.len(), t.elapsed());
        let t = std::time::Instant::now();
        assert_eq!(all.iter().map(|l| size(Path::new(&l.project))).collect::<Vec<_>>(), sizes);
        println!("again in {:?}", t.elapsed());
        for (l, s) in all.iter().zip(&sizes) {
            let fits = displays().zip(*s).is_some_and(|(d, s)| span::parts(&d.1, 20.0, s).is_some());
            if fits {
                let id = crate::wallpaper::folder_of(&l.project);
                println!("{id} {:?} {} film {}\n    {:?}", s.unwrap(), l.title, l.film.is_some(), spread(&id, Path::new(&l.project), 20.0, &config, &user));
            }
        }
        println!("{} have a size", sizes.iter().flatten().count());
    }
}
