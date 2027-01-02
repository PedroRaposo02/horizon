//! Alt+Tab as a scene of the look. As the stained glass one it is a process of its own: the shell keeps the keyboard and
//! decides, and says over a pipe what there is; this one draws, and tells what the mouse did.
use crate::stained::{answer, clean, grab, lies, pump};
use crate::state::{Field, State};
use crate::views::scene;
use crate::win::{self, Button, Ev};
use vitral_compose::carousel::{self as draws, Paper, Scene, Stage};
use vitral_compose::{Bitmap, Gfx};
use vitral_core::carousel::{Card, Carousel, Pace, FOCUS, HOLE, PITCH, RING, STEP, WALL};
use vitral_core::color::{rgb, Color};
use vitral_core::config::{EclipseScene, Look, Skin};
use vitral_core::i18n::tr;
use vitral_core::{rect, Rect};
use vitral_motion::{Motion, Style};
use vitral_platform::image::Pixels;
use vitral_platform::util::{self, hwnd, thread, Monitor};
use std::collections::HashMap;
use std::io::BufRead;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::Desktop::DesktopWindowTarget;

/// The option this program is started with to be that process.
pub const FLAG: &str = "--scene";
/// To make a graphics device takes longer than anybody waits for Alt+Tab, so this process stays. It sleeps until it is told
/// something; this is only the longest sleep there is.
const REST: Duration = Duration::from_secs(86_400);

/// All there is to show.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Told {
    pub monitor: isize,
    pub skin: Skin,
    /// Which scene, in Eclipse.
    pub scene: EclipseScene,
    pub pace: Pace,
    /// The colour of light, 0xRRGGBB.
    pub lamp: u32,
    /// Of Seasons: two for each mood, the second by day.
    pub season: u8,
    pub font: String,
    pub chosen: usize,
    /// What was typed, and what is said if there is no window.
    pub words: String,
    pub empty: String,
    pub wins: Vec<Shown>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub key: isize,
    pub icon: String,
    pub name: String,
    /// What goes on in it.
    pub note: String,
}
impl Told {
    pub fn of(st: &State, motion: Motion, monitor: isize) -> Told {
        let own = st.sheet.as_ref().map(|s| s.1.hwnd);
        let wins = st.switch.iter().filter_map(|h| {
            let icon = if own == Some(*h) { format!("{}logo", crate::icons::SHOW) } else { st.owner.get(h).cloned().unwrap_or_default() };
            let note = st.doing(*h).map_or(String::new(), |d| format!("{}  {}", d.who, d.words).trim_end().into());
            Some(Shown { key: *h, icon, name: st.win(*h)?.title.clone(), note })
        });
        // Always light in the dark, also when the colours of the day are darker.
        let (l, c, h) = st.pal.accent.oklch();
        let day = st.cfg.look.skin == Skin::Seasons && !st.pal.dark;
        let lamp = if day { st.pal.accent } else { Color::from_oklch(l.max(0.78), c, h) };
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
        Told {
            monitor,
            skin: st.cfg.look.skin,
            scene: st.cfg.general.alt_tab_eclipse,
            pace: if motion.reduced { Pace::Still } else if motion.style == Style::Calm { Pace::Calm } else { Pace::Lively },
            lamp: byte(lamp.r) << 16 | byte(lamp.g) << 8 | byte(lamp.b),
            season: vitral_core::seasons::mood() * 2 + day as u8,
            font: st.cfg.look.font.clone(),
            chosen: st.selected,
            words: st.draft(Field::Filter).to_string(),
            empty: if st.switch.is_empty() { tr("No windows").into() } else { String::new() },
            wins: wins.collect(),
        }
    }
    fn kind(&self) -> usize {
        Carousel::kind(self.skin, self.scene)
    }
    /// `what`: `show`, or `ready` if it only may be shown soon.
    pub fn line(&self, what: &str) -> String {
        let mut s = format!("{what}\t{}\t{}\t{}\t{}\t{:06x}\t{}\t{}\t{}\t{}\t{}", self.monitor, self.skin as u8, self.scene as u8, self.pace as u8, self.lamp, self.season, clean(&self.font), self.chosen, clean(&self.words), clean(&self.empty));
        for w in &self.wins {
            s += &format!("\t{}\t{}\t{}\t{}", w.key, clean(&w.icon), clean(&w.name), clean(&w.note));
        }
        s
    }
    fn read(line: &str) -> Option<Told> {
        let mut p = line.split('\t').skip(1);
        let mut t = Told {
            monitor: p.next()?.parse().ok()?,
            skin: *Skin::ALL.get(p.next()?.parse::<usize>().ok()?)?,
            scene: *EclipseScene::ALL.get(p.next()?.parse::<usize>().ok()?)?,
            pace: *[Pace::Lively, Pace::Calm, Pace::Still].get(p.next()?.parse::<usize>().ok()?)?,
            lamp: u32::from_str_radix(p.next()?, 16).ok()?,
            season: p.next()?.parse().ok()?,
            font: p.next()?.into(),
            chosen: p.next()?.parse().ok()?,
            words: p.next()?.into(),
            empty: p.next()?.into(),
            wins: vec![],
        };
        while let (Some(k), Some(icon), Some(name), Some(note)) = (p.next(), p.next(), p.next(), p.next()) {
            t.wins.push(Shown { key: k.parse().ok()?, icon: icon.into(), name: name.into(), note: note.into() });
        }
        Some(t)
    }
    fn second(&self) -> [f32; 3] {
        let c = vitral_core::seasons::second(self.season / 2, self.season % 2 == 0);
        [c.r, c.g, c.b]
    }
    /// Letters and corners as the look has them.
    fn wear(&self, gfx: &Gfx) {
        let mut l = Look { font: self.font.clone(), ..Look::default() };
        self.skin.put_on(&mut l);
        l.wear();
        gfx.shared.set_family(&l.font);
    }
}

