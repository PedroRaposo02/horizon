//! What the parts of the window look like. After a click, a move or a reading only those that look different now are painted:
//! drawing is most of what the task manager itself uses, and from one moment to the next nearly all of it stays.
use super::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use winapi::shared::windef::{HDC, HWND};

/// Where a part is, and a number for everything it is drawn from.
pub type Look = (R, u64);

/// The rows on screen: the first one, and the one after the last.
pub fn rows_shown(ui: &Ui, area: R, row_h: i32) -> std::ops::Range<usize> {
    let first = (ui.scroll / row_h as f64).floor().max(0.0) as usize;
    let last = ((ui.scroll + area.h() as f64) / row_h as f64).ceil() as usize + 1;
    first.min(ui.rows.len())..last.min(ui.rows.len())
}

fn number(x: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}

/// The language and the style. A program that missed the message about a change finds out by itself, at any moment (an
/// elevated one always misses it); then everything is painted.
pub type Dress = (winrust_common::Lang, winrust_common::style::Style);

/// The parts to paint again, where something was or is now. None: nothing is known of what was.
fn changed(was: &[Look], now: &[Look]) -> Option<Vec<R>> {
    let key = |l: &Look| (l.0.l, l.0.t, l.0.r, l.0.b, l.1);
    let missing = |of: &[Look], from: &[Look]| -> Vec<R> {
        let there: HashSet<_> = from.iter().map(key).collect();
        of.iter().filter(|l| !there.contains(&key(l))).map(|l| l.0).collect()
    };
    (!was.is_empty()).then(|| {
        let mut parts = missing(was, now);
        parts.extend(missing(now, was));
        parts
    })
}

impl App {
    fn looks(&self, g: &G, ui: &Ui, d: &Data) -> Vec<Look> {
        let Some(lay) = &ui.lay else { return vec![] };
        let (th, page) = (&ui.th, ui.page);
        let hover = |h: Hit| ui.hit == h;
        // whatever else is different when one of these is
        let mut out = vec![(lay.client, number((page as usize, ui.run, lay.nav.r, lay.strip.b)))];
        let whole = self.win.handle.hwnd().is_some_and(|h| unsafe { IsZoomed(h) != 0 });
        out.extend(lay.caption.iter().enumerate().map(|(i, r)| (*r, number((hover(Hit::Caption(i)), whole)))));
        out.extend(lay.nav_items.iter().enumerate().map(|(i, r)| (*r, number(hover(Hit::Nav(i))))));
        out.extend(lay.buttons.iter().map(|(r, b, name, _)| (*r, number((name, mouse::enabled(ui, d, *b), hover(Hit::Button(*b)))))));
        if lay.strip.h() > 0 {
            out.push((lay.strip, number(d.ticks)));
        }
        for (r, hit) in [(lay.run_ok, Hit::RunOk), (lay.run_cancel, Hit::RunCancel), (lay.run_browse, Hit::RunBrowse)].into_iter().filter(|_| ui.run) {
            out.push((r, number(hover(hit))));
        }
        out.extend(self.tip_place(g, ui, lay.client).map(|r| (r, number(ui.tip.as_ref().map(|t| &t.0)))));
        out.extend(self.toast_place(g, ui, lay.client).map(|r| (r, number(ui.toast.as_ref().map(|t| &t.0)))));
        let bar = |content: f64| {
            let active = ui.drag.is_some() || hover(Hit::VBar);
            crate::draw::vbar_place(g, lay.vbar, content, ui.scroll, active).map(|r| (r, number(active)))
        };
        match page {
            Page::Performance => {
                out.extend(lay.perf_items.iter().enumerate().map(|(i, r)| (*r, number((d.ticks, hover(Hit::PerfItem(i)), perf_kinds(d).get(i) == Some(&ui.perf_sel))))));
                out.push((R { r: lay.client.r, ..lay.perf_main }, number((d.ticks, ui.perf_sel, ui.scroll.to_bits(), d.cfg.summary, d.cfg.cpu_graph, d.cfg.kernel_times))));
                out.extend(bar(lay.perf_content_h));
            }
            Page::Settings => out.extend(lay.setting_cards.iter().enumerate().map(|(i, (r, id))| (*r, number((hover(Hit::Setting(i)), setting_on(*id, d)))))),
            Page::Insights => out.push((lay.body, number((d.ticks, ui.scroll.to_bits())))),
            _ => {
                self.table_looks(ui, d, lay, th, &mut out);
                out.extend(bar(ui.rows.len() as f64 * g.px(ROW_H) as f64));
            }
        }
        out.iter_mut().for_each(|l| l.0 = l.0.and(lay.client));
        out.retain(|l| !l.0.empty());
        out
    }

