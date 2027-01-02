//! The windows that GlazeWM has put side by side: where each of them is, which one has the keyboard, and when one of
//! them moves. One thread that sleeps until a window or GlazeWM says something. It never starts GlazeWM.
use crate::util::{hwnd, id};
use crate::Post;
use vitral_core::glaze::{self, Dress, Ear, Heard, Said};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// One that stands still where it can be seen. `at`: left, top, right, bottom on the desktop, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    pub window: isize,
    pub monitor: isize,
    pub at: (i32, i32, i32, i32),
    /// It has the keyboard.
    pub lit: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// All that stand still now.
    Tiles(Vec<Tile>),
    /// GlazeWM keeps no room for the islands, so somebody else has to; or that is over.
    Room(bool),
}
/// What is wanted of all this.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wish {
    pub frames: bool,
    /// For the settings of GlazeWM that are in our data folder.
    pub dress: Dress,
}

static WISH: Mutex<Option<Wish>> = Mutex::new(None);
static THREAD: AtomicU32 = AtomicU32::new(0);

/// Ask for this from now on. The first call starts the thread.
pub fn want(w: Wish, post: impl FnOnce() -> Post<Change>) {
    let mut now = WISH.lock().unwrap();
    if now.as_ref() == Some(&w) {
        return;
    }
    *now = Some(w);
    drop(now);
    match THREAD.load(Relaxed) {
        0 => {
            // Until it says its number, `poke` reaches nobody; it reads the wish after that.
            THREAD.store(u32::MAX, Relaxed);
            let post = post();
            crate::util::thread("tiles", move || Watch::new(post).run());
        }
        _ => poke(),
    }
}
fn poke() {
    unsafe {
        let _ = PostThreadMessageW(THREAD.load(Relaxed), WM_NULL, WPARAM(0), LPARAM(0));
    }
}

/// A window that has not moved for so long has arrived.
const STILL: Duration = Duration::from_millis(60);
/// GlazeWM places the windows right after it has said something.
const SOON: Duration = Duration::from_millis(25);
/// The colour may go on changing while somebody tries colours, and with every change GlazeWM goes over all windows.
const DRESS: Duration = Duration::from_millis(1500);
/// By then the strip for the islands is there.
const FIRST: Duration = Duration::from_millis(500);
/// One that has just started does not answer yet.
const AGAIN: Duration = Duration::from_secs(2);
const TRIES: u8 = 5;
/// Both are started together, and it may be the later one.
const AWAITED: Duration = Duration::from_secs(40);
/// It takes in a new window within this time, or not at all.
const ARRIVES: Duration = Duration::from_secs(2);

