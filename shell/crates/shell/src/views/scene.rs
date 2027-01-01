//! What is written over the scene of Alt+Tab: names, keys, and in Cockpit the instruments. The rest is in `carousel.hlsl`.
use crate::carousel::{Faces, Shown, Told};
use vitral_compose::{Align, Painter, TextStyle};
use vitral_core::carousel::{Card, Carousel};
use vitral_core::color::{rgb, Color};
use vitral_core::config::{EclipseScene, Skin};
use vitral_core::seasons::season;
use vitral_core::{rect, Rect};

/// Between two windows, in degrees of the compass of Cockpit.
const TURN: f32 = 24.0;

fn style(size: f32, weight: u16, color: Color, align: Align) -> TextStyle {
    TextStyle { size, weight, align, color, wrap: false }
}

/// Everything the names need to know.
struct Over<'a, 'p> {
    p: &'a mut Painter<'p>,
    faces: &'a Faces,
    lamp: Color,
    ink: Color,
    dark: Color,
    /// Points in the height of a screen, and the middle of it.
    k: f32,
    mid: (f32, f32),
    there: f32,
}
impl Over<'_, '_> {
    fn at(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (self.mid.0 + x * self.k, self.mid.1 + y * self.k)
    }
    fn face(&self, w: &Shown, r: Rect, a: f32) -> bool {
        let Some(i) = self.faces.get(&w.icon).and_then(|f| f.as_deref()) else { return false };
        self.p.image_fit(i, r, a);
        true
    }
    fn text(&self, s: &str, r: Rect, size: f32, weight: u16, c: Color, align: Align) {
        self.p.text(s, r, style(size, weight, c, align));
    }
    /// A sign, a name and what goes on, in one line around `x`. `room`: no wider than this.
    fn name(&self, w: &Shown, key: Option<usize>, (x, y): (f32, f32), room: f32, size: f32, a: f32, plate: bool) {
        self.named(w, key, (x, y), room, size, a, plate, false);
    }
    fn named(&self, w: &Shown, key: Option<usize>, (x, y): (f32, f32), room: f32, size: f32, a: f32, plate: bool, keep: bool) {
        let tall = size * 2.2;
        let pic = if self.faces.get(&w.icon).is_some_and(|f| f.is_some()) { size * 1.35 } else { 0.0 };
        let gap = if pic > 0.0 { size * 0.55 } else { 0.0 };
        let num = key.map(|n| n.to_string()).unwrap_or_default();
        let wide = |s: &str, size: f32, weight| if s.is_empty() { 0.0 } else { self.p.measure(s, size, weight).ceil() + 1.0 };
        let digit = if num.is_empty() { 0.0 } else { size * 1.35 };
        let free = (room - pic - gap - digit - 2.0 * size).max(0.0);
        let name = wide(&w.name, size, 600).min(free);
        let note = wide(&w.note, size * 0.86, 400).min((free - name - size).max(0.0)).min(room * 0.45);
        let note = if note < size * 3.0 { 0.0 } else { note };
        let all = pic + gap + name + digit + if note > 0.0 { note + size } else { 0.0 } + 1.7 * size;
        let r = rect((x - all / 2.0).clamp(8.0, (self.p.size.0 - all - 8.0).max(8.0)), y, all, tall);
        // Many names at once, and all the time: each is drawn only once.
        if keep {
            let (rgb, all) = (self.lamp, r.w);
            let key = format!("{}\t{}\t{}\t{num}\t{size}\t{all}\t{name}\t{note}\t{}\t{}\t{}", w.name, w.note, w.icon, rgb.r, rgb.g, rgb.b);
            self.p.keep(&key, r, a, |p| Over { p, ..*self }.line(w, &num, (pic, gap, name, note, digit), rect(0.0, 0.0, r.w, r.h), size, 1.0, false));
        } else {
            self.line(w, &num, (pic, gap, name, note, digit), r, size, a, plate);
        }
    }
    fn line(&self, w: &Shown, num: &str, (pic, gap, name, note, digit): (f32, f32, f32, f32, f32), r: Rect, size: f32, a: f32, plate: bool) {
        let tall = r.h;
        if plate {
            self.p.fill(r, tall / 2.0, self.dark.alpha(0.78 * a));
            self.p.stroke(r, tall / 2.0, 1.0, self.lamp.alpha(0.35 * a));
        } else {
            self.p.fill(r, tall / 2.0, self.dark.alpha(if self.dark == Color::BLACK { 0.84 } else { 0.55 } * a));
        }
        let mut x = r.x + size * 0.85;
        if self.face(w, rect(x, r.cy() - pic / 2.0, pic, pic), a) {
            x += pic + gap;
        }
        self.text(&w.name, rect(x, r.y, name, tall), size, 600, self.ink.alpha(a), Align::Left);
        x += name;
        if note > 0.0 {
            self.text(&w.note, rect(x + size, r.y, note, tall), size * 0.86, 400, self.lamp.alpha(a), Align::Left);
        }
        if digit > 0.0 {
            self.text(num, rect(r.right() - digit - size * 0.4, r.y, digit, tall), size * 0.86, 600, self.ink.alpha(0.6 * a), Align::Center);
        }
    }
    fn close(&self, c: (f32, f32), side: f32, on: bool, a: f32, round: bool) -> Rect {
        let r = rect(c.0 - side / 2.0, c.1 - side / 2.0, side, side);
        let col = if on { rgb(0xd8343c).alpha(a) } else { self.dark.alpha(0.86 * a) };
        if round {
            self.p.circle(c.0, c.1, side / 2.0, col);
            self.p.arc(c.0, c.1, side / 2.0, 1.0, 0.0, 1.0, self.ink.alpha(0.35 * a));
        } else {
            self.p.fill(r, 0.0, col);
            self.p.stroke(r, 0.0, 1.0, self.lamp.alpha(0.7 * a));
        }
        self.p.icon('\u{E711}', r, side * 0.42, self.ink.alpha(a));
        r
    }
}

