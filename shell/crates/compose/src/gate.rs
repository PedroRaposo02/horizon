//! Glass that opens out of what was clicked and goes back into it. The compositor runs all of it, and the lights that go
//! along are formulas of the same five numbers as the glass.
//!
//! The liquid glass is painted only once, where the glass ends: what grows is the window onto it. So it cannot lag behind.
use super::*;
use vitral_motion::fall::{Turns, MOST};
use vitral_motion::gate::{Leg, Way};
use vitral_motion::Motion;

/// What goes along with the glass while it opens and closes. It stays with it, dark, and costs nothing then.
struct Halo {
    way: Way,
    light: Color,
    /// Each fades on its own.
    lights: Vec<Visual>,
    /// Light that runs round the edge.
    round: Vec<CompositionGeometry>,
    corners: Vec<ContainerVisual>,
    /// What falls over it, and the picture of that.
    falling: Vec<SpriteVisual>,
    _leaf: Option<crate::gfx::Layer>,
}
#[derive(Default)]
pub(super) struct Gate {
    halo: Option<Halo>,
    /// What it came out of, and will go back into.
    from: Option<Rect>,
    /// The point it grows from otherwise.
    home: Option<(f32, f32)>,
}

thread_local! {
    /// Sheets that open together share what falls.
    static TURNS: RefCell<Turns> = RefCell::default();
}
/// The room of a petal or a leaf, and how large the usual one is there: some are larger.
const LEAF: (f32, f32) = (24.0, 20.0);
const USUAL: f32 = 13.0;

fn keys(o: &impl Interface, name: &HSTRING, keys: &[(f32, f32)], time: Duration) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let c = o.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    let soft = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.3, Y: 0.0 }, Vector2 { X: 0.4, Y: 1.0 })?;
    keys.iter().try_for_each(|(t, v)| a.InsertKeyFrameWithEasingFunction(*t, *v, &soft))?;
    a.SetDuration(span(time))?;
    o.StartAnimation(name, &a)
}

/// Through all of these at an even pace.
fn along(o: &impl Interface, name: &HSTRING, keys: impl Iterator<Item = (f32, f32)>, time: Duration, after: Duration) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let c = o.Compositor()?;
    let (a, even) = (c.CreateScalarKeyFrameAnimation()?, c.CreateLinearEasingFunction()?);
    for (t, v) in keys {
        a.InsertKeyFrameWithEasingFunction(t, v, &even)?;
    }
    a.SetDuration(span(time))?;
    a.SetDelayTime(span(after))?;
    o.StartAnimation(name, &a)
}

impl Glass {
    /// It belongs to this place, in pixels of its overlay.
    pub fn belong(&self, from: Rect) {
        self.gate.borrow_mut().from = Some(from);
    }
    /// The panes of liquid glass are painted where it will be.
    pub(super) fn resting(&self) -> [Animated; 5] {
        self.still.get().unwrap_or(*self.values.borrow())
    }
    /// About to go somewhere else: from now on it grows from the point it had before it opened.
    pub fn unhook(&self) -> Result<()> {
        let Some((ax, ay)) = self.gate.borrow_mut().home.take() else { return Ok(()) };
        let (was, now) = (self.anchor.replace((ax, ay)), Instant::now());
        let mut v = self.values.borrow_mut();
        let (w, h) = (v[2].at(now), v[3].at(now));
        for (i, (size, by)) in [(w, ax - was.0), (h, ay - was.1)].into_iter().enumerate() {
            let (x, s) = v[i].at(now);
            v[i] = Animated::moving(x + size.0 * by, s + size.1 * by);
            put(&self.props, NAMES[i], v[i].value(now))?;
        }
        self.still.set(None);
        self.props.InsertScalar(h!("ax"), ax)?;
        self.props.InsertScalar(h!("ay"), ay)
    }