/// Is it running? The same question it asks itself before it starts.
pub fn runs() -> bool {
    unsafe {
        match OpenMutexW(SYNCHRONIZATION_ACCESS_RIGHTS(0), false, w!("Global\\325d0ed7-7f60-4925-8d1b-aa287b26b218")) {
            Ok(h) => {
                let _ = CloseHandle(h);
                true
            }
            // It may have more rights than we have.
            Err(e) => e.code() == ERROR_ACCESS_DENIED.to_hresult(),
        }
    }
}
/// Fill a screen with this window: as the big tile of GlazeWM if that has it, maximised by Windows otherwise. `at`: the
/// screen with this point of the desktop, or the one it is on. `new`: it has just opened, and GlazeWM may not have it yet.
/// `back`: if it fills that screen already, it goes back to where it was before.
pub fn widen(h: isize, at: Option<(i32, i32)>, new: bool, back: bool) {
    crate::util::thread("widen", move || {
        let wide = crate::wins::fullscreen(h).is_none()
            && match runs().then(|| big(h, at, new, back)) {
                Some(Ok(Some(wide))) => wide,
                _ => maximise(h, at, back),
            };
        // To bring it back from being minimised as well would undo it.
        match wide {
            true => crate::wins::front(h),
            false => crate::wins::activate(h),
        }
    });
}
/// Those that were big when they were put away here. GlazeWM brings every window back to its tile.
static AWAY: Mutex<Vec<isize>> = Mutex::new(vec![]);
/// Minimise the window in front. `next`: another one of its program, which comes forward instead unless this one is big.
pub fn put_away(h: isize, next: Option<isize>) {
    crate::util::thread("put away", move || {
        let big = runs() && shake(glaze::PORT).and_then(|mut s| ask(&mut s, glaze::SCREENS)).is_ok_and(|t| glaze::is_big(&t, h));
        if let Some(n) = next.filter(|_| !big) {
            return bring(n);
        }
        let mut away = AWAY.lock().unwrap();
        away.retain(|x| *x != h);
        if big {
            away.push(h);
        }
        drop(away);
        crate::wins::minimize(h);
    });
}
/// Bring a window forward, as big as it was when it was put away.
pub fn bring(h: isize) {
    let mut away = AWAY.lock().unwrap();
    let n = away.len();
    away.retain(|x| *x != h);
    let was = away.len() < n;
    drop(away);
    match was && unsafe { IsIconic(hwnd(h)).as_bool() } {
        true => widen(h, None, false, false),
        false => crate::wins::activate(h),
    }
}
/// Whether GlazeWM has done what was wanted. `None`: it does not have that window.
fn big(h: isize, at: Option<(i32, i32)>, new: bool, back: bool) -> std::io::Result<Option<bool>> {
    let mut s = shake(glaze::PORT)?;
    let mut told = glaze::big(&ask(&mut s, glaze::SCREENS)?, h, at, back);
    if new && told.is_none() {
        // Listen first, so that it cannot be missed between the question and the wait.
        let mut hears = shake(glaze::PORT)?;
        ask(&mut hears, glaze::ARRIVALS)?;
        hears.set_read_timeout(Some(ARRIVES))?;
        let (since, mut ear) = (Instant::now(), Ear::default());
        loop {
            told = glaze::big(&ask(&mut s, glaze::SCREENS)?, h, at, back);
            if told.is_some() || since.elapsed() > ARRIVES || next(&mut hears, &mut ear).is_err() {
                break;
            }
        }
    }
    let Some(told) = told else { return Ok(None) };
    for what in &told {
        ask(&mut s, what)?;
    }
    Ok(Some(!told.is_empty()))
}
/// By Windows itself.
fn maximise(h: isize, at: Option<(i32, i32)>, back: bool) -> bool {
    let here = unsafe { MonitorFromWindow(hwnd(h), MONITOR_DEFAULTTONEAREST).0 as isize };
    if back && crate::wins::maximised(h) && at.is_none_or(|(x, y)| crate::util::monitor_at(x, y) == here) {
        return unsafe { ShowWindowAsync(hwnd(h), SW_RESTORE).as_bool() };
    }
    match at.filter(|_| crate::wins::can_maximise(h)).and_then(|(x, y)| crate::wins::landing(h, x, y)).filter(|l| l.monitor != here) {
        Some(mut l) => {
            l.maximized = true;
            crate::wins::move_to(h, &l)
        }
        None => crate::wins::maximise(h),
    }
}
/// Tell GlazeWM, if it runs, that this window is kept over the others, or no longer is.
pub fn keep(h: isize, up: bool) {
    static TILED: Mutex<Vec<isize>> = Mutex::new(Vec::new());
    if !runs() {
        return;
    }
    let tell = || -> std::io::Result<()> {
        let mut s = shake(glaze::PORT)?;
        let all = ask(&mut s, glaze::ASK)?;
        let mut tiled = TILED.lock().unwrap();
        let had = tiled.contains(&h);
        tiled.retain(|t| *t != h);
        if let Some(what) = glaze::kept(&all, h, up, had) {
            if up && glaze::tiled(&all, h) {
                tiled.push(h);
            }
            ask(&mut s, &what)?;
        }
        Ok(())
    };
    let _ = tell();
}
/// Its first answer.
fn ask(s: &mut TcpStream, what: &str) -> std::io::Result<String> {
    s.write_all(&glaze::say(what))?;
    next(s, &mut Ear::default())
}
fn next(s: &mut TcpStream, ear: &mut Ear) -> std::io::Result<String> {
    let mut b = vec![0u8; 16 << 10];
    loop {
        let n = s.read(&mut b)?;
        for h in ear.hear(&b[..n]) {
            match h {
                Heard::Text(t) => return Ok(t),
                Heard::Answer(a) => s.write_all(&a)?,
                Heard::End => return Err(std::io::ErrorKind::ConnectionAborted.into()),
            }
        }
        if n == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
    }
}
fn shake(port: u16) -> std::io::Result<TcpStream> {
    let mut s = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_millis(300))?;
    s.set_nodelay(true)?;
    s.set_write_timeout(Some(Duration::from_millis(500)))?;
    s.set_read_timeout(Some(Duration::from_millis(500)))?;
    s.write_all(glaze::HELLO.as_bytes())?;
    let (mut head, mut one) = (vec![], [0u8; 1]);
    while !head.ends_with(b"\r\n\r\n") && head.len() < 4096 {
        s.read_exact(&mut one)?;
        head.push(one[0]);
    }
    if !head.starts_with(b"HTTP/1.1 101") {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok(s)
}
/// `None`: it is gone.
type News = (u32, Option<Said>);
/// The conversation with it. What it says goes to `to`, with this number.
struct Line {
    out: TcpStream,
    number: u32,
}
impl Line {
    fn open(port: u16, number: u32, to: Sender<News>) -> std::io::Result<Line> {
        let s = shake(port)?;
        s.set_read_timeout(None)?;
        let (mut hears, mut answers) = (s.try_clone()?, s.try_clone()?);
        crate::util::thread("glazewm", move || {
            let (mut ear, mut b) = (Ear::default(), vec![0u8; 16 << 10]);
            'all: while let Ok(n @ 1..) = hears.read(&mut b) {
                for h in ear.hear(&b[..n]) {
                    match h {
                        Heard::Text(t) => {
                            let said = glaze::read(&t);
                            if said != Said::Other && to.send((number, Some(said))).is_err() {
                                break 'all;
                            }
                            poke();
                        }
                        Heard::Answer(a) => drop(answers.write_all(&a)),
                        Heard::End => break 'all,
                    }
                }
            }
            let _ = to.send((number, None));
            poke();
        });
        let mut l = Line { out: s, number };
        l.say(glaze::LISTEN)?;
        Ok(l)
    }
    fn say(&mut self, what: &str) -> std::io::Result<()> {
        self.out.write_all(&glaze::say(what))
    }
}
impl Drop for Line {
    fn drop(&mut self) {
        let _ = self.out.shutdown(Shutdown::Both);
    }
}