    fn table_looks(&self, ui: &Ui, d: &Data, lay: &Lay, th: &Theme, out: &mut Vec<Look>) {
        let (cols, xs, area) = (columns(ui.page), &lay.col_x, lay.rows_area);
        let row_h = (ROW_H * self.scale).round() as i32;
        let none = ui.rows.is_empty().then(|| (&ui.search, d.ticks > 0, d.startup.is_some()));
        out.push((lay.card, number(none)));
        let line = (self.drop_line(ui, lay), if let Hit::ColResize(i) = ui.hit { Some(i) } else { None });
        out.push((lay.header, number(line)));
        let sort = ui.sort_of(ui.page);
        let tall = ui.page == Page::Processes && lay.strip.h() == 0;
        for (i, &c) in lay.cols.iter().enumerate() {
            let sum = cols[c].metric.filter(|_| tall).map(|m| agg_text(d, m));
            let look = (c, sum, (sort.0 == c).then_some(sort.1), ui.hit == Hit::Header(i));
            out.push((R::new(xs[i], lay.header.t, xs[i + 1], lay.header.b), number(look)));
        }
        for i in rows_shown(ui, area, row_h) {
            let (row, y) = (&ui.rows[i], area.t + i as i32 * row_h - ui.scroll as i32);
            if row.header {
                out.push((R::new(area.l, y, area.r, y + row_h).and(area), number((&row.cells, y))));
                continue;
            }
            let base = (ui.sel.as_deref() == Some(row.key.as_str()), matches!(ui.hit, Hit::Row(j) | Hit::Chevron(j) if j == i), row.sev, y);
            for (n, &c) in lay.cols.iter().enumerate() {
                let hot = row.heat.get(c).copied().flatten().map(|(v, scale)| (heat(th, v, scale).c(), v < 0.05));
                // none, not there yet, or this one
                let icon = row.icon_path.as_deref().filter(|_| c == 0).map(|p| d.res.get(p).map_or(0, |r| r.icon));
                let look = (base, hot, row.cells.get(c), (row.depth, row.expandable, row.expanded, icon));
                out.push((R::new(xs[n], y, xs[n + 1], y + row_h).and(area), number(look)));
            }
        }
    }

    /// Works out the places anew, and what is under the pointer there.
    pub(super) fn settle(&self, g: &G, ui: &mut Ui, d: &Data, w: i32, h: i32) {
        let lay = self.compute_layout(g, ui, d, w, h);
        // прокрутка не должна выходить за содержимое
        let max_scroll = (self.content_height(g, ui, &lay, d) - self.scroll_area_h(ui, &lay)).max(0.0);
        ui.scroll = ui.scroll.clamp(0.0, max_scroll);
        ui.lay = Some(lay);
        // the wheel and the refresh move rows under a pointer that stands still
        if ui.hover_list && ui.drag.is_none() && ui.col_drag.is_none() && ui.head_drag.is_none() {
            ui.hit = self.hit_test(ui, ui.mouse.0, ui.mouse.1);
        }
    }

    /// What looks different from what was painted last, and it counts as painted from now on. None: everything.
    pub(super) fn new_looks(&self, g: &G, ui: &Ui, d: &Data) -> Option<Vec<R>> {
        let now = self.looks(g, ui, d);
        let parts = changed(&self.painted.borrow(), &now);
        self.painted.replace(now);
        parts
    }

    /// Has only that painted which looks different now.
    pub(crate) fn refresh(&self) {
        let dress = Some((winrust_common::lang(), winrust_common::style::style()));
        let (Some(h), true) = (self.win.handle.hwnd(), self.dress.replace(dress) == dress) else { return self.invalidate() };
        let parts = (|| {
            let (Ok(d), Ok(mut ui), Ok(back)) = (self.data.try_borrow(), self.ui.try_borrow_mut(), self.back.try_borrow()) else { return None };
            let g = self.measure(back.as_ref()?.dc, &ui);
            let client = ui.lay.as_ref()?.client;
            self.settle(&g, &mut ui, &d, client.r, client.b);
            changed(&self.painted.borrow(), &self.looks(&g, &ui, &d))
        })();
        match parts {
            Some(parts) => parts.into_iter().for_each(|r| ask::ask(h as HWND, Some(r))),
            None => self.invalidate(),
        }
    }

    fn measure(&self, dc: HDC, ui: &Ui) -> G<'_> {
        G { dc, on: None, s: self.scale, th: ui.th, fonts: &self.fonts }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_looks_different_is_painted() {
        let r = |i| R::new(0, i, 10, i + 1);
        let was = [(r(0), 1), (r(1), 2), (r(2), 3)];
        assert!(changed(&was, &was).is_some_and(|c| c.is_empty()));
        assert!(changed(&was, &[(r(0), 1), (r(1), 9), (r(2), 3)]).is_some_and(|c| c == [r(1), r(1)]));
        assert!(changed(&was, &was[..2]).is_some_and(|c| c == [r(2)]), "a row less: what is under it");
        assert!(changed(&was, &[(r(0), 1), (r(1), 2), (r(5), 3)]).is_some_and(|c| c == [r(2), r(5)]), "another place: both");
        assert!(changed(&[], &was).is_none(), "nothing was painted yet");
    }
}
