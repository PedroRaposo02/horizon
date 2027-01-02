//! The looks side by side, each as a small picture in its own colours, and what choosing one will do.
use super::look::{self, chance, eclipse, lamp, light, planet, space};
use super::seasons;
use crate::state::*;
use crate::ui::*;
use std::rc::Rc;
use vitral_core::color::{Color, Palette};
use vitral_core::config::{Edge, Look, Skin};
use vitral_core::i18n::tr;
use vitral_core::sets::Set;
use vitral_core::{rect, Rect};

const PAD: f32 = 18.0;
const GAP: f32 = 8.0;
const CARD: f32 = 180.0;
/// Between the picture and the edge of its card.
const MAT: f32 = 7.0;
const PICTURE: f32 = 112.0;
const NAME: f32 = 36.0;
const FOOT: f32 = 32.0;

pub fn skin_name(s: Skin) -> &'static str {
    match s {
        Skin::Orbit => tr("Orbit"),
        Skin::Cockpit => tr("Cockpit"),
        Skin::Eclipse => tr("Eclipse"),
        Skin::Seasons => tr("Seasons"),
    }
}
pub fn set_name(s: Set) -> &'static str {
    match s {
        Set::Space => tr("Space"),
        Set::Seasons => tr("Seasons"),
        Set::Other => tr("Other"),
    }
}
/// A look that is chosen now is kept for the set of the wallpaper, as in `Look::keep_sets`, or for all.
pub fn line(l: &Look) -> String {
    match l.set.filter(|_| l.follow) {
        Some(s) => tr("Becomes the look for {}").replace("{}", set_name(s)),
        None => tr("Becomes the look for everything").into(),
    }
}
/// For those who cannot see it: the chosen one, and the line below.
pub fn said(st: &State) -> Option<String> {
    Skin::ALL.get(st.selected).map(|s| format!("{}, {}", skin_name(*s), line(&st.cfg.look)))
}

pub fn size(ctx: Ctx) -> (f32, f32) {
    let n = Skin::ALL.len() as f32;
    ((n * CARD + (n - 1.0) * GAP + 2.0 * PAD).min(ctx.w - 24.0), PAD + MAT + PICTURE + NAME + 8.0 + FOOT + 12.0)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, 0.0);
    a.cut_top(PAD);
    let cards = a.cut_top(MAT + PICTURE + NAME).columns(Skin::ALL.len(), GAP);
    for (i, (s, r)) in Skin::ALL.iter().zip(cards).enumerate() {
        let on = *s == st.cfg.look.skin;
        if i == st.selected {
            if st.cfg.look.skin == Skin::Eclipse {
                // Its light at the foot alone is too little for a card.
                ui.p.fill(r, 9.5, c.accent.alpha(0.13));
                ui.p.stroke(r, 9.5, 1.0, c.accent.alpha(0.55));
            }
            look::chosen(ui, r);
        }
        picture(ui, *s, rect(r.x + MAT, r.y + MAT, r.w - 2.0 * MAT, PICTURE));
        let mut row = rect(r.x + MAT + 3.0, r.bottom() - NAME, r.w - 2.0 * MAT - 6.0, NAME);
        let key = row.cut_left(20.0).center(20.0, 20.0);
        ui.p.fill(key, 6.0, c.track);
        ui.center(&(i + 1).to_string(), key, 11.0, 600, c.dim);
        row.cut_left(8.0);
        if on {
            ui.p.icon(g::CHECK, row.cut_right(18.0), 14.0, c.accent);
        }
        ui.text(skin_name(*s), row, 13.5, if i == st.selected { 600 } else { 400 }, c.text);
        let spot = ui.spot(r, skin_name(*s), 9.5, Act::Wear(*s));
        (spot.role, spot.detail) = (Role::Radio(on), (i + 1).to_string());
    }
    a.cut_top(8.0);
    let mut foot = a.cut_top(FOOT);
    let label = tr("The look follows the wallpapers");
    let w = ui.p.measure(label, 12.5, 400) + 72.0;
    let t = foot.cut_right(w);
    ui.text(label, rect(t.x + 10.0, t.y, t.w - 62.0, t.h), 12.5, 400, c.dim);
    ui.toggle(t, 6.0, 12.0, st.cfg.look.follow, label, Act::Set(Rc::new(|c| c.look.follow_sets(!c.look.follow))));
    foot.cut_left(MAT + 3.0);
    ui.text(&line(&st.cfg.look), foot, 12.5, 400, c.dim);
}