pub type Faces = HashMap<String, Option<Rc<Bitmap>>>;
enum In {
    Line(String),
    Icon(String, Option<Pixels>),
    End,
}

/// How much of the picture of a window has arrived, and of the large one.
type Seen = HashMap<isize, (f32, f32)>;
/// Where the picture of a window is, and how large the window is.
type Slot = (Rect, (f32, f32));

/// The windows on one screen, and what is drawn there.
struct Place {
    m: Monitor,
    show: isize,
    input: isize,
    /// The pictures of the windows need one of ours that is on the screen: a dot nobody can see.
    dot: isize,
    stage: Stage,
    _target: DesktopWindowTarget,
}
impl Place {
    fn new(gfx: &Rc<Gfx>, m: &Monitor, kind: usize) -> Result<Place> {
        let stage = Stage::new(gfx, m.id, kind, (m.w as u32, m.h as u32), m.scale, &crate::app::file("shaders"))?;
        let (show, input) = win::pair(m.x, m.y, m.w, m.h, true)?;
        unsafe {
            let target = gfx.compositor.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd(show), false)?;
            target.SetRoot(stage.visual())?;
            let ex = WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_TOPMOST;
            let dot = CreateWindowExW(ex, win::CLASS, w!(""), WS_POPUP, m.x, m.y, 1, 1, None, None, None, None)?;
            let _ = SetLayeredWindowAttributes(dot, COLORREF(0), 1, LWA_ALPHA);
            win::region(input, &[(0, 0, m.w, m.h, 0)]);
            Ok(Place { m: m.clone(), show, input, dot: util::id(dot), stage, _target: target })
        }
    }
    /// From here on the windows are seen.
    fn watch(&mut self) -> Result<()> {
        win::visible(self.dot, true);
        win::raise(self.dot);
        self.stage.watch(self.dot)
    }
    fn hide(&mut self) {
        for h in [self.show, self.input, self.dot] {
            win::visible(h, false);
        }
        self.stage.close();
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        self.hide();
        for h in [self.show, self.input, self.dot] {
            win::destroy(h);
        }
    }
}