    fn run(&self, to: [f32; 5], legs: [Leg; 5]) -> Result<()> {
        let (now, c) = (Instant::now(), &self.gfx.compositor);
        for (i, a) in self.values.borrow_mut().iter_mut().enumerate() {
            let from = a.value(now);
            let (v, after) = a.go_after(now, to[i], legs[i]);
            if a.settled(now) {
                put(&self.props, NAMES[i], to[i])?;
                continue;
            }
            let x = c.CreateSpringScalarAnimation()?;
            x.SetDampingRatio(legs[i].0.zeta)?;
            x.SetPeriod(span(legs[i].0.period()))?;
            x.SetInitialValue(&single(from)?)?;
            x.SetInitialVelocity(v)?;
            x.SetFinalValue(&single(to[i])?)?;
            if !after.is_zero() {
                x.SetDelayTime(span(after))?;
                x.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
            }
            self.props.StartAnimation(NAMES[i], &x)?;
        }
        Ok(())
    }
    /// What there is of it where it is nearest to what it belongs to. Never outside its own place: there is no
    /// glass painted there.
    fn seed(&self, way: Way, from: Rect, to: Rect, k: f32) -> Shape {
        let (w, h) = match way {
            Way::Orbit | Way::Seasons => {
                let d = from.w.min(from.h).clamp(10.0 * k, 26.0 * k);
                (d, d)
            }
            Way::Cockpit => (from.w.max(20.0 * k), 2.0 * k),
            Way::Eclipse => ((from.w * 0.5).clamp(12.0 * k, 60.0 * k), 2.0 * k),
        };
        let (w, h) = (w.min(to.w), h.min(to.h));
        let at = |c: f32, side: f32, from: f32, all: f32| c.clamp(from + side / 2.0, from + all - side / 2.0) - side / 2.0;
        Shape { rect: rect(at(from.cx(), w, to.x, to.w), at(from.cy(), h, to.y, to.h), w, h), radius: h / 2.0 }
    }

    /// Open out of where it belongs to, to `to`; turn round if it was on its way back. `light`: the colour of its lights.
    pub fn open(&self, to: Shape, m: Motion, light: Color, k: f32) -> Result<()> {
        let way = Way::of(vitral_shapes::skin::kind());
        let back = self.leaving();
        let Some(legs) = m.open(way) else {
            self.move_to(to, None)?;
            return self.show();
        };
        let from = self.gate.borrow().from.unwrap_or(to.rect.center(0.0, 0.0));
        if !back {
            self.show()?;
            if way == Way::Cockpit {
                let was = self.anchor.get();
                self.set_anchor(0.5, 0.5)?;
                self.gate.borrow_mut().home = Some(was);
            }
            self.move_to(self.seed(way, from, to.rect, k), None)?;
        }
        self.visible.set(true);
        self.fade_until.set(None);
        let end = self.numbers(to);
        self.run(end, legs)?;
        self.still.set(Some(end.map(Animated::new)));

        let new = |v: f32| (!back).then_some(v);
        let (time, after) = m.told(way);
        // What is above is not cut off by the glass, so it waits for it.
        let wait = after + time / 2;
        let after = if back { Duration::ZERO } else { after };
        fade(&self.root, new(0.0), 1.0, time / 2, Duration::ZERO)?;
        // Small glass would lie on a shadow larger than itself.
        fade(&self.shadow, new(0.0), 1.0, time, if back { after } else { time.mul_f32(0.9) })?;
        for (v, after) in [(&self.content, after), (&self.above, wait)] {
            fade(v, new(0.0), 1.0, time, after)?;
            if matches!(way, Way::Orbit | Way::Seasons) {
                self.rest(&v.cast()?)?;
                scale(v, new(0.55), 1.0, Some(legs[2].0), Duration::ZERO)?;
            }
        }
        self.halo_for(way, light, k)?;
        self.shine_out(from, to.rect, true, m, !back, k)
    }

