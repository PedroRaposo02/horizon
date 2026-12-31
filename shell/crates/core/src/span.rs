//! One wallpaper of Wallpaper Engine over all displays, in millimetres: which are wide enough, and which part of it each
//! display shows. Everything here is said in the wallpaper's own units, counted from its left upper corner.
use serde_json::{json, Map, Value};

/// At least so much of the wallpaper is still seen when it fills the desk. On a desk of 2.86 : 1 this takes 21:9 (17% is
/// cut off) and two screens of 16:9 side by side (20%), and leaves out 16:9 (38%) and three screens (46%).
const KEEP: f32 = 0.75;
/// No more than so many pixels, along one side, for one point of the wallpaper. Measured on the display with the largest
/// pixels: on a finer one the same point is just as large.
const BLUR: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Display {
    /// Its left edge on the desktop of Windows, which says only what stands beside what.
    pub x: i32,
    pub px: (u32, u32),
    pub mm: (f32, f32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The part for each of the displays, or `None` if this wallpaper is better off once on every one. They stand side by
/// side with their lower edges level and `gap` mm between the pictures; the wallpaper fills all of it from its middle.
pub fn parts(all: &[Display], gap: f32, size: (f32, f32)) -> Option<Vec<Part>> {
    let fine = |d: &Display| d.mm.0 > 0.0 && d.mm.1 > 0.0 && d.px.0 > 0 && d.px.1 > 0;
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by_key(|i| all[*i].x);
    // One above the other is another desk than this.
    let beside = order.windows(2).all(|p| all[p[0]].x + all[p[0]].px.0 as i32 <= all[p[1]].x);
    if all.len() < 2 || !all.iter().all(fine) || !beside || size.0 <= 0.0 || size.1 <= 0.0 {
        return None;
    }
    let w = all.iter().map(|d| d.mm.0).sum::<f32>() + gap * (all.len() - 1) as f32;
    let h = all.iter().map(|d| d.mm.1).fold(0.0, f32::max);
    let (desk, own) = (w / h, size.0 / size.1);
    let per_mm = (size.0 / w).min(size.1 / h);
    let coarse = all.iter().map(|d| d.px.0 as f32 / d.mm.0).fold(f32::MAX, f32::min);
    if (desk / own).min(own / desk) < KEEP || coarse / per_mm > BLUR {
        return None;
    }
    let (left, top) = ((size.0 - w * per_mm) / 2.0, (size.1 - h * per_mm) / 2.0);
    let mut out = vec![Part { x: 0.0, y: 0.0, w: 0.0, h: 0.0 }; all.len()];
    let mut x = 0.0;
    for i in order {
        let (dw, dh) = all[i].mm;
        out[i] = Part { x: left + x * per_mm, y: top + (h - dh) * per_mm, w: dw * per_mm, h: dh * per_mm };
        x += dw + gap;
    }
    Some(out)
}

/// The settings that make Wallpaper Engine show this part of a scene on a display of so many pixels: its alignment
/// "Free" with position and zoom. It shows `(2 - zoom)^4` units for each pixel, and the position runs from a scene
/// that has just left the display on the one side (0) to one that has just left it on the other (100%).
/// Only its names are in its own documentation. How it counts was read by others, for 2.8.42:
/// https://github.com/kabegame/kabegame/blob/main/.claude/plans/wpe-import/3-scene/rea-render-size.md
pub fn free(p: &Part, px: (u32, u32), size: (f32, f32)) -> Map<String, Value> {
    let per_px = p.w / px.0 as f32;
    let (w, h) = (px.0 as f32 * per_px, px.1 as f32 * per_px);
    // Pixels are not always quite square; what differs is shared out above and below.
    let y = p.y + (p.h - h) / 2.0;
    let set = json!({"alignment": 4, "alignmentfliph": false, "alignmentz": 100.0 * (2.0 - per_px.powf(0.25)),
        "alignmentx": 100.0 * (size.0 - p.x) / (size.0 + w), "alignmenty": 100.0 * (size.1 - y) / (size.1 + h),
        // Each display would shift its part by where the mouse is on it.
        "cameraparallax": false});
    set.as_object().cloned().unwrap_or_default()
}

/// How large a display says it is, in mm, from its EDID.
pub fn edid(b: &[u8]) -> Option<(f32, f32)> {
    let d = b.get(54..72)?;
    // The first timing says it in mm; it is something else if it has no clock.
    let mm = (d[12] as u32 | (d[14] as u32 & 0xf0) << 4, d[13] as u32 | (d[14] as u32 & 0x0f) << 8);
    let cm = (b[21] as u32 * 10, b[22] as u32 * 10);
    let is = |v: (u32, u32)| v.0 > 0 && v.1 > 0;
    [mm, cm].into_iter().zip([d[0] != 0 || d[1] != 0, true]).find(|(v, ok)| *ok && is(*v)).map(|(v, _)| (v.0 as f32, v.1 as f32))
}

fn user<'a>(config: &'a Value, name: &str) -> &'a Value {
    let some = || config.as_object()?.values().find(|u| u["general"]["wallpaperconfig"].is_object());
    config.get(name).or_else(some).unwrap_or(&Value::Null)
}
/// What Wallpaper Engine calls these displays, given by the names Windows has for them. `None` if they are not each on
/// their own there: a group is one place that it draws on, and it knows nothing about millimetres.
pub fn places(config: &Value, name: &str, devices: &[String]) -> Option<Vec<String>> {
    let general = &user(config, name)["general"];
    let set = &general["wallpaperconfig"];
    if set["layout"].as_i64().unwrap_or(0) != 0 || set["profile"]["groups"].as_object().is_some_and(|g| !g.is_empty()) {
        return None;
    }
    let same = |s: &str| s.replace('\\', "/").to_lowercase();
    let map = general["user"]["monitormap"].as_object()?;
    let mut out: Vec<String> = vec![];
    for d in devices {
        let at = map.iter().find(|(k, _)| same(k) == same(d))?.1["location"].as_u64()?;
        let at = format!("Monitor{at}");
        if out.contains(&at) {
            return None;
        }
        out.push(at);
    }
    Some(out)
}
/// What the user has changed of the wallpaper in this folder for this place.
pub fn own(config: &Value, name: &str, folder: &str, place: &str) -> Map<String, Value> {
    let within = format!("/{folder}/");
    let all = user(config, name)["wproperties"].as_object();
    all.into_iter().flatten().find(|(file, _)| file.replace('\\', "/").contains(&within)).and_then(|(_, at)| at[place].as_object().cloned()).unwrap_or_default()
}