/// One time it is open.
struct Open {
    s: Carousel,
    told: Told,
    seen: Seen,
    cards: Vec<Card>,
    /// Where the pointer was; it counts once it has moved.
    from: Option<(i32, i32)>,
    at: (i32, i32),
    buttons: Vec<(isize, Rect)>,
    pressed: Option<(isize, bool)>,
    /// Something else than a movement has changed.
    dirty: bool,
}
impl Open {
    fn new(told: &Told, m: &Monitor, at: (i32, i32)) -> Open {
        Open { s: Carousel::new(told.skin, told.pace, m.w as f32 / m.h as f32).with(told.scene), told: Told::default(), seen: HashMap::new(), cards: vec![], from: Some(at), at, buttons: vec![], pressed: None, dirty: true }
    }
    fn near(&self, m: &Monitor) -> Option<isize> {
        if self.from.is_some() || self.s.going() {
            return None;
        }
        // The button lies over the corner of its window.
        let u = m.h as f32;
        self.on_close().or_else(|| self.s.under(&self.cards, (self.at.0 as f32 - m.w as f32 / 2.0) / u, self.at.1 as f32 / u - 0.5))
    }
    fn on_close(&self) -> Option<isize> {
        self.buttons.iter().find(|b| b.1.contains(self.at.0 as f32, self.at.1 as f32)).map(|b| b.0)
    }
    fn tell(&mut self, t: Told) {
        self.s.show(&t.wins.iter().map(|w| w.key).collect::<Vec<_>>(), t.chosen);
        self.told = t;
        self.dirty = true;
    }
    /// The windows as they are now. `slot`: see `Slot`.
    fn pose(&mut self, slot: impl Fn(isize) -> Option<Slot>) {
        self.cards = self.s.cards(|k| slot(k).map_or(1.6, |s| (s.1 .0 / s.1 .1).clamp(0.45, 2.6)));
    }
    fn scene(&self, slot: impl Fn(isize) -> Option<Slot>, large: Option<Rect>, land: Option<Rect>) -> Scene {
        let s = &self.s;
        let front = self.cards.iter().find(|c| c.key == s.shown()).map_or(1.6, |c| c.right[0].hypot(c.right[1]) / c.down[1].max(0.01));
        let sky = s.sky(front);
        let aisle = s.skin != Skin::Eclipse || s.scene == EclipseScene::Aisle;
        let cards = self.cards.iter().map(|c| {
            let c = match land {
                Some(to) if s.going() && c.key == s.chosen => s.landed(*c, to),
                _ => *c,
            };
            let (seen, sharp) = self.seen.get(&c.key).copied().unwrap_or_default();
            let chosen = c.key == s.chosen;
            draws::Card {
                at: c.at,
                right: c.right,
                down: c.down,
                slot: slot(c.key).map(|s| s.0).unwrap_or_default(),
                seen,
                sharp: if chosen && large.is_some() { sharp } else { 0.0 },
                there: if s.going() && !chosen { c.there * (1.0 - 3.0 * s.grown()).max(0.0) } else { c.there },
                light: c.light,
                lit: c.lit,
                near: c.near,
            }
        });
        Scene {
            kind: Carousel::kind(s.skin, s.scene),
            cards: cards.collect(),
            open: s.open(),
            left: 1.0 - s.grown(),
            flow: s.flow,
            at: s.at,
            speed: s.speed,
            focus: FOCUS,
            lamp: rgb(self.told.lamp),
            hole: if s.skin == Skin::Seasons { self.told.second() } else if aisle { HOLE } else { sky.disc },
            world: if s.skin == Skin::Seasons { [(self.told.season / 2) as f32, (self.told.season % 2 == 0) as u8 as f32, 0.0, 0.0] } else if aisle { [STEP, WALL, RING, PITCH] } else { sky.more },
            large: large.unwrap_or_default(),
        }
    }
}

pub fn run(args: &[String]) -> Result<()> {
    unsafe { RoInitialize(RO_INIT_SINGLETHREADED)? };
    let _queue = unsafe { CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })? };
    let (tx, rx) = channel::<In>();
    let me = unsafe { GetCurrentThreadId() };
    let post = move |tx: &Sender<In>, i: In| {
        let _ = tx.send(i);
        unsafe {
            let _ = PostThreadMessageW(me, WM_NULL, WPARAM(0), LPARAM(0));
        }
    };
    let to = tx.clone();
    thread("orders", move || {
        for l in std::io::stdin().lock().lines().map_while(|l| l.ok()) {
            post(&to, In::Line(l));
        }
        post(&to, In::End);
    });
    // Windows takes some 35 ms for one icon of a store app.
    let (ask, asked) = channel::<String>();
    let asked = Arc::new(Mutex::new(asked));
    for _ in 0..3 {
        let (asked, to) = (asked.clone(), tx.clone());
        thread("icons", move || {
            unsafe {
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
            }
            loop {
                let Ok(k) = asked.lock().unwrap().recv() else { break };
                let p = crate::icons::load(&k);
                post(&to, In::Icon(k, p));
            }
        });
    }
    win::register()?;
    let gfx = Gfx::new()?;
    let all = util::monitors();
    let id = args.first().and_then(|a| a.parse::<isize>().ok());
    let m = all.iter().find(|m| Some(m.id) == id).or(all.iter().find(|m| m.primary)).or(all.first()).ok_or(Error::from(E_FAIL))?;
    // The screen and the look it will most likely be.
    let c = vitral_core::config::Config::load(&crate::app::file("config.toml"));
    serve(&gfx, Place::new(&gfx, m, Carousel::kind(c.look.skin, c.general.alt_tab_eclipse))?, &rx, &ask)
}

