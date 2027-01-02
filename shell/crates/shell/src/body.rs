//! Pictures of the glass through its real shader, over a picture and over a page full of words, with what is on it on
//! top: the directions of `vitral_compose::liquid::body` side by side.
use super::*;
use vitral_compose::liquid::body::{skin, Body, Cover, Piece, Table};
use vitral_core::config::Skin;

const SIZE: (f32, f32) = (1280.0, 900.0);

struct Scene {
    pieces: Vec<Piece>,
    /// How deep the shadow of each is.
    deep: Vec<f32>,
    names: Vec<String>,
    content: Vec<u8>,
    pal: vitral_core::color::Palette,
}

/// `glass folder [wall=picture.jpg] [accent=#rrggbb] [skin=eclipse] [mood=winter] [light] [tint=0.5] [sheer=1.0] [with=home,only-sound,tray] [bend=1.0] [scale=1.0] [cost]`
pub fn sample(args: &[String]) -> Result<()> {
    let val = |f: &str| args.iter().find_map(|a| a.strip_prefix(f)?.strip_prefix('='));
    let num = |f: &str| val(f).and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0);
    let has = |f: &str| args.iter().any(|a| a == f);
    let dir = std::path::PathBuf::from(args.first().map_or(".", |s| s.as_str()));
    let scale = num("scale");
    let accent = val("accent").and_then(Color::parse).unwrap_or(rgb(0xf0a24c));
    let look = Skin::ALL.iter().copied().find(|s| Some(format!("{s:?}").to_lowercase().as_str()) == val("skin")).unwrap_or_default();
    vitral_core::seasons::pose(val("mood"));
    let gfx = Gfx::new()?;
    let px = ((SIZE.0 * scale) as u32, (SIZE.1 * scale) as u32);
    let wall = val("wall").and_then(|w| os::image::load(w, 4096).ok()).map(|p| Bitmap::new(p.w, p.h, p.bgra));
    let dark = gfx.offscreen(px.0, px.1, scale, |p| match &wall {
        // As large as it is on a screen, and the part where bright and dark meet.
        Some(b) => p.image(b, rect(-330.0, -90.0, b.w as f32, b.h as f32), 0.0, 1.0),
        None => p.fill_gradient(p.area(), 0.0, &[(0.0, rgb(0x05070f)), (0.5, rgb(0xb06a2a)), (1.0, rgb(0x05070f))], true),
    })?;
    let bright = gfx.offscreen(px.0, px.1, scale, page)?;

    let with: Vec<&str> = val("with").unwrap_or("home,only-sound,tray").split(',').collect();
    let sheer = val("sheer").and_then(|s| s.parse().ok());
    let made = scene(&gfx, look, (!has("light"), val("tint").and_then(|s| s.parse().ok()), sheer), accent, &with, px, scale)?;
    let theme = (if made.pal.dark { vitral_compose::liquid::Shade::Dark } else { vitral_compose::liquid::Shade::White }, made.pal.accent, false, num("bend"));
    if has("cost") {
        for mut t in Table::on_cards(px, scale)? {
            t.lay(&dark);
            let mut all = [[0.0f64; 7]; 4];
            for round in 0..7 {
                for (b, to) in Body::ALL.into_iter().zip(&mut all) {
                    t.wear(b);
                    to[round] = t.cost(&made.pieces, theme, 60)?;
                }
            }
            for (b, mut v) in Body::ALL.into_iter().zip(all) {
                v.sort_by(f64::total_cmp);
                println!("{}: {b:?} {:.3} ms ({:.3} to {:.3})", t.name, v[3], v[0], v[6]);
            }
        }
        return Ok(());
    }
    let mut table = Table::on_processor(px, scale)?;
    if has("pressed") {
        let r = made.pieces.last().map_or(rect(0.0, 0.0, 0.0, 0.0), |p| p.0);
        table.glow = (r.cx(), r.cy(), 1.0);
    }
    for (name, back) in [("dark", &dark), ("bright", &bright)] {
        let mut cells = vec![];
        for b in Body::ALL {
            let px_of = shot(&mut table, &made, theme, back, b, px, name)?;
            os::image::save_png(&dir.join(format!("{name}-{}.png", format!("{b:?}").to_lowercase())), &Pixels { w: px.0, h: px.1, bgra: px_of.clone() })?;
            cells.push((format!("{b:?}").to_uppercase(), px_of));
        }
        sheet(&gfx, &dir.join(format!("sheet-{name}.png")), &cells, px, 2)?;
    }
    Ok(())
}

