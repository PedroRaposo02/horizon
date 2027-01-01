use crate::{data::CAP, ui::*};
use std::collections::VecDeque;
use winapi::shared::windef::POINT;

/// The top of a graph that has no natural maximum (disk and network rates): 1, 2 or 5 times a power of ten, `least` or more.
/// Such a label is easy to read, and the scale stays put while the peak wanders below it.
pub(super) fn round_max(peak: f32, least: f32) -> f32 {
    let need = (peak * 1.05).max(least);
    let unit = 10f32.powf(need.log10().floor());
    [1.0, 2.0, 5.0].into_iter().map(|m| m * unit).find(|&top| top >= need).unwrap_or(10.0 * unit)
}

// One set of buffers per paint, shared by thumbnails and all graph tiles.
#[derive(Default)]
pub(super) struct GraphBuffers {
    polygons: Vec<Vec<POINT>>,
}

impl GraphBuffers {
    fn polygon(&mut self, slot: usize, r: R, data: &VecDeque<f32>, ymax: f32) -> &[POINT] {
        let n = data.len();
        if self.polygons.len() <= slot {
            self.polygons.resize_with(slot + 1, Vec::new);
        }
        let pts = &mut self.polygons[slot];
        pts.clear();
        pts.reserve(n + 2);
        pts.extend(data.iter().enumerate().map(|(i, &v)| POINT {
            x: r.r - ((n - 1 - i) as i32) * r.w() / (CAP as i32 - 1),
            y: r.b - 1 - ((v / ymax.max(0.001)).clamp(0.0, 1.0) * (r.h() - 2) as f32) as i32,
        }));
        pts.push(POINT { x: r.r, y: r.b });
        pts.push(POINT { x: pts[0].x, y: r.b });
        pts
    }

    fn line(&self, slot: usize) -> &[POINT] {
        let pts = &self.polygons[slot];
        &pts[..pts.len() - 2] // omit the two vertices closing the fill
    }

    fn lines(&self, g: &G, r: R, shown: &[(usize, Rgb)], big: bool) {
        for &(i, c) in shown {
            let p: Vec<(f32, f32)> = self.line(i).iter().map(|p| (p.x as f32, p.y as f32)).collect();
            match g.th.skin {
                Skin::Orbit => super::orbit::line(g, r, &p, c, big),
                Skin::Cockpit => super::cockpit::line(g, r, &p, c, big),
                Skin::Eclipse => super::eclipse::line(g, r, &p, c, big),
                Skin::Seasons(mood) => super::seasons::line(g, r, &p, c, big, mood),
            }
        }
    }

    /// The small graph of a device, in an instrument that shows its load.
    pub(super) fn thumb(&mut self, g: &G, r: R, series: &[(&VecDeque<f32>, Rgb)], ymax: f32) {
        let load = series.iter().filter_map(|s| s.0.back()).copied().fold(0.0, f32::max) / ymax.max(0.001);
        let c = series.first().map_or(g.th.accent, |s| s.1);
        let draw = |at: R| {
            let shown: Vec<(usize, Rgb)> = series.iter().enumerate().filter(|(_, (data, _))| data.len() >= 2).map(|(i, s)| (i, s.1)).collect();
            for &(i, _) in &shown {
                self.polygon(i, at, series[i].0, ymax);
            }
            self.lines(g, at, &shown, false);
        };
        let load = load.clamp(0.0, 1.0);
        match g.th.skin {
            Skin::Orbit => super::orbit::thumb(g, r, load, c, draw),
            Skin::Cockpit => super::cockpit::thumb(g, r, load, c, draw),
            Skin::Eclipse => super::eclipse::thumb(g, r, load, c, draw),
            Skin::Seasons(mood) => super::seasons::thumb(g, r, load, c, mood, draw),
        }
    }

