//! Lines and surfaces of light: half transparent, with gradients, at any place between two pixels.
use super::{G, R, Rgb, plate::Plate};
use std::ptr::null_mut;
use windows_sys::Win32::Graphics::GdiPlus as gp;

pub type P = (f32, f32);

fn argb(c: Rgb, a: f32) -> u32 {
    ((a.clamp(0.0, 1.0) * 255.0).round() as u32) << 24 | (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32
}

fn pts(p: &[P]) -> Vec<gp::PointF> {
    p.iter().map(|p| gp::PointF { X: p.0, Y: p.1 }).collect()
}

/// What the edge of a surface is like in the look of now.
pub enum Shape {
    Round(f32),
    /// Two corners cut off, as of a metal plate.
    Cut(f32),
}

pub fn outline(r: (f32, f32, f32, f32), shape: Shape) -> *mut gp::GpPath {
    let (l, t, w, h) = r;
    let mut p = null_mut();
    unsafe {
        gp::GdipCreatePath(gp::FillModeAlternate, &mut p);
        match shape {
            Shape::Round(radius) => {
                let d = (radius * 2.0).min(w).min(h).max(0.1);
                for (x, y, a) in [(l, t, 180.0), (l + w - d, t, 270.0), (l + w - d, t + h - d, 0.0), (l, t + h - d, 90.0)] {
                    gp::GdipAddPathArc(p, x, y, d, d, a, 90.0);
                }
                gp::GdipClosePathFigure(p);
            }
            Shape::Cut(c) => {
                let c = c.min(w / 2.0).min(h / 2.0).max(0.0);
                let v = pts(&[(l + c, t), (l + w, t), (l + w, t + h - c), (l + w - c, t + h), (l, t + h), (l, t + c)]);
                gp::GdipAddPathPolygon(p, v.as_ptr(), v.len() as i32);
            }
        }
    }
    p
}

pub struct Light<'a> {
    pub g: *mut gp::GpGraphics,
    pub on: Option<&'a Plate>,
}

