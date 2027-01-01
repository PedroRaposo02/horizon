//! Draws Alt+Tab as a scene of the look: `carousel.hlsl` does what is in space, `Painter` what is written over it.
use crate::fan::any_device;
use crate::gfx::Gfx;
use crate::kept::Kept;
use crate::liquid;
use crate::painter::Painter;
use crate::scenes::Parts;
use crate::stained::{chain, read, Live};
use vitral_shapes::color::Color;
use vitral_shapes::Rect;
use std::cell::Cell;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::UI::Composition::SpriteVisual;
use windows_numerics::Matrix3x2;

/// How many windows the shader has room for.
const ROOM: usize = 14;

/// One window. `at`, `right`, `down`: its middle and the way to its edges, as the camera sees them.
#[derive(Clone, Copy, Default)]
pub struct Card {
    pub at: [f32; 3],
    pub right: [f32; 3],
    pub down: [f32; 3],
    /// Where in the picture of all windows it is, and how much of that has arrived; also of the large one.
    pub slot: Rect,
    pub seen: f32,
    pub sharp: f32,
    pub there: f32,
    pub light: f32,
    pub lit: f32,
    pub near: f32,
}
pub struct Scene {
    /// See `Parts::of`.
    pub kind: usize,
    pub cards: Vec<Card>,
    pub open: f32,
    /// How much of the scene there still is while the chosen one takes the screen.
    pub left: f32,
    pub flow: f32,
    pub at: f32,
    pub speed: f32,
    pub focus: f32,
    pub lamp: Color,
    pub hole: [f32; 3],
    pub world: [f32; 4],
    pub large: Rect,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Params {
    size: [f32; 2],
    wide: f32,
    open: f32,
    flow: f32,
    at: f32,
    speed: f32,
    focus: f32,
    lamp: [f32; 4],
    hole: [f32; 4],
    world: [f32; 4],
    big: [f32; 4],
    mid: [[f32; 4]; ROOM],
    right: [[f32; 4]; ROOM],
    down: [[f32; 4]; ROOM],
    slot: [[f32; 4]; ROOM],
    more: [[f32; 4]; ROOM],
}

struct Brush {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    kind: usize,
    all: ID3D11VertexShader,
    card: ID3D11VertexShader,
    ground: ID3D11PixelShader,
    face: ID3D11PixelShader,
    /// What the windows of Eclipse throw into the depth. See `Parts::light`.
    light: Option<(ID3D11VertexShader, ID3D11PixelShader, u32, u32)>,
    more: u32,
    /// A slow card draws what is behind the windows at half the size, and this enlarges it.
    half: Option<(ID3D11Texture2D, ID3D11ShaderResourceView, ID3D11PixelShader)>,
    drawn: Cell<Option<Instant>>,
    params: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    blend: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    dc: ID2D1DeviceContext,
    kept: Kept,
    gfx: Rc<Gfx>,
    w: u32,
    h: u32,
    scale: f32,
}

/// Compiling takes a third of a second, and what comes out is always the same: it is kept in this folder.
fn code(kept: Option<&Path>, source: &str, entry: PCSTR, target: PCSTR) -> Result<Vec<u8>> {
    let file = kept.map(|d| {
        let mut h = std::hash::DefaultHasher::new();
        unsafe { (source, entry.as_bytes(), target.as_bytes()).hash(&mut h) };
        d.join(format!("{:016x}.cso", h.finish()))
    });
    if let Some(b) = file.as_ref().and_then(|f| std::fs::read(f).ok()).filter(|b| b.starts_with(b"DXBC")) {
        return Ok(b);
    }
    let b = liquid::compile(source, entry, target)?;
    if let Some(f) = file {
        let _ = std::fs::create_dir_all(f.parent().unwrap_or(Path::new(".")));
        // Never half a file under that name.
        let part = f.with_extension(format!("{}.part", std::process::id()));
        let _ = std::fs::write(&part, &b).and_then(|_| std::fs::rename(&part, &f));
    }
    Ok(b)
}

impl Brush {
    fn new(gfx: &Rc<Gfx>, d: &ID3D11Device, kind: usize, (w, h): (u32, u32), scale: f32, kept: Option<&Path>, slow: bool) -> Result<Brush> {
        let parts = Parts::of(kind);
        let vs = |entry| -> Result<ID3D11VertexShader> {
            let mut s = None;
            unsafe { d.CreateVertexShader(&code(kept, parts.source, entry, s!("vs_4_0"))?, None, Some(&mut s))? };
            s.ok_or(E_FAIL.into())
        };
        let ps = |entry| -> Result<ID3D11PixelShader> {
            let mut s = None;
            unsafe { d.CreatePixelShader(&code(kept, parts.source, entry, s!("ps_4_0"))?, None, Some(&mut s))? };
            s.ok_or(E_FAIL.into())
        };
        unsafe {
            let (mut params, mut sampler, mut blend, mut raster) = (None, None, None, None);
            d.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: size_of::<Params>() as u32, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, None, Some(&mut params))?;
            let clamp = D3D11_TEXTURE_ADDRESS_CLAMP;
            d.CreateSamplerState(
                &D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: clamp, AddressV: clamp, AddressW: clamp, ComparisonFunc: D3D11_COMPARISON_NEVER, MaxLOD: f32::MAX, ..Default::default() },
                Some(&mut sampler),
            )?;
            let mut all = D3D11_BLEND_DESC::default();
            all.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            d.CreateBlendState(&all, Some(&mut blend))?;
            d.CreateRasterizerState(&D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, ..Default::default() }, Some(&mut raster))?;
            Ok(Brush {
                ctx: d.GetImmediateContext()?,
                kind,
                all: vs(parts.all)?,
                card: vs(parts.card)?,
                ground: ps(parts.ground)?,
                face: ps(parts.face)?,
                light: parts.light.map(|(v, p, each, once)| Ok::<_, Error>((vs(v)?, ps(p)?, each, once))).transpose()?,
                more: parts.more,
                half: if parts.halves && slow {
                    let t = liquid::texture(d, w.div_ceil(2), h.div_ceil(2), D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE)?;
                    Some((t.clone(), liquid::view(d, &t)?, ps(s!("ps_copy"))?))
                } else {
                    None
                },
                drawn: Cell::new(None),
                params: params.ok_or(E_FAIL)?,
                sampler: sampler.ok_or(E_FAIL)?,
                blend: blend.ok_or(E_FAIL)?,
                raster: raster.ok_or(E_FAIL)?,
                dc: gfx.factory.CreateDevice(&d.cast::<IDXGIDevice>()?)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?,
                kept: Kept::default(),
                device: d.clone(),
                gfx: gfx.clone(),
                w,
                h,
                scale,
            })
        }
    }
    /// A picture on the card, BGRA, and all the smaller ones of it if it is to be seen out of focus.
    fn picture(&self, w: u32, h: u32, bgra: &[u8], soft: bool) -> Result<ID3D11ShaderResourceView> {
        if w == 0 || h == 0 || bgra.len() < w as usize * h as usize * 4 {
            return Err(E_INVALIDARG.into());
        }
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: if soft { 0 } else { 1 },
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_SHADER_RESOURCE | if soft { D3D11_BIND_RENDER_TARGET } else { D3D11_BIND_FLAG(0) }).0 as u32,
            MiscFlags: if soft { D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32 } else { 0 },
            ..Default::default()
        };
        unsafe {
            let mut t = None;
            self.device.CreateTexture2D(&desc, None, Some(&mut t))?;
            let t = t.ok_or(E_FAIL)?;
            self.ctx.UpdateSubresource(&t, 0, None, bgra.as_ptr() as _, w * 4, 0);
            let v = liquid::view(&self.device, &t)?;
            if soft {
                self.ctx.GenerateMips(&v);
            }
            Ok(v)
        }
    }
    fn draw<R>(&self, to: &ID3D11Texture2D, screen: &ID3D11ShaderResourceView, live: Option<&ID3D11ShaderResourceView>, s: &Scene, over: impl FnOnce(&mut Painter) -> R) -> Result<R> {
        let four = |a: [f32; 3], b: f32| [a[0], a[1], a[2], b];
        let place = |r: Rect| [r.x, r.y, r.w, r.h];
        let count = s.cards.len().min(ROOM);
        let mut p = Params {
            size: [self.w as f32, self.h as f32],
            wide: self.w as f32 / self.h as f32,
            open: s.open,
            flow: s.flow,
            at: s.at,
            speed: s.speed,
            focus: s.focus,
            lamp: [s.lamp.r, s.lamp.g, s.lamp.b, count as f32],
            hole: four(s.hole, s.left),
            world: s.world,
            big: place(s.large),
            ..Default::default()
        };
        for (i, c) in s.cards.iter().take(ROOM).enumerate() {
            p.mid[i] = four(c.at, 0.0);
            p.right[i] = four(c.right, c.near);
            p.down[i] = four(c.down, if live.is_some() { c.sharp } else { 0.0 });
            p.slot[i] = place(c.slot);
            p.more[i] = [c.there, c.light, c.lit, if live.is_some() { c.seen } else { 0.0 }];
        }
        unsafe {
            let c = &self.ctx;
            let onto = |t: &ID3D11Texture2D, p: &mut Params, w: u32, h: u32| -> Result<()> {
                p.size = [w as f32, h as f32];
                c.UpdateSubresource(&self.params, 0, None, p as *const _ as _, 0, 0);
                c.OMSetRenderTargets(Some(&[Some(liquid::target(&self.device, t)?)]), None);
                c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: w as f32, Height: h as f32, MaxDepth: 1.0, ..Default::default() }]));
                Ok(())
            };
            let full = |ps: &ID3D11PixelShader| {
                c.OMSetBlendState(None, None, u32::MAX);
                c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                c.VSSetShader(&self.all, None);
                c.PSSetShader(ps, None);
                c.Draw(3, 0);
                c.OMSetBlendState(&self.blend, None, u32::MAX);
                c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            };
            c.RSSetState(&self.raster);
            c.VSSetConstantBuffers(0, Some(&[Some(self.params.clone())]));
            c.PSSetConstantBuffers(0, Some(&[Some(self.params.clone())]));
            c.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            c.PSSetShaderResources(0, Some(&[Some(screen.clone()), live.cloned()]));
            // Some take the colour of a window before they draw it.
            c.VSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            c.VSSetShaderResources(1, Some(&[live.cloned()]));
            // Thirty times a second is enough for it on a slow card; the windows move as often as the screen can show.
            let fresh = self.half.is_none() || self.drawn.get().is_none_or(|t| t.elapsed() > Duration::from_millis(24));
            if fresh {
                match &self.half {
                    Some((t, ..)) => onto(t, &mut p, self.w.div_ceil(2), self.h.div_ceil(2))?,
                    None => onto(to, &mut p, self.w, self.h)?,
                }
                full(&self.ground);
                if let Some((vs, ps, each, once)) = &self.light {
                    c.VSSetShader(vs, None);
                    c.PSSetShader(ps, None);
                    c.DrawInstanced(4, each * count as u32 + once, 0, 0);
                }
                self.drawn.set(Some(Instant::now()));
            }
            if let Some((_, v, copy)) = &self.half {
                onto(to, &mut p, self.w, self.h)?;
                c.PSSetShaderResources(0, Some(&[Some(v.clone())]));
                full(copy);
            }
            c.VSSetShader(&self.card, None);
            c.PSSetShader(&self.face, None);
            c.DrawInstanced(4, count as u32 + self.more, 0, 0);
            c.PSSetShaderResources(0, Some(&[None, None]));
            c.VSSetShaderResources(1, Some(&[None]));
            c.OMSetBlendState(None, None, u32::MAX);
            c.OMSetRenderTargets(None, None);
            let out = self.write(to, over);
            c.Flush();
            out
        }
    }
    unsafe fn write<R>(&self, to: &ID3D11Texture2D, over: impl FnOnce(&mut Painter) -> R) -> Result<R> {
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };
        let sheet = self.dc.CreateBitmapFromDxgiSurface(&to.cast::<IDXGISurface>()?, Some(&props))?;
        self.dc.SetTarget(&sheet);
        self.dc.BeginDraw();
        let k = self.scale;
        let mut p = Painter::new(&self.dc, &self.gfx, Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: 0.0, M32: 0.0 }, k, (self.w as f32 / k, self.h as f32 / k));
        p.kept = Some(&self.kept);
        let out = over(&mut p);
        let r = self.dc.EndDraw(None, None);
        self.dc.SetTarget(None);
        r.map(|_| out)
    }
}

