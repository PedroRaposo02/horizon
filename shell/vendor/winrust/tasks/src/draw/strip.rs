//! The instruments above the list of processes: the whole PC at a glance. Which kind, the look says.
use super::{agg_text, art::{Places, seed}, cockpit, eclipse, graph::round_max, orbit, seasons};
use crate::{app::*, data::*, model::*, ui::*};
use std::{collections::VecDeque, time::Instant};
use winapi::{shared::windef, um::winuser::*};

/// The way from one reading to the next: short, and then nothing moves until the next one.
pub const MOVE_TIMER: usize = 80;
const MOVE_STEP: u32 = 45;
const MOVE_SECS: f32 = 0.27;

/// The loads of the parts, and of the programs by name.
type State = ([f32; 5], Vec<(String, f32)>);

#[derive(Default)]
pub struct Motion {
    now: Option<State>,
    from: Option<(Instant, State)>,
}

impl Motion {
    /// On its way from readings that were a little lower.
    pub fn halfway(d: &Data) -> Motion {
        let mut was = state(&readings(d));
        was.0.iter_mut().for_each(|v| *v *= 0.8);
        Motion { now: None, from: Some((Instant::now(), was)) }
    }
}

fn state(m: &Readings) -> State {
    (std::array::from_fn(|i| m.of[i].load), m.bodies.iter().map(|b| (b.name.clone(), b.load)).collect())
}

fn worth_moving(was: &State, now: &State) -> bool {
    was.0.iter().zip(&now.0).any(|(a, b)| (a - b).abs() >= 0.02)
}

/// Puts the readings back towards where they were, by `much` of the way.
fn back(m: &mut Readings, was: &State, much: f32) {
    for (v, w) in m.of.iter_mut().zip(&was.0) {
        v.load += (w - v.load) * much;
    }
    for b in &mut m.bodies {
        if let Some((_, w)) = was.1.iter().find(|w| w.0 == b.name) {
            b.load += (w - b.load) * much;
        }
    }
}

fn animations() -> bool {
    let mut on = 1;
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    on != 0
}

/// Their height, in a window that has room for them and at least ten rows.
pub const STRIP_H: f64 = 136.0;
pub const STRIP_FROM: f64 = 640.0;

pub const METRICS: [Metric; 5] = [Metric::Cpu, Metric::Mem, Metric::Disk, Metric::Net, Metric::Gpu];

pub struct Reading {
    pub name: &'static str,
    pub text: String,
    /// 0 to 1.
    pub load: f32,
    pub past: Vec<f32>,
    pub colour: Rgb,
}

/// A process that does something.
pub struct Body {
    pub name: String,
    pub load: f32,
    pub size: f32,
    /// Where it is on its way, 0 to 1: always the same for the same process.
    pub at: f32,
}

pub struct Readings {
    pub of: Vec<Reading>,
    pub bodies: Vec<Body>,
}

/// Under heavy load: from here an instrument warns.
pub const HIGH: f32 = 0.9;

pub fn readings(d: &Data) -> Readings {
    let s = &d.series;
    let top = round_max(s.rx.iter().chain(&s.tx).copied().fold(0.0, f32::max), 1000.0);
    let of = METRICS.into_iter().enumerate().map(|(i, m)| {
        let (past, top): (&VecDeque<f32>, f32) = match m {
            Metric::Cpu => (&s.cpu, 100.0),
            Metric::Mem => (&s.mem, 100.0),
            Metric::Disk => (&s.disk, 100.0),
            Metric::Net => (&s.rx, top),
            Metric::Gpu => (&s.gpu, 100.0),
        };
        let past: Vec<f32> = past.iter().map(|v| (v / top).clamp(0.0, 1.0)).collect();
        let load = if m == Metric::Net { past.last().copied().unwrap_or(0.0) } else { (super::agg_value(d, m) as f32 / 100.0).clamp(0.0, 1.0) };
        let name = columns(Page::Processes).iter().find(|c| c.metric == Some(m)).map_or("", |c| c.title);
        Reading { name, text: agg_text(d, m), load, past, colour: super::series_color(i) }
    }).collect();
    Readings { of, bodies: bodies(d) }
}

/// The busiest programs, the first one most.
fn bodies(d: &Data) -> Vec<Body> {
    let mut all: Vec<(String, f32, u64)> = vec![];
    for p in d.procs.iter().filter(|p| p.cpu >= 0.3 || p.gpu >= 1.0) {
        match all.iter_mut().find(|a| a.0 == p.name) {
            Some(a) => (a.1, a.2) = (a.1 + p.cpu.max(p.gpu), a.2 + p.mem),
            None => all.push((p.name.clone(), p.cpu.max(p.gpu), p.mem)),
        }
    }
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    all.truncate(8);
    let share = |m: u64| (m as f32 / d.mem_total.max(1) as f32 * 4.0).sqrt().min(1.0);
    all.into_iter().map(|(name, load, mem)| Body { at: seed(&name), size: share(mem), load: (load / 100.0).min(1.0), name: name.trim_end_matches(".exe").into() }).collect()
}