    /// График: сетка, заливка под линией и сама линия; самое новое значение — справа.
    /// `shade` — слой одной заливкой, без линии (время ядра): рисуется поверх заливок рядов, но под их линиями.
    /// `tag` — метка типа ядра («P», «E», «LP») в левом верхнем углу плитки и тонкая акцентная полоска сверху.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw(&mut self, g: &G, r: R, series: &[(&VecDeque<f32>, Rgb)], shade: Option<(&VecDeque<f32>, Rgb)>, ymax: f32, grid: bool, tag: Option<&str>) {
        let th = g.th;
        let shown: Vec<(usize, Rgb)> = series.iter().enumerate().filter(|(_, (data, _))| data.len() >= 2).map(|(i, s)| (i, s.1)).collect();
        for &(i, _) in &shown {
            self.polygon(i, r, series[i].0, ymax);
        }
        let radius = g.px(if grid { 10.0 } else { 7.0 }).min(r.h() / 4);
        let round = if th.skin == Skin::Cockpit { 0 } else { radius };
        if grid {
            super::art::ground(g, r, ymax == 100.0, |g, r| {
                g.round(r, radius, th.panel);
                g.with_round_clip(r, round, || match th.skin {
                    Skin::Orbit => {
                        for i in 1..4 {
                            g.hline(r.l, r.r, r.t + r.h() * i / 4, th.panel.lerp(th.border, 0.5));
                        }
                        super::orbit::field(g, r)
                    }
                    Skin::Cockpit => super::cockpit::field(g, r, ymax == 100.0),
                    Skin::Eclipse => super::eclipse::field(g, r),
                    Skin::Seasons(mood) => super::seasons::field(g, r, mood),
                });
            });
        } else {
            g.round(r, radius, th.panel);
        }
        g.with_round_clip(r, round, || {
            if let Some((data, color)) = shade.filter(|(d, _)| d.len() >= 2) {
                g.polygon(self.polygon(series.len(), r, data, ymax), th.panel.lerp(color, 0.5));
            }
            self.lines(g, r, &shown, grid);
        });
        if grid && th.skin == Skin::Cockpit {
            super::cockpit::frame(g, r);
            if let (Some(&(i, c)), true) = (shown.first(), ymax == 100.0) {
                let v = series[i].0.back().copied().unwrap_or(0.0);
                let y = self.line(i).last().map_or(r.b, |p| p.y) as f32;
                super::cockpit::flag(g, r, y, &format!("{v:.0}"), if v >= super::strip::HIGH * 100.0 { th.bad } else { c });
            }
        }
        let first = series.first().map_or(th.border, |s| s.1);
        if let Some(tag) = tag {
            if r.w() >= g.px(32.0) && r.h() >= g.px(26.0) {
                let pad_x = g.px(4.0);
                let pad_y = g.px(4.0);
                let bw = g.text_w(tag, Font::Small) + g.px(6.0);
                let bh = g.px(14.0);
                let badge = R::new(r.l + pad_x, r.t + pad_y, (r.l + pad_x + bw).min(r.r - g.px(2.0)), (r.t + pad_y + bh).min(r.b - g.px(2.0)));
                let bg = th.panel.lerp(first, 0.25);
                g.round(badge, g.px(5.0), bg);
                g.text_center(badge, tag, Font::Small, first.readable_on(bg, th.text));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_tops_are_round_and_hold_the_peak() {
        assert_eq!([0.0, 0.9, 1.0, 37.0, 413.0, 3100.0].map(|v| round_max(v, 1.0)), [1.0, 1.0, 2.0, 50.0, 500.0, 5000.0]);
        assert_eq!([0.0, 900.0, 301_000.0, 960_000.0].map(|v| round_max(v, 1000.0)), [1000.0, 1000.0, 500_000.0, 2_000_000.0]);
        for i in 1..5000 {
            let peak = i as f32 * 0.73;
            let top = round_max(peak, 1.0);
            assert!(top >= peak * 1.04 && top <= (peak * 2.7).max(1.0), "{peak} -> {top}");
        }
        // a peak that drifts by a tenth does not move the scale
        assert_eq!(round_max(300.0, 1.0), round_max(330.0, 1.0));
    }

    #[test]
    fn graph_buffers_keep_shade_separate_and_reuse_shorter_lines() {
        let mut buffers = GraphBuffers::default();
        let r = R::new(0, 0, CAP as i32 - 1, 102);
        let full = VecDeque::from(vec![50.0; CAP]);
        let short = VecDeque::from([-1.0, 120.0]);
        let ptr = buffers.polygon(0, r, &full, 100.0).as_ptr();
        buffers.polygon(1, r, &short, 100.0);
        assert_eq!(buffers.line(0).len(), CAP);
        assert_eq!(buffers.line(0)[0].y, 51);

        let pts = buffers.polygon(0, r, &short, 100.0);
        assert_eq!(pts.as_ptr(), ptr);
        let xy: Vec<_> = pts.iter().map(|p| (p.x, p.y)).collect();
        assert_eq!(buffers.line(0).len(), short.len());
        assert_eq!(xy, [(r.r - 1, 101), (r.r, 1), (r.r, 102), (r.r - 1, 102)]);
    }
}