/// Graphics that share the memory of the processor.
fn slow(d: &ID3D11Device) -> bool {
    let own = || -> Result<usize> { unsafe { Ok(d.cast::<IDXGIDevice>()?.GetAdapter()?.GetDesc()?.DedicatedVideoMemory) } };
    own().is_ok_and(|m| m < 1 << 30)
}

/// The screen it is drawn on.
pub struct Stage {
    brush: Brush,
    swap: IDXGISwapChain1,
    visual: SpriteVisual,
    screen: Option<ID3D11ShaderResourceView>,
    kept: PathBuf,
    pub live: Option<Live>,
}
impl Stage {
    /// The size is in pixels. `kept`: a folder for what need not be made twice.
    pub fn new(gfx: &Rc<Gfx>, monitor: isize, kind: usize, (w, h): (u32, u32), scale: f32, kept: &Path) -> Result<Stage> {
        let device = liquid::device_for(monitor).map(|d| d.0).or_else(|_| any_device(D3D_DRIVER_TYPE_HARDWARE))?;
        unsafe {
            // The pictures of the windows arrive on a thread of the system.
            let _ = device.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
            let (swap, visual) = chain(gfx, &device, (w, h))?;
            Ok(Stage { brush: Brush::new(gfx, &device, kind, (w, h), scale, Some(kept), slow(&device))?, swap, visual, screen: None, kept: kept.into(), live: None })
        }
    }
    pub fn slow(&self) -> bool {
        slow(&self.brush.device)
    }
    pub fn kind(&self) -> usize {
        self.brush.kind
    }
    /// The scene of another look.
    pub fn dress(&mut self, kind: usize) -> Result<()> {
        let b = &self.brush;
        if b.kind != kind {
            self.brush = Brush::new(&b.gfx, &b.device, kind, (b.w, b.h), b.scale, Some(&self.kept), slow(&b.device))?;
        }
        Ok(())
    }
    pub fn visual(&self) -> &SpriteVisual {
        &self.visual
    }
    /// Begins with the screen as it is: BGRA.
    pub fn open(&mut self, (w, h): (u32, u32), bgra: &[u8]) -> Result<()> {
        self.screen = Some(self.brush.picture(w, h, bgra, true)?);
        Ok(())
    }
    /// From here on the windows are seen. `win`: see `Live::new`.
    pub fn watch(&mut self, win: isize) -> Result<()> {
        if self.live.is_none() {
            self.live = Some(Live::new(&self.brush.device, win, (self.brush.w, self.brush.h))?);
        }
        Ok(())
    }
    /// Everything that is only needed while it is seen.
    pub fn close(&mut self) {
        (self.live, self.screen) = (None, None);
        unsafe {
            self.brush.ctx.ClearState();
            self.brush.ctx.Flush();
            if let Ok(d) = self.brush.device.cast::<IDXGIDevice3>() {
                d.Trim();
            }
        }
    }
    pub fn catch(&mut self) -> bool {
        self.live.as_mut().is_some_and(|l| l.catch())
    }
    /// Draws, and waits until the screen can show it.
    pub fn draw<R>(&self, s: &Scene, over: impl FnOnce(&mut Painter) -> R) -> Result<R> {
        let live = self.live.as_ref().and_then(|l| l.seen());
        unsafe {
            let out = self.brush.draw(&self.swap.GetBuffer(0)?, self.screen.as_ref().ok_or(E_FAIL)?, live, s, over)?;
            self.swap.Present(1, DXGI_PRESENT(0)).ok()?;
            Ok(out)
        }
    }
}

