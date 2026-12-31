//! Panels that come out of what was clicked and go back into it, and the arrow of the tray.
use super::*;
use smooth_compose::latch::Latch;
use smooth_compose::play::Carrier;
use smooth_motion::gate::Way;

/// The icons in the background are open, or being chosen from there.
pub fn shows_tray(w: Option<&What>) -> bool {
    use crate::state::Quick;
    matches!(w, Some(What::Quick(Quick::Hidden | Quick::Tray(true))))
}

impl Page {
    pub(super) fn arrow(&mut self, cx: &Cx) -> Result<()> {
        let Some(r) = self.out.latch else {
            if let Some(l) = self.latch.take() {
                self.drop_part(&l.visual);
            }
            return Ok(());
        };
        if self.latch.is_none() {
            let l = Latch::new(cx.gfx, &cx.st.pal, cx.scale, self.ajar)?;
            self.root.Children()?.InsertAtTop(&l.visual)?;
            self.latch = Some(l);
        }
        self.latch.as_ref().unwrap().place((r.cx() * cx.scale, r.cy() * cx.scale))
    }
    /// The arrow says whether what it leads to is open.
    pub fn latch(&mut self, cx: &Cx, open: bool) -> Result<()> {
        self.ajar = open;
        self.latch.as_ref().map_or(Ok(()), |l| l.go(open, cx.motion.latch(Way::of(smooth_core::skin::kind()))))
    }
    /// The pictures on it come one after another, from the side of `at`, a point of the page.
    fn file_in(&self, cx: &Cx, at: (f32, f32)) -> Result<()> {
        let far = |l: &Live| (l.sprite.r.cx() - at.0).hypot(l.sprite.r.cy() - at.1);
        let mut all: Vec<_> = self.sprites.values().filter(|l| l.pic.is_some()).collect();
        all.sort_by(|a, b| far(a).total_cmp(&far(b)));
        for (n, l) in all.iter().enumerate() {
            let (holder, pic) = l.pic.as_ref().unwrap();
            let after = cx.motion.file(Way::of(smooth_core::skin::kind()), n, all.len());
            let on = cx.motion.follow().map(|s| Spring::new(s.omega * 1.6, s.zeta));
            let up = if at.1 < l.sprite.r.cy() { -12.0 } else { 12.0 } * cx.scale;
            fade(holder, Some(0.0), 1.0, cx.motion.content_out(), after)?;
            go(&pic.visual, h!("Offset.Y"), on.map(|_| up), 0.0, on, after)?;
            scale(&pic.visual, on.map(|_| 0.4), 1.0, on, after)?;
        }
        Ok(())
    }
}

impl Surface {
    /// Something that belongs to `from`. One that is still on its way back turns round where it is.
    #[allow(clippy::too_many_arguments)]
    pub fn come(cx: &Cx, style: &GlassStyle, overlay: (f32, f32), what: &What, r: Rect, anchor: (f32, f32), from: Rect, leaving: &mut Vec<(Surface, Option<Carrier>)>) -> Result<Surface> {
        let back = leaving.iter().position(|(s, c)| c.is_none() && s.what == *what && !cx.motion.reduced).map(|i| leaving.remove(i).0);
        let Some(mut s) = back else {
            let s = Surface::new(cx, style, overlay, what, r, anchor)?;
            s.enter(cx, from)?;
            return Ok(s);
        };
        if let Ok(p) = s.glass.root.Parent() {
            p.Children()?.Remove(&s.glass.root)?;
        }
        let at = std::mem::replace(&mut s.rect, r);
        s.enter(cx, from)?;
        s.rect = at;
        s.update(cx, what, r, u32::MAX, cx.motion.panel())?;
        Ok(s)
    }
    pub fn enter(&self, cx: &Cx, from: Rect) -> Result<()> {
        let from = if from == Rect::default() { self.rect.center(24.0, 24.0) } else { from };
        self.belong(cx, from);
        let fresh = !self.glass.leaving();
        self.glass.open(self.shape(cx, self.rect), cx.motion, cx.st.pal.accent, cx.scale)?;
        if fresh && shows_tray(Some(&self.what)) && !cx.motion.reduced {
            self.page.file_in(cx, (from.cx() - self.rect.x, from.cy() - self.rect.y))?;
        }
        Ok(())
    }
    /// What it goes back into.
    pub fn belong(&self, cx: &Cx, from: Rect) {
        self.glass.belong(px(from, cx.scale));
    }
    pub fn go_back(&self, cx: &Cx) -> Result<()> {
        self.glass.shut(cx.motion, cx.st.pal.accent, cx.scale)
    }
}
