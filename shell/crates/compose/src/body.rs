//! Glass with a body: a surface over the whole piece, and one light on it. The shaders are in body.hlsl.
use super::*;
pub use vitral_shapes::skin;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Body {
    Drop,
    Slab,
    Cast,
    /// None: the glass of `liquid.hlsl`.
    #[default]
    Now,
}
impl Body {
    /// In the order of the settings.
    pub const ALL: [Body; 4] = [Body::Drop, Body::Slab, Body::Cast, Body::Now];
    /// How much of the usual blur it has. Round glass magnifies the letters behind it.
    pub(super) fn blur(self) -> f32 {
        if self == Body::Drop { 1.3 } else { 1.0 }
    }
    fn made(self, d: &ID3D11Device) -> Result<ID3D11PixelShader> {
        let entry = match self {
            Body::Drop => s!("ps_drop"),
            Body::Slab => s!("ps_slab"),
            Body::Cast => s!("ps_cast"),
            Body::Now => return Err(E_FAIL.into()),
        };
        let mut shader = None;
        unsafe { d.CreatePixelShader(&compile(&source(), entry, s!("ps_4_0"))?, None, Some(&mut shader))? };
        shader.ok_or(E_FAIL.into())
    }
}
fn source() -> String {
    // `GLASS_HLSL`: a file instead, to see a change of it in `--render glass` without building.
    let own = std::env::var("GLASS_HLSL").ok().and_then(|f| std::fs::read_to_string(f).ok());
    [include_str!("liquid.hlsl"), own.as_deref().unwrap_or(include_str!("body.hlsl"))].concat()
}

/// The shaders, each made when it is first needed.
#[derive(Default)]
pub(super) struct Bodies([OnceCell<Option<ID3D11PixelShader>>; 3]);
impl Bodies {
    pub(super) fn get(&self, d: &ID3D11Device, b: Body) -> Option<&ID3D11PixelShader> {
        self.0.get(b as usize)?.get_or_init(|| b.made(d).inspect_err(|e| eprintln!("liquid: {b:?}: {e}")).ok()).as_ref()
    }
}

/// A body and its colour, above and below. How much there is of that is the alpha of `top`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover {
    pub body: Body,
    pub top: Color,
    pub low: Color,
}
impl Default for Cover {
    fn default() -> Self {
        Cover { body: Body::Now, top: Color::BLACK.alpha(0.0), low: Color::BLACK }
    }
}
impl Cover {
    pub(super) fn top(&self) -> [f32; 4] {
        [self.top.r, self.top.g, self.top.b, self.top.a]
    }
    pub(super) fn more(&self, bend: f32) -> [f32; 4] {
        [bend, self.low.r, self.low.g, self.low.b]
    }
}

/// A piece of glass in pixels, its corner, and its colour. The body is that of the table.
pub type Piece = (Rect, f32, Cover);

