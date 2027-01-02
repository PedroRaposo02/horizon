//! How things open and close, as strips of pictures: `--render film out.png quick-sound skin=eclipse`. The compositor
//! draws them as it does on the screen, but no window is made.
use crate::overlay::in_the_middle;
use crate::state::*;
use crate::surface::gate::shows_tray;
use crate::surface::{px, Cx, Surface};
use crate::ui::Ctx;
use crate::{layout, views};
use vitral_compose::parts::Lens;
use vitral_compose::reel::Reel;
use vitral_compose::{Backdrop, Bitmap, Gfx, GlassStyle};
use vitral_core::config::Island;
use vitral_core::{rect, Rect};
use vitral_motion::Motion;
use vitral_platform::image::{save_png, Pixels};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_numerics::Vector3;

/// `at=0,40,80`: when after the click, in ms. `shut=300`: when it is clicked again, and `again=360` once more.
/// `crop=x,y,w,h` in units, `cols=5`, `zoom=3`, `arrow`: only the arrow of the tray, `calm`, `still`; `plain`: only faded in, to compare what it costs.
pub fn sample(gfx: &Rc<Gfx>, st: &State, what: What, out: &str, args: &[String]) -> Result<()> {
    let has = |f: &str| args.iter().any(|a| a == f);
    let val = |f: &str| args.iter().find_map(|a| a.strip_prefix(f)?.strip_prefix('='));
    let nums = |f: &str| val(f).map(|v| v.split(',').filter_map(|n| n.parse::<f32>().ok()).collect::<Vec<_>>());
    let k: f32 = val("scale").and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let ms = |f: &str| nums(f).and_then(|v| v.first().copied()).map(|n| Duration::from_secs_f32(n / 1000.0));
    let (shut, again) = (ms("shut"), ms("again"));
    let at = nums("at").unwrap_or(vec![0.0, 20.0, 40.0, 60.0, 90.0, 120.0, 160.0, 200.0, 260.0, 400.0]);
    let motion = Motion { reduced: has("still"), style: if has("calm") { vitral_motion::Style::Calm } else { Default::default() }, ..Default::default() };

    let mut ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
    let (w, h) = (ctx.w * k, ctx.h * k);
    let c = &gfx.compositor;
    let (root, all) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
    root.Children()?.InsertAtTop(&all)?;
    let lens = Lens::new(gfx)?;
    let wall = st.wallpaper.clone().unwrap_or_else(|| Bitmap::new(1, 1, vec![60, 44, 36, 255]));
    let picture = |b: &Rc<Bitmap>| -> Result<_> {
        let l = gfx.layer()?;
        l.paint(b.w as f32, b.h as f32, 1.0, |p| p.image(b, p.area(), 0.0, 1.0))?;
        l.stretch()?;
        l.visual.SetSize(windows_numerics::Vector2 { X: w, Y: h })?;
        Ok(l)
    };
    let mut soft = Pixels { w: wall.w, h: wall.h, bgra: wall.bgra.clone() };
    soft.blur((wall.w / 90).max(1) as usize);
    let (behind, blurred) = (picture(&wall)?, picture(&Bitmap::new(soft.w, soft.h, soft.bgra))?);
    all.Children()?.InsertAtBottom(&behind.visual)?;
    let style = GlassStyle::new(Backdrop::Wallpaper(blurred.brush().cast()?), k, 1.0);

    let mut places = vec![];
    let mut islands = vec![];
    for _ in 0..2 {
        places = layout::islands(st, &gfx.shared, &mut ctx, None);
        let cx = Cx { gfx, st, motion, ctx, scale: k, lens: &lens };
        islands.clear();
        for (i, r) in &places {
            islands.push((*i, Surface::new(&cx, &style, (w, h), &What::Island(*i), *r, (0.5, 0.0))?));
        }
        for key in st.wanted.borrow_mut().drain().collect::<Vec<_>>() {
            let p = crate::icons::load(&key).map(|p| Bitmap::new(p.w, p.h, p.bgra));
            st.icons.borrow_mut().insert(key, p);
        }
    }
    let cx = Cx { gfx, st, motion, ctx, scale: k, lens: &lens };
    for (_, s) in &islands {
        all.Children()?.InsertAtTop(&s.glass.root)?;
        s.glass.show()?;
    }
    // What opens it, as a click on that would.
    let leads = |a: &Act| matches!(a, Act::Toggle(x) if *x == what) || matches!((a, &what), (Act::App(a), What::Windows(b)) if a == b) || matches!((a, &what), (Act::Toggle(What::Quick(Quick::Main)), What::Quick(q)) if q.column().is_some());
    let from = islands.iter().find_map(|(_, s)| s.page.out.spots.iter().find(|p| leads(&p.act)).map(|p| p.r.offset(s.rect.x, s.rect.y)));
    let bar = |i: Island| places.iter().find(|p| p.0 == i).map(|p| p.1);
    let from = from.or(match what {
        What::Menu(_) => Some(rect(700.0, 500.0, 0.0, 0.0)),
        What::Settings(_) => Some(Rect::default()),
        What::Start => bar(Island::Apps).map(|r| rect(r.x + 8.0, r.y, 48.0, 48.0)),
        _ => bar(Island::Pill),
    });
    let from = from.unwrap_or_default();
    let size = views::size(st, &gfx.shared, ctx, &what);
    let foot = layout::edge_at(ctx, from.cy()) == layout::Edge::Bottom;
    let list: Vec<(What, Rect, (f32, f32))> = match &what {
        What::Quick(q) if q.column().is_some() => {
            let open = q.column().unwrap();
            let island = bar(Island::Status).unwrap_or(from);
            views::quick::column(st, ctx, island, open).into_iter().map(|(b, r)| (What::Bead(b, open == Some(b)), r, (1.0, 0.0))).collect()
        }
        What::Menu(_) => vec![(what.clone(), layout::at(ctx, from.x, from.y, size), (0.0, 0.0))],
        What::Start => vec![(what.clone(), layout::launcher(ctx, size), (0.5, 0.0))],
        w if in_the_middle(w) || matches!(w, What::Settings(_) | What::Themes) => vec![(what.clone(), layout::middle(ctx, size), (0.5, 0.5))],
        _ => vec![(what.clone(), layout::above(ctx, from, size, layout::GAP), (0.5, if foot { 1.0 } else { 0.0 }))],
    };
    // Pictures on it that have to be read first.
    for _ in 0..2 {
        for (w1, r, a) in &list {
            Surface::new(&cx, &style, (w, h), w1, *r, *a)?;
        }
        for key in st.wanted.borrow_mut().drain().collect::<Vec<_>>() {
            let p = crate::icons::load(&key).map(|p| Bitmap::new(p.w, p.h, p.bgra));
            st.icons.borrow_mut().insert(key, p);
        }
    }

    let zoom = nums("zoom").map_or(if has("arrow") { 5.0 } else { 1.0 }, |v| v[0]) as usize;
    let part = match nums("crop").as_deref() {
        Some([x, y, w, h]) => rect(*x, *y, *w, *h),
        _ if has("arrow") => from.center(40.0, 40.0),
        _ => {
            let u = list.iter().fold(if from == Rect::default() { list[0].1 } else { from }, |u, (_, r, _)| {
                let (x, y) = (u.x.min(r.x), u.y.min(r.y));
                rect(x, y, u.right().max(r.right()) - x, u.bottom().max(r.bottom()) - y)
            });
            let (x, y) = ((u.x - 30.0).max(0.0), (u.y - 30.0).max(0.0));
            rect(x, y, (u.right() + 30.0).min(ctx.w) - x, (u.bottom() + 30.0).min(ctx.h) - y)
        }
    };
    let part = px(part, k);
    all.SetOffset(Vector3 { X: -part.x, Y: -part.y, Z: 0.0 })?;
    let mut reel = Reel::new(&root, (part.w as u32, part.h as u32))?;
    let run = |reel: &mut Reel, until: Duration| -> Result<()> {
        while Reel::now() < until {
            // Only this sends what was changed.
            unsafe {
                let t = SetTimer(None, 0, 5, None);
                let mut m = MSG::default();
                let _ = GetMessageW(&mut m, None, 0, 0);
                let _ = KillTimer(None, t);
                DispatchMessageW(&m);
            }
            reel.wind()?;
        }
        Ok(())
    };
    run(&mut reel, Reel::now() + Duration::from_millis(500))?;
    if reel.seen.is_empty() {
        eprintln!("the compositor gave no picture");
    }

    let start = Reel::now();
    let tray = |on: bool, islands: &mut Vec<(Island, Surface)>| -> Result<()> {
        islands.iter_mut().filter(|s| s.0 == Island::Status).try_for_each(|(_, s)| s.page.latch(&cx, on && shows_tray(Some(&what))))
    };
    let mut away = vec![];
    let open = |away: &mut Vec<_>| -> Result<Vec<Surface>> {
        let t = Instant::now();
        let v = list.iter().map(|(w1, r, a)| {
            if has("plain") {
                let s = Surface::new(&cx, &style, (w, h), w1, *r, *a)?;
                s.glass.pop_in((from.cx() * k, from.cy() * k), motion.popover(), motion.pop())?;
                return Ok(s);
            }
            Surface::come(&cx, &style, (w, h), w1, *r, *a, from, away)
        });
        let v = v.collect::<Result<Vec<_>>>()?;
        eprintln!("opened in {:?}", t.elapsed());
        v.iter().try_for_each(|s| all.Children()?.InsertAtTop(&s.glass.root))?;
        Ok(v)
    };
    let mut on = open(&mut away)?;
    tray(true, &mut islands)?;
    if let Some(t) = shut {
        run(&mut reel, start + t)?;
        for s in on.drain(..) {
            s.go_back(&cx)?;
            away.push((s, None));
        }
        tray(false, &mut islands)?;
    }
    if let Some(t) = again {
        run(&mut reel, start + t)?;
        on.extend(open(&mut away)?);
        tray(true, &mut islands)?;
    }
    let end = start + Duration::from_secs_f32(at.iter().copied().fold(0.0, f32::max) / 1000.0 + 0.1);
    while Reel::now() < end {
        run(&mut reel, (Reel::now() + Duration::from_millis(8)).min(end))?;
        for (s, _) in &mut away {
            s.tick(Instant::now());
        }
    }
    let moving = reel.seen.iter().filter(|f| f.0 > start).count();
    let since = |f: &(Duration, Vec<u8>)| f.0.saturating_sub(start);
    eprintln!("{moving} pictures, from {:?} to {:?} of {:?}", reel.seen.iter().map(since).find(|t| !t.is_zero()), reel.seen.last().map(since), end - start);

    // One beside the other.
    let (fw, fh, gap) = (part.w as usize * zoom, part.h as usize * zoom, 6);
    let cols = nums("cols").map_or((1900 / (fw + gap)).max(1), |v| v[0] as usize).min(at.len());
    let (sw, sh) = (cols * (fw + gap), at.len().div_ceil(cols) * (fh + gap));
    let mut sheet = vec![0u8; sw * sh * 4];
    sheet.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
    for (i, t) in at.iter().enumerate() {
        let t = start + Duration::from_secs_f32(t / 1000.0);
        let Some((_, pic)) = reel.seen.iter().rev().find(|f| f.0 <= t).or(reel.seen.first()) else { continue };
        let (x0, y0) = (i % cols * (fw + gap), i / cols * (fh + gap));
        for y in 0..fh {
            for x in 0..fw {
                let from = (y / zoom * part.w as usize + x / zoom) * 4;
                let to = ((y0 + y) * sw + x0 + x) * 4;
                sheet[to..to + 3].copy_from_slice(&pic[from..from + 3]);
            }
        }
    }
    save_png(std::path::Path::new(out), &Pixels { w: sw as u32, h: sh as u32, bgra: sheet })
}
