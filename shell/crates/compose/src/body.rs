//! Glass with a body: directions to choose from. Nothing on the screen uses them yet; `--render glass` does.
use super::*;
pub use smooth_shapes::skin;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    /// As it is on the screen.
    Now,
    Slab,
    Drop,
    Cast,
}
impl Body {
    pub const ALL: [Body; 4] = [Body::Now, Body::Slab, Body::Drop, Body::Cast];
    /// Its shader, and how much of the usual blur it has.
    fn made(self, d: &ID3D11Device) -> Result<Option<(ID3D11PixelShader, f32)>> {
        let (entry, blur) = match self {
            Body::Now => return Ok(None),
            Body::Slab => (s!("ps_slab"), 1.0),
            Body::Drop => (s!("ps_drop"), 1.3),
            Body::Cast => (s!("ps_cast"), 1.0),
        };
        // `GLASS_HLSL`: a file instead, to see a change of it without building.
        let own = std::env::var("GLASS_HLSL").ok().and_then(|f| std::fs::read_to_string(f).ok());
        let code = compile(&[include_str!("liquid.hlsl"), own.as_deref().unwrap_or(include_str!("body.hlsl"))].concat(), entry, s!("ps_4_0"))?;
        let mut shader = None;
        unsafe { d.CreatePixelShader(&code, None, Some(&mut shader))? };
        Ok(Some((shader.ok_or(E_FAIL)?, blur)))
    }
}

/// A piece of glass in pixels, its corner, and what covers it for the sake of the letters.
pub type Piece = (Rect, f32, Color);

/// The real glass over a picture in memory.
pub struct Table {
    device: ID3D11Device,
    lens: Lens,
    to: ID3D11Texture2D,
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
        Ok(Table { lens: Lens::new(&device, w, h, scale)?, to: texture(&device, w, h, D3D11_BIND_RENDER_TARGET)?, device, name })
    }
    pub fn wear(&mut self, body: Body) -> Result<()> {
        self.lens.own = body.made(&self.device)?;
        Ok(())
    }
    pub fn lay(&self, bgra: &[u8]) {
        unsafe { self.lens.ctx.UpdateSubresource(&self.lens.behind, 0, None, bgra.as_ptr() as _, self.lens.w * 4, 0) }
    }
    fn draw(&self, to: &ID3D11RenderTargetView, pieces: &[Piece], theme: Theme) {
        let own = self.lens.own.is_some();
        let places: Vec<_> = pieces.iter().map(|(r, q, c)| Place { bare: true, cover: if own { [c.r, c.g, c.b, c.a] } else { [0.0; 4] }, ..Place::new(*r, *q, false) }).collect();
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
        let piece = (rect(40.0, 40.0, 320.0, 220.0), 28.0, Color { r: 0.03, g: 0.1, b: 0.28, a: 0.4 });
        let mut seen = vec![];
        for b in Body::ALL {
            t.wear(b).unwrap();
            let px = t.shot(&[piece], (true, Color { r: 0.94, g: 0.64, b: 0.3, a: 1.0 }, false, 1.0)).unwrap();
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
}