impl Light<'_> {
    fn pen(&self, c: Rgb, a: f32, w: f32, draw: impl FnOnce(*mut gp::GpPen)) {
        if a <= 0.0 {
            return;
        }
        unsafe {
            let mut pen = null_mut();
            gp::GdipCreatePen1(argb(c, a), w, gp::UnitPixel, &mut pen);
            gp::GdipSetPenLineJoin(pen, gp::LineJoinRound);
            draw(pen);
            gp::GdipDeletePen(pen);
        }
    }
    fn brush(&self, c: Rgb, a: f32, draw: impl FnOnce(*mut gp::GpBrush)) {
        unsafe {
            let mut b = null_mut();
            gp::GdipCreateSolidFill(argb(c, a), &mut b);
            draw(b as _);
            gp::GdipDeleteBrush(b as _);
        }
    }
    pub fn lines(&self, p: &[P], c: Rgb, a: f32, w: f32) {
        if p.len() > 1 {
            let v = pts(p);
            self.pen(c, a, w, |pen| unsafe { gp::GdipDrawLines(self.g, pen, v.as_ptr(), v.len() as i32); });
        }
    }
    pub fn dashes(&self, p: &[P], c: Rgb, a: f32, w: f32) {
        let v = pts(p);
        self.pen(c, a, w, |pen| unsafe {
            gp::GdipSetPenDashStyle(pen, gp::DashStyleDash);
            gp::GdipDrawLines(self.g, pen, v.as_ptr(), v.len() as i32);
        });
    }
    /// A line that comes out of nothing at its left end.
    pub fn dawning(&self, p: &[P], c: Rgb, a: f32, w: f32) {
        if p.len() < 2 {
            return;
        }
        let v = pts(p);
        let (x0, x1) = (p[0].0, p[p.len() - 1].0.max(p[0].0 + 1.0));
        unsafe {
            for (a, w) in [(a * 0.10, w * 5.5), (a * 0.22, w * 2.8), (a, w)] {
                let (mut br, mut pen) = (null_mut(), null_mut());
                let (p1, p2) = (gp::PointF { X: x0 - 1.0, Y: 0.0 }, gp::PointF { X: x1 + 1.0, Y: 0.0 });
                gp::GdipCreateLineBrush(&p1, &p2, argb(c, 0.0), argb(c, a), gp::WrapModeTileFlipXY, &mut br);
                gp::GdipSetLineBlend(br, [0.0f32, 0.75, 1.0].as_ptr(), [0.0f32, 0.3, 1.0].as_ptr(), 3);
                gp::GdipCreatePen2(br as _, w, gp::UnitPixel, &mut pen);
                gp::GdipSetPenLineJoin(pen, gp::LineJoinRound);
                gp::GdipDrawLines(self.g, pen, v.as_ptr(), v.len() as i32);
                gp::GdipDeletePen(pen);
                gp::GdipDeleteBrush(br as _);
            }
        }
    }
    /// A line that glows.
    pub fn strand(&self, p: &[P], c: Rgb, a: f32, w: f32) {
        self.lines(p, c, a * 0.10, w * 5.5);
        self.lines(p, c, a * 0.22, w * 2.8);
        self.lines(p, c, a, w);
    }
    pub fn fill(&self, p: &[P], c: Rgb, a: f32) {
        let v = pts(p);
        self.brush(c, a, |b| unsafe { gp::GdipFillPolygon(self.g, b, v.as_ptr(), v.len() as i32, gp::FillModeAlternate); });
    }
    /// Filled from `a.1` at the height `a.0` to `b.1` at `b.0`.
    pub fn fade(&self, p: &[P], c: Rgb, a: (f32, f32), b: (f32, f32)) {
        let v = pts(p);
        unsafe {
            let mut br = null_mut();
            let (p1, p2) = (gp::PointF { X: 0.0, Y: a.0 - 1.0 }, gp::PointF { X: 0.0, Y: b.0.max(a.0 + 1.0) + 1.0 });
            gp::GdipCreateLineBrush(&p1, &p2, argb(c, a.1), argb(c, b.1), gp::WrapModeTileFlipXY, &mut br);
            gp::GdipFillPolygon(self.g, br as _, v.as_ptr(), v.len() as i32, gp::FillModeAlternate);
            gp::GdipDeleteBrush(br as _);
        }
    }
    /// A thin bar that fades along its length.
    pub fn beam(&self, from: P, to: P, c: Rgb, a: (f32, f32), w: f32) {
        unsafe {
            let (mut br, mut pen) = (null_mut(), null_mut());
            let (p1, p2) = (gp::PointF { X: from.0, Y: from.1 }, gp::PointF { X: to.0, Y: to.1 });
            gp::GdipCreateLineBrush(&p1, &p2, argb(c, a.0), argb(c, a.1), gp::WrapModeTileFlipXY, &mut br);
            gp::GdipCreatePen2(br as _, w, gp::UnitPixel, &mut pen);
            gp::GdipDrawLine(self.g, pen, from.0, from.1, to.0, to.1);
            gp::GdipDeletePen(pen);
            gp::GdipDeleteBrush(br as _);
        }
    }
    /// Degrees from three o'clock, clockwise.
    pub fn arc(&self, c: P, r: f32, from: f32, sweep: f32, col: Rgb, a: f32, w: f32) {
        self.pen(col, a, w, |pen| unsafe { gp::GdipDrawArc(self.g, pen, c.0 - r, c.1 - r, r * 2.0, r * 2.0, from, sweep); });
    }
    pub fn disc(&self, c: P, r: f32, col: Rgb, a: f32) {
        self.brush(col, a, |b| unsafe { gp::GdipFillEllipse(self.g, b, c.0 - r, c.1 - r, r * 2.0, r * 2.0); });
    }
    /// Light around a point, gone at `r`.
    pub fn glow(&self, c: P, r: f32, col: Rgb, a: f32) {
        unsafe {
            let (mut p, mut b) = (null_mut(), null_mut());
            gp::GdipCreatePath(gp::FillModeAlternate, &mut p);
            gp::GdipAddPathEllipse(p, c.0 - r, c.1 - r, r * 2.0, r * 2.0);
            if gp::GdipCreatePathGradientFromPath(p, &mut b) == 0 {
                gp::GdipSetPathGradientCenterColor(b, argb(col, a));
                gp::GdipSetPathGradientSurroundColorsWithCount(b, &argb(col, 0.0), &mut 1);
                gp::GdipFillEllipse(self.g, b as _, c.0 - r, c.1 - r, r * 2.0, r * 2.0);
                gp::GdipDeleteBrush(b as _);
            }
            gp::GdipDeletePath(p);
        }
    }
    pub fn plate(&self, r: R, shape: Shape, c: Rgb, a: f32) {
        unsafe { gp::GdipFlush(self.g, gp::FlushIntentionSync) };
        if self.on.is_some_and(|p| p.fill(r, &shape, c, a)) {
            return;
        }
        let p = outline((r.l as f32, r.t as f32, r.w() as f32, r.h() as f32), shape);
        self.brush(c, a, |b| unsafe { gp::GdipFillPath(self.g, b, p); });
        unsafe { gp::GdipDeletePath(p) };
    }
    pub fn frame(&self, r: R, shape: Shape, c: Rgb, a: f32, w: f32) {
        let p = outline((r.l as f32 + w / 2.0, r.t as f32 + w / 2.0, r.w() as f32 - w, r.h() as f32 - w), shape);
        self.pen(c, a, w, |pen| unsafe { gp::GdipDrawPath(self.g, pen, p); });
        unsafe { gp::GdipDeletePath(p) };
    }
}

/// The brackets at the corners of an instrument.
pub fn brackets(l: &Light, r: R, len: f32, c: Rgb, a: f32, w: f32) {
    let (x0, y0, x1, y1) = (r.l as f32 + w / 2.0, r.t as f32 + w / 2.0, r.r as f32 - w / 2.0, r.b as f32 - w / 2.0);
    for (x, y, dx, dy) in [(x0, y0, len, len), (x1, y0, -len, len), (x0, y1, len, -len), (x1, y1, -len, -len)] {
        l.lines(&[(x + dx, y), (x, y), (x, y + dy)], c, a, w);
    }
}

impl G<'_> {
    pub fn f(&self, v: f32) -> f32 {
        v * self.s as f32
    }
    pub fn light(&self, draw: impl FnOnce(&Light)) {
        self.soft(|g| draw(&Light { g, on: self.on }));
    }
}
