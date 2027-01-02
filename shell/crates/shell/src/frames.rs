//! Frames around the windows that GlazeWM has put side by side.
//!
//! One window of ours for each display, under all others: the frames only show in the gaps, over the wallpaper, so they
//! can never cover a menu, a dialog or a program, and there is no order to keep among windows. One for each program's
//! window would have to be put right under it again with every change of the front. It has no picture of its own size;
//! all frames of a display share two small ones.
use crate::app::App;
use crate::jobs::{Link, Msg};
use crate::win;
use vitral_compose::tiles::{Edging, Sheets};
use vitral_compose::Gfx;
use vitral_core::color::Color;
use vitral_core::glaze::{self, Dress};
use vitral_platform::tiles::{self as os, Change, Tile, Wish};
use vitral_platform::util::{hwnd, id, monitors, Monitor};
use std::collections::HashMap;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::ContainerVisual;

/// The form, the colour, and which graphics device it was painted with.
type Look = (u8, Color, u64, u8);

struct Display {
    m: Monitor,
    show: isize,
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    sheets: Sheets,
    edges: HashMap<isize, (Tile, Edging)>,
}
impl Drop for Display {
    fn drop(&mut self) {
        win::destroy(self.show);
    }
}
/// Clicks go through it, it never has the keyboard, and it is in no list of windows.
fn under(m: &Monitor) -> Result<isize> {
    unsafe {
        let ex = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED;
        let h = CreateWindowExW(ex, win::CLASS, w!(""), WS_POPUP, m.x, m.y, m.w, m.h, None, None, Some(GetModuleHandleW(None)?.into()), None)?;
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
        let on = BOOL(1);
        let _ = DwmSetWindowAttribute(h, DWMWA_EXCLUDED_FROM_PEEK, &on as *const _ as _, 4);
        // It covers the screen, but it is no full-screen program.
        let _ = SetPropW(h, w!("NonRudeHWND"), Some(HANDLE(1 as _)));
        Ok(id(h))
    }
}
impl Display {
    fn new(gfx: &Rc<Gfx>, m: Monitor, look: Look) -> Result<Display> {
        let sheets = Sheets::new(gfx, look.0, look.1, m.scale)?;
        let show = under(&m)?;
        let made = (|| {
            let c = &gfx.compositor;
            let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd(show), false)? };
            let root = c.CreateContainerVisual()?;
            target.SetRoot(&root)?;
            Result::Ok((target, root))
        })();
        let (_target, root) = made.inspect_err(|_| win::destroy(show))?;
        Ok(Display { m, show, _target, root, sheets, edges: HashMap::new() })
    }
    fn set(&mut self, gfx: &Gfx, all: &[Tile], moves: bool) -> Result<()> {
        let mine = |h: &isize| all.iter().find(|t| t.window == *h && t.monitor == self.m.id);
        let had = !self.edges.is_empty();
        let gone: Vec<isize> = self.edges.iter().filter(|(h, e)| mine(h).is_none_or(|t| t.at != e.0.at)).map(|e| *e.0).collect();
        for h in gone {
            if let Some((_, e)) = self.edges.remove(&h) {
                self.root.Children()?.Remove(&e.root)?;
            }
        }
        for t in all.iter().filter(|t| t.monitor == self.m.id) {
            match self.edges.get_mut(&t.window) {
                Some((_, e)) => e.light(t.lit, moves)?,
                None => {
                    let (l, u, r, b) = t.at;
                    let at = ((l - self.m.x) as f32, (u - self.m.y) as f32, (r - l) as f32, (b - u) as f32);
                    let e = Edging::new(gfx, &self.sheets, at, t.lit, moves)?;
                    self.root.Children()?.InsertAtTop(&e.root)?;
                    self.edges.insert(t.window, (*t, e));
                }
            }
        }
        let has = !self.edges.is_empty();
        if has && !had {
            unsafe {
                let _ = SetWindowPos(hwnd(self.show), Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW);
            }
        } else if had && !has {
            win::visible(self.show, false);
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct Frames {
    look: Option<Look>,
    displays: Vec<Display>,
    tiles: Vec<Tile>,
    /// GlazeWM leaves the room for the islands to us.
    pub room: bool,
}
impl Frames {
    fn wear(&mut self, gfx: &Rc<Gfx>, look: Option<Look>, moves: bool) {
        if self.look != look {
            self.look = look;
            self.again(gfx, moves);
        }
    }
    /// The displays are others now.
    pub fn again(&mut self, gfx: &Rc<Gfx>, moves: bool) {
        self.displays.clear();
        self.set(gfx, self.tiles.clone(), moves);
    }
    pub fn set(&mut self, gfx: &Rc<Gfx>, tiles: Vec<Tile>, moves: bool) {
        self.tiles = tiles;
        let Some(look) = self.look else { return };
        if self.tiles.iter().any(|t| !self.displays.iter().any(|d| d.m.id == t.monitor)) {
            for m in monitors().into_iter().filter(|m| self.tiles.iter().any(|t| t.monitor == m.id)) {
                if !self.displays.iter().any(|d| d.m.id == m.id) {
                    match Display::new(gfx, m, look) {
                        Ok(d) => self.displays.push(d),
                        Err(e) => eprintln!("frames: {e}"),
                    }
                }
            }
        }
        for d in &mut self.displays {
            if let Err(e) = d.set(gfx, &self.tiles, moves) {
                eprintln!("frames: {e}");
            }
        }
    }
}

impl App {
    /// GlazeWM and the frames get the look and the colour of now, if that is wanted.
    pub fn side_by_side(&mut self) {
        if self.run.trial || self.run.setup || self.run.hands_off {
            return;
        }
        let (t, skin, accent) = (self.st.cfg.tiling, self.st.cfg.look.skin, self.st.pal.accent);
        // The themes of Flow are dark: by day they need the accent as it was.
        vitral_platform::flow::wear(skin, if skin == vitral_core::config::Skin::Seasons { self.st.pal.glass } else { accent });
        let link: Link = self.link.clone();
        let dress = Dress { look: t.dress.then(|| (glaze::corners(skin).to_string(), accent.hex())) };
        os::want(Wish { frames: t.frames, dress }, move || link.post(Msg::Tiles));
        let look = t.frames.then(|| (skin as u8, accent, self.gfx.generation(), vitral_core::seasons::mood()));
        self.frames.wear(&self.gfx, look, !self.motion.reduced);
    }
    pub fn side_by_side_now(&mut self, c: Change) {
        match c {
            Change::Tiles(v) => self.frames.set(&self.gfx, v, !self.motion.reduced),
            Change::Room(on) => {
                self.frames.room = on;
                self.reserve();
            }
        }
    }
}

/// `--render tiles out.png [skin=] [accent=] [scale=] [wall=]`: three windows side by side, drawn into a picture.
pub fn sample(args: &[String]) -> Result<()> {
    use vitral_compose::tiles::sheet;
    use vitral_platform::image::{load, save_png, Pixels};
    let val = |f: &str| args.iter().find_map(|a| a.strip_prefix(f)?.strip_prefix('='));
    let k: f32 = val("scale").and_then(|v| v.parse().ok()).unwrap_or(1.0);
    let look = val("skin").map_or(0, |s| ["orbit", "cockpit", "eclipse", "seasons"].iter().position(|n| *n == s).unwrap_or(0) as u8);
    let accent = val("accent").and_then(Color::parse).unwrap_or(vitral_core::color::rgb(0xf0a24c));
    vitral_core::seasons::pose(val("mood"));
    let (w, h) = (1280usize, 760usize);
    let mut px: Vec<u8> = [16, 11, 10, 255].repeat(w * h);
    if let Some(p) = val("wall").and_then(|f| load(f, 4096).ok()) {
        for (i, c) in px.chunks_exact_mut(4).enumerate() {
            let (x, y) = (i % w * p.w as usize / w, i / w * p.h as usize / h);
            c.copy_from_slice(&p.bgra[(y * p.w as usize + x) * 4..][..4]);
        }
    }
    let at = |v: f32| (v * k).round() as i32;
    let (g, mid) = (at(12.0), w as i32 * 3 / 5);
    let boxes = [(g, at(40.0), mid, h as i32 - g, true), (mid + g, at(40.0), w as i32 - g, h as i32 / 2, false), (mid + g, h as i32 / 2 + g, w as i32 - g, h as i32 - g, false)];
    for (l, t, r, b, lit) in boxes {
        let s = sheet(look, lit, accent, k);
        let (e, i, n) = (s.reach as i32, s.inset as i32, s.side as i32);
        let from = |v: i32, long: i32| if v < i { v } else if v >= long - i { n - (long - v) } else { i };
        for y in (t - e).max(0)..(b + e).min(h as i32) {
            for x in (l - e).max(0)..(r + e).min(w as i32) {
                let (sx, sy) = (from(x - l + e, r - l + 2 * e), from(y - t + e, b - t + 2 * e));
                let c = &s.px[((sy * n + sx) * 4) as usize..][..4];
                let to = &mut px[(y as usize * w + x as usize) * 4..][..3];
                for (to, v) in to.iter_mut().zip(c) {
                    *to = (*v as u32 + *to as u32 * (255 - c[3] as u32) / 255).min(255) as u8;
                }
            }
        }
    }
    // The windows lie over all of it.
    let round = [8.0, 0.0, 4.0, 8.0][look as usize] * k;
    for (l, t, r, b, lit) in boxes {
        for (y, x) in (t..b).flat_map(|y| (l..r).map(move |x| (y, x))) {
            let side = |v: i32, a: i32, b: i32| (a as f32 + round - v as f32 - 0.5).max(v as f32 + 0.5 - b as f32 + round).max(0.0);
            let a = (round - side(x, l, r).hypot(side(y, t, b)) + 0.5).clamp(0.0, 1.0);
            let c: [u8; 3] = if y < t + at(30.0) { [44, 38, 36] } else if lit { [30, 25, 24] } else { [27, 23, 22] };
            let to = &mut px[(y as usize * w + x as usize) * 4..][..3];
            to.iter_mut().zip(c).for_each(|(to, v)| *to = (*to as f32 + (v as f32 - *to as f32) * if round > 0.0 { a } else { 1.0 }) as u8);
        }
    }
    save_png(std::path::Path::new(args.get(1).map_or("tiles.png", |s| s)), &Pixels { w: w as u32, h: h as u32, bgra: px })
}