/// Returns where the buttons to close a window are, in pixels. `bare`: whose picture is not there.
pub fn draw(p: &mut Painter, s: &Carousel, cards: &[Card], told: &Told, faces: &Faces, on_close: Option<isize>, bare: &dyn Fn(isize) -> bool) -> Vec<(isize, Rect)> {
    let there = if s.going() { (1.0 - 5.0 * s.grown()).max(0.0) } else { ((s.open() - 0.35) / 0.65).max(0.0) };
    let mut out = vec![];
    if there <= 0.01 {
        return out;
    }
    let (w, h) = p.size;
    let scale = p.scale;
    let dark = match s.skin {
        Skin::Orbit => rgb(0x060b1c),
        Skin::Cockpit => rgb(0x0a1014),
        Skin::Eclipse => Color::BLACK,
        Skin::Seasons => season::paper(told.season / 2, told.season % 2 == 0)[0],
    };
    let ink = match s.skin {
        Skin::Cockpit => rgb(0xdce5ea),
        Skin::Seasons => season::paper(told.season / 2, told.season % 2 == 0)[2],
        _ => Color::WHITE,
    };
    let o = Over { p, faces, lamp: rgb(told.lamp), ink, dark, k: h, mid: (w / 2.0, h / 2.0), there };
    let of = |key: isize| told.wins.iter().position(|w| w.key == key).map(|i| (i, &told.wins[i]));
    let mut last = None;
    for (nth, c) in cards.iter().enumerate() {
        let Some((i, w)) = of(c.key) else { continue };
        // Whether something nearer lies over this point.
        let hidden = |(x, y): (f32, f32)| cards[nth + 1..].iter().any(|n| n.there > 0.3 && n.holds(x, y));
        let a = there * c.there;
        if a < 0.02 {
            continue;
        }
        let chosen = c.key == s.chosen;
        let b = c.bounds();
        let low = o.at(c.on_screen(0.0, 1.0));
        if bare(c.key) {
            let (x, y) = o.at(c.on_screen(0.0, 0.0));
            let side = (b.h * o.k * 0.34).min(96.0);
            o.face(w, rect(x - side / 2.0, y - side / 2.0, side, side), a);
        }
        let digit = (i < 9 && told.words.is_empty()).then_some(i + 1);
        match s.skin {
            Skin::Cockpit if !chosen && hidden((b.cx(), b.bottom() + 0.02)) => {}
            Skin::Cockpit => target(&o, s, c, (i, told.wins.len()), w, a),
            Skin::Eclipse if chosen => {
                // It stands in the middle before its window does, over everything.
                let y = o.mid.1 + s.foot() * o.k;
                last = Some((w, digit, (y + (low.1 - y) * c.lit + 12.0).min(h - 48.0)));
            }
            _ if chosen => {
                let y = (low.1 + 12.0).min(h - 48.0);
                o.name(w, digit, (low.0, y), (o.k * 0.95).min(o.p.size.0 - 24.0), 16.0, a * c.lit, true);
            }
            // On a strip of the same paper, like what is written under a picture.
            Skin::Seasons => o.name(w, digit, (low.0, low.1 + 9.0), (b.w * o.k * 1.25).max(110.0), 12.0, a * (1.0 - c.lit * 2.0).max(0.0), true),
            Skin::Orbit => {
                // Whose name would lie on another window or before the hole has only its sign.
                let far = b.cx().hypot(b.cy() + 0.17);
                if c.light > 0.68 {
                    o.name(w, digit, (low.0, low.1 + 6.0), b.w * o.k * 1.35, 12.5, a * ((c.light - 0.68) * 9.0).min(1.0), false);
                } else if far > 0.34 && !hidden((b.cx(), b.bottom() + 0.02)) {
                    let side = (b.h * o.k * 0.14).clamp(13.0, 24.0);
                    o.face(w, rect(low.0 - side / 2.0, low.1 + 5.0, side, side), a * ((far - 0.34) * 12.0).min(1.0));
                }
            }
            Skin::Eclipse if s.scene != EclipseScene::Aisle => {
                // Everybody has a name here, also the smallest.
                let size = if b.h > 0.13 { 12.5 } else { 11.5 };
                // In steps, or a name that does not fit would be another one in every picture.
                let room = ((b.w * 1.12 + 0.012).max(0.13) * o.k / 16.0).floor() * 16.0;
                let a = a * (1.0 - c.lit * 2.2).max(0.0);
                if a > 0.01 {
                    o.named(w, digit, (low.0, low.1 + 4.0), room, size, a, false, true);
                }
            }
            Skin::Eclipse => {
                let foot = c.on_screen(0.0, 1.0);
                if c.lit > 0.45 || [b.x, foot.0, b.right()].iter().any(|x| hidden((*x, foot.1 + 0.02))) {
                } else if b.h > 0.17 {
                    o.name(w, digit, (low.0, low.1 + 3.0), b.w.max(b.h * 1.5) * o.k * 1.05, 12.5, a, false);
                } else {
                    let side = (b.h * o.k * 0.2).clamp(13.0, 20.0);
                    o.face(w, rect(low.0 - side / 2.0, low.1 + 4.0, side, side), a * c.light);
                }
            }
        }
        if (chosen && c.lit > 0.9 && s.clear()) || (c.near > 0.3 && !chosen) {
            let (x, y) = o.at(c.on_screen(1.0, -1.0));
            let side = if chosen { 28.0 } else { 24.0 };
            let at = if s.skin == Skin::Cockpit { (x - side / 2.0 - 12.0, y + side / 2.0 + 12.0) } else { (x - side * 0.2, y + side * 0.2) };
            let r = o.close(at, side, on_close == Some(c.key), a * if chosen { (c.lit - 0.9) * 10.0 } else { c.near }, s.skin != Skin::Cockpit);
            out.push((c.key, rect(r.x * scale, r.y * scale, r.w * scale, r.h * scale)));
        }
    }
    if let Some((w, digit, y)) = last {
        o.name(w, digit, (o.mid.0, y), (o.k * 0.95).min(o.p.size.0 - 24.0), 16.0, there, true);
    }
    if s.skin == Skin::Cockpit {
        bridge(&o, s, told);
    }
    let words = if told.empty.is_empty() { told.words.clone() } else if told.words.is_empty() { told.empty.clone() } else { format!("{}  \u{b7}  {}", told.words, told.empty) };
    if !words.is_empty() {
        let long = (o.p.measure(&words, 17.0, 600).ceil() + 1.0).min(w * 0.6);
        let r = rect((w - long) / 2.0 - 34.0, h * if s.skin == Skin::Cockpit { 0.105 } else { 0.035 }, long + 68.0, 42.0);
        o.p.fill(r, 21.0, dark.alpha(0.9 * there));
        o.p.stroke(r, 21.0, 1.2, o.lamp.alpha(0.8 * there));
        o.p.icon('\u{E721}', rect(r.x + 16.0, r.y, 18.0, r.h), 15.0, o.lamp.alpha(there));
        o.text(&words, rect(r.x + 44.0, r.y, long, r.h), 17.0, 600, ink.alpha(there), Align::Left);
    }
    out
}
/// The corners round a target, its number, and for the one that is locked all that is known about it.
fn target(o: &Over, s: &Carousel, c: &Card, (i, n): (usize, usize), w: &Shown, a: f32) {
    let (b, lamp) = (c.bounds(), o.lamp);
    let ((l, t), (r, d)) = (o.at((b.x, b.y)), o.at((b.right(), b.bottom())));
    let chosen = c.key == s.chosen;
    let tag = format!("T{:02}", i + 1);
    let course = |i: f32| format!("{:03.0}", (i * TURN).rem_euclid(360.0));
    if !chosen {
        if r < 110.0 || l > o.p.size.0 - 110.0 {
            return;
        }
        let (y, l) = (d + 9.0, l.max(14.0));
        o.text(&tag, rect(l, y, 28.0, 16.0), 11.0, 600, lamp.alpha(a), Align::Left);
        let side = if o.face(w, rect(l + 30.0, y, 16.0, 16.0), a) { 52.0 } else { 32.0 };
        o.text(&w.name, rect(l + side, y, (r - l - side).max(0.0), 16.0), 12.0, 400, o.ink.alpha(0.86 * a), Align::Left);
        return;
    }
    // They close in as it is caught.
    let gap = 13.0 + 46.0 * (1.0 - c.lit) + 10.0 * (s.speed.abs() * 0.12).min(1.0);
    let (l, t, r, d) = (l - gap, t - gap, r + gap, d + gap);
    let (long, wide) = (30.0, 2.5);
    let on = lamp.alpha(a * (0.4 + 0.6 * c.lit));
    for (x, y, sx, sy) in [(l, t, 1.0, 1.0), (r, t, -1.0, 1.0), (r, d, -1.0, -1.0), (l, d, 1.0, -1.0)] {
        o.p.line((x, y), (x + sx * long, y), wide, on);
        o.p.line((x, y), (x, y + sy * long), wide, on);
    }
    let (mx, my) = ((l + r) / 2.0, (t + d) / 2.0);
    for (x, y, dx, dy) in [(mx, t, 0.0, -1.0), (l, my, -1.0, 0.0), (r, my, 1.0, 0.0)] {
        o.p.line((x - dx * 4.0, y - dy * 4.0), (x + dx * 12.0, y + dy * 12.0), 1.5, on);
    }
    let seen = a * ((c.lit - 0.6) * 2.5).max(0.0);
    // Its plate hangs on the frame.
    let y = d + 7.0;
    let num = format!("{:02}/{:02}", i + 1, n);
    let head = 62.0;
    let room = r - l;
    o.p.fill(rect(l, y, head, 28.0), 0.0, lamp.alpha(seen));
    o.text(&num, rect(l, y, head, 28.0), 14.0, 700, o.dark.alpha(seen), Align::Center);
    o.p.fill(rect(l + head, y, room - head, 28.0), 0.0, o.dark.alpha(0.82 * seen));
    let mut x = l + head + 10.0;
    if o.face(w, rect(x, y + 5.0, 18.0, 18.0), seen) {
        x += 26.0;
    }
    let end = r - 78.0;
    let name = (o.p.measure(&w.name.to_uppercase(), 15.0, 600).ceil() + 1.0).min(end - x);
    o.text(&w.name, rect(x, y, name, 28.0), 15.0, 600, o.ink.alpha(seen), Align::Left);
    if end - x - name > 70.0 && !w.note.is_empty() {
        o.text(&w.note, rect(x + name + 14.0, y, end - x - name - 14.0, 28.0), 13.0, 400, lamp.alpha(seen), Align::Left);
    }
    o.text(&format!("HDG {}", course(i as f32)), rect(r - 76.0, y, 68.0, 28.0), 11.0, 600, lamp.alpha(seen), Align::Right);
    // How far it still is: the marks run past while it comes nearer.
    for k in 0..=20 {
        let y = t + 40.0 + (d - t - 80.0) * k as f32 / 20.0;
        let long = if k % 5 == 0 { 9.0 } else { 4.0 };
        o.p.line((r + 6.0, y), (r + 6.0 + long, y), 1.0, o.ink.alpha(0.45 * a));
        o.p.line((l - 6.0, y), (l - 6.0 - long, y), 1.0, o.ink.alpha(0.45 * a));
    }
    let v = 1.0 - c.lit;
    let y = t + 40.0 + (d - t - 80.0) * (0.5 + 0.5 * v);
    o.p.fill(rect(r + 17.0, y - 1.5, 12.0, 3.0), 0.0, lamp.alpha(a));
}