fn scene(gfx: &Rc<Gfx>, look: Skin, (dark, tint, sheer): (bool, Option<f32>, Option<f32>), accent: Color, with: &[&str], (w, h): (u32, u32), scale: f32) -> Result<Scene> {
    let made = |name: &str| {
        let mut st = demo(dark, None, Some(accent));
        look.put_on(&mut st.cfg.look);
        st.cfg.look.wear();
        st.cfg.look.tint = tint.unwrap_or(st.cfg.look.tint);
        if let Some(v) = sheer {
            st.cfg.look.own_sheer = true;
            st.cfg.look.set_sheer(v);
        }
        gfx.shared.set_family(&st.cfg.look.font);
        st.pal = look.dye(st.cfg.look.palette(dark, st.pal.accent));
        let list = pick(&mut st, name).unwrap_or_default();
        (st, list)
    };
    let sh = &gfx.shared;
    let mut ctx = Ctx { apps: 10, monitor: 1, w: SIZE.0, h: SIZE.1 };
    let (bar, _) = made("bar");
    let islands = layout::islands(&bar, sh, &mut ctx, None);
    let mut all: Vec<(usize, What, Rect)> = islands.into_iter().map(|(i, r)| (0, What::Island(i), r)).collect();
    let mut states = vec![bar];
    for (at, name) in with.iter().enumerate() {
        let right = at > 0;
        let (st, list) = made(name);
        let what = list[0].clone();
        let (pw, ph) = views::size(&st, sh, ctx, &what);
        let below = all.iter().filter(|a| a.0 > 0 && right && a.2.x > SIZE.0 / 2.0).map(|a| a.2.bottom() + 18.0).fold(72.0, f32::max);
        all.push((states.len(), what, rect(if right { SIZE.0 - pw - 40.0 } else { 40.0 }, below, pw, ph)));
        states.push(st);
    }
    let pal = states[0].pal;
    let mut content = vec![];
    // The first time finds out which pictures are needed.
    for _ in 0..2 {
        content = gfx.offscreen(w, h, scale, |p| {
            for (i, what, r) in &all {
                view(p, &states[*i], ctx, what, *r);
            }
        })?;
        for st in &states {
            let wanted: Vec<String> = st.wanted.borrow_mut().drain().collect();
            for k in wanted {
                let i = crate::icons::load(&k).map(|p| Bitmap::new(p.w, p.h, p.bgra));
                st.icons.borrow_mut().insert(k, i);
            }
        }
    }
    let pieces = all.iter().map(|(_, what, r)| {
        let p = if matches!(what, What::Island(_)) { pal } else { crate::surface::panel(pal, sheer.is_some(), false) };
        (crate::surface::px(*r, scale), views::radius(what, *r).min(r.h / 2.0) * scale, Cover { body: Body::Now, top: vitral_compose::glass::thin(p.tint.0, &p), low: p.tint.1 })
    });
    Ok(Scene { pieces: pieces.collect(), deep: all.iter().map(|(_, w, r)| views::depth(w, *r) * scale).collect(), names: all.iter().map(|(_, w, _)| format!("{w:?}")).collect(), content, pal })
}

