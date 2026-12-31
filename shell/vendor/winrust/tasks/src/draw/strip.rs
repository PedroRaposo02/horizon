//! The instruments above the list of processes: the whole PC at a glance. Which kind, the look says.
use super::{agg_text, art::{Places, seed}, cockpit, eclipse, graph::round_max, orbit};
use crate::{app::*, data::*, model::*, ui::*};
use std::collections::VecDeque;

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
    pub fn draw_strip(&self, g: &G, d: &Data, lay: &Lay) {
        if lay.strip.h() == 0 || !g.shown(lay.strip) {
            return;
        }
        let m = readings(d);
        g.with_clip(lay.strip, || match g.th.skin {
            Skin::Orbit => orbit::strip(g, lay.strip, &m),
            Skin::Cockpit => cockpit::strip(g, lay.strip, &m),
            Skin::Eclipse => eclipse::strip(g, lay.strip, &m),
        });
    }
}