/// The compass over everything: every window stands on it at its course.
fn bridge(o: &Over, s: &Carousel, told: &Told) {
    let (a, w) = (o.there, o.p.size.0);
    let n = told.wins.len();
    let half = (w * 0.27).min(400.0);
    let (x0, y) = (w / 2.0, 42.0);
    let each = 58.0;
    o.p.fill(rect(x0 - half - 18.0, 12.0, 2.0 * half + 36.0, 46.0), 0.0, o.dark.alpha(0.72 * a));
    o.p.line((x0 - half - 18.0, 58.0), (x0 + half + 18.0, 58.0), 1.0, o.lamp.alpha(0.6 * a));
    let edge = |x: f32| ((half - (x - x0).abs()) / 60.0).clamp(0.0, 1.0);
    let from = ((s.at - half / each) * 6.0).ceil() as i32;
    for k in from..=((s.at + half / each) * 6.0) as i32 {
        let x = x0 + (k as f32 / 6.0 - s.at) * each;
        let long = if k % 6 == 0 { 0.0 } else if k % 3 == 0 { 9.0 } else { 5.0 };
        o.p.line((x, 58.0 - long), (x, 58.0), 1.0, o.ink.alpha(0.5 * a * edge(x)));
    }
    if n > 0 {
        let many = (half / each).ceil() as i32;
        for k in (s.at.round() as i32 - many)..=(s.at.round() as i32 + many) {
            let x = x0 + (k as f32 - s.at) * each;
            let here = a * edge(x);
            // With few windows the compass comes round soon; each is on it once.
            if here <= 0.01 || !(-0.49..0.51).contains(&((k as f32 - s.at) / n as f32)) {
                continue;
            }
            let win = &told.wins[k.rem_euclid(n as i32) as usize];
            let on = 1.0 - (x - x0).abs().min(each) / each;
            let side = 20.0 + 6.0 * on;
            if !o.face(win, rect(x - side / 2.0, y - 8.0 - side / 2.0, side, side), here * (0.6 + 0.4 * on)) {
                o.p.fill(rect(x - 6.0, y - 14.0, 12.0, 12.0), 0.0, o.lamp.alpha(here * 0.7));
            }
        }
    }
    // The needle.
    o.p.line((x0, 58.0), (x0, 72.0), 2.0, o.lamp.alpha(a));
    o.p.line((x0 - 7.0, 72.0), (x0 + 7.0, 72.0), 2.0, o.lamp.alpha(a));
}
