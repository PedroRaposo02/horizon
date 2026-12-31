//! What only one look has: Orbit, Cockpit and Eclipse draw the same things in their own way.
//! Orbit: everything is a body in space. Cockpit: the instruments of a ship. Eclipse: black, and made of light.
use super::bar::DOCK;
use crate::state::*;
use crate::ui::*;
use smooth_compose::{Align, Painter};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Island, Skin};
use smooth_core::date::minutes;
use smooth_core::skin::{kind, COCKPIT, ECLIPSE};
use smooth_core::{rect, Rect};
use std::f32::consts::TAU;

/// The room the little sky of the clock takes.
pub const SKY: f32 = 16.0;
const CELL: f32 = 7.0;

/// The same number for the same place every time, 0–1: a sky that is painted again must not jump.
fn chance(n: usize, salt: u32) -> f32 {
    let mut x = (n as u32).wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    x = (x ^ (x >> 12)).wrapping_mul(0x297A_2D39);
    (x ^ (x >> 15)) as f32 / u32::MAX as f32
}

/// On the glass and under everything else.
pub fn under(ui: &mut Ui, w: &What) {
    if matches!(w, What::Tip(_) | What::Nook(_) | What::Carried(_)) {
        return;
    }
    let a = ui.p.area();
    let small = matches!(w, What::Island(_)) || a.h < 70.0;
    let a = if *w == What::Island(Island::Apps) { rect(a.x, a.y, a.w, DOCK) } else { a };
    // The dock goes on below the screen, without corners there.
    let q = super::radius(w, a);
    let shape = if *w == What::Island(Island::Apps) { rect(a.x, a.y, a.w, a.h + q) } else { a };
    let c = ui.c;
    ui.p.clip(a);
    match ui.st.cfg.look.skin {
        Skin::Orbit => ui.p.within(shape, q, |p| space(p, &c, a, small)),
        Skin::Cockpit => {
            panel(ui, a, small);
            if *w == What::Island(Island::Clock) {
                // The day, from one midnight to the next.
                cells(ui, rect(a.x + 12.0, a.bottom() - 5.0, a.w - 24.0, 2.0), minutes(ui.st.now) as f32 / 1440.0);
            }
        }
        Skin::Eclipse => ui.p.within(shape, q, |p| light(p, &c, a, small)),
    }
    if *w == What::Island(Island::Apps) && ui.st.cfg.look.skin == Skin::Orbit {
        ui.p.fill(rect(a.x + 12.0, 27.5, a.w - 24.0, 1.0), 0.0, ui.c.accent.alpha(0.3));
    }
    ui.p.unclip();
}

fn space(p: &Painter, c: &Palette, a: Rect, small: bool) {
    let q = a.inset(10.0, 4.0);
    let n = if small { a.w / 9.0 } else { (a.w * a.h / 1900.0).min(300.0) } as usize;
    for i in 0..n {
        let (x, y, s) = (q.x + q.w * chance(i, 1), q.y + q.h * chance(i, 2), chance(i, 3));
        let col = if i % 7 == 0 { c.accent } else if c.dark { Color::WHITE } else { c.text };
        p.circle(x, y, 0.4 + 0.5 * s * s, col.alpha((0.16 + 0.6 * s * s * s) * if small { 0.6 } else { 1.0 }));
    }
    if small {
        return;
    }
    // A planet far below, with the light of the wallpaper along its horizon.
    let far = a.w * 1.15;
    let (x, y) = (a.x + a.w * 0.66, a.bottom() + far - (a.h * 0.075).min(46.0));
    p.circle(x, y, far, if c.dark { Color::BLACK.alpha(0.34) } else { c.accent.alpha(0.2) });
    for i in 1..=16 {
        let wide = (a.h / 1200.0).clamp(0.12, 0.5) * (i * i) as f32;
        p.arc(x, y, far + wide / 2.0, wide, 0.0, 1.0, c.accent.alpha(0.022));
    }
    p.arc(x, y, far, 1.4, 0.0, 1.0, c.accent.alpha(0.7));
    // Two orbits, and who goes round there.
    let (x, y) = (a.right() - 26.0, a.y + 8.0);
    for (i, r) in [58.0f32, 104.0].into_iter().enumerate() {
        p.arc(x, y, r, 1.0, 0.0, 1.0, c.text.alpha(0.13));
        let (s, k) = (TAU * (0.735 - 0.01 * i as f32)).sin_cos();
        p.circle(x + r * s, y - r * k, 3.4 - i as f32, if i == 0 { c.accent.alpha(0.75) } else { c.text.alpha(0.45) });
    }
}

