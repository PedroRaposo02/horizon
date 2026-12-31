//! Several displays as they stand on the desk: in millimetres, with the edges of the screens between them.

/// Between the pictures of two displays, in millimetres.
const GAP: f32 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Left,
    Right,
    Up,
    Down,
}
/// A display as Windows has it, in pixels, and its size in millimetres if it says one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub mm: Option<(f32, f32)>,
}
impl Screen {
    pub fn has(&self, x: i32, y: i32) -> bool {
        (self.x..self.x + self.w).contains(&x) && (self.y..self.y + self.h).contains(&y)
    }
    /// How far apart two of them are, across and down; below zero: that much of their sides is shared.
    fn apart(&self, o: &Screen) -> (i32, i32) {
        ((self.x - o.x - o.w).max(o.x - self.x - self.w), (self.y - o.y - o.h).max(o.y - self.y - self.h))
    }
}
/// Where a display is, measured from the left upper corner of the first one. Lengths are in units of that one's
/// height / 720, as in the fan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// How many of its pixels one unit is.
    pub unit: f32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// The size a display says it has, if its pixels are square then: some say nothing, or make it up.
pub fn believed((w, h): (i32, i32), (a, b): (f32, f32)) -> Option<(f32, f32)> {
    let square = |a: f32, b: f32| a > 60.0 && b > 60.0 && ((a / w as f32) / (b / h as f32) - 1.0).abs() < 0.08;
    // One that was turned may tell its size as if it was not.
    [(a, b), (b, a)].into_iter().find(|s| square(s.0, s.1))
}

/// All of them around the one at `home`, in their real sizes. If one does not say its size, all are measured in pixels.
/// Side by side they stand as Windows has them, from their lower edges; above each other, from their middles.
pub fn parts(all: &[Screen], home: usize) -> Vec<Part> {
    let real = all.iter().all(|s| s.mm.is_some());
    let gap = if real { GAP } else { 0.0 };
    // From the height alone: they round to whole millimetres, and points are square.
    let size = |s: &Screen| s.mm.filter(|_| real).map_or((s.w as f32, s.h as f32), |mm| (mm.1 / s.h as f32 * s.w as f32, mm.1));
    let mut at: Vec<Option<(f32, f32)>> = vec![None; all.len()];
    at[home] = Some((0.0, 0.0));
    let far = |a: usize, b: usize| {
        let (x, y) = all[a].apart(&all[b]);
        (x.max(0) + y.max(0), x.max(y))
    };
    // The next one is always the nearest to those that have their place.
    while let Some((to, from)) = (0..all.len()).filter(|i| at[*i].is_none()).flat_map(|i| (0..all.len()).map(move |j| (i, j))).filter(|p| at[p.1].is_some()).min_by_key(|p| far(p.0, p.1)) {
        let (s, o, (x, y)) = (&all[to], &all[from], at[from].unwrap());
        let ((w, h), (ow, oh)) = (size(s), size(o));
        let one = oh / o.h as f32;
        let (across, down) = s.apart(o);
        at[to] = Some(if across >= down {
            let lower = ((s.y + s.h) - (o.y + o.h)) as f32 * one;
            (if s.x < o.x { x - gap - w } else { x + ow + gap }, y + oh - h + lower)
        } else {
            let right = ((s.x * 2 + s.w) - (o.x * 2 + o.w)) as f32 / 2.0 * one;
            (x + (ow - w) / 2.0 + right, if s.y < o.y { y - gap - h } else { y + oh + gap })
        });
    }
    let unit = size(&all[home]).1 / 720.0;
    all.iter()
        .zip(at)
        .map(|(s, at)| {
            let ((w, h), (x, y)) = (size(s), at.unwrap_or_default());
            Part { unit: s.h as f32 / h * unit, x: x / unit, y: y / unit, w: w / unit, h: h / unit }
        })
        .collect()
}

