//! What only one look has: the marks that Orbit, Cockpit and Eclipse draw on the same views.
use super::bar::DOCK;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Island, Skin};
use smooth_core::date::minutes;
use smooth_core::{rect, Rect};

/// The room the little sky of the clock takes.
pub const SKY: f32 = 16.0;
const CELL: f32 = 7.0;

/// On the glass and under everything else.
pub fn under(ui: &mut Ui, w: &What) {
    if ui.st.cfg.look.skin != Skin::Cockpit || matches!(w, What::Tip(_) | What::Nook(_) | What::Carried(_) | What::Music) {
        return;
    }
    let a = ui.p.area();
    let a = if *w == What::Island(Island::Apps) { rect(a.x, a.y, a.w, DOCK) } else { a };
    brackets(ui, a);
    if *w == What::Island(Island::Clock) {
        // The day, from one midnight to the next.
        cells(ui, rect(a.x + 12.0, a.bottom() - 5.0, a.w - 24.0, 2.0), minutes(ui.st.now) as f32 / 1440.0);
    }
}
fn brackets(ui: &mut Ui, a: Rect) {
    let (l, t, c) = ((a.h * 0.22).min(12.0), 1.5, ui.c.accent);
    for (x, y) in [(a.x, a.y), (a.right(), a.y), (a.x, a.bottom()), (a.right(), a.bottom())] {
        let (left, top) = (x == a.x, y == a.y);
        ui.p.fill(rect(if left { x } else { x - l }, if top { y } else { y - t }, l, t), 0.0, c);
        ui.p.fill(rect(if left { x } else { x - t }, if top { y } else { y - l }, t, l), 0.0, c);
    }
}
fn cells(ui: &mut Ui, r: Rect, v: f32) {
    let n = (r.w / CELL).floor().max(1.0);
    let w = r.w / n;
    for i in 0..n as usize {
        let on = (i as f32 + 0.5) / n <= v;
        ui.p.fill(rect(r.x + i as f32 * w, r.y, w - 2.0, r.h), 0.0, if on { ui.c.accent } else { ui.c.track });
    }
}
/// The bar of a slider, if this look has its own. `head` is the room of its symbol.
pub fn slider(ui: &mut Ui, r: Rect, v: f32, head: f32) -> bool {
    let own = ui.st.cfg.look.skin == Skin::Cockpit;
    if own {
        if head > 0.0 {
            ui.p.fill(rect(r.x, r.y, head, r.h), 0.0, ui.c.accent);
        }
        cells(ui, rect(r.x + head + 2.0, r.y + r.h * 0.2, r.w - head - 2.0, r.h * 0.6), v);
    }
    own
}
/// Whether the clock has a sky beside its digits.
pub fn has_sky(st: &State) -> bool {
    st.cfg.look.skin != Skin::Cockpit
}
pub fn sky(ui: &mut Ui, r: Rect) {
    let (x, y, c) = (r.cx(), r.cy(), ui.c);
    if ui.st.cfg.look.skin == Skin::Eclipse {
        ui.p.circle(x, y, 7.5, c.accent.alpha(0.25));
        ui.p.circle(x + 0.7, y - 0.7, 6.4, c.accent);
        return ui.p.circle(x, y, 5.8, smooth_core::color::Color::BLACK);
    }
    // The moon goes round once an hour.
    let m = (minutes(ui.st.now) % 60) as f32 / 60.0;
    ui.p.ring(x, y, 6.0, 1.4, m, c.accent, c.text.alpha(0.25));
    let (s, k) = (m * std::f32::consts::TAU).sin_cos();
    ui.p.circle(x + 6.0 * s, y - 6.0 * k, 2.2, c.accent);
}
/// The app in front.
pub fn front(ui: &mut Ui, r: Rect) {
    if ui.st.cfg.look.skin == Skin::Orbit {
        ui.p.orbit((r.cx(), r.y + 28.0), (24.5, 8.5), -0.38, 1.4, ui.c.accent);
    }
}
