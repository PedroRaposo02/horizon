//! The fan of wallpapers over all displays. It comes out of one of them, `home`, where everything is as with a single
//! one. Each of the others has a window of its own that shows its part of the same fan, at the size it really has.
use vitral_compose::fan::{Pic, Scene, Side, Sight, Stage, View};
use vitral_compose::Gfx;
use vitral_core::desk::{self, Part, Way};
use vitral_core::fan::HUB;
use vitral_platform::desk::screen;
use vitral_platform::util::{hwnd, Monitor};
use windows::core::*;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::UI::Composition::Desktop::DesktopWindowTarget;

use crate::win::{self, Ev};

/// Which displays the fan is on: the first is where it comes out. `None`: only on the one with this point, as ever.
pub struct Plan {
    pub side: Side,
    pub all: Vec<(Monitor, Part)>,
}
/// `taken`: there is a game or a film.
pub fn plan(all: &[Monitor], (x, y): (i32, i32), taken: &[isize]) -> Option<Plan> {
    let screens: Vec<_> = all.iter().map(screen).collect();
    order(all, &screens, (x, y), taken)
}
fn order(all: &[Monitor], screens: &[desk::Screen], (x, y): (i32, i32), taken: &[isize]) -> Option<Plan> {
    let free = |i: usize| !taken.contains(&all[i].id);
    let here = screens.iter().position(|s| s.has(x, y))?;
    let (at, side) = if free(here) {
        let m = &all[here];
        (here, Side::near(((x - m.x) as f32, (y - m.y) as f32), (m.w as f32, m.h as f32)))
    } else {
        ((0..all.len()).find(|i| free(*i))?, Side::Bottom)
    };
    let way = match side {
        Side::Left => Way::Left,
        Side::Right => Way::Right,
        Side::Top => Way::Up,
        Side::Bottom => Way::Down,
    };
    let home = desk::outermost(screens, at, way, free);
    let mut list: Vec<_> = all.iter().cloned().zip(desk::parts(screens, home)).enumerate().filter(|(i, _)| free(*i)).collect();
    list.sort_by_key(|(i, _)| *i != home);
    Some(Plan { side, all: list.into_iter().map(|(_, p)| p).collect() })
}
fn views(p: &Plan) -> Vec<View> {
    let view = |q: &Part| View::new(p.side, p.all[0].1.w, HUB, q.unit, (q.x, q.y, q.w, q.h));
    let mut v: Vec<_> = p.all.iter().map(|q| view(&q.1)).collect();
    // The light and the pictures run equally fast everywhere, so they are one movement.
    let far = v.iter().fold(0.0f32, |f, v| f.max(v.far));
    v.iter_mut().for_each(|v| v.far = far);
    v
}