/// The last display that way, one beside the other, of those that are `free`.
pub fn outermost(all: &[Screen], from: usize, way: Way, free: impl Fn(usize) -> bool) -> usize {
    let mut at = from;
    loop {
        let me = all[at];
        let next = (0..all.len()).filter(|i| {
            let o = all[*i];
            let (across, down) = me.apart(&o);
            match way {
                Way::Left => down < 0 && o.x + o.w <= me.x,
                Way::Right => down < 0 && o.x >= me.x + me.w,
                Way::Up => across < 0 && o.y + o.h <= me.y,
                Way::Down => across < 0 && o.y >= me.y + me.h,
            }
        });
        match next.min_by_key(|i| { let a = me.apart(&all[*i]); a.0.max(a.1) }) {
            Some(i) if free(i) => at = i,
            _ => return at,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const LONG: f32 = 194.0 * 16.0 / 9.0;
    const WIDE: f32 = 336.0 * 16.0 / 9.0;
    const MAIN: Screen = Screen { x: 0, y: 0, w: 1920, h: 1080, mm: Some((597.0, 336.0)) };
    const LAPTOP: Screen = Screen { x: -1920, y: 0, w: 1920, h: 1080, mm: Some((344.0, 194.0)) };
    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }
    #[test]
    fn one_display_is_measured_as_ever() {
        let p = parts(&[Screen { w: 2560, h: 1440, ..MAIN }], 0);
        assert!(p.len() == 1 && p[0].x == 0.0 && p[0].y == 0.0 && near(p[0].unit, 2.0) && near(p[0].h, 720.0));
    }
    #[test]
    fn a_laptop_beside_a_large_one_keeps_its_real_size() {
        let p = parts(&[MAIN, LAPTOP], 0);
        let mm = 336.0 / 720.0;
        assert!(near(p[1].x * mm, -20.0 - LONG) && near((p[1].y + p[1].h) * mm, 336.0) && near(p[1].h * mm, 194.0), "{p:?}");
        assert!(near(p[1].unit / p[0].unit, 336.0 / 194.0));
        let p = parts(&[MAIN, LAPTOP], 1);
        assert!(near(p[0].x * 194.0 / 720.0, 20.0 + LONG) && near(p[0].y + p[0].h, 720.0) && p[0].y < 0.0, "{p:?}");
    }
    #[test]
    fn above_below_and_further_away() {
        let above = Screen { y: -1080, ..LAPTOP };
        let above = Screen { x: 0, ..above };
        let p = parts(&[MAIN, above, Screen { y: 1080, x: 0, ..LAPTOP }, Screen { x: 1920, ..LAPTOP }], 0);
        let mm = 336.0 / 720.0;
        assert!(near(p[1].x * mm, (WIDE - LONG) / 2.0) && near(p[1].y * mm, -214.0));
        assert!(near(p[2].y * mm, 356.0) && near(p[3].x * mm, 20.0 + WIDE));
        // Behind another one: both gaps count.
        let p = parts(&[MAIN, Screen { x: -3840, ..LAPTOP }, LAPTOP], 0);
        assert!(near(p[1].x * mm, 2.0 * (-20.0 - LONG)), "{p:?}");
    }
    #[test]
    fn without_sizes_it_is_pixels() {
        let p = parts(&[MAIN, Screen { mm: None, y: 100, ..LAPTOP }], 0);
        assert_eq!(p[1], Part { unit: 1.5, x: -1280.0, y: 100.0 / 1.5, w: 1280.0, h: 720.0 });
        assert_eq!(believed((1920, 1080), (597.0, 336.0)), Some((597.0, 336.0)));
        assert_eq!(believed((1080, 1920), (597.0, 336.0)), Some((336.0, 597.0)));
        assert_eq!([believed((1920, 1080), (0.0, 0.0)), believed((1920, 1080), (320.0, 320.0))], [None; 2]);
    }
    #[test]
    fn it_opens_at_the_outer_edge() {
        let all = [MAIN, LAPTOP, Screen { x: 0, y: 1080, ..LAPTOP }];
        assert_eq!([Way::Left, Way::Right, Way::Up, Way::Down].map(|w| outermost(&all, 0, w, |_| true)), [1, 0, 0, 2]);
        assert_eq!(outermost(&all, 0, Way::Left, |i| i != 1), 0, "a game is there");
        assert_eq!(outermost(&all[..1], 0, Way::Down, |_| true), 0);
    }
}