/// Shadow, glass, edge and what is on it, one over the other as the compositor lays them.
fn shot(table: &mut Table, s: &Scene, theme: vitral_compose::liquid::Theme, back: &[u8], body: Body, (w, h): (u32, u32), over_what: &str) -> Result<Vec<u8>> {
    table.wear(body);
    table.lay(back);
    let glass = table.shot(&s.pieces, theme)?;
    let mut out: Vec<f32> = back.iter().map(|b| *b as f32 / 255.0).collect();
    let over = |out: &mut Vec<f32>, x: i32, y: i32, c: [f32; 3], a: f32| {
        if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
            let i = (y as u32 * w + x as u32) as usize * 4;
            (0..3).for_each(|k| out[i + k] = c[k] + out[i + k] * (1.0 - a));
        }
    };
    let line = skin::edge();
    let rim = skin::rim(s.pal.accent);
    for ((r, q, cover), deep) in s.pieces.iter().zip(&s.deep) {
        let (reach, inset, n, mut px) = vitral_compose::glass::card_shadow(*deep, q.round(), 1.0);
        if line == skin::Edge::Glow {
            skin::shine(&mut px, n as usize, s.pal.accent);
        }
        let (x0, y0, x1, y1) = ((r.x - reach) as i32, (r.y - reach) as i32, (r.right() + reach) as i32, (r.bottom() + reach) as i32);
        // A nine-grid: its corners as they are, its middle as wide as it takes.
        let part = |at: i32, long: i32| {
            let at = at as f32;
            let (long, inset, n) = (long as f32, (inset as f32).min(long as f32 / 2.0), n as f32);
            (if at < inset { at } else if at >= long - inset { n - (long - at) } else { n / 2.0 }).clamp(0.0, n - 1.0) as usize
        };
        for y in y0..y1 {
            for x in x0..x1 {
                let i = (part(y - y0, y1 - y0) * n as usize + part(x - x0, x1 - x0)) * 4;
                over(&mut out, x, y, [0, 1, 2].map(|k| px[i + k] as f32 / 255.0), px[i + 3] as f32 / 255.0);
            }
        }
        let (hx, hy) = (r.w / 2.0, r.h / 2.0);
        for y in r.y as i32 - 1..=r.bottom() as i32 {
            for x in r.x as i32 - 1..=r.right() as i32 {
                let (qx, qy) = ((x as f32 + 0.5 - r.cx()).abs() - hx + q, (y as f32 + 0.5 - r.cy()).abs() - hy + q);
                let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - q;
                let a = (0.5 - d).clamp(0.0, 1.0);
                if a <= 0.0 || x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    continue;
                }
                let i = (y as u32 * w + x as u32) as usize * 4;
                over(&mut out, x, y, [0, 1, 2].map(|k| glass[i + k] as f32 / 255.0 * a), a);
                if body == Body::Now {
                    let c = cover.top.mix(cover.low, (y as f32 - r.y) / r.h);
                    over(&mut out, x, y, [c.b, c.g, c.r].map(|v| v * cover.top.a * a), cover.top.a * a);
                }
                if let Some((top, low)) = rim {
                    let c = top.mix(low, (y as f32 - r.y) / r.h);
                    let a = (1.0 - (d + 0.5).abs()).clamp(0.0, 1.0) * c.a;
                    over(&mut out, x, y, [c.b, c.g, c.r].map(|v| v * a), a);
                }
            }
        }
    }
    // How well letters can be read on it: against the brightest there is, and how restless it is behind a line of them.
    let ink = s.pal.text;
    for ((r, ..), name) in s.pieces.iter().zip(&s.names) {
        let at = |x: usize, y: usize| { let i = (y * w as usize + x) * 4; Color { r: out[i + 2], g: out[i + 1], b: out[i], a: 1.0 } };
        let r = r.inset((r.w * 0.28).min(18.0), (r.h * 0.28).min(18.0));
        // A list may be longer than the picture.
        let r = rect(r.x, r.y, r.w.min(w as f32 - r.x), r.h.min(h as f32 - r.y));
        let mut all: Vec<f32> = (r.y as usize..r.bottom() as usize).flat_map(|y| (r.x as usize..r.right() as usize).map(move |x| (x, y))).map(|(x, y)| at(x, y).luminance()).collect();
        let step: f32 = (r.y as usize..r.bottom() as usize).flat_map(|y| (r.x as usize..r.right() as usize - 4).map(move |x| (x, y))).map(|(x, y)| (at(x, y).g - at(x + 4, y).g).abs()).sum::<f32>() / all.len() as f32;
        all.sort_by(f32::total_cmp);
        let worst = all[if s.pal.dark { all.len() * 99 / 100 } else { all.len() / 100 }];
        let (a, b) = (ink.luminance() + 0.05, worst + 0.05);
        println!("{body:?} over {over_what} {name}: contrast {:.1}, restless {:.2}%", a.max(b) / a.min(b), step * 100.0);
    }
    for (i, p) in s.content.chunks_exact(4).enumerate() {
        if p[3] > 0 {
            over(&mut out, (i as u32 % w) as i32, (i as u32 / w) as i32, [0, 1, 2].map(|k| p[k] as f32 / 255.0), p[3] as f32 / 255.0);
        }
    }
    Ok(out.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2], 1.0]).map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect())
}