thread_local!(static EVENTS: RefCell<Vec<(u32, isize)>> = const { RefCell::new(vec![]) });
unsafe extern "system" fn hook(_: HWINEVENTHOOK, ev: u32, h: HWND, obj: i32, child: i32, _: u32, _: u32) {
    if obj == OBJID_WINDOW.0 && child == 0 && !h.is_invalid() {
        EVENTS.with_borrow_mut(|e| {
            if e.last() != Some(&(ev, id(h))) {
                e.push((ev, id(h)));
            }
        });
    }
}
struct Hook(HWINEVENTHOOK);
impl Hook {
    /// `thread`: 0 for all.
    fn new(from: u32, to: u32, thread: u32) -> Hook {
        Hook(unsafe { SetWinEventHook(from, to, None, Some(hook), 0, thread, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS) })
    }
}
impl Drop for Hook {
    fn drop(&mut self) {
        let _ = unsafe { UnhookWinEvent(self.0) };
    }
}

/// Where it is, if a frame around it would be seen.
fn place(h: isize) -> Option<(isize, (i32, i32, i32, i32))> {
    unsafe {
        let w = hwnd(h);
        if !IsWindowVisible(w).as_bool() || IsIconic(w).as_bool() || IsZoomed(w).as_bool() {
            return None;
        }
        let (mut cloaked, mut r) = (0u32, RECT::default());
        let _ = DwmGetWindowAttribute(w, DWMWA_CLOAKED, &mut cloaked as *mut _ as _, 4);
        DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &mut r as *mut _ as _, size_of::<RECT>() as u32).ok()?;
        let m = MonitorFromWindow(w, MONITOR_DEFAULTTONULL);
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if cloaked != 0 || !GetMonitorInfoW(m, &mut i).as_bool() {
            return None;
        }
        let q = i.rcMonitor;
        let full = r.left <= q.left && r.top <= q.top && r.right >= q.right && r.bottom >= q.bottom;
        (!full && r.right > r.left && r.bottom > r.top).then_some((m.0 as isize, (r.left, r.top, r.right, r.bottom)))
    }
}

