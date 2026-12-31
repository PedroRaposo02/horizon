//! How long the window takes to answer. The real messages go to a window that is never shown, and what they ask for is painted
//! into a picture: `--tasks --still times [look=cockpit] [scale=1.25] [size=1120x740]`; `first` is the way from the start of
//! the program to the first picture and to the first list; `reading=20` takes in that many readings of this PC;
//! `check` compares every partial painting with a whole one.
use crate::{app::{*, ask}, data::*, draw::strip::Motion, model::Page, still::{Canvas, made_up, private_mb, size, val}, ui::*};
use std::{rc::Rc, time::{Duration, Instant}};
use winapi::{shared::windef::HWND, um::{processthreadsapi::*, sysinfoapi::GetSystemTimePreciseAsFileTime, wingdi::*, winuser::*}};

struct Watch<'a> {
    app: &'a App,
    h: HWND,
    c: Canvas,
    /// Whether what was painted is compared with a window painted as a whole.
    check: bool,
}

/// Median and worst.
fn sum_up(mut t: Vec<f64>) -> (f64, f64) {
    t.sort_by(f64::total_cmp);
    (t.get(t.len() / 2).copied().unwrap_or(0.0), t.last().copied().unwrap_or(0.0))
}

fn say(what: &str, t: Vec<f64>) {
    let (m, w) = sum_up(t);
    println!("{what:<34} {m:7.2} {w:7.2}");
}