/// The room of the strip under the head of the page; empty where there is none.
pub fn place(page: Page, l: i32, r: i32, t: i32, h: i32, s: f64) -> R {
    let shown = page == Page::Processes && h as f64 >= STRIP_FROM * s;
    R::new(l, t, r, t + if shown { (STRIP_H * s).round() as i32 } else { 0 })
}

pub fn places(lay: &Lay) -> Places {
    let last = lay.nav_items.iter().rev().nth(1).map_or(0, |r| r.b);
    let foot = lay.nav_items.last().map_or(0, |r| r.t);
    Places { size: (lay.client.w(), lay.client.h()), nav: lay.nav, hollow: R::new(0, last.min(foot), lay.nav.r, foot), strip: lay.strip }
}

impl App {
    /// New readings: the instruments go there from where they were, if somebody looks.
    pub fn move_strip(&self, h: windef::HWND) {
        let room = self.ui.borrow().lay.as_ref().is_some_and(|l| l.strip.h() > 0);
        let now = room.then(|| readings(&self.data.borrow()));
        let was = std::mem::replace(&mut self.motion.borrow_mut().now, now.as_ref().map(state));
        let (Some(was), Some(now)) = (was, now) else { return };
        // a window in front cannot be covered, and one behind a game leaves the PC to it
        if worth_moving(&was, &state(&now)) && unsafe { GetForegroundWindow() == h } && animations() {
            self.motion.borrow_mut().from = Some((Instant::now(), was));
            unsafe { SetTimer(h, MOVE_TIMER, MOVE_STEP, None) };
        }
    }

    pub fn on_move_timer(&self, h: windef::HWND) {
        let mut m = self.motion.borrow_mut();
        if m.from.as_ref().is_none_or(|f| f.0.elapsed().as_secs_f32() >= MOVE_SECS) {
            m.from = None;
            unsafe { KillTimer(h, MOVE_TIMER) };
        }
        if let Some(lay) = &self.ui.borrow().lay {
            ask::ask(h, Some(lay.strip));
        }
    }

    pub fn draw_strip(&self, g: &G, d: &Data, lay: &Lay) {
        if lay.strip.h() == 0 || !g.shown(lay.strip) {
            return;
        }
        let mut m = readings(d);
        let mut slide = 0.0;
        if let Some((since, was)) = &self.motion.borrow().from {
            let t = (since.elapsed().as_secs_f32() / MOVE_SECS).min(1.0);
            slide = (1.0 - t).powi(3);
            back(&mut m, was, slide);
        }
        g.with_clip(lay.strip, || match g.th.skin {
            Skin::Orbit => orbit::strip(g, lay.strip, &m),
            Skin::Cockpit => cockpit::strip(g, lay.strip, &m),
            Skin::Eclipse => eclipse::strip(g, lay.strip, &m, slide),
            Skin::Seasons(mood) => seasons::strip(g, lay.strip, &m, mood),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some(cpu: f32) -> Readings {
        let of = METRICS.iter().map(|_| Reading { name: "", text: String::new(), load: cpu, past: vec![], colour: Rgb(0, 0, 0) }).collect();
        Readings { of, bodies: vec![Body { name: "a".into(), load: cpu, size: 0.0, at: 0.0 }] }
    }

    #[test]
    fn the_instruments_go_from_one_reading_to_the_next() {
        let (was, now) = (state(&some(0.2)), state(&some(0.6)));
        assert!(worth_moving(&was, &now) && !worth_moving(&was, &state(&some(0.21))));
        for (much, load) in [(1.0, 0.2), (0.5, 0.4), (0.0, 0.6)] {
            let mut m = some(0.6);
            back(&mut m, &was, much);
            assert!((m.of[0].load - load).abs() < 1e-5 && (m.bodies[0].load - load).abs() < 1e-5);
        }
    }

    #[test]
    fn a_low_window_keeps_its_rows() {
        assert_eq!(place(Page::Processes, 0, 800, 110, 639, 1.0).h(), 0);
        assert_eq!(place(Page::Processes, 0, 800, 110, 800, 1.25).h(), 170);
        assert_eq!(place(Page::Services, 0, 800, 110, 900, 1.0).h(), 0);
    }

    #[test]
    fn the_same_program_is_one_body() {
        let mut d = Data::new(crate::store::Settings::default());
        crate::still::made_up(&mut d, true);
        let mut twin = d.procs[0].clone();
        twin.pid += 1;
        d.procs.push(twin);
        let b = bodies(&d);
        assert_eq!(b.iter().filter(|b| b.name == "game").count(), 1);
        assert!(b.len() <= 8 && b.windows(2).all(|w| w[0].load >= w[1].load) && b[0].load <= 1.0);
    }
}