/// Without those that a bigger one hides.
fn in_view(all: Vec<Tile>) -> Vec<Tile> {
    let within = |a: &Tile, b: &Tile| a.monitor == b.monitor && a.at != b.at && b.at.0 <= a.at.0 && b.at.1 <= a.at.1 && b.at.2 >= a.at.2 && b.at.3 >= a.at.3;
    all.iter().filter(|a| !all.iter().any(|b| within(a, b))).copied().collect()
}

/// A dialog in front belongs to its window.
fn lit(h: isize, front: isize) -> bool {
    h == front || h == crate::wins::root_owner(front)
}

struct Watch {
    post: Post<Change>,
    wish: Wish,
    line: Option<Line>,
    lines: u32,
    news: (Sender<News>, Receiver<News>),
    /// Those it has placed, the ones that are shown, and what was said about them last.
    tiled: Vec<isize>,
    shown: Vec<Tile>,
    said: Vec<Tile>,
    /// Its settings leave the room for the islands to us, and we have said so.
    room: bool,
    front: isize,
    general: Vec<Hook>,
    near: HashMap<u32, Vec<Hook>>,
    /// When to look where they are, to dress it, and to call it again.
    look: Option<Instant>,
    /// When one of them moved last.
    moved: Option<Instant>,
    dress: Option<Instant>,
    call: Option<Instant>,
    tries: u8,
    awaited: Option<Instant>,
    /// It reads settings that are not ours.
    foreign: bool,
}