fn sheet(gfx: &Rc<Gfx>, to: &std::path::Path, cells: &[(String, Vec<u8>)], (w, h): (u32, u32), across: u32) -> Result<()> {
    const HEAD: f32 = 44.0;
    const GAP: f32 = 16.0;
    let rows = (cells.len() as u32).div_ceil(across);
    let (cw, ch) = (w as f32 + GAP, h as f32 + HEAD + GAP);
    let (sw, sh) = ((cw * across as f32 + GAP) as u32, (ch * rows as f32 + GAP) as u32);
    let bgra = gfx.offscreen(sw, sh, 1.0, |p| {
        p.fill_gradient(p.area(), 0.0, &[(0.0, rgb(0x1b1d22)), (1.0, rgb(0x1b1d22))], false);
        for (i, (name, px)) in cells.iter().enumerate() {
            let (x, y) = (GAP + (i as u32 % across) as f32 * cw, GAP + (i as u32 / across) as f32 * ch);
            p.text(name, rect(x + 4.0, y, w as f32, HEAD), TextStyle { size: 22.0, weight: 600, align: Default::default(), color: Color::WHITE, wrap: false });
            p.image(&Bitmap::new(w, h, px.clone()), rect(x, y + HEAD, w as f32, h as f32), 0.0, 1.0);
        }
    })?;
    os::image::save_png(to, &Pixels { w: sw, h: sh, bgra })
}

/// A bright page as a browser shows it, full of words.
fn page(p: &mut Painter) {
    let style = |size, weight, color| TextStyle { size, weight, align: Default::default(), color, wrap: false };
    let (ink, grey, blue) = (rgb(0x202124), rgb(0x5f6368), rgb(0x1a56c4));
    let a = p.area();
    p.fill(a, 0.0, Color::WHITE);
    p.fill(rect(0.0, 0.0, a.w, 58.0), 0.0, rgb(0xeef1f5));
    for (i, t) in ["Overview", "Guides", "Reference", "Examples", "Releases", "Community", "Support"].iter().enumerate() {
        p.text(t, rect(40.0 + i as f32 * 130.0, 16.0, 120.0, 26.0), style(15.0, 600, if i == 1 { blue } else { ink }));
    }
    let words = "The harbour office opens at eight and the first boat leaves an hour later. Bring the blue folder and both sets of keys, and ask for the tide table at the desk. Whoever arrives early can wait in the small room above the stairs, where the window looks out over the water and the old crane. ";
    let long: Vec<char> = words.repeat(3).chars().collect();
    for (column, x) in [30.0, 450.0, 870.0].into_iter().enumerate() {
        let mut y = 78.0;
        let mut n = column * 37;
        while y < a.h {
            p.text(["Getting there and back", "What to bring along", "Tides, winds and weather", "Opening hours"][n % 4], rect(x, y, 390.0, 30.0), style(21.0, 700, ink));
            y += 36.0;
            for _ in 0..7 {
                let line: String = long[n % 280..n % 280 + 60].iter().collect();
                p.text(line.trim(), rect(x, y, 390.0, 20.0), style(14.0, 400, if n % 5 == 3 { blue } else if n % 7 == 2 { grey } else { ink }));
                y += 21.0;
                n += 57;
            }
            if n % 2 == 1 {
                p.fill_gradient(rect(x, y + 8.0, 380.0, 92.0), 6.0, &[(0.0, rgb(0x2f7cf6)), (0.5, rgb(0xf2a33c)), (1.0, rgb(0xd9466f))], true);
                y += 108.0;
            }
            y += 16.0;
        }
    }
}