/// What this look is like, whichever is on.
fn picture(ui: &mut Ui, s: Skin, r: Rect) {
    let mut own = ui.st.cfg.look.clone();
    s.put_on(&mut own);
    let c = s.dye(own.palette(ui.c.dark, ui.c.glass));
    let q = 2.0 + 14.0 * own.corners;
    let (top, bottom) = match own.edge {
        Edge::None => (c.rim, c.rim),
        Edge::Line => (c.accent.alpha(0.5), c.accent.alpha(0.5)),
        Edge::Glow => (c.accent.alpha(0.9), c.accent.alpha(0.1)),
    };
    // Cut out with corners of its own: `fill` would give them those of the look that is on.
    ui.p.within(r, q, |p| p.fill_gradient(r, 0.0, &[(0.0, top), (1.0, bottom)], false));
    let r = r.inset(1.0, 1.0);
    let ground = [(0.0, c.tint.0.alpha(1.0)), (1.0, c.tint.1.alpha(1.0))];
    ui.p.within(r, q - 1.0, |p| {
        p.fill_gradient(r, 0.0, &ground, false);
        match s {
            Skin::Orbit => orbit(p, &c, r),
            Skin::Cockpit => {}
            Skin::Eclipse => {
                light(p, &c, r, false);
                eclipse(p, r.cx(), r.cy(), 21.0, lamp(&c));
            }
            Skin::Seasons => {
                let middle = r.center(58.0, 58.0);
                seasons::panel(p, &c, r);
                seasons::fallen(p, &c, r, |f| f.right() < middle.x || f.x > middle.right() || f.bottom() < middle.y || f.y > middle.bottom());
                p.wash((r.cx(), r.cy()), (27.0, 25.5), 0.8, seasons::second(&c).alpha(if c.dark { 0.22 } else { 0.34 }));
                seasons::emblem(p, &c, (r.cx(), r.cy()), 42.0, 1.0);
            }
        }
    });
    if s == Skin::Cockpit {
        let was = std::mem::replace(&mut ui.c, c);
        ui.p.clip(r);
        look::panel(ui, r, false);
        for i in 0..12 {
            let at = i as f32 / 12.0;
            ui.p.arc(r.cx(), r.cy(), 22.0, 5.0, at + 0.03, at + 0.056, if i < 8 { c.accent } else { c.track });
        }
        ui.p.unclip();
        ui.c = was;
    }
}
fn orbit(p: &vitral_compose::Painter, c: &Palette, r: Rect) {
    space(p, c, r);
    for i in 0..34 {
        let s = chance(i, 33);
        let col = if c.dark { Color::WHITE } else { c.text };
        p.circle(r.x + r.w * chance(i, 31), r.y + r.h * 0.9 * chance(i, 32), 0.4 + 0.6 * s * s, col.alpha(0.2 + 0.5 * s));
    }
    let at = (r.cx(), r.cy());
    p.orbit(at, (38.0, 11.0), -0.35, 1.4, (0.0, 1.0), c.text.alpha(0.6));
    planet(p, at.0, at.1, 20.0, c.accent);
    p.orbit(at, (38.0, 11.0), -0.35, 1.6, (0.0, 0.5), c.text.alpha(0.95));
}

#[cfg(test)]
mod tests {
    use super::*;
    use vitral_core::config::Config;
    #[test]
    fn the_line_says_what_the_look_is_for() {
        let mut l = Config::default().look;
        assert_eq!((l.follow, line(&l).as_str()), (true, "Becomes the look for everything"), "no set is on");
        l.enter(Some((Set::Space, None)));
        assert_eq!(line(&l), "Becomes the look for Space");
        l.enter(Some((Set::Seasons, None)));
        assert_eq!(line(&l), "Becomes the look for Seasons");
        l.follow_sets(false);
        assert_eq!(line(&l), "Becomes the look for everything");
    }
}
