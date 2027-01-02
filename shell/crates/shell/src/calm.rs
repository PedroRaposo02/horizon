//! Lets the wallpaper stand still while the PC is streamed and while nobody is there. `core/src/calm.rs` decides.
use crate::app::{App, Tick};
use std::time::{Duration, Instant};
use vitral_core::calm::{Now, HOLD};
use vitral_platform::calm::{self, Pads};
use vitral_platform::util;

pub struct Calm {
    /// Until then the wallpaper comes out of the dark.
    hold: Instant,
    listens: bool,
    pads: Pads,
    /// When a controller was touched last.
    touched: Instant,
}
impl Default for Calm {
    fn default() -> Self {
        let now = Instant::now();
        Calm { hold: now + Duration::from_secs(HOLD), listens: false, pads: Pads::default(), touched: now }
    }
}

impl App {
    fn calms(&self) -> bool {
        !self.run.trial && !self.run.setup && !self.run.hands_off
    }
    pub fn calm(&mut self) {
        if !self.calms() {
            return;
        }
        let now = Instant::now();
        let pads = Pads::now(self.calm.listens.then_some(&self.calm.pads));
        if pads.touched(&self.calm.pads) {
            self.calm.touched = now;
        }
        self.calm.pads = pads;
        let cfg = self.st.cfg.calm;
        let v = cfg.judge(Now {
            streams: cfg.stream && calm::streams(),
            idle: (util::idle_seconds() as u64).min(self.calm.touched.elapsed().as_secs()),
            hold: self.calm.hold.saturating_duration_since(now).as_millis().div_ceil(1000) as u64,
            still: calm::is_still(),
            pad: pads.any(),
        });
        calm::want(v.still);
        if std::mem::replace(&mut self.calm.listens, v.listen) != v.listen {
            calm::listen(self.link_host(), v.listen);
        }
        self.cancel(Tick::Calm);
        if let Some(s) = v.again {
            self.after(Tick::Calm, s * 1000 + 50);
        }
    }
    /// The displays or the wallpaper are others now.
    pub fn calm_later(&mut self) {
        self.calm.hold = Instant::now() + Duration::from_secs(HOLD);
        self.calm();
    }
    /// The first input after nobody was there.
    pub fn calm_ends(&mut self) {
        if self.calm.listens {
            self.calm.touched = Instant::now();
            self.calm();
        }
    }
    /// Nobody is left to let it go on later.
    pub fn calm_leaves(&self) {
        if self.calms() {
            calm::wake();
        }
    }
}