/// The real glass over a picture in memory.
pub struct Table {
    device: ID3D11Device,
    lens: Lens,
    to: ID3D11Texture2D,
    body: Body,
    /// Where it is pressed, and how much.
    pub glow: (f32, f32, f32),
    pub name: String,
}
impl Table {
    pub fn on_processor(size: (u32, u32), scale: f32) -> Result<Table> {
        Table::new(crate::fan::any_device(D3D_DRIVER_TYPE_WARP)?, "processor".into(), size, scale)
    }
    pub fn on_cards(size: (u32, u32), scale: f32) -> Result<Vec<Table>> {
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
            let mut all = vec![];
            for a in (0..).map_while(|i| factory.EnumAdapters1(i).ok()) {
                let desc = a.GetDesc1()?;
                if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                    continue;
                }
                let mut dev = None;
                D3D11CreateDevice(&a, D3D_DRIVER_TYPE_UNKNOWN, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, None)?;
                all.push(Table::new(dev.ok_or(E_FAIL)?, String::from_utf16_lossy(&desc.Description).trim_end_matches('\0').into(), size, scale)?);
            }
            Ok(all)
        }
    }
    fn new(device: ID3D11Device, name: String, (w, h): (u32, u32), scale: f32) -> Result<Table> {
        Ok(Table { lens: Lens::new(&device, w, h, scale)?, to: texture(&device, w, h, D3D11_BIND_RENDER_TARGET)?, body: Body::Now, glow: (0.0, 0.0, 0.0), device, name })
    }
    pub fn wear(&mut self, body: Body) {
        self.body = body;
    }
    pub fn lay(&self, bgra: &[u8]) {
        unsafe { self.lens.ctx.UpdateSubresource(&self.lens.behind, 0, None, bgra.as_ptr() as _, self.lens.w * 4, 0) }
    }
    fn draw(&self, to: &ID3D11RenderTargetView, pieces: &[Piece], theme: Theme) {
        let places: Vec<_> = pieces.iter().map(|(r, q, c)| Place { bare: true, cover: Cover { body: self.body, ..*c }, glow: self.glow, ..Place::new(*r, *q, false) }).collect();
        self.lens.draw(to, &places, theme, 0.0);
    }
    /// What is drawn, BGRA. Between the pieces there is nothing.
    pub fn shot(&self, pieces: &[Piece], theme: Theme) -> Result<Vec<u8>> {
        let (w, h, c) = (self.lens.w, self.lens.h, &self.lens.ctx);
        unsafe {
            let to = target(&self.device, &self.to)?;
            c.ClearRenderTargetView(&to, &[0.0; 4]);
            self.draw(&to, pieces, theme);
            let desc = D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..Default::default() };
            let mut t = None;
            self.device.CreateTexture2D(&desc, None, Some(&mut t))?;
            let t = t.ok_or(E_FAIL)?;
            c.CopyResource(&t, &self.to);
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            c.Map(&t, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let out = (0..h as usize).flat_map(|y| std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w as usize * 4)).copied().collect();
            c.Unmap(&t, 0);
            Ok(out)
        }
    }
    /// Milliseconds the graphics card needs for one picture, by its own clock, out of `n`.
    pub fn cost(&self, pieces: &[Piece], theme: Theme, n: u32) -> Result<f64> {
        let c = &self.lens.ctx;
        unsafe {
            let query = |kind| -> Result<ID3D11Query> {
                let mut q = None;
                self.device.CreateQuery(&D3D11_QUERY_DESC { Query: kind, MiscFlags: 0 }, Some(&mut q))?;
                q.ok_or(E_FAIL.into())
            };
            let (whole, from, end) = (query(D3D11_QUERY_TIMESTAMP_DISJOINT)?, query(D3D11_QUERY_TIMESTAMP)?, query(D3D11_QUERY_TIMESTAMP)?);
            let to = target(&self.device, &self.to)?;
            c.Begin(&whole);
            c.End(&from);
            (0..n).for_each(|_| self.draw(&to, pieces, theme));
            c.End(&end);
            c.End(&whole);
            c.Flush();
            // Not ready yet is no error, only nothing written.
            let wait = |q: &ID3D11Query, to: *mut core::ffi::c_void, size: usize| -> Result<()> {
                let start = Instant::now();
                loop {
                    c.GetData(q, Some(to), size as u32, 0)?;
                    if *(to as *const u64) != 0 {
                        return Ok(());
                    }
                    if start.elapsed() > Duration::from_secs(10) {
                        return Err(E_FAIL.into());
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
            };
            let mut times = [0u64; 2];
            let mut clock = D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default();
            wait(&whole, &mut clock as *mut _ as _, size_of_val(&clock))?;
            wait(&from, &mut times[0] as *mut _ as _, 8)?;
            wait(&end, &mut times[1] as *mut _ as _, 8)?;
            if clock.Disjoint.as_bool() {
                return Ok(f64::NAN);
            }
            Ok((times[1] - times[0]) as f64 * 1000.0 / clock.Frequency as f64 / n as f64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Each is made, is another one than that on the screen, stays in its shape and lets letters be read over white.
    #[test]
    fn every_body_is_glass() {
        let (w, h) = (400u32, 300u32);
        let mut t = Table::on_processor((w, h), 1.0).unwrap();
        t.lay(&vec![255; (w * h * 4) as usize]);
        let navy = Color { r: 0.03, g: 0.1, b: 0.28, a: 0.4 };
        let piece = (rect(40.0, 40.0, 320.0, 220.0), 28.0, Cover { body: Body::Now, top: navy, low: navy });
        let mut seen = vec![];
        for b in Body::ALL {
            t.wear(b);
            let px = t.shot(&[piece], (crate::liquid::Shade::Dark, Color { r: 0.94, g: 0.64, b: 0.3, a: 1.0 }, false, 1.0)).unwrap();
            let at = |x: u32, y: u32| px[((y * w + x) * 4) as usize..][..4].to_vec();
            assert_eq!((at(10, 10)[3], at(200, 150)[3]), (0, 255));
            if b != Body::Now {
                assert!((80..320).all(|x| (80..220).all(|y| at(x, y)[1] < 150)), "{b:?}");
                // Its face is not one and the same everywhere.
                assert!(at(90, 80) != at(310, 220), "{b:?}");
            }
            assert!(!seen.contains(&px), "{b:?}");
            seen.push(px);
        }
    }
    /// While a panel grows its light moves along with it, without a jump.
    #[test]
    fn it_grows_without_a_jump() {
        let (w, h) = (400u32, 500u32);
        let mut t = Table::on_processor((w, h), 1.0).unwrap();
        t.lay(&(0..w * h).flat_map(|i| [60 + (i / w / 4) as u8, 90, 160, 255]).collect::<Vec<u8>>());
        let navy = Color { r: 0.03, g: 0.1, b: 0.28, a: 0.4 };
        for b in Body::ALL {
            t.wear(b);
            let mut last: Option<Vec<u8>> = None;
            for i in 0..80 {
                let tall = 36.0 + i as f32 * 5.0;
                let px = t.shot(&[(rect(40.0, 20.0, 300.0, tall), (tall / 2.0).min(28.0), Cover { body: Body::Now, top: navy, low: navy })], (crate::liquid::Shade::Dark, Color::WHITE, false, 1.0)).unwrap();
                // How bright it is as a whole.
                let light = |p: &[u8]| (40..340).map(|x| p[((38 * w + x) * 4 + 1) as usize] as f32).sum::<f32>() / 300.0;
                if let Some(l) = &last {
                    assert!((light(l) - light(&px)).abs() < 6.0, "{b:?} at {tall}: {} {}", light(l), light(&px));
                }
                last = Some(px);
            }
        }
    }
    /// Chosen in the settings, it is drawn again although nothing moves.
    #[test]
    fn another_body_is_another_pane() {
        let of = |body| Pane { values: [vitral_motion::Animated::new(9.0); 5], anchor: (0.0, 0.0), rainbow: false, turns: false, glow: vitral_motion::Animated::new(0.0), lit: (0.0, 0.0), bare: true, under: 0, cover: Cover { body, ..Default::default() } };
        assert!(of(Body::Drop).same(&of(Body::Drop)) && !of(Body::Drop).same(&of(Body::Slab)));
    }
}
