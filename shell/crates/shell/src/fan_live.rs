//! What moves in the fan of wallpapers: the film in the middle, and next to it the small moving pictures that come with
//! wallpapers of Wallpaper Engine. Only while the fan is open and rests; everything ends with `Show`.
use vitral_compose::fan::{Loader, Pic};
use vitral_platform::film::Film;
use vitral_platform::gif::Gif;
use vitral_platform::util::thread;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;

/// Small ones that move at the same time, and how far from the middle.
pub const SMALL: usize = 4;
pub const REACH: usize = 5;
/// Not more pictures than one in this time, for all of them together.
pub const PACE: Duration = Duration::from_millis(33);

/// What it is of, and its file.
type Of = (String, String);
type Wake = Arc<dyn Fn() + Send + Sync>;
#[derive(Default)]
struct Shared {
    /// Which film is wanted, and that one once it is open.
    film: Mutex<(Option<Of>, Option<Film>)>,
    fresh: Mutex<Vec<(String, Pic)>>,
}
pub struct Show {
    load: Loader,
    wake: Wake,
    all: Arc<Shared>,
    film: Option<Of>,
    canvas: Option<(String, Pic, ID3D11Texture2D)>,
    room: (u32, u32),
    small: Vec<Of>,
    /// Tells the thread with the small ones that others are wanted.
    rest: Arc<AtomicBool>,
}
impl Show {
    /// `room`: how large a film can get. `wake`: there is something new for `take`.
    pub fn new(load: Loader, room: (u32, u32), wake: impl Fn() + Send + Sync + 'static) -> Show {
        Show { load, wake: Arc::new(wake), all: Default::default(), film: None, canvas: None, room, small: vec![], rest: Default::default() }
    }
    /// These, and nothing else.
    pub fn want(&mut self, film: Option<Of>, small: Vec<Of>) {
        if film != self.film {
            self.film = film;
            // Taken out first: closing a player takes a moment, and nobody may wait for the lock meanwhile.
            let (_, old) = std::mem::replace(&mut *self.all.film.lock().unwrap(), (self.film.clone(), None));
            thread("walls film ends", move || drop(old));
            self.canvas = None;
            if let Some(of) = self.film.clone() {
                let (all, wake) = (self.all.clone(), self.wake.clone());
                thread("walls film", move || match Film::open(&of.1, move || wake()) {
                    Ok(f) => {
                        let mut to = all.film.lock().unwrap();
                        // Or it was opened too late, and ends here.
                        if to.0.as_ref() == Some(&of) {
                            to.1 = Some(f);
                        }
                    }
                    Err(e) => eprintln!("walls: {}: {e}", of.1),
                });
            }
        }
        if small != self.small {
            self.small = small;
            self.rest.store(true, Relaxed);
            self.rest = Default::default();
            if !self.small.is_empty() {
                let (list, load, all, rest, wake) = (self.small.clone(), self.load.clone(), self.all.clone(), self.rest.clone(), self.wake.clone());
                thread("walls small", move || turn(list, &load, &all, &rest, &*wake));
            }
        }
    }
    pub fn wants(&self, of: &str) -> bool {
        self.film.iter().chain(&self.small).any(|o| o.0 == of)
    }
    /// The pictures that are new: whose, and whether it is a film.
    pub fn take(&mut self) -> Vec<(String, Pic, bool)> {
        let mut out: Vec<_> = std::mem::take(&mut *self.all.fresh.lock().unwrap()).into_iter().filter(|f| self.small.iter().any(|s| s.0 == f.0)).map(|(k, p)| (k, p, false)).collect();
        let film = self.all.film.lock().unwrap();
        let (Some(of), Some(f)) = &*film else { return out };
        if !f.fresh() {
            return out;
        }
        if self.canvas.is_none() {
            let Some(size) = f.size() else { return out };
            let (w, h) = within(size, self.room);
            self.canvas = self.load.canvas(w, h).inspect_err(|e| eprintln!("walls: film: {e}")).ok().map(|(p, t)| (of.0.clone(), p, t));
        }
        if let Some((k, p, t)) = &self.canvas {
            match f.paint(t) {
                Ok(()) => out.push((k.clone(), p.clone(), true)),
                Err(e) => eprintln!("walls: film: {e}"),
            }
        }
        out
    }
}
impl Drop for Show {
    fn drop(&mut self) {
        self.want(None, vec![]);
    }
}
/// As large as it is needed to fill the room, and no larger than it is.
fn within((w, h): (u32, u32), room: (u32, u32)) -> (u32, u32) {
    let k = (room.0 as f32 / w as f32).max(room.1 as f32 / h as f32).min(1.0);
    ((w as f32 * k).round() as u32, (h as f32 * k).round() as u32)
}
/// All of them in one beat, so that the fan is drawn once for all.
fn turn(list: Vec<Of>, load: &Loader, all: &Shared, rest: &AtomicBool, wake: &dyn Fn()) {
    let mut on: Vec<_> = list.into_iter().filter_map(|(k, path)| Gif::open(&path).ok().map(|g| (k, g, Instant::now()))).collect();
    while !on.is_empty() && !rest.load(Relaxed) {
        let begun = Instant::now();
        let mut new = vec![];
        on.retain_mut(|(k, g, next)| {
            // Some have more pictures than are shown.
            let mut steps = 0;
            while *next <= begun && steps < 4 {
                match g.step() {
                    Ok(ms) => *next += Duration::from_millis(ms as u64),
                    Err(_) => return false,
                }
                steps += 1;
            }
            if *next < begun {
                *next = begun;
            }
            if steps > 0 {
                let p = g.now();
                new.extend(load.load(p.w, p.h, &p.bgra).ok().map(|p| (k.clone(), p)));
            }
            true
        });
        if rest.load(Relaxed) {
            break;
        }
        if !new.is_empty() {
            let mut to = all.fresh.lock().unwrap();
            to.retain(|f| !new.iter().any(|n| n.0 == f.0));
            to.append(&mut new);
            drop(to);
            wake();
        }
        std::thread::sleep(PACE.saturating_sub(begun.elapsed()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The wallpapers of this computer as they move in the fan, seen on both displays: `LIVE_OUT` gets the pictures.
    #[test]
    #[ignore]
    fn on_this_computer() {
        use vitral_compose::fan::{offscreen_view, Pane, Scene, Side, Sight, View};
        use vitral_core::color::Color;
        use vitral_core::desk::{parts, Screen};
        use vitral_core::fan::{Fan, HUB};
        use windows::Win32::System::WinRT::*;
        let out = std::env::var("LIVE_OUT").unwrap();
        let _queue = unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA }).unwrap() };
        let all = vitral_platform::wallpaper::engine_has();
        let film = all.iter().find(|l| l.film.is_some()).unwrap();
        let small: Vec<_> = all.iter().filter(|l| l.film.is_none() && l.picture.ends_with(".gif")).take(SMALL).collect();
        let gfx = vitral_compose::Gfx::new().unwrap();
        let main = Screen { x: 0, y: 0, w: 1920, h: 1080, mm: Some((597.0, 336.0)) };
        let desk = parts(&[main, Screen { x: -1920, mm: Some((344.0, 194.0)), ..main }], 0);
        for (n, p) in desk.iter().enumerate() {
            let v = View::new(Side::Bottom, desk[0].w, HUB, p.unit, (p.x, p.y, p.w, p.h));
            offscreen_view(&gfx, (1920, 1080), 1.0, Side::Bottom, HUB, Some(v), |put, shot| {
                let mut show = Show::new(put.clone(), (1920, 1080), || ());
                show.want(Some((film.project.clone(), film.film.clone().unwrap())), small.iter().map(|l| (l.project.clone(), l.picture.clone())).collect());
                let mut fan = Fan::new(13, false);
                (0..150).for_each(|_| fan.step(0.01));
                let (mut pics, mut counts) = (std::collections::HashMap::new(), std::collections::HashMap::<String, usize>::new());
                for t in 0..2 {
                    let until = Instant::now() + Duration::from_secs(3);
                    while Instant::now() < until {
                        for (k, p, _) in show.take() {
                            *counts.entry(k.clone()).or_default() += 1;
                            pics.insert(k, p);
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    let of = |i: usize| match i {
                        0 => Some(&film.project),
                        i => small.get(i.min(13 - i) - 1).map(|l| &l.project),
                    };
                    let panes = fan.panes().into_iter().map(|p| {
                        let pic = of(fan.item(p.at).unwrap()).and_then(|k| pics.get(k));
                        Pane { from: p.from, to: p.to, light: p.light, front: p.front, tint: Color::WHITE, sight: Sight { small: pic, full: None, sharp: 0.0, seen: 1.0 } }
                    });
                    let s = Scene { panes: panes.collect(), flood: None, lines: 1.0, melt: 0.0, accent: Color::WHITE, age: 0.0, there: 0.0, petals: vec![], words: [""; 3], hint: "", signs: [""; 2], writing: false };
                    std::fs::write(format!("{out}/live-{n}-{t}.bgra"), shot(&s)?).unwrap();
                }
                println!("display {n}: {:?}", counts.values());
                assert!(counts.contains_key(&film.project), "the film plays");
                Ok(())
            })
            .unwrap();
        }
    }
    #[test]
    fn a_film_is_no_larger_than_it_is_seen() {
        assert_eq!(within((3840, 2160), (1920, 1080)), (1920, 1080));
        assert_eq!(within((3440, 1440), (1920, 1080)), (2580, 1080));
        assert_eq!(within((1280, 720), (1920, 1080)), (1280, 720));
    }
}
