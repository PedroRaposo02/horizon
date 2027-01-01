//! Cards, buttons and what is chosen, as the look of now makes them.
use super::{G, R, Rgb, Skin, light::{Shape, brackets}};

impl G<'_> {
    pub(super) fn shape(&self, r: (f32, f32), radius: f32) -> Shape {
        let round = radius * 2.0 >= r.0.min(r.1) - 1.0; // a knob, a dot, a pill stays what it is
        match self.th.skin {
            _ if round => Shape::Round(radius),
            Skin::Orbit => Shape::Round(radius),
            Skin::Cockpit => Shape::Cut(radius * 0.55),
            Skin::Eclipse => Shape::Round(radius * 0.3),
            Skin::Seasons(_) => Shape::Round(radius * 1.15),
        }
    }

    /// What figures lie on.
    pub fn card(&self, r: R, radius: i32, c: Rgb) {
        if r.w() <= 0 || r.h() <= 0 || !self.shown(r) {
            return;
        }
        let (th, w) = (self.th, self.f(1.0).max(1.0));
        let shape = || self.shape((r.w() as f32, r.h() as f32), radius as f32);
        let (l, t, rr, k) = (r.l as f32, r.t as f32, r.r as f32, radius as f32);
        self.light(|p| match th.skin {
            // lit from above, by a star far away
            Skin::Orbit => {
                p.plate(r, shape(), c, 0.93);
                p.frame(r, shape(), th.accent.lerp(th.text, 0.4), 0.10, w);
                p.beam((l + k, t + w / 2.0), (l + k + (rr - l) * 0.55, t + w / 2.0), th.accent, (0.75, 0.0), w);
            }
            // a plate screwed on
            Skin::Cockpit => {
                p.plate(r, shape(), c, 1.0);
                p.frame(r, shape(), th.border, 1.0, w);
                p.beam((l + k, t + w / 2.0), (rr - w, t + w / 2.0), th.text, (0.35, 0.2), w);
            }
            // a pane before the light
            Skin::Eclipse => {
                p.plate(r, shape(), c, 0.94);
                p.frame(r, shape(), th.text, 0.07, w);
                let mid = l + (rr - l) * 0.62;
                p.beam((l + (rr - l) * 0.12, t + w / 2.0), (mid, t + w / 2.0), th.accent.lerp(th.text, 0.4), (0.0, 0.85), w);
                p.beam((mid, t + w / 2.0), (rr - k, t + w / 2.0), th.accent.lerp(th.text, 0.4), (0.85, 0.0), w);
            }
            // a sheet of paper, and a line of the pen along its upper edge
            Skin::Seasons(_) => {
                p.plate(r, shape(), c, 0.94);
                p.frame(r, shape(), th.text, 0.09, w);
                p.beam((l + k * 1.4, t + w * 2.5), (l + k * 1.4 + (rr - l) * 0.4, t + w * 2.5), th.text, (0.26, 0.0), w);
            }
        });
    }

    /// Marks what is chosen.
    pub fn chosen(&self, r: R, radius: i32) {
        let (th, w) = (self.th, self.f(1.5));
        match th.skin {
            Skin::Orbit => {
                self.light(|p| p.plate(r, Shape::Round(radius as f32), th.accent, 0.13));
                self.ring(r, radius, th.accent);
            }
            Skin::Cockpit => self.light(|p| {
                p.plate(r, Shape::Cut(0.0), th.accent, 0.12);
                brackets(p, r, self.f(7.0), th.accent, 1.0, w);
                p.lines(&[(r.l as f32 + w * 1.5, r.t as f32 + self.f(9.0)), (r.l as f32 + w * 1.5, r.b as f32 - self.f(9.0))], th.accent, 1.0, self.f(3.0));
            }),
            Skin::Eclipse => self.light(|p| {
                let (l, rr, b, warm) = (r.l as f32, r.r as f32, r.b as f32 - w / 2.0, th.accent.lerp(th.text, 0.35));
                let mid = l + (rr - l) * 0.3;
                p.fade(&[(l, r.t as f32), (rr, r.t as f32), (rr, b), (l, b)], th.accent, (r.t as f32, 0.0), (b, 0.2));
                p.beam((l, b), (mid, b), warm, (0.15, 1.0), w);
                p.beam((mid, b), (rr, b), warm, (1.0, 0.0), w);
            }),
            // washed with the accent, and underlined by hand
            Skin::Seasons(_) => self.light(|p| {
                p.plate(r, Shape::Round(radius as f32 * 1.15), th.accent, if th.dark { 0.2 } else { 0.15 });
                let (l, b) = (r.l as f32 + self.f(11.0), r.b as f32 - self.f(3.6));
                let long = r.w() as f32 - self.f(22.0);
                p.fill(&[(l, b), (l + long * 0.3, b - w * 0.9), (l + long, b - w * 0.3), (l + long * 0.4, b + w * 0.6)], th.accent, 0.95);
            }),
        }
    }
}