    /// Go back into where it belongs, and be gone.
    pub fn shut(&self, m: Motion, light: Color, k: f32) -> Result<()> {
        let way = Way::of(vitral_shapes::skin::kind());
        let (from, legs, time) = (self.gate.borrow().from, m.shut(way), m.shut_time());
        let (Some(from), Some(legs), true) = (from, legs, self.visible()) else { return self.pop_out(m.popover().mul_f32(0.8)) };
        let rest = self.target();
        self.visible.set(false);
        self.fade_until.set(Some(Instant::now() + time));
        let still = self.resting();
        self.run(self.numbers(self.seed(way, from, rest.rect, k)), legs)?;
        self.still.set(Some(still));

        fade(&self.root, None, 0.0, time.mul_f32(0.3), time.mul_f32(0.7))?;
        fade(&self.shadow, None, 0.0, time.mul_f32(0.5), Duration::ZERO)?;
        for (v, part) in [(&self.content, 0.55), (&self.above, 0.25)] {
            fade(v, None, 0.0, time.mul_f32(part), Duration::ZERO)?;
            if matches!(way, Way::Orbit | Way::Seasons) {
                self.rest(&v.cast()?)?;
                scale(v, None, 0.4, Some(legs[2].0), Duration::ZERO)?;
            }
        }
        self.halo_for(way, light, k)?;
        self.shine_out(from, rest.rect, false, m, false, k)
    }