/// One of the other displays.
pub struct Beside {
    pub m: Monitor,
    pub stage: Stage,
    pub show: isize,
    input: isize,
    /// What is on its desktop now.
    pub now: Option<Pic>,
    _target: DesktopWindowTarget,
}
impl Drop for Beside {
    fn drop(&mut self) {
        win::destroy(self.input);
        win::destroy(self.show);
    }
}
#[derive(Default)]
pub struct Desk {
    places: Vec<(Monitor, Part)>,
    home: isize,
    pub others: Vec<Beside>,
}
impl Desk {
    /// The windows stay hidden until `open`.
    pub fn new(gfx: &Gfx, plan: &Plan, stage: &mut Stage, home: isize) -> Result<Desk> {
        let mut out = Desk { places: plan.all.clone(), home, others: vec![] };
        let views = views(plan);
        for ((m, _), v) in plan.all.iter().zip(&views).skip(1) {
            let mut stage = stage.beside((m.w as u32, m.h as u32), m.scale, plan.all.len() as u32)?;
            stage.view(*v);
            let (show, input) = win::pair(m.x, m.y, m.w, m.h, true)?;
            let target = unsafe { gfx.compositor.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(hwnd(show), false)? };
            target.SetRoot(stage.visual())?;
            win::region(input, &[(0, 0, m.w, m.h, 0)]);
            out.others.push(Beside { m: m.clone(), stage, show, input, now: None, _target: target });
        }
        if !out.others.is_empty() {
            stage.view(views[0]);
        }
        Ok(out)
    }
    pub fn open(&self) {
        for b in &self.others {
            win::visible(b.show, true);
            win::visible(b.input, true);
        }
        self.raise();
    }
    pub fn raise(&self) {
        for b in &self.others {
            win::raise(b.show);
            win::raise(b.input);
        }
    }
    /// No more clicks.
    pub fn deaf(&self) {
        self.others.iter().for_each(|b| win::visible(b.input, false));
    }
    /// The hub, the name and the signs are only at home. `now`: which pane is what the desktop shows. `own`: what this
    /// display shows of this pane, or of the picture that was chosen, if that is not the same as at home.
    pub fn draw<'a>(&'a self, s: &mut Scene<'a>, now: Option<usize>, own: impl Fn(usize, Option<usize>) -> Option<Sight<'a>>) -> Result<()> {
        s.there = 0.0;
        let (home, flood) = (s.panes.iter().map(|p| p.sight).collect::<Vec<_>>(), s.flood);
        for (d, b) in self.others.iter().enumerate() {
            let there = b.now.as_ref().map(|p| Sight { small: Some(p), full: Some(p), sharp: 1.0, seen: 1.0 });
            for (i, p) in s.panes.iter_mut().enumerate() {
                p.sight = if now == Some(i) { there } else { own(d, Some(i)) }.unwrap_or(home[i]);
            }
            s.flood = flood.map(|f| own(d, None).unwrap_or(f));
            b.stage.follow(s)?;
        }
        Ok(())
    }
    /// What the mouse did on another display, as if home went on there: the same direction from the hub.
    pub fn here(&self, e: Ev) -> Ev {
        if self.others.is_empty() {
            return e;
        }
        let at = |h: isize, x: i32, y: i32| {
            let m = self.others.iter().find(|b| b.input == h).map_or(&self.places[0].0, |b| &b.m);
            let (x, y) = seen_from_home(&self.places, (x + m.x, y + m.y));
            (self.home, x, y)
        };
        match e {
            Ev::Move(h, x, y) => { let (h, x, y) = at(h, x, y); Ev::Move(h, x, y) }
            Ev::Press(h, b, x, y) => { let (h, x, y) = at(h, x, y); Ev::Press(h, b, x, y) }
            Ev::Release(h, b, x, y) => { let (h, x, y) = at(h, x, y); Ev::Release(h, b, x, y) }
            e => e,
        }
    }
}
/// A point of the desktop, in home's pixels from its corner.
fn seen_from_home(places: &[(Monitor, Part)], (x, y): (i32, i32)) -> (i32, i32) {
    let (home, _) = &places[0];
    let on = places[1..].iter().find(|(m, _)| (m.x..m.x + m.w).contains(&x) && (m.y..m.y + m.h).contains(&y));
    on.map_or((x - home.x, y - home.y), |(m, p)| {
        let k = places[0].1.unit;
        ((((x - m.x) as f32 / p.unit + p.x) * k).round() as i32, (((y - m.y) as f32 / p.unit + p.y) * k).round() as i32)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn two() -> (Vec<Monitor>, Vec<desk::Screen>) {
        let m = |id, x, scale| Monitor { id, name: String::new(), x, y: 0, w: 1920, h: 1080, scale, primary: id == 1 };
        let all = vec![m(1, 0, 1.0), m(2, -1920, 1.25)];
        let mm = [(597.0, 336.0), (344.0, 194.0)];
        let screens = all.iter().zip(mm).map(|(m, s)| desk::Screen { x: m.x, y: m.y, w: m.w, h: m.h, mm: Some(s) }).collect();
        (all, screens)
    }
    fn found(at: (i32, i32), taken: &[isize]) -> Option<(Side, Vec<isize>)> {
        let (all, screens) = two();
        order(&all, &screens, at, taken).map(|p| (p.side, p.all.iter().map(|m| m.0.id).collect()))
    }
    #[test]
    fn it_comes_out_where_the_displays_end() {
        assert_eq!(found((960, 1000), &[]), Some((Side::Bottom, vec![1, 2])));
        assert_eq!(found((20, 500), &[]), Some((Side::Left, vec![2, 1])), "not between the two");
        assert_eq!(found((-20, 500), &[]), Some((Side::Right, vec![1, 2])));
        assert_eq!(found((-960, 1000), &[]), Some((Side::Bottom, vec![2, 1])));
    }
    #[test]
    fn nothing_is_drawn_over_a_game() {
        assert_eq!(found((20, 500), &[2]), Some((Side::Left, vec![1])));
        assert_eq!(found((960, 1000), &[1]), Some((Side::Bottom, vec![2])));
        assert_eq!(found((960, 1000), &[1, 2]), None);
    }
    #[test]
    fn a_click_next_door_keeps_its_direction() {
        let (all, screens) = two();
        let p = order(&all, &screens, (960, 1000), &[]).unwrap().all;
        assert_eq!(seen_from_home(&p, (5, 7)), (5, 7));
        // Its lower right corner: 20 mm left of the main one, at the same height.
        let (x, y) = seen_from_home(&p, (-1, 1079));
        assert!((x + 64).abs() <= 2 && (y - 1079).abs() <= 1, "{x} {y}");
        let (x, y) = seen_from_home(&p, (-1920, 0));
        assert!((x + 1173).abs() <= 2 && (y - 456).abs() <= 2, "{x} {y}");
    }
}