/// Pictures of it in memory: BGRA. `live` is a picture of all windows side by side.
pub struct Paper {
    brush: Brush,
    to: ID3D11Texture2D,
    screen: ID3D11ShaderResourceView,
    live: ID3D11ShaderResourceView,
}
impl Paper {
    /// `card`: on the graphics card of this screen instead of the processor, to see how long that takes.
    pub fn new(gfx: &Rc<Gfx>, kind: usize, (w, h): (u32, u32), scale: f32, screen: (u32, u32, &[u8]), live: (u32, u32, &[u8]), card: Option<isize>, half: bool) -> Result<Paper> {
        let d = card.map_or_else(|| any_device(D3D_DRIVER_TYPE_WARP), |m| liquid::device_for(m).map(|d| d.0))?;
        let brush = Brush::new(gfx, &d, kind, (w, h), scale, None, half || card.is_some() && slow(&d))?;
        let to = liquid::texture(&d, w, h, D3D11_BIND_RENDER_TARGET)?;
        Ok(Paper { screen: brush.picture(screen.0, screen.1, screen.2, true)?, live: brush.picture(live.0, live.1, live.2, false)?, to, brush })
    }
    pub fn draw(&self, s: &Scene, over: impl FnOnce(&mut Painter)) -> Result<()> {
        self.brush.draw(&self.to, &self.screen, Some(&self.live), s, over)
    }
    pub fn read(&self) -> Result<Vec<u8>> {
        read(&self.brush.device, &self.brush.ctx, &self.to, (self.brush.w, self.brush.h))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Bitmap;
    /// An icon stays in memory when another look, or another screen, takes over with a device of its own.
    #[test]
    fn an_icon_goes_from_one_look_to_the_next() {
        let _ = unsafe { windows::Win32::System::WinRT::RoInitialize(windows::Win32::System::WinRT::RO_INIT_SINGLETHREADED) };
        let q = unsafe { windows::Win32::System::WinRT::CreateDispatcherQueueController(windows::Win32::System::WinRT::DispatcherQueueOptions { dwSize: size_of::<windows::Win32::System::WinRT::DispatcherQueueOptions>() as u32, threadType: windows::Win32::System::WinRT::DQTYPE_THREAD_CURRENT, apartmentType: windows::Win32::System::WinRT::DQTAT_COM_STA }) };
        let gfx = Gfx::new().unwrap();
        let grey = [90u8; 8 * 8 * 4];
        let icon = Bitmap::new(4, 4, [0, 0, 255, 255].repeat(16));
        for kind in [0, 1, 2, 0] {
            let p = Paper::new(&gfx, kind, (64, 48), 1.0, (8, 8, &grey), (8, 8, &grey), None, false).unwrap();
            p.draw(&Scene { kind, cards: vec![], open: 1.0, left: 1.0, flow: 0.0, at: 0.0, speed: 0.0, focus: 1.0, lamp: Color::WHITE, hole: [0.0, 0.0, 0.2], world: [1.0; 4], large: Rect::default() }, |p| p.image(&icon, vitral_shapes::rect(16.0, 16.0, 16.0, 16.0), 0.0, 1.0)).unwrap();
            let px = p.read().unwrap();
            let at = (24 * 64 + 24) * 4;
            assert!(px[at + 2] > 240 && px[at] < 15, "look {kind}: {:?}", &px[at..at + 4]);
        }
        drop(q);
    }
}