/// The folder of our preset of the wallpaper `id` for one place; `id` alone is the preset for all of them.
pub fn folder(id: &str, place: Option<&str>) -> String {
    place.map_or(format!("vitral-{id}"), |p| format!("vitral-{id}-{p}"))
}
/// Which wallpaper of the workshop is in this folder, be it itself or a preset of ours.
pub fn id_of(folder: &str) -> Option<&str> {
    let id = folder.strip_prefix("vitral-").map_or(folder, |f| f.split('-').next().unwrap_or(f));
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    const DESK: [Display; 2] = [Display { x: 0, px: (1920, 1080), mm: (597.0, 336.0) }, Display { x: -1920, px: (1920, 1080), mm: (344.0, 194.0) }];

    /// What Wallpaper Engine shows with these, as the notes linked above have it: left, top, width, height.
    fn shows(set: &Map<String, Value>, px: (u32, u32), size: (f32, f32)) -> [f32; 4] {
        let v = |k: &str| set[k].as_f64().unwrap() as f32 * 0.01;
        let axis = |scene: f32, window: f32, a: f32| {
            let (near, far) = (scene - a * (window + scene), scene - (1.0 - a) * (window + scene));
            let more = (scene - near - far) * ((2.0 - v("alignmentz")).powi(4) - 1.0).max(-0.99);
            let near = near - more * a;
            (near, scene - (far - more * (1.0 - a)) - near)
        };
        let (x, y) = (axis(size.0, px.0 as f32, v("alignmentx")), axis(size.1, px.1 as f32, v("alignmenty")));
        [x.0, y.0, x.1, y.1]
    }
    #[test]
    fn both_parts_have_real_sizes() {
        for size in [(3840.0, 1080.0), (7680.0, 2160.0), (5120.0, 2160.0), (7614.0, 3238.0)] {
            let p = parts(&DESK, 20.0, size).unwrap();
            let (main, side) = (p[0], p[1]);
            let mm = main.w / 597.0;
            assert!((side.w / 344.0 - mm).abs() < 0.001 && (main.h / 336.0 - mm).abs() < 0.001);
            assert!((main.x - (side.x + side.w) - 20.0 * mm).abs() < 0.1, "what the edges hide is left out");
            assert!((main.y + main.h - side.y - side.h).abs() < 0.1, "level below");
            assert!((side.x + main.x + main.w - size.0).abs() < 0.5 && side.x > -0.1 && main.y > -0.1, "{p:?}");
        }
    }
    #[test]
    fn free_alignment_shows_that_part() {
        for size in [(3840.0, 1080.0), (7680.0, 2160.0), (2560.0, 1080.0)] {
            for (p, d) in parts(&DESK, 20.0, size).unwrap().iter().zip(&DESK) {
                let got = shows(&free(p, d.px, size), d.px, size);
                // The panels are not exactly 16:9: half a millimetre.
                let most = 0.6 * p.w / d.mm.0;
                for (got, want) in got.iter().zip([p.x, p.y, p.w, p.h]) {
                    assert!((got - want).abs() < most, "{got} {want} {p:?}");
                }
            }
        }
    }
    #[test]
    fn only_wide_ones_that_stay_sharp() {
        let is = |w: f32, h: f32| parts(&DESK, 20.0, (w, h)).is_some();
        assert!(is(3840.0, 1080.0) && is(2560.0, 1080.0) && is(3440.0, 1440.0) && is(7614.0, 3238.0));
        assert!(!is(3840.0, 2160.0) && !is(6000.0, 3375.0), "a third of it would be gone");
        assert!(!is(5760.0, 1080.0), "made for three");
        assert!(!is(1920.0, 819.0) && !is(770.0, 370.0), "too small");
        assert!(!is(0.0, 0.0));
        assert_eq!(parts(&DESK[..1], 20.0, (3840.0, 1080.0)), None);
        assert_eq!(parts(&[DESK[0], Display { x: 0, ..DESK[1] }], 20.0, (3840.0, 1080.0)), None, "one above the other");
    }
    #[test]
    fn a_display_says_its_size() {
        let mut b = vec![0u8; 128];
        (b[21], b[22]) = (60, 34);
        assert_eq!(edid(&b), Some((600.0, 340.0)));
        b[54] = 1;
        b[66..69].copy_from_slice(&[0x55, 0x50, 0x21]);
        assert_eq!(edid(&b), Some((597.0, 336.0)));
        assert!(edid(&b[..60]).is_none() && edid(&[0; 128]).is_none());
    }
    fn config(layout: i32, groups: &str) -> Value {
        let text = r##"{"?v":1,"me":{"general":{"wallpaperconfig":{"layout":LAYOUT,"profile":GROUPS},"user":{"monitormap":{
            "//?/DISPLAY#HPN3942#5&1#{e}":{"location":0},"//?/DISPLAY#BOE08DF#4&2#{e}":{"location":1},"//?/DISPLAY#OLD#5&1#{e}":{"location":0}}}},
            "wproperties":{"C:/w/77/scene.pkg":{"Monitor0":{"volume":0}}}}}"##;
        serde_json::from_str(&text.replace("LAYOUT", &layout.to_string()).replace("GROUPS", groups)).unwrap()
    }
    #[test]
    fn finds_the_places_of_the_displays() {
        let of = |c: &Value, d: &[&str]| places(c, "me", &d.iter().map(|d| format!(r"\\?\display#{d}#{{e}}")).collect::<Vec<_>>());
        let c = config(0, "null");
        assert_eq!(of(&c, &["BOE08DF#4&2", "hpn3942#5&1"]), Some(vec!["Monitor1".into(), "Monitor0".into()]));
        assert_eq!(of(&c, &["OLD#5&1", "hpn3942#5&1"]), None, "two in one place");
        assert_eq!(of(&c, &["BOE08DF#4&2", "NEW#1"]), None);
        assert_eq!(of(&config(1, "null"), &["BOE08DF#4&2"]), None);
        assert_eq!(of(&config(0, r#"{"groups":{"group_1":{}}}"#), &["BOE08DF#4&2"]), None);
        assert_eq!(places(&Value::Null, "me", &["a".into()]), None);
        assert_eq!(own(&c, "me", "77", "Monitor0")["volume"], 0);
        assert!(own(&c, "me", "77", "Monitor1").is_empty() && own(&c, "me", "7", "Monitor0").is_empty());
    }
    #[test]
    fn presets_lead_back_to_the_wallpaper() {
        for f in ["77".into(), folder("77", None), folder("77", Some("Monitor1"))] {
            assert_eq!(id_of(&f), Some("77"));
        }
        assert!(["horizon-ember", "vitral-", "", "vitral-..-1", "7a"].iter().all(|f| id_of(f).is_none()));
    }
}