fn panel(ui: &mut Ui, a: Rect, small: bool) {
    let ink = ui.c.text;
    if !small {
        for i in 1..(a.w / 24.0) as i32 {
            ui.p.fill(rect(a.x + i as f32 * 24.0, a.y, 1.0, a.h), 0.0, ink.alpha(if i % 5 == 0 { 0.07 } else { 0.03 }));
        }
        for i in 1..(a.h / 24.0) as i32 {
            ui.p.fill(rect(a.x, a.y + i as f32 * 24.0, a.w, 1.0), 0.0, ink.alpha(if i % 5 == 0 { 0.07 } else { 0.03 }));
        }
        // Rulers along two sides.
        for i in 3..((a.h - 20.0) / 8.0) as i32 {
            ui.p.fill(rect(a.x + 2.0, a.y + i as f32 * 8.0, if i % 5 == 0 { 7.0 } else { 3.0 }, 1.0), 0.0, ink.alpha(0.4));
        }
        for i in 3..((a.w - 20.0) / 8.0) as i32 {
            ui.p.fill(rect(a.x + i as f32 * 8.0, a.y + 2.0, 1.0, if i % 5 == 0 { 6.0 } else { 3.0 }), 0.0, ink.alpha(0.4));
        }
        // Which panel this is, as on the plate of a machine.
        let plate = format!("HZN-{:03} / {:.0}.{:.0}", (a.w * 7.0 + a.h * 3.0) as u32 % 1000, a.w, a.h);
        ui.p.text(&plate, rect(a.x + 16.0, a.bottom() - 11.0, 160.0, 9.0), Ui::style(7.5, 600, ink.alpha(0.45), Align::Left));
        for i in 0..7 {
            let x = a.right() - 60.0 + i as f32 * 6.0;
            ui.p.line((x, a.bottom() - 3.0), (x + 5.0, a.bottom() - 9.0), 2.0, ui.c.accent.alpha(0.8));
        }
    }
    let (l, t, c) = ((a.h * 0.22).min(14.0), 1.5, ui.c.accent);
    for (left, top) in [(true, true), (false, true), (true, false), (false, false)] {
        let (x, y) = (if left { a.x } else { a.right() }, if top { a.y } else { a.bottom() });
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

fn light(p: &Painter, c: &Palette, a: Rect, small: bool) {
    if small {
        return p.glow(a.x + a.w * 0.12, a.y, a.h * 1.6, c.accent.alpha(0.42));
    }
    p.glow(a.x + a.w * 0.16, a.y - 30.0, a.w.max(a.h) * 0.62, c.accent.alpha(0.30));
    // Threads of light that hang through the dark, denser near the source.
    let n = (a.w / 5.0) as usize;
    for i in 0..n {
        let (x, s) = (chance(i, 5).powf(1.35), chance(i, 6));
        let long = a.h * (0.25 + 0.75 * chance(i, 7));
        let col = if i % 3 == 0 { Color::WHITE } else { c.accent };
        let most = 0.05 + if col == Color::WHITE { 0.2 } else { 0.4 } * s.powi(5) * (1.0 - 0.6 * x);
        let r = rect(a.x + 8.0 + (a.w - 16.0) * x, a.y, if s > 0.93 { 1.6 } else { 0.8 }, long);
        p.fill_gradient(r, 0.0, &[(0.0, col.alpha(most)), (0.5, col.alpha(most * 0.45)), (1.0, col.alpha(0.0))], false);
    }
}

/// A dark body in front of its sun.
fn eclipse(p: &Painter, x: f32, y: f32, r: f32, c: Color) {
    p.glow(x, y, r * 2.3, c.alpha(0.75));
    p.circle(x, y, r * 1.12, c.mix(Color::WHITE, 0.35));
    p.circle(x - r * 0.05, y + r * 0.05, r, Color::BLACK);
}
fn planet(p: &Painter, x: f32, y: f32, r: f32, c: Color) {
    p.glow(x, y, r * 2.2, c.alpha(0.45));
    p.circle(x, y, r, c);
    // Its night side.
    p.arc(x, y, r * 0.78, r * 0.44, 0.27, 0.62, Color::BLACK.alpha(0.32));
}

/// The bar of a slider. `head` is the room of its symbol.
pub fn slider(ui: &mut Ui, r: Rect, v: f32, head: f32) {
    let c = ui.c;
    if kind() == COCKPIT {
        if head > 0.0 {
            ui.p.fill(rect(r.x, r.y, head, r.h), 0.0, c.accent);
        }
        return cells(ui, rect(r.x + head + 2.0, r.y + r.h * 0.2, r.w - head - 2.0, r.h * 0.6), v);
    }
    if head > 0.0 {
        ui.p.circle(r.x + head / 2.0, r.cy(), head * 0.42, c.accent);
    }
    let from = if head > 0.0 { head + 6.0 } else { 0.0 };
    path(ui, rect(r.x + from, r.y, r.w - from, r.h), v, (r.h * 0.27).min(9.0));
}
/// A thin one, for the volume of one program.
pub fn thin(ui: &mut Ui, r: Rect, v: f32) {
    if kind() == COCKPIT {
        cells(ui, rect(r.x, r.cy() - 4.0, r.w, 8.0), v)
    } else {
        path(ui, r, v, 5.5)
    }
}
/// The one that is chosen among some that stand side by side.
pub fn chosen(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    match kind() {
        COCKPIT => {
            ui.p.fill(r, 0.0, c.accent.alpha(0.2));
            ui.p.fill(rect(r.x, r.y, 3.0, r.h), 0.0, c.accent);
        }
        ECLIPSE => {
            ui.p.clip(r);
            ui.p.glow(r.cx(), r.bottom() + 6.0, r.w.min(110.0) * 0.55, c.accent.alpha(0.6));
            ui.p.unclip();
            let w = r.w * 0.36;
            ui.p.fill_gradient(rect(r.cx() - w, r.bottom() - 1.5, 2.0 * w, 1.5), 0.0, &[(0.0, c.accent.alpha(0.0)), (0.5, c.accent.mix(Color::WHITE, 0.5)), (1.0, c.accent.alpha(0.0))], true);
        }
        _ => {
            ui.p.fill(r, 9.5, c.raised);
            ui.p.stroke(r, 9.5, 1.0, c.accent.alpha(0.55));
            ui.p.circle(r.right() - r.h * 0.42, r.y + 0.5, 2.4, c.accent);
        }
    }
}
/// How much there is of what a whole bar stands for, behind its words.
pub fn full(ui: &mut Ui, r: Rect, q: f32, v: f32) {
    let c = ui.c;
    let to = r.h + (r.w - r.h) * v;
    let lit = c.accent.mix(if c.dark { Color::WHITE } else { c.accent }, 0.45);
    match kind() {
        COCKPIT => {
            ui.p.fill(rect(r.x, r.y, to, r.h), 0.0, c.accent.alpha(0.16));
            cells(ui, rect(r.x + 16.0, r.bottom() - 9.0, r.w - 32.0, 4.0), v);
        }
        ECLIPSE => {
            ui.p.fill_gradient(rect(r.x, r.y, to, r.h), 0.0, &[(0.0, c.accent.alpha(0.0)), (0.75, c.accent.alpha(0.14)), (1.0, c.accent.alpha(0.6))], true);
            ui.p.fill(rect(r.x + to - 1.5, r.y, 1.5, r.h), 0.0, lit);
        }
        _ => {
            // The day side of a planet that turns into view.
            ui.p.fill_gradient(rect(r.x, r.y, to, r.h), q, &[(0.0, c.accent.alpha(0.06)), (0.7, c.accent.alpha(0.28)), (1.0, c.accent.alpha(0.62))], true);
            ui.p.arc(r.x + to - r.h / 2.0, r.cy(), r.h / 2.0 - 0.8, 1.6, 0.0, 0.5, lit);
        }
    }
}

/// What the sign for playing lies on. Gives the colour of the sign.
pub fn play(ui: &mut Ui, r: Rect) -> Color {
    let c = ui.c;
    match kind() {
        COCKPIT => {
            ui.p.fill(r, 0.0, c.accent);
            c.on_accent
        }
        ECLIPSE => {
            eclipse(&ui.p, r.cx(), r.cy(), r.h * 0.44, c.accent);
            Color::WHITE
        }
        _ => {
            ui.p.orbit((r.cx(), r.cy()), (r.h * 0.72, r.h * 0.2), -0.35, 1.4, (0.0, 1.0), c.text.alpha(0.8));
            planet(&ui.p, r.cx(), r.cy(), r.h * 0.46, c.accent);
            c.on_accent
        }
    }
}
/// A button that is the one to press.
pub fn primary(ui: &mut Ui, r: Rect, q: f32) -> Color {
    let c = ui.c;
    if kind() != ECLIPSE {
        ui.p.fill(r, q, c.accent);
        return c.on_accent;
    }
    ui.p.clip(r);
    ui.p.glow(r.cx(), r.bottom(), r.w * 0.6, c.accent.alpha(0.55));
    ui.p.unclip();
    ui.p.stroke(r, q, 1.2, c.accent);
    c.accent.mix(if c.dark { Color::WHITE } else { Color::BLACK }, 0.45)
}
fn path(ui: &mut Ui, r: Rect, v: f32, knob: f32) {
    let (c, y) = (ui.c, r.cy());
    let x = r.x + knob + (r.w - 2.0 * knob) * v;
    ui.p.fill(rect(r.x, y - 0.5, r.w, 1.0), 0.0, c.text.alpha(0.32));
    if kind() == ECLIPSE {
        ui.p.fill_gradient(rect(r.x, y - 1.0, x - r.x, 2.0), 0.0, &[(0.0, c.accent.alpha(0.0)), (0.7, c.accent), (1.0, Color::WHITE)], true);
        return eclipse(&ui.p, x, y, knob * 0.95, c.accent);
    }
    for i in 0..=4 {
        ui.p.circle(r.x + r.w * i as f32 / 4.0, y, 1.5, c.text.alpha(0.45));
    }
    ui.p.fill_gradient(rect(r.x, y - 1.25, x - r.x, 2.5), 0.0, &[(0.0, c.accent.alpha(0.1)), (1.0, c.accent)], true);
    planet(&ui.p, x, y, knob, c.accent);
    ui.p.orbit((x, y), (knob * 1.75, knob * 0.5), -0.35, 1.2, (0.0, 1.0), c.text.alpha(0.85));
}
pub fn switch(ui: &Ui, t: Rect, on: bool) {
    let (c, p, r) = (ui.c, &ui.p, t.h / 2.0);
    if kind() == COCKPIT {
        p.stroke(t, 0.0, 1.0, if on { c.accent } else { c.text.alpha(0.4) });
        let half = rect(if on { t.cx() } else { t.x } + 3.0, t.y + 3.0, t.w / 2.0 - 6.0, t.h - 6.0);
        p.fill(half, 0.0, if on { c.accent } else { c.text.alpha(0.4) });
        let other = rect(if on { t.x } else { t.cx() }, t.y, t.w / 2.0, t.h);
        return p.text(if on { "I" } else { "O" }, other, Ui::style(9.0, 700, c.text.alpha(0.7), Align::Center));
    }
    let (x, y) = (if on { t.right() - r } else { t.x + r }, t.cy());
    p.fill(rect(t.x + 4.0, y - 0.5, t.w - 8.0, 1.0), 0.0, c.text.alpha(0.35));
    match (kind() == ECLIPSE, on) {
        (true, true) => eclipse(p, x, y, r * 0.66, c.accent),
        (false, true) => {
            planet(p, x, y, r * 0.66, c.accent);
            p.orbit((x, y), (r * 1.2, r * 0.36), -0.35, 1.2, (0.0, 1.0), c.text.alpha(0.85));
        }
        _ => p.arc(x, y, r * 0.6, 1.4, 0.0, 1.0, c.dim),
    }
}

/// How much of something is in use. `bare`: there is nothing written in the middle.
pub fn gauge(ui: &mut Ui, (x, y): (f32, f32), r: f32, width: f32, v: f32, (col, track): (Color, Color), bare: bool) {
    let (v, p) = (v.clamp(0.0, 1.0), &ui.p);
    match kind() {
        COCKPIT if bare => {
            for i in 0..5 {
                let (h, on) = (r * (0.5 + 0.36 * i as f32), v * 5.0 > i as f32 + 0.25);
                p.fill(rect(x - r + i as f32 * r * 0.42, y + r - h, r * 0.27, h), 0.0, if on { col } else { track });
            }
        }
        COCKPIT => {
            for i in 0..12 {
                let at = i as f32 / 12.0;
                p.arc(x, y, r, width, at + 0.012, at + 0.07, if at < v { col } else { track });
            }
        }
        // The sun comes out from behind the moon as there is more to do.
        ECLIPSE if bare => {
            p.glow(x, y, r * 2.0, col.alpha(0.15 + 0.5 * v));
            p.circle(x, y, r, col.mix(Color::WHITE, 0.25));
            let b = rect(x - r - 1.0, y - r - 1.0, 2.0 * r + 2.0, 2.0 * r + 2.0);
            ui.p.clip(b);
            ui.p.circle(x - (0.12 + 1.9 * v) * r, y + 0.1 * r, r * 1.0, Color::BLACK);
            ui.p.unclip();
        }
        _ => {
            p.arc(x, y, r, 1.0, 0.0, 1.0, track.alpha((track.a * 1.6).min(1.0)));
            p.arc(x, y, r, width * 0.7, 0.0, v, col);
            let (s, k) = (v * TAU).sin_cos();
            p.circle(x + r * s, y - r * k, width * 0.95, col);
            if bare {
                p.circle(x, y, r * 0.3, col.alpha(0.7));
            }
        }
    }
}

/// Whether the clock has a sky beside its digits.
pub fn has_sky(st: &State) -> bool {
    st.cfg.look.skin != Skin::Cockpit
}
pub fn sky(ui: &mut Ui, r: Rect) {
    let (x, y, c) = (r.cx(), r.cy(), ui.c);
    if kind() == ECLIPSE {
        return eclipse(&ui.p, x, y, 5.6, c.accent);
    }
    // The moon goes round once an hour.
    let m = (minutes(ui.st.now) % 60) as f32 / 60.0;
    gauge(ui, (x, y), 6.4, 2.2, m, (c.accent, c.text.alpha(0.25)), true);
}

/// Behind an app on the dock: `n` is its place, `windows` how many it has open.
pub fn app(ui: &mut Ui, r: Rect, n: usize, windows: usize, front: bool, alert: bool) {
    let c = ui.c;
    let (x, y, col) = (r.cx(), r.y + 28.0, if alert { c.warn } else { c.accent });
    match kind() {
        COCKPIT => {
            ui.p.fill(rect(r.x, r.y + 8.0, 1.0, DOCK - 16.0), 0.0, c.text.alpha(0.14));
            if front {
                ui.p.fill(rect(r.x + 1.0, r.y + 1.5, r.w - 1.0, DOCK - 3.0), 0.0, col.alpha(0.2));
                ui.p.fill(rect(r.x + 1.0, r.y, r.w - 1.0, 2.0), 0.0, col);
            }
            // The number that opens it together with the Windows key.
            if n < 9 {
                ui.p.text(&format!("{}", n + 1), rect(r.x + 4.0, r.y + 3.0, 10.0, 9.0), Ui::style(8.0, 600, c.text.alpha(0.6), Align::Left));
            }
        }
        ECLIPSE if windows > 0 => {
            let (w, most) = if front { (34.0, 0.85) } else { (22.0, 0.34) };
            ui.p.fill_gradient(rect(x - w / 2.0, r.y, w, DOCK), 0.0, &[(0.0, col.alpha(0.0)), (0.45, col.alpha(most * 0.22)), (1.0, col.alpha(most))], false);
        }
        ECLIPSE => {}
        _ if windows > 0 => {
            ui.p.arc(x, y, 23.5, 1.0, 0.0, 1.0, col.alpha(if front { 0.9 } else { 0.38 }));
            if front {
                ui.p.glow(x, y, 32.0, col.alpha(0.5));
            }
            // A moon for every window.
            for i in 0..windows.min(5) {
                let (s, k) = (TAU * (0.125 + i as f32 * 0.085)).sin_cos();
                ui.p.circle(x + 23.5 * s, y - 23.5 * k, 2.9, col);
            }
        }
        _ => {}
    }
}

/// The start button.
pub fn mark(p: &Painter, c: &Palette, t: Rect) {
    let (x, y, hot) = (t.cx(), t.cy(), c.accent.mix(Color::WHITE, 0.4));
    match kind() {
        COCKPIT => {
            p.arc(x, y, 12.5, 1.4, 0.0, 1.0, c.text.alpha(0.8));
            for i in 0..4 {
                let (s, k) = (TAU * i as f32 / 4.0).sin_cos();
                p.line((x + 8.0 * s, y - 8.0 * k), (x + 17.0 * s, y - 17.0 * k), 1.6, c.text);
                let at = 0.045 + i as f32 / 4.0;
                p.arc(x, y, 6.5, 2.2, at, at + 0.16, c.accent);
            }
            p.circle(x, y, 1.8, c.accent);
        }
        ECLIPSE => {
            p.glow(x, y, 24.0, c.accent.alpha(0.95));
            eclipse(p, x, y, 11.5, c.accent);
            p.glow(x + 8.5, y - 8.5, 9.0, Color::WHITE);
        }
        // As it is seen: the disk before it, and the light of the disk behind it bent over and under the shadow.
        _ => {
            p.glow(x, y, 23.0, c.accent.alpha(0.6));
            p.orbit((x, y), (18.0, 3.8), -0.22, 2.4, (0.0, 1.0), c.accent);
            p.circle(x, y, 11.2, c.accent);
            p.circle(x, y, 10.0, hot);
            p.circle(x, y, 8.6, Color::BLACK);
            p.orbit((x, y), (18.0, 3.8), -0.22, 2.8, (0.0, 0.5), hot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_sky_stays_where_it_is() {
        let sky: Vec<f32> = (0..300).map(|i| chance(i, 1)).collect();
        assert!(sky.iter().all(|v| (0.0..=1.0).contains(v)));
        assert_eq!(sky[7], chance(7, 1));
        for part in 0..4 {
            let n = sky.iter().filter(|v| (**v * 4.0).min(3.0) as i32 == part).count();
            assert!((45..=105).contains(&n), "{n} of 300 in quarter {part}");
        }
    }
}