/// What is made ready while nobody knows yet whether it will be shown.
struct Ready {
    told: Told,
    /// The place it is for.
    n: usize,
    since: Instant,
}

fn serve(gfx: &Rc<Gfx>, first: Place, rx: &Receiver<In>, ask: &Sender<String>) -> Result<()> {
    let mut faces = Faces::new();
    // One for every screen, made while there is nothing else to do.
    let mut places = vec![first];
    let mut to_make: Vec<Monitor> = util::monitors().into_iter().filter(|m| m.id != places[0].m.id).collect();
    let mut open: Option<(usize, Open)> = None;
    let mut ready: Option<Ready> = None;
    let (mut last, mut raised) = (Instant::now(), Instant::now());
    let mut wait = None;
    loop {
        let busy = ready.as_ref().is_some_and(|r| places[r.n].stage.live.is_none());
        pump(if open.is_some() {
            wait
        } else if busy {
            None
        } else {
            Some(if ready.is_some() { Duration::from_millis(200) } else if to_make.is_empty() { REST } else { Duration::from_millis(400) })
        });
        let mut heard = false;
        for i in rx.try_iter() {
            heard = true;
            match i {
                In::End => return Ok(()),
                In::Icon(k, p) => {
                    faces.insert(k, p.map(|p| Bitmap::new(p.w, p.h, p.bgra)));
                    if let Some((_, o)) = &mut open {
                        o.dirty = true;
                    }
                }
                In::Line(l) if l.starts_with("show") || l.starts_with("ready") => {
                    let Some(t) = Told::read(&l) else { continue };
                    if faces.len() > 200 {
                        faces.clear();
                    }
                    for w in &t.wins {
                        if !faces.contains_key(&w.icon) {
                            faces.insert(w.icon.clone(), None);
                            let _ = ask.send(w.icon.clone());
                        }
                    }
                    let shows = l.starts_with("show");
                    if let Some((n, o)) = &mut open {
                        if shows && !o.s.going() && places[*n].m.id == t.monitor && Carousel::kind(o.s.skin, o.s.scene) == t.kind() {
                            o.tell(t);
                            continue;
                        }
                        // Again, before the last time was over. The picture of the screen is to be without it.
                        places[*n].hide();
                        open = None;
                        unsafe {
                            let _ = DwmFlush();
                        }
                    }
                    let fits = |r: &Ready| places[r.n].m.id == t.monitor && r.told.kind() == t.kind() && r.since.elapsed() < Duration::from_secs(1);
                    if !ready.as_ref().is_some_and(fits) {
                        if let Some(r) = ready.take() {
                            places[r.n].hide();
                        }
                        let n = match places.iter().position(|p| p.m.id == t.monitor) {
                            Some(n) => n,
                            None => {
                                let m = util::monitors().into_iter().find(|m| m.id == t.monitor).ok_or(E_FAIL)?;
                                to_make.retain(|o| o.id != m.id);
                                places.push(Place::new(gfx, &m, t.kind())?);
                                places.len() - 1
                            }
                        };
                        let p = &mut places[n];
                        p.stage.dress(t.kind())?;
                        t.wear(gfx);
                        let s = grab(&p.m).ok_or(E_FAIL)?;
                        p.stage.open((s.w, s.h), &s.bgra)?;
                        ready = Some(Ready { told: t.clone(), n, since: Instant::now() });
                    }
                    if !shows {
                        continue;
                    }
                    let Some(Ready { n, .. }) = ready.take() else { continue };
                    let p = &mut places[n];
                    p.stage.visual().SetOpacity(1.0)?;
                    let c = util::cursor();
                    let mut o = Open::new(&t, &p.m, (c.0 - p.m.x, c.1 - p.m.y));
                    o.tell(t);
                    // Not the desktop once more, but the first step away from it.
                    o.s.step(0.016, None);
                    draw(p, &mut o, &faces)?;
                    for h in [p.show, p.input] {
                        win::visible(h, true);
                        win::raise(h);
                    }
                    win::cursor(IDC_HAND);
                    last = Instant::now();
                    open = Some((n, o));
                    // Until the pictures of the windows are here their places are dark.
                    p.watch()?;
                }
                In::Line(l) => {
                    if let Some(r) = ready.take() {
                        places[r.n].hide();
                    }
                    let Some((n, o)) = &mut open else { continue };
                    // Whatever is behind it can be used at once.
                    win::visible(places[*n].input, false);
                    let key = l.strip_prefix("take\t").and_then(|h| h.parse().ok());
                    // Nothing was chosen: back to the one in front.
                    let front = o.told.wins.first().map(|w| w.key);
                    o.s.take(key.or(front).unwrap_or(o.s.chosen));
                }
            }
        }
        while let Some(e) = win::next() {
            if e == Ev::Display {
                // Another size, or one screen less: begin anew.
                return Ok(());
            }
            if let Some((n, o)) = &mut open {
                mouse(o, &places[*n].m, e);
            }
        }
        let Some((n, o)) = &mut open else {
            if heard {
                continue;
            }
            if let Some(r) = &ready {
                let p = &mut places[r.n];
                if p.stage.live.is_none() {
                    // Whoever only taps the keys is gone by now.
                    p.watch()?;
                    let keys: Vec<isize> = r.told.wins.iter().take(12).map(|w| w.key).collect();
                    if let (Some(l), Some(c)) = (&mut p.stage.live, r.told.wins.get(r.told.chosen)) {
                        l.want(&keys, c.key);
                    }
                } else if r.since.elapsed() > Duration::from_secs(2) {
                    p.hide();
                    ready = None;
                }
            } else if let Some(m) = to_make.pop() {
                let kind = places[0].stage.kind();
                places.push(Place::new(gfx, &m, kind)?);
            }
            continue;
        };
        let place = &mut places[*n];
        let now = Instant::now();
        let time = (now - last).as_secs_f32().min(0.05);
        last = now;
        let still = o.s.rests();
        let near = o.near(&place.m);
        o.s.step(time, near);
        if let Some(l) = &mut place.stage.live {
            let keys: Vec<isize> = o.cards.iter().rev().take(12).map(|c| c.key).collect();
            if !o.s.going() && !keys.is_empty() {
                l.want(&keys, o.s.chosen);
            }
        }
        let new = place.stage.catch();
        for w in &o.told.wins {
            let l = place.stage.live.as_ref();
            let (seen, sharp) = o.seen.entry(w.key).or_default();
            let was = (*seen, *sharp);
            let soft = |v: &mut f32, on: bool, long: f32| *v = if on { (*v + time / long).min(1.0) } else { 0.0 };
            soft(seen, l.is_some_and(|l| l.slot(w.key).is_some()), 0.08);
            soft(sharp, l.is_some_and(|l| l.large(w.key).is_some()), 0.12);
            o.dirty |= was != (*seen, *sharp);
        }
        if o.s.over() {
            place.hide();
            open = None;
            continue;
        }
        // At rest nothing is drawn but what changes in the windows themselves, and that no faster than a film.
        if o.s.alive() {
            // The light goes on, at rest thirty or sixty times a second.
            wait = (still && o.s.rests() && !o.dirty).then(|| Duration::from_millis(if place.stage.slow() { 24 } else { 9 }));
        } else if still && o.s.rests() && !o.dirty {
            wait = Some(Duration::from_millis(if new { 30 } else { 12 }));
            if !new {
                continue;
            }
        } else {
            wait = None;
        }
        o.dirty = false;
        if o.s.going() {
            place.stage.visual().SetOpacity(o.s.there())?;
        }
        draw(place, o, &faces)?;
        // The bar puts itself on top now and then.
        if raised.elapsed() > Duration::from_millis(250) {
            raised = now;
            win::raise(place.show);
            win::raise(place.input);
        }
    }
}
fn draw(place: &Place, o: &mut Open, faces: &Faces) -> Result<()> {
    let live = place.stage.live.as_ref();
    let slot = |k: isize| live.and_then(|l| l.slot(k));
    let land = if o.s.going() { lies(o.s.chosen, &place.m).filter(|l| l.1 > 0.05).map(|l| l.0) } else { None };
    o.pose(slot);
    let s = o.scene(slot, live.and_then(|l| l.large(o.s.chosen)), land);
    let bare = |k: isize| o.seen.get(&k).is_none_or(|s| s.0 < 0.5) && slot(k).is_none();
    let on = o.on_close();
    let b = place.stage.draw(&s, |p| scene::draw(p, &o.s, &o.cards, &o.told, faces, on, &bare))?;
    o.buttons = b;
    Ok(())
}
fn mouse(o: &mut Open, m: &Monitor, e: Ev) {
    match e {
        Ev::Move(_, x, y) => {
            let was = o.on_close();
            o.at = (x, y);
            if o.from.is_some_and(|f| (f.0 - x).abs().max((f.1 - y).abs()) > 4) {
                o.from = None;
            }
            o.dirty |= was != o.on_close();
        }
        Ev::Wheel(_, by, ..) if !o.s.going() => answer("turn", if by > 0 { -1 } else { 1 }),
        Ev::Press(_, b, x, y) if !o.s.going() => {
            (o.at, o.from) = ((x, y), None);
            crate::big::press();
            o.pressed = match b {
                Button::Left => o.on_close().map(|k| (k, true)).or_else(|| o.near(m).map(|k| (k, false))),
                Button::Middle => o.near(m).map(|k| (k, true)),
                Button::Right => None,
            };
        }
        Ev::Release(_, b, x, y) => {
            o.at = (x, y);
            let (big, Some((key, close))) = (crate::big::release(), o.pressed.take()) else { return };
            let still = if close && b == Button::Left { o.on_close() } else { o.near(m) };
            if still == Some(key) {
                answer(if close { "close" } else if big { "big" } else { "take" }, key);
            }
        }
        _ => {}
    }
}