impl Watch<'_> {
    fn send(&self, msg: u32, w: usize, at: (i32, i32)) {
        unsafe { SendMessageW(self.h, msg, w, (at.1 << 16 | at.0 & 0xffff) as isize) };
    }
    /// Paints what was asked for, as WM_PAINT would.
    fn paint(&self) {
        self.paint_all(false);
    }
    fn paint_all(&self, again: bool) {
        let asked = ask::taken();
        if asked.is_empty() {
            return;
        }
        unsafe {
            let mut rc = std::mem::zeroed();
            GetClientRect(self.h, &mut rc);
            let all = R::new(0, 0, rc.right, rc.bottom);
            self.app.paint_on(self.c.dc, all.r, all.b, asked.into_iter().map(|r| r.unwrap_or(all)).collect(), &self.app.data.borrow(), &mut self.app.ui.borrow_mut());
            GdiFlush();
        }
        self.app.place_search();
        self.app.place_run_input();
        if self.check && !again {
            let was = self.c.pixels.to_vec();
            self.app.invalidate();
            self.paint_all(true);
            let wrong: Vec<usize> = was.iter().zip(self.c.pixels).enumerate().filter(|(_, (a, b))| **a & 0xffffff != **b & 0xffffff).map(|(i, _)| i).collect();
            if let Some(i) = wrong.first() {
                let w = (2000.0 * self.app.scale) as usize;
                println!("  {} pixels were not painted right, the first at {}, {}", wrong.len(), i % w, i / w);
            }
        }
    }
    fn time(&self, n: usize, mut act: impl FnMut(usize)) -> Vec<f64> {
        (0..n).map(|i| {
            let t = Instant::now();
            act(i);
            self.paint();
            t.elapsed().as_secs_f64() * 1000.0
        }).collect()
    }
    fn lay<T>(&self, of: impl Fn(&Lay) -> T) -> T {
        of(self.app.ui.borrow().lay.as_ref().unwrap())
    }
    fn click(&self, at: (i32, i32)) {
        self.send(WM_LBUTTONDOWN, 1, at);
        self.send(WM_LBUTTONUP, 0, at);
    }
    fn go(&self, page: Page) {
        self.app.go_page(page);
        self.app.invalidate();
        self.paint();
    }
    /// The window with a page this large.
    fn sized(&self, w: i32, h: i32) {
        unsafe {
            let (mut outer, mut page) = std::mem::zeroed::<[winapi::shared::windef::RECT; 2]>().into();
            GetWindowRect(self.h, &mut outer);
            GetClientRect(self.h, &mut page);
            let (fw, fh) = (outer.right - outer.left - page.right, outer.bottom - outer.top - page.bottom);
            SetWindowPos(self.h, std::ptr::null_mut(), 0, 0, w + fw, h + fh, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
}

fn mid(r: R) -> (i32, i32) {
    ((r.l + r.r) / 2, (r.t + r.b) / 2)
}

/// Since Windows made this process.
fn age() -> f64 {
    unsafe {
        let mut t: [winapi::shared::minwindef::FILETIME; 5] = std::mem::zeroed();
        let [born, e, k, u, now] = &mut t;
        GetProcessTimes(GetCurrentProcess(), born, e, k, u);
        GetSystemTimePreciseAsFileTime(now);
        let n = |f: &winapi::shared::minwindef::FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
        (n(now) - n(born)) as f64 / 10_000.0
    }
}

pub fn run(app: &Rc<App>, args: &[String]) {
    let (w, h) = size(args);
    let px = |v: i32| (v as f64 * app.scale) as i32;
    let t = Watch { app, h: app.win.handle.hwnd().unwrap(), c: Canvas::new(px(2000), px(1200)), check: args.iter().any(|a| a == "check") };
    t.sized(px(w), px(h));
    if args.iter().any(|a| a == "first") {
        first(&t);
    } else if let Some(n) = val(args, "reading").and_then(|n| n.parse().ok()) {
        readings(&t, n);
    } else {
        answers(&t, (px(w), px(h)));
    }
    let _ = std::fs::remove_dir_all(crate::store::dir());
}

fn first(t: &Watch) {
    t.app.invalidate();
    t.paint();
    let empty = age();
    t.app.tick();
    let mut m = unsafe { std::mem::zeroed() };
    while t.app.data.borrow().ticks == 0 && unsafe { GetMessageW(&mut m, t.h, 0, 0) } > 0 {
        unsafe { DispatchMessageW(&m) };
    }
    t.paint();
    println!("first picture {empty:.1} first list {:.1} memory {:.1}", age(), private_mb());
}

/// What the thread of the window has to do with a reading that has arrived.
fn readings(t: &Watch, n: usize) {
    let src = t.app.data.borrow_mut().sources();
    let mut all = [vec![], vec![], vec![]];
    t.app.invalidate();
    for i in 0..n + 3 {
        let g = gather(&src);
        let a = Instant::now();
        t.app.data.borrow_mut().apply(g);
        let b = Instant::now();
        t.app.rebuild();
        let c = Instant::now();
        t.app.refresh();
        t.paint();
        if i >= 3 {
            for (v, d) in all.iter_mut().zip([b - a, c - b, c.elapsed()]) {
                v.push(d.as_secs_f64() * 1000.0);
            }
        }
        std::thread::sleep(Duration::from_millis(700));
    }
    println!("{} processes", t.app.data.borrow().procs.len());
    for (what, v) in ["reading: taking it in", "reading: the rows", "reading: painting"].into_iter().zip(all) {
        say(what, v);
    }
}

fn answers(t: &Watch, size: (i32, i32)) {
    {
        let mut d = t.app.data.borrow_mut();
        made_up(&mut d, false);
        let few = d.procs.clone();
        // three hundred, some of them several of one program
        d.procs = (0..300u32).map(|i| {
            let mut p = few[i as usize % few.len()].clone();
            p.pid = 90_001 + i * 2; // no process has an odd number
            if i >= 26 {
                p.name = format!("tool-{}.exe", i % 150);
                (p.title, p.cpu) = (None, p.cpu / (i / 26) as f32);
            }
            p
        }).collect();
    }
    let app = t.app;
    app.rebuild();
    app.invalidate();
    t.paint();
    let row = |n: usize| t.lay(|l| (l.rows_area.l + l.rows_area.w() / 3, l.rows_area.t + (crate::draw::ROW_H * app.scale) as i32 * n as i32 + 8));
    let hover = |at| t.send(WM_MOUSEMOVE, 0, at);

    say("move over the rows", t.time(60, |i| hover(row(2 + i * 5 % 9))));
    let nav = t.lay(|l| l.nav_items.clone());
    say("move over the pages", t.time(40, |i| hover(mid(nav[1 + i % 4]))));
    let buttons = t.lay(|l| l.buttons.clone());
    say("move over the buttons", t.time(40, |i| hover(mid(buttons[i % buttons.len()].0))));
    say("click on a row", (0..60).map(|i| {
        let at = row(2 + i * 5 % 9);
        hover(at);
        t.paint();
        t.time(1, |_| t.click(at))[0]
    }).collect());
    say("click on a header", (0..40).map(|i| {
        let at = t.lay(|l| (l.col_x[2 + i / 2 % 3] + 20, l.header.b - 12));
        hover(at);
        t.paint();
        t.time(1, |_| t.click(at))[0]
    }).collect());
    let run = t.lay(|l| mid(l.buttons[0].0));
    say("click on a button", (0..30).map(|_| {
        hover(run);
        t.paint();
        let took = t.time(1, |_| t.click(run))[0];
        t.app.close_run_dialog();
        t.paint();
        took
    }).collect());
    hover(row(4));
    t.paint();
    say("a notch of the wheel", t.time(60, |i| t.send(WM_MOUSEWHEEL, (if i % 40 < 20 { -120i16 } else { 120 } as u16 as usize) << 16, row(4))));
    app.ui.borrow_mut().scroll = 0.0;
    let edit = app.search.handle.hwnd().unwrap();
    say("a letter in the search", t.time(48, |i| unsafe {
        SendMessageW(edit, WM_CHAR, if i % 8 < 4 { b"tool"[i % 4] as usize } else { 8 }, 0);
    }));
    app.search.set_text("");
    app.on_search_changed();
    t.paint();
    for (page, name) in [(Page::Performance, "to the performance page"), (Page::Processes, "to the processes")] {
        let at = mid(nav[crate::model::NAV.iter().position(|n| n.0 == page).unwrap()]);
        let away = if page == Page::Processes { Page::Performance } else { Page::Processes };
        say(name, (0..20).map(|_| {
            t.go(away);
            hover(at);
            t.paint();
            t.time(1, |_| t.click(at))[0]
        }).collect());
    }
    say("to the details", (0..20).map(|_| {
        t.go(Page::Processes);
        t.time(1, |_| { app.go_page(Page::Details); app.invalidate(); })[0]
    }).collect());
    t.go(Page::Performance);
    let items = t.lay(|l| l.perf_items.clone());
    say("a device of the performance page", (0..30).map(|i| {
        let at = mid(items[i % items.len()]);
        hover(at);
        t.paint();
        t.time(1, |_| t.click(at))[0]
    }).collect());
    let steps = |name: &str, (w, h): (i32, i32)| {
        t.sized(w, h);
        t.paint();
        say(name, t.time(40, |i| t.sized(w - 3 * (i as i32 % 20 + 1), h - 2 * (i as i32 % 20 + 1))));
    };
    steps("a step of the size, performance", size);
    steps("the same at 1920x1080", (1920, 1080));
    t.go(Page::Processes);
    steps("a step of the size, processes", size);
    steps("the same at 1920x1080", (1920, 1080));
    t.sized(size.0, size.1);
    t.paint();
    say("the instruments on their way", (0..60).map(|i| {
        *app.motion.borrow_mut() = Motion::halfway(&app.data.borrow());
        std::thread::sleep(Duration::from_millis(i % 7));
        t.time(1, |_| app.on_move_timer(t.h))[0]
    }).collect());
    for (name, (w, h)) in [("the resting art made anew", size), ("the same at 1920x1080", (1920, 1080))] {
        t.sized(w, h);
        app.invalidate();
        t.paint();
        say(name, (0..12).map(|_| {
            app.art.borrow_mut().clear();
            app.invalidate();
            let whole = t.time(1, |_| ())[0];
            app.invalidate();
            whole - t.time(1, |_| ())[0]
        }).collect());
    }
    t.sized(size.0, size.1);
    t.paint();
    app.invalidate();
    say("the whole window", t.time(30, |_| app.invalidate()));
    println!("{:.1} MB", private_mb());
}