    fn halo_for(&self, way: Way, light: Color, k: f32) -> Result<()> {
        let mut gate = self.gate.borrow_mut();
        if gate.halo.as_ref().is_some_and(|h| h.way == way && h.light == light) {
            return Ok(());
        }
        let (c, kids) = (&self.gfx.compositor, self.root.Children()?);
        for v in gate.halo.take().iter().flat_map(|h| &h.lights) {
            kids.Remove(v)?;
        }
        let hot = light.mix(Color::WHITE, 0.55);
        let mut h = Halo { way, light, lights: vec![], round: vec![], corners: vec![], falling: vec![], _leaf: None };
        let solid = |col: Color| c.CreateColorBrushWithColor(ui_color(col));
        let fading = |stops: &[(f32, Color)]| -> Result<CompositionLinearGradientBrush> {
            let b = c.CreateLinearGradientBrush()?;
            stops.iter().try_for_each(|(at, col)| b.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(*at, ui_color(*col))?))?;
            Ok(b)
        };
        // As wide as the glass, `high` pixels, around a height of the glass: 0 is its upper edge, `g.ay` where it opens from.
        let line = |high: f32, wide: f32, at: &str| -> Result<SpriteVisual> {
            let v = c.CreateSpriteVisual()?;
            v.StartAnimation(h!("Size"), &self.expr(&HSTRING::from(format!("Vector2(g.w * {wide}, {high})")))?)?;
            v.StartAnimation(h!("Offset"), &self.expr(&HSTRING::from(format!("Vector3(g.px - g.w * g.ax - g.w * {}, g.py - g.h * g.ay + g.h * {at} - {}, 0)", (wide - 1.0) / 2.0, high / 2.0)))?)?;
            Ok(v)
        };
        match way {
            Way::Orbit => {
                let v = c.CreateShapeVisual()?;
                v.SetSize(self.rim.Size()?)?;
                // A comet: its head is the end of its tail.
                for (wide, col, from, to) in [(7.0, light.alpha(0.16), 0.0, 0.3), (3.6, light.alpha(0.4), 0.08, 0.3), (1.8, hot, 0.0, 0.3), (10.0, light.alpha(0.45), 0.2996, 0.3), (4.6, Color::WHITE, 0.2996, 0.3)] {
                    let geo = c.CreateRoundedRectangleGeometry()?;
                    geo.StartAnimation(h!("Offset"), &self.expr(h!("Vector2(g.px - g.w * g.ax, g.py - g.h * g.ay)"))?)?;
                    geo.StartAnimation(h!("Size"), &self.expr(h!("Vector2(g.w, g.h)"))?)?;
                    geo.StartAnimation(h!("CornerRadius"), &self.expr(h!("Vector2(Min(g.r, g.h / 2), Min(g.r, g.h / 2))"))?)?;
                    geo.SetTrimStart(from)?;
                    geo.SetTrimEnd(to)?;
                    let s = c.CreateSpriteShapeWithGeometry(&geo)?;
                    s.SetStrokeThickness(wide * k)?;
                    s.SetStrokeStartCap(CompositionStrokeCap::Round)?;
                    s.SetStrokeEndCap(CompositionStrokeCap::Round)?;
                    s.SetStrokeBrush(&solid(col)?)?;
                    v.Shapes()?.Append(&s)?;
                    h.round.push(geo.cast()?);
                }
                h.lights.push(v.cast()?);
            }
            Way::Seasons => {
                let (all, leaf) = (c.CreateContainerVisual()?, self.gfx.layer()?);
                let side = LEAF.0;
                leaf.paint(side, side, k, |p| p.motif(vitral_shapes::season::mood(), (side / 2.0, side / 2.0), LEAF.1, 0.0, light.alpha(0.9)))?;
                for _ in 0..MOST {
                    let v = c.CreateSpriteVisual()?;
                    v.SetSize(Vector2 { X: side * k, Y: side * k })?;
                    v.SetCenterPoint(Vector3 { X: side * k / 2.0, Y: side * k / 2.0, Z: 0.0 })?;
                    v.SetBrush(leaf.brush())?;
                    all.Children()?.InsertAtTop(&v)?;
                    h.falling.push(v);
                }
                h._leaf = Some(leaf);
                h.lights.push(all.cast()?);
            }
            Way::Cockpit => {
                let beam = line((2.0 * k).round().max(2.0), 1.0, "0.5")?;
                beam.SetBrush(&fading(&[(0.0, light), (0.5, hot), (1.0, light)])?)?;
                h.lights.push(beam.cast()?);
                let all = c.CreateContainerVisual()?;
                let (long, thick) = ((14.0 * k).round(), (2.0 * k).round());
                for (left, top) in [(true, true), (false, true), (true, false), (false, false)] {
                    let v = c.CreateContainerVisual()?;
                    for (w, h) in [(long, thick), (thick, long)] {
                        let s = c.CreateSpriteVisual()?;
                        s.SetSize(Vector2 { X: w, Y: h })?;
                        s.SetOffset(Vector3 { X: if left { 0.0 } else { -w }, Y: if top { 0.0 } else { -h }, Z: 0.0 })?;
                        s.SetBrush(&solid(light)?)?;
                        v.Children()?.InsertAtTop(&s)?;
                    }
                    all.Children()?.InsertAtTop(&v)?;
                    h.corners.push(v);
                }
                h.lights.push(all.cast()?);
            }
            Way::Eclipse => {
                let beam = line((2.0 * k).round().max(2.0), 1.0, "g.ay")?;
                beam.SetBrush(&fading(&[(0.0, light.alpha(0.0)), (0.22, light), (0.5, Color::WHITE), (0.78, light), (1.0, light.alpha(0.0))])?)?;
                h.lights.push(beam.cast()?);
                let sun = line(130.0 * k, 1.16, "g.ay")?;
                let b = c.CreateRadialGradientBrush()?;
                for (at, a) in [(0.0, 1.0), (0.16, 0.55), (0.4, 0.13), (1.0, 0.0)] {
                    b.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(at, ui_color(light.alpha(a)))?)?;
                }
                sun.SetBrush(&b)?;
                h.lights.push(sun.cast()?);
            }
        }
        for (i, v) in h.lights.iter().enumerate() {
            v.SetOpacity(0.0)?;
            // The light of a sun is behind what covers it.
            if way == Way::Eclipse && i == 1 { kids.InsertAtBottom(v)? } else { kids.InsertAtTop(v)? }
        }
        gate.halo = Some(h);
        Ok(())
    }

    fn shine_out(&self, from: Rect, to: Rect, open: bool, m: Motion, fresh: bool, k: f32) -> Result<()> {
        let gate = self.gate.borrow();
        let Some(h) = &gate.halo else { return Ok(()) };
        let time = if open { m.glow(h.way) } else { m.shut_time() };
        for (i, v) in h.lights.iter().enumerate() {
            if h.way == Way::Seasons && open {
                continue;
            }
            let way: &[(f32, f32)] = match (h.way, i, open) {
                (Way::Orbit, _, true) => &[(0.08, 1.0), (0.55, 1.0), (1.0, 0.0)],
                (Way::Orbit, _, false) => &[(0.2, 0.9), (0.7, 0.9), (1.0, 0.0)],
                (Way::Seasons, ..) => &[(1.0, 0.0)],
                // The beam of a tube that warms up.
                (Way::Cockpit, 0, true) => &[(0.05, 1.0), (0.25, 1.0), (0.6, 0.0), (1.0, 0.0)],
                (Way::Cockpit, 0, false) => &[(0.3, 0.7), (0.8, 1.0), (1.0, 0.0)],
                (Way::Cockpit, _, true) => &[(0.05, 1.0), (0.7, 1.0), (1.0, 0.0)],
                (Way::Cockpit, _, false) => &[(0.1, 1.0), (0.85, 1.0), (1.0, 0.0)],
                (Way::Eclipse, 0, true) => &[(0.05, 1.0), (0.5, 1.0), (1.0, 0.0)],
                (Way::Eclipse, _, true) => &[(0.15, 1.0), (0.45, 0.9), (1.0, 0.0)],
                (Way::Eclipse, _, false) => &[(0.35, 1.0), (0.75, 1.0), (1.0, 0.0)],
            };
            keys(v, h!("Opacity"), way, time)?;
        }
        // Once round, and the other way back.
        for g in &h.round {
            if fresh {
                put(g, h!("TrimOffset"), 0.0)?;
            }
            keys(g, h!("TrimOffset"), &[(1.0, if open { 1.0 } else { 0.0 })], time)?;
        }
        if h.way == Way::Seasons && open {
            self.fall(h, from, to, time, k)?;
        }
        let (a, b) = if open { (from, to) } else { (to, from) };
        let at = |r: Rect, i: usize| (if i % 2 == 0 { r.x } else { r.right() }, if i < 2 { r.y } else { r.bottom() });
        for (i, v) in h.corners.iter().enumerate() {
            let (a, b) = (at(a, i), at(b, i));
            let on = if open { m.brackets() } else { m.shut(h.way).map(|l| l[2].0) };
            for (n, a, b) in [(h!("Offset.X"), a.0, b.0), (h!("Offset.Y"), a.1, b.1)] {
                go(v, n, fresh.then_some(a), b, on, Duration::ZERO)?;
            }
        }
        Ok(())
    }

    /// Petals, leaves or snow over a sheet that opens, each time in another way.
    fn fall(&self, h: &Halo, from: Rect, to: Rect, time: Duration, k: f32) -> Result<()> {
        let size = (to.w / k, to.h / k);
        let cast = TURNS.with_borrow_mut(|t| t.next(Instant::now(), size));
        let (time, half) = (time.mul_f32(cast.fall.lasts()), LEAF.0 * k / 2.0);
        for v in &h.lights {
            let seen = if cast.pieces > 0 { 1.0 } else { 0.0 };
            along(v, h!("Opacity"), [(0.0, 0.0), (0.08, 0.0), (0.28, seen), (0.62, seen), (1.0, 0.0)].into_iter(), time, cast.after)?;
        }
        for (i, v) in h.falling.iter().enumerate() {
            v.SetIsVisible(i < cast.pieces)?;
            if i >= cast.pieces {
                continue;
            }
            let much = cast.size(i) * USUAL / LEAF.1;
            v.SetScale(Vector3 { X: much, Y: much, Z: 1.0 })?;
            let way = cast.path(i, size, ((from.cx() - to.x) / k, (from.cy() - to.y) / k));
            along(v, h!("Offset.X"), way.iter().map(|p| (p.at, to.x + p.x * k - half)), time, cast.after)?;
            along(v, h!("Offset.Y"), way.iter().map(|p| (p.at, to.y + p.y * k - half)), time, cast.after)?;
            along(v, h!("RotationAngleInDegrees"), way.iter().map(|p| (p.at, p.turn)), time, cast.after)?;
        }
        Ok(())
    }
}