/// `out.png [skin=orbit] [scene=walls] [mood=winter] [light] [accent=#f2a65a] [scale=1.25] [size=1920x1080] [n=7] [t=1.5]`: a moment of it, `t` seconds after it
/// opened, with pictures that came with the program. `turn=0.1`: so long after Tab was pressed once more; with `film=8` as
/// many moments of that, in files with a number, and with `hold` Tab again at each, with `rest` never. `half`: as a slow card draws it. `take=0.05`: so long after it was let go. `find=ma`, `calm`, `still`,
/// `near=3`: pointed at. `pics=folder`: pictures of windows, up to 12. `odd`: tall, wide and tiny windows, and one without a picture. `time`: how long the graphics card takes, and how long it is until the first picture.
pub fn sample(args: &[String]) -> Result<()> {
    let has = |f: &str| args.iter().any(|a| a == f);
    let val = |f: &str| args.iter().find_map(|a| a.strip_prefix(f)?.strip_prefix('='));
    let num = |f: &str| val(f).and_then(|v| v.parse::<f32>().ok());
    if has("time") {
        return times();
    }
    let (w, h) = val("size").and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).unwrap_or((1920u32, 1080u32));
    let n = num("n").map_or(7, |n| n as usize).max(1);
    let gfx = Gfx::new()?;
    let m = Monitor { id: 0, name: String::new(), x: 0, y: 0, w: w as i32, h: h as i32, scale: num("scale").unwrap_or(1.0), primary: true };
    let pics: Vec<Pixels> = ["start-en", "win-clips-en", "clips-en", "files-en", "home-en", "peek-en", "win-start-en", "quick-en", "tasks-en", "menu-en", "win-menu-en", "cover"].iter().filter_map(|n| crate::icons::load(&format!("{}{n}", crate::icons::SHOW))).collect();
    // Others instead, in the order of their names.
    let own = val("pics").and_then(|d| std::fs::read_dir(d).ok()).map(|d| {
        let mut files: Vec<_> = d.flatten().map(|f| f.path().to_string_lossy().into_owned()).collect();
        files.sort();
        files.iter().filter_map(|f| vitral_platform::image::load(f, 1400).ok()).take(12).collect::<Vec<Pixels>>()
    });
    let pics = own.filter(|p| !p.is_empty()).unwrap_or(pics);
    let names = ["Pictures", "Calculator", "cargo build", "Ideas for the garden - a rather long title that does not fit", "Packing list", "Recipes", "Inbox", "Slow Rivers", "Notes", "Pull request", "Settings", "Music"];
    // Side by side, as the live ones are.
    let (cw, ch) = (1400u32, 1000u32);
    let mut all = vec![30u8; (cw * 4 * ch * 3 * 4) as usize];
    let mut slots = vec![];
    for (i, p) in pics.iter().enumerate() {
        let (x, y) = (i as u32 % 4 * cw, i as u32 / 4 * ch);
        for row in 0..p.h.min(ch) {
            let (a, b) = (((y + row) * cw * 4 + x) as usize * 4, (row * p.w) as usize * 4);
            let long = p.w.min(cw) as usize * 4;
            all[a..a + long].copy_from_slice(&p.bgra[b..b + long]);
        }
        let (pw, ph) = (p.w.min(cw) as f32, p.h.min(ch) as f32);
        slots.push((rect(x as f32 / (cw * 4) as f32, y as f32 / (ch * 3) as f32, pw / (cw * 4) as f32, ph / (ch * 3) as f32), (pw, ph)));
    }
    let of = |k: isize| (k as usize - 1) % pics.len();
    let skin = match val("skin") {
        Some("cockpit") => Skin::Cockpit,
        Some("eclipse") => Skin::Eclipse,
        Some("seasons") => Skin::Seasons,
        _ => Skin::Orbit,
    };
    let scene = match val("scene") {
        Some("totality") => EclipseScene::Totality,
        Some("wheel") => EclipseScene::Wheel,
        Some("walls") => EclipseScene::Walls,
        _ => EclipseScene::Aisle,
    };
    let lamp = val("accent").and_then(Color::parse).unwrap_or(rgb(0xf2a65a));
    let lamp = if has("light") && skin == Skin::Seasons { vitral_core::seasons::season::daylight(lamp, Color::WHITE, 4.6) } else { lamp };
    let byte = |v: f32| (v * 255.0).round() as u32;
    let mood = val("mood").and_then(vitral_core::sets::Mood::named).map_or(0, |m| m as u8);
    let mut told = Told {
        skin,
        scene,
        season: mood * 2 + has("light") as u8,
        pace: if has("still") { Pace::Still } else if has("calm") { Pace::Calm } else { Pace::Lively },
        lamp: byte(lamp.r) << 16 | byte(lamp.g) << 8 | byte(lamp.b),
        chosen: 1 % n,
        words: val("find").unwrap_or("").into(),
        empty: if has("none") { tr("No windows").into() } else { String::new() },
        wins: (0..if has("none") { 0 } else { n }).map(|i| Shown { key: i as isize + 1, icon: format!("{}", i % pics.len()), name: names[i % names.len()].into(), note: if i == 1 { "Ada  Shall we go at six?".into() } else { String::new() } }).collect(),
        ..Told::default()
    };
    told.wear(&gfx);
    let faces: Faces = pics.iter().enumerate().map(|(i, p)| {
        let p = p.shrink(128, 128);
        (i.to_string(), Some(Bitmap::new(p.w, p.h, p.bgra)))
    }).collect();
    let mut o = Open::new(&told, &m, (0, 0));
    o.seen = (1..=n as isize).map(|k| (k, (1.0, 0.0))).collect();
    o.tell(told.clone());
    let near = num("near").map(|k| k as isize);
    o.s.step(num("t").unwrap_or(1.5), near);
    let front = val("wall").and_then(|f| vitral_platform::image::load(f, 1920).ok()).unwrap_or_else(|| pics[0].shrink(w, h));
    let paper = Paper::new(&gfx, told.kind(), (w, h), m.scale, (front.w, front.h, &front.bgra), (cw * 4, ch * 3, &all), None, has("half"))?;
    let slot = |k: isize| {
        let (r, (w, h)) = slots.get(of(k)).copied()?;
        let cut = |x: f32, y: f32| Some((rect(r.x, r.y, r.w * x, r.h * y), (w * x, h * y)));
        match k % 4 {
            0 if has("odd") => cut(0.3, 1.0),
            1 if has("odd") => cut(1.0, 0.3),
            2 if has("odd") => cut(0.12, 0.12),
            3 if has("odd") => None,
            _ => cut(1.0, 1.0),
        }
    };
    let out = args.first().map_or("out.png", |a| a.as_str());
    let shot = |o: &mut Open, to: &str| -> Result<()> {
        o.pose(slot);
        let s = o.scene(slot, None, Some(rect(-0.86, -0.48, 1.6, 0.92)));
        paper.draw(&s, |p| {
            scene::draw(p, &o.s, &o.cards, &o.told, &faces, None, &|k| has("bare") || slot(k).is_none());
        })?;
        vitral_platform::image::save_png(std::path::Path::new(to), &Pixels { w, h, bgra: paper.read()? })
    };
    if let Some(t) = num("turn") {
        if !has("rest") {
            told.chosen = (told.chosen + 1) % n;
            o.tell(told.clone());
        }
        let film = num("film").map_or(1, |f| f as usize);
        for i in 0..film {
            if i > 0 && has("hold") {
                told.chosen = (told.chosen + 1) % n;
                o.tell(told.clone());
            }
            o.s.step(t, near);
            shot(&mut o, &if film > 1 { out.replace(".png", &format!("-{i}.png")) } else { out.into() })?;
        }
        return Ok(());
    }
    if let Some(t) = num("take") {
        o.s.take(o.s.chosen);
        o.s.step(t, None);
    }
    shot(&mut o, out)
}

