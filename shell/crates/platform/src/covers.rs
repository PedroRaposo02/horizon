//! Our own wallpapers bring a sharp picture of themselves for each of the two displays (`wallpapers/build.mjs`). It is
//! what the picker shows until Wallpaper Engine has read the page, and tells whether the page can be seen by now.
use crate::image::{self, Pixels};
use crate::wallpaper::{far, screens};
use std::path::{Path, PathBuf};

/// What a display is called in those pages, by where it begins; `all`: where each begins.
pub(crate) fn side(x: i32, all: &[i32]) -> &'static str {
    match () {
        _ if all.len() != 2 || all.iter().all(|x| *x >= 0) => "single",
        _ if x < 0 => "left",
        _ => "main",
    }
}
fn file(project: &str, x: i32, all: &[i32]) -> Option<PathBuf> {
    let f = Path::new(project).with_file_name(format!("cover-{}.jpg", side(x, all)));
    f.is_file().then_some(f)
}
/// The picture of this wallpaper for the display that begins there.
pub fn cover(project: &str, x: i32) -> Option<String> {
    let all: Vec<i32> = screens().iter().map(|s| s.1 .0).collect();
    Some(file(project, x, &all)?.to_string_lossy().into_owned())
}

fn little(p: &Pixels) -> Pixels {
    p.shrink(64, 36)
}
/// Is it more like the first of these than like any other? The page moves, so it is never quite the same.
fn like(p: &Pixels, cover: &Pixels, others: &[&Pixels]) -> bool {
    let d = far(p, cover);
    others.iter().all(|o| d < far(p, o))
}
struct One {
    at: (i32, i32, i32, i32),
    cover: Pixels,
    /// What was there before.
    first: Option<Pixels>,
}
pub(crate) struct Covers(Vec<One>);
impl Covers {
    /// Only if there is one for every display.
    pub fn of(project: &str) -> Option<Covers> {
        let screens = screens();
        let all: Vec<i32> = screens.iter().map(|s| s.1 .0).collect();
        let one = |at: (i32, i32, i32, i32)| {
            let cover = little(&image::load(&file(project, at.0, &all)?.to_string_lossy(), 0).ok()?);
            Some(One { at, cover, first: shot(at) })
        };
        Some(Covers(screens.iter().map(|s| one(s.1)).collect::<Option<Vec<_>>>()?)).filter(|c| !c.0.is_empty())
    }
    fn shows(&self, n: usize) -> bool {
        let Some(now) = shot(self.0[n].at) else { return false };
        // A page is black at first, and may show the part of another display for a moment.
        let black = Pixels { w: 1, h: 1, bgra: vec![0, 0, 0, 255] };
        let black = Pixels { bgra: black.bgra.repeat((now.w * now.h) as usize), ..now.clone() };
        let rest = self.0.iter().enumerate().filter(|o| o.0 != n).map(|o| &o.1.cover);
        like(&now, &self.0[n].cover, &rest.chain(&self.0[n].first).chain([&black]).collect::<Vec<_>>())
    }
    /// Every display has its part of the new one.
    pub fn there(&self) -> bool {
        (0..self.0.len()).all(|n| self.shows(n))
    }
    fn at_home(&self) -> Option<usize> {
        self.0.iter().position(|o| (o.at.0, o.at.1) == (0, 0))
    }
    pub fn main(&self) -> bool {
        self.at_home().is_some_and(|n| self.shows(n))
    }
    /// Is there at least something else on the main display? The user may have set the page so that it looks different.
    pub fn changed(&self) -> bool {
        let one = self.at_home().map(|n| &self.0[n]);
        one.and_then(|o| Some(far(o.first.as_ref()?, &shot(o.at)?) > 8)).unwrap_or(false)
    }
}
fn shot((x, y, w, h): (i32, i32, i32, i32)) -> Option<Pixels> {
    unsafe { crate::lock::shot_of(x, y, w, h, false) }.ok().map(|p| little(&p))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_display_has_its_own() {
        assert_eq!([side(0, &[0, -1920]), side(-1920, &[0, -1920])], ["main", "left"]);
        assert_eq!([side(0, &[0]), side(1920, &[0, 1920]), side(-1, &[0, -1, 5])], ["single"; 3]);
    }
    /// With the pictures of this repository: none is taken for another one, for the other part or for a black page.
    #[test]
    fn a_page_is_known_by_its_cover() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        let ready = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../wallpapers/ready");
        let mut all = vec![];
        for n in ["blackhole", "nebula", "galaxy", "aurora"] {
            for d in ["main", "left"] {
                let f = ready.join(format!("horizon-{n}")).join(format!("cover-{d}.jpg"));
                all.push(little(&image::load(&f.to_string_lossy(), 0).unwrap()));
            }
        }
        all.push(Pixels { w: 64, h: 36, bgra: [0, 0, 0, 255].repeat(64 * 36) });
        for (i, cover) in all.iter().enumerate().take(8) {
            let others: Vec<_> = all.iter().enumerate().filter(|o| o.0 != i).map(|o| o.1).collect();
            println!("{i}: the nearest other is {} away", others.iter().map(|o| far(cover, o)).min().unwrap());
            // Darker by a tenth, as if it had moved on.
            let now = Pixels { bgra: cover.bgra.iter().map(|v| (*v as u32 * 9 / 10) as u8).collect(), ..cover.clone() };
            assert!(like(&now, cover, &others), "{i}");
            for o in &all {
                assert!(o == cover || !like(o, cover, &others), "{i}");
            }
        }
    }
}