impl Watch {
    fn new(post: Post<Change>) -> Watch {
        Watch {
            post,
            wish: Wish::default(),
            line: None,
            lines: 0,
            news: channel(),
            tiled: vec![],
            shown: vec![],
            said: vec![],
            room: false,
            front: 0,
            general: vec![],
            near: HashMap::new(),
            look: None,
            moved: None,
            dress: None,
            call: None,
            tries: 0,
            awaited: None,
            foreign: false,
        }
    }
    fn run(mut self) {
        let mut m = MSG::default();
        unsafe {
            // Only now does it have a queue that something can be posted to.
            let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE);
            THREAD.store(GetCurrentThreadId(), Relaxed);
        }
        loop {
            self.wished();
            while let Ok((n, said)) = self.news.1.try_recv() {
                if self.line.as_ref().is_some_and(|l| l.number == n) {
                    self.heard(said);
                }
            }
            for (ev, h) in EVENTS.take() {
                self.event(ev, h);
            }
            self.due();
            self.tell();
            let next = [self.look, self.dress, self.call].into_iter().flatten().min();
            let ms = next.map_or(INFINITE, |t| t.saturating_duration_since(Instant::now()).as_millis() as u32 + 1);
            unsafe {
                MsgWaitForMultipleObjects(None, false, ms, QS_ALLINPUT);
                while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&m);
                }
            }
        }
    }
    fn wished(&mut self) {
        let now = WISH.lock().unwrap().clone().unwrap_or_default();
        if now == self.wish && !self.general.is_empty() {
            return;
        }
        let was = std::mem::replace(&mut self.wish, now);
        if self.general.is_empty() {
            self.general = [(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND), (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND), (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED)].map(|(a, b)| Hook::new(a, b, 0)).into();
            self.front = crate::wins::foreground();
            self.tries = 0;
            self.awaited = Some(Instant::now() + AWAITED);
            self.call = Some(Instant::now());
        }
        if was.dress != self.wish.dress {
            self.dress = Some(Instant::now() + DRESS);
        }
        if was.frames != self.wish.frames {
            self.look = Some(Instant::now());
        }
    }
    fn gone(&mut self) {
        self.line = None;
        self.tiled.clear();
        self.near.clear();
        self.shown.clear();
        (self.look, self.dress) = (None, None);
        self.keep_room();
    }
    /// Only while it runs with the settings in our folder. Before it reads them again: the windows are too low for a
    /// moment then, and never under the islands.
    fn keep_room(&mut self) {
        let now = self.line.is_some() && !self.foreign && std::fs::read_to_string(file()).is_ok_and(|t| glaze::says_above(&t));
        if std::mem::replace(&mut self.room, now) != now {
            (self.post)(Change::Room(now));
        }
    }
    fn heard(&mut self, said: Option<Said>) {
        match said {
            None => {
                self.gone();
                // It may only have been a moment.
                self.tries = 0;
                self.awaited = Some(Instant::now() + AWAITED);
                self.call = Some(Instant::now() + AGAIN);
            }
            Some(Said::Tiled(v)) => {
                self.tiled = v;
                self.follow();
                self.measure();
            }
            Some(Said::Config(file)) => {
                self.foreign = !same(&file);
                self.keep_room();
                // Somebody else may have written it, with the colours of another day.
                self.dress = Some(Instant::now() + DRESS);
                self.soon(SOON);
            }
            Some(Said::Event(_)) => self.soon(SOON),
            Some(Said::Other) => {}
        }
    }
    fn soon(&mut self, d: Duration) {
        let t = Instant::now() + d;
        self.look = Some(self.look.map_or(t, |l| l.min(t)));
    }
    /// Listen to those windows, and to no others: the pointer moves all the time as well.
    fn follow(&mut self) {
        if !self.wish.frames {
            return self.near.clear();
        }
        let threads: Vec<u32> = self.tiled.iter().map(|h| unsafe { GetWindowThreadProcessId(hwnd(*h), None) }).filter(|t| *t != 0).collect();
        self.near.retain(|t, _| threads.contains(t));
        for t in threads {
            self.near.entry(t).or_insert_with(|| [(EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE), (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE)].map(|(a, b)| Hook::new(a, b, t)).into());
        }
    }
    fn event(&mut self, ev: u32, h: isize) {
        if ev == EVENT_SYSTEM_FOREGROUND {
            self.front = h;
            if self.line.is_none() && self.call.is_none() {
                self.tries = TRIES - 2;
                self.call = Some(Instant::now());
            }
            let front = self.front;
            self.shown.iter_mut().for_each(|t| t.lit = lit(t.window, front));
            return;
        }
        if !self.tiled.contains(&h) {
            return;
        }
        let was = self.shown.iter().position(|t| t.window == h);
        // Many programs say they have moved when they have not.
        if ev == EVENT_OBJECT_LOCATIONCHANGE && was.is_some_and(|i| place(h) == Some((self.shown[i].monitor, self.shown[i].at))) {
            return;
        }
        if let Some(i) = was {
            self.shown.remove(i);
        }
        self.moved = Some(Instant::now());
        self.look = self.moved.map(|t| t + STILL);
    }
    fn measure(&mut self) {
        self.shown.clear();
        if self.wish.frames {
            let of = |h: &isize| place(*h).map(|(monitor, at)| Tile { window: *h, monitor, at, lit: lit(*h, self.front) });
            self.shown = in_view(self.tiled.iter().filter_map(of).collect());
        }
    }
    fn due(&mut self) {
        let now = Instant::now();
        let is = |t: &mut Option<Instant>| t.is_some_and(|t| t <= now) && t.take().is_some();
        if is(&mut self.call) && self.line.is_none() {
            self.connect();
        }
        // GlazeWM may have said something in the middle of a movement.
        if let Some(t) = self.moved.map(|t| t + STILL).filter(|t| *t > now && self.look.is_some()) {
            self.look = Some(t);
        }
        if is(&mut self.look) && self.line.as_mut().is_some_and(|l| l.say(glaze::ASK).is_err()) {
            self.gone();
        }
        if is(&mut self.dress) && self.line.is_some() {
            self.wear();
        }
    }
    /// After this only when another window comes to the front.
    fn wait(&mut self) {
        let again = Instant::now() + AGAIN;
        self.call = self.awaited.filter(|t| again < *t).map(|_| again);
    }
    fn connect(&mut self) {
        if !runs() {
            return self.wait();
        }
        self.lines += 1;
        match Line::open(glaze::PORT, self.lines, self.news.0.clone()) {
            Ok(l) => {
                self.line = Some(l);
                self.foreign = false;
                self.front = crate::wins::foreground();
                self.soon(Duration::ZERO);
                self.keep_room();
                self.dress = Some(Instant::now() + FIRST);
            }
            Err(e) => {
                self.tries += 1;
                if self.tries < TRIES {
                    self.call = Some(Instant::now() + AGAIN);
                } else {
                    eprintln!("tiles: GlazeWM does not answer: {e}");
                    self.wait();
                }
            }
        }
    }
    /// Only the settings in our own folder, which `tiling\start.ps1` puts there, and only if something is different.
    fn wear(&mut self) {
        if self.foreign {
            return;
        }
        let to = file();
        let Some(new) = std::fs::read_to_string(&to).ok().and_then(|t| glaze::dressed(&t, &self.wish.dress)) else { return };
        // It would read half a file otherwise.
        let part = to.with_extension("new");
        if let Err(e) = std::fs::write(&part, new).and_then(|_| std::fs::rename(&part, &to)) {
            return eprintln!("tiles: {e}");
        }
        if self.line.as_mut().is_some_and(|l| l.say(glaze::RELOAD).is_err()) {
            self.gone();
        }
    }
    fn tell(&mut self) {
        if self.shown != self.said {
            self.said = self.shown.clone();
            (self.post)(Change::Tiles(self.said.clone()));
        }
    }
}
fn file() -> PathBuf {
    crate::util::data_dir().join("glazewm.yaml")
}
fn same(other: &str) -> bool {
    let whole = |p: PathBuf| std::fs::canonicalize(p).ok();
    whole(file()).is_some_and(|f| whole(other.into()) == Some(f))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn watch() -> Watch {
        let mut w = Watch::new(std::sync::Arc::new(|_| ()));
        w.wish.frames = true;
        w
    }
    #[test]
    fn a_window_that_moves_loses_its_frame_until_it_stands_still() {
        let tile = |window, lit| Tile { window, monitor: 1, at: (0, 0, 9, 9), lit };
        let mut w = watch();
        w.tiled = vec![5, 6];
        w.shown = vec![tile(5, true), tile(6, false)];
        w.event(EVENT_SYSTEM_FOREGROUND, 6);
        assert_eq!(w.shown, [tile(5, false), tile(6, true)]);
        w.event(EVENT_OBJECT_LOCATIONCHANGE, 7);
        assert!(w.look.is_none(), "not one of them");
        w.event(EVENT_OBJECT_LOCATIONCHANGE, 5);
        assert_eq!(w.shown, [tile(6, true)]);
        let due = w.look.unwrap();
        std::thread::sleep(Duration::from_millis(5));
        w.event(EVENT_OBJECT_LOCATIONCHANGE, 5);
        assert!(w.look.unwrap() > due, "it goes on moving");
        w.gone();
        assert!(w.shown.is_empty() && w.look.is_none());
    }
    #[test]
    fn waits_for_one_that_starts_later_but_not_for_ever() {
        let mut w = watch();
        w.awaited = Some(Instant::now() + AWAITED);
        w.wait();
        assert!(w.call.is_some());
        w.awaited = Some(Instant::now());
        w.wait();
        assert!(w.call.is_none(), "nothing goes on asking");
    }
    #[test]
    fn a_big_one_hides_the_frames_behind_it() {
        let tile = |window, monitor, at| Tile { window, monitor, at, lit: false };
        let (left, right, other) = (tile(1, 1, (12, 58, 954, 1012)), tile(2, 1, (966, 58, 1908, 1012)), tile(3, 2, (12, 58, 954, 1012)));
        assert_eq!(in_view(vec![left, right, other]), [left, right, other]);
        let big = tile(4, 1, (12, 58, 1908, 1012));
        assert_eq!(in_view(vec![left, right, other, big]), [other, big]);
    }
    /// A stand-in for GlazeWM, on a port of its own: nothing real hears of it.
    #[test]
    fn hears_what_glazewm_says_and_when_it_goes() {
        let s = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = s.local_addr().unwrap().port();
        let there = std::thread::spawn(move || {
            let (mut c, _) = s.accept().unwrap();
            let mut b = vec![0u8; glaze::HELLO.len()];
            c.read_exact(&mut b).unwrap();
            c.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n").unwrap();
            let mut b = vec![0u8; glaze::say(glaze::LISTEN).len()];
            c.read_exact(&mut b).unwrap();
            assert_eq!(b, glaze::say(glaze::LISTEN));
            let t = br#"{"data":{"eventType":"focus_changed"}}"#;
            c.write_all(&[&[0x81, t.len() as u8], &t[..]].concat()).unwrap();
        });
        let (tx, rx) = channel();
        let l = Line::open(port, 3, tx).unwrap();
        there.join().unwrap();
        let wait = Duration::from_secs(5);
        assert_eq!(rx.recv_timeout(wait), Ok((3, Some(Said::Event("focus_changed".into())))));
        assert_eq!(rx.recv_timeout(wait), Ok((3, None)));
        drop(l);
    }
}