/// What it costs on this machine. Nothing is shown.
fn times() -> Result<()> {
    let t = Instant::now();
    let ms = |t: Instant| t.elapsed().as_secs_f32() * 1000.0;
    win::register()?;
    let gfx = Gfx::new()?;
    let mut said = format!("graphics {:.0} ms", ms(t));
    let all = util::monitors();
    for m in &all {
        let others = EclipseScene::ALL.iter().skip(1).map(|s| (Skin::Eclipse, *s));
        for (skin, scene) in Skin::ALL.iter().map(|s| (*s, EclipseScene::Aisle)).chain(others) {
            let kind = Carousel::kind(skin, scene);
            let t = Instant::now();
            let mut place = Place::new(&gfx, m, kind)?;
            said += &format!("\n{}x{} {skin:?} {scene:?}: made {:.0}", m.w, m.h, ms(t));
            let t = Instant::now();
            let p = grab(m).ok_or(E_FAIL)?;
            said += &format!(", screen {:.0}", ms(t));
            let t = Instant::now();
            place.stage.open((p.w, p.h), &p.bgra)?;
            let told = Told { skin, scene, lamp: 0xf2a65a, chosen: 1, wins: (1..=12).map(|k| Shown { key: k, name: "Window".into(), ..Shown::default() }).collect(), ..Told::default() };
            told.wear(&gfx);
            let mut o = Open::new(&told, m, (0, 0));
            o.tell(told);
            draw(&place, &mut o, &Faces::new())?;
            said += &format!(", first picture {:.0}", ms(t));
            o.s.step(1.0, None);
            // Without a screen to wait for, what holds this up is the drawing.
            let paper = Paper::new(&gfx, kind, (m.w as u32, m.h as u32), m.scale, (p.w, p.h, &p.bgra), (p.w, p.h, &p.bgra), Some(m.id), false)?;
            o.pose(|_| None);
            let s = o.scene(|_| Some((rect(0.0, 0.0, 1.0, 1.0), (1.6, 1.0))), None, None);
            let _ = paper.read()?;
            let t = Instant::now();
            for _ in 0..60 {
                paper.draw(&s, |p| {
                    scene::draw(p, &o.s, &o.cards, &o.told, &Faces::new(), None, &|_| false);
                })?;
            }
            let hand = ms(t) / 60.0;
            let _ = paper.read()?;
            said += &format!(", every picture {:.1} ms ({hand:.1} of the processor)", ms(t) / 60.0);
        }
    }
    println!("{said}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_said_is_what_is_heard() {
        let t = Told {
            monitor: -7,
            skin: Skin::Eclipse,
            scene: EclipseScene::Wheel,
            pace: Pace::Calm,
            lamp: 0x00a65a,
            season: 7,
            font: "Bahnschrift".into(),
            chosen: 1,
            words: "ó b".into(),
            empty: String::new(),
            wins: vec![Shown { key: 5, icon: "C:\\a.exe".into(), name: "one\ttwo\nthree".into(), note: "Ada".into() }, Shown { key: 6, ..Shown::default() }],
        };
        let mut r = Told::read(&t.line("show")).unwrap();
        assert!(!t.line("show").contains('\n'));
        assert_eq!(r.wins[0].name, "one two three");
        r.wins[0].name = t.wins[0].name.clone();
        assert_eq!(r, t);
        assert_eq!(Told::read("show\t1\t9"), None);
    }
}
