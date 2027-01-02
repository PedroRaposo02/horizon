//! Liquid glass: what is behind the window, bent at the edges of every piece of glass.
//!
//! The shader and the way to keep our own window out of the picture are adapted from puw_notch
//! (https://github.com/erikpuw/puw_notch), MIT, (c) 2026 erikpuw.
//!
//! Each screen has a thread that sleeps until something on that screen changes, takes over just the parts
//! that did, and draws again only if one of them is near glass. Without glass on show it lets go of the
//! screen altogether, so a game or a video has it to itself.
use crate::{front, gfx::Gfx};
use vitral_motion::Animated;
use vitral_shapes::color::Color;
use vitral_shapes::{rect, Rect};
use std::cell::OnceCell;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::WinRT::Composition::ICompositorInterop;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::UI::Composition::*;

#[path = "body.rs"]
pub mod body;
use body::Cover;

/// One piece of glass: its five springs, as the compositor runs them, and the point that stays put.
#[derive(Clone, Copy, Debug)]
pub struct Pane {
    pub values: [Animated; 5],
    pub anchor: (f32, f32),
    /// Its edge has all the colours, going round.
    pub rainbow: bool,
    /// The colours are on the move. Every step is a new picture for Windows, so only while somebody looks.
    pub turns: bool,
    /// How brightly it is lit where it is pressed, 0–1, and that point of the window.
    pub glow: Animated,
    pub lit: (f32, f32),
    /// Without the light around its edge; only clear glass can do that.
    pub bare: bool,
    /// Its window, if others can lie over it; 0 if it is always in front.
    pub under: isize,
    pub cover: Cover,
}
/// A piece of glass right now.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    r: Rect,
    radius: f32,
    rainbow: bool,
    /// Where it is lit, and how brightly.
    glow: (f32, f32, f32),
    bare: bool,
    under: isize,
    cover: Cover,
}
impl Place {
    pub(crate) fn new(r: Rect, radius: f32, rainbow: bool) -> Place {
        Place { r, radius, rainbow, glow: (0.0, 0.0, 0.0), bare: false, under: 0, cover: Cover::default() }
    }
}
impl Pane {
    fn at(&self, now: Instant) -> Place {
        let [px, py, w, h, r] = self.values.map(|v| v.value(now));
        Place {
            glow: (self.lit.0, self.lit.1, self.glow.value(now)),
            bare: self.bare,
            under: self.under,
            cover: self.cover,
            ..Place::new(rect(px - w * self.anchor.0, py - h * self.anchor.1, w, h), r, self.rainbow)
        }
    }
    fn settled(&self, now: Instant) -> bool {
        self.values.iter().chain([&self.glow]).all(|v| v.settled(now))
    }
    fn same(&self, o: &Pane) -> bool {
        self.anchor == o.anchor
            && self.rainbow == o.rainbow
            && self.turns == o.turns
            && self.lit == o.lit
            && self.bare == o.bare
            && self.under == o.under
            && self.cover == o.cover
            && self.glow.target() == o.glow.target()
            && self.values.iter().zip(&o.values).all(|(a, b)| a.target() == b.target())
    }
}

/// How far from a piece of glass something can still be seen in it: the bend and the blur.
const REACH: f32 = 72.0;
/// 60 pictures a second while the glass itself moves, 30 for what moves behind it.
const PACE: Duration = Duration::from_millis(16);
const CALM: Duration = Duration::from_millis(33);
/// Our own redraw comes back as a change of the screen within this time, although we are not in the picture.
const ECHO: Duration = Duration::from_millis(80);
/// The rainbow goes round in this time, in so many steps a second.
const ROUND: f32 = 12.0;
const STEP: Duration = Duration::from_millis(66);
const SETTLE: Duration = Duration::from_millis(150);
const AGAIN: Duration = Duration::from_millis(1200);

/// How the glass is coloured. `White`: light, with hardly any colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shade {
    Dark,
    White,
    Soft,
    Strong,
}
/// Its shade, the colour it takes, whether it is the early one, which takes none, and how strongly it bends.
pub type Theme = (Shade, Color, bool, f32);
type Tx = (Vec<Pane>, Theme);

pub struct Liquid {
    tx: Sender<Tx>,
    pub brush: CompositionSurfaceBrush,
    sent: std::cell::RefCell<Option<Tx>>,
}

impl Liquid {
    /// For the window `show`, which covers `w`×`h` pixels from `x`,`y` of the desktop, on that monitor.
    pub fn new(gfx: &Gfx, show: isize, monitor: isize, (x, y, w, h): (i32, i32, i32, i32), scale: f32) -> Result<Liquid> {
        let (device, output, corner) = device_for(monitor)?;
        let lens = Lens::new(&device, w as u32, h as u32, scale)?;
        unsafe {
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: w as u32,
                Height: h as u32,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                ..Default::default()
            };
            let factory: IDXGIFactory2 = device.cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
            let swap = factory.CreateSwapChainForComposition(&device, &desc, None)?;
            let surface = gfx.compositor.cast::<ICompositorInterop>()?.CreateCompositionSurfaceForSwapChain(&swap)?;
            let brush = gfx.compositor.CreateSurfaceBrushWithSurface(&surface)?;
            brush.SetStretch(CompositionStretch::None)?;
            brush.SetHorizontalAlignmentRatio(0.0)?;
            brush.SetVerticalAlignmentRatio(0.0)?;
            leave_out(show);
            let (tx, rx) = channel();
            let worker = Worker { lens, swap, output, dup: None, offset: (x - corner.0, y - corner.1), corner, rects: vec![], moves: vec![], holes: vec![], known: vec![], stirred: false, drawn: vec![], fresh: true };
            std::thread::Builder::new().name("liquid".into()).spawn(move || worker.run(rx)).map_err(|_| Error::from(E_FAIL))?;
            Ok(Liquid { tx, brush, sent: Default::default() })
        }
    }
    /// The glass on show. Cheap when nothing is different.
    pub fn panes(&self, panes: Vec<Pane>, theme: Theme) {
        let mut sent = self.sent.borrow_mut();
        if sent.as_ref().is_some_and(|(p, t)| *t == theme && p.len() == panes.len() && p.iter().zip(&panes).all(|(a, b)| a.same(b))) {
            return;
        }
        let _ = self.tx.send((panes.clone(), theme));
        *sent = Some((panes, theme));
    }
}

/// Keep a window out of desktop duplication, and out of nothing else, so that screenshots and shared
/// screens still show it. Windows does not document this; where it refuses, the window has to stay out
/// of every picture, or the glass would see itself.
pub fn leave_out(h: isize) {
    let ok = leave_out_if(h, true);
    eprintln!("liquid: {}", if ok { "left out of duplication only" } else { "left out of every capture" });
}
fn leave_out_if(h: isize, out: bool) -> bool {
    let h = HWND(h as _);
    const EXCLUDED_FROM_DDA: u32 = 24;
    #[repr(C)]
    struct Data {
        attr: u32,
        data: *mut core::ffi::c_void,
        size: usize,
    }
    type Set = unsafe extern "system" fn(HWND, *mut Data) -> i32;
    unsafe {
        let set = GetModuleHandleW(w!("user32.dll")).ok().and_then(|l| GetProcAddress(l, s!("SetWindowCompositionAttribute")));
        let mut on = out as i32;
        let ok = set.is_some_and(|f| std::mem::transmute::<_, Set>(f)(h, &mut Data { attr: EXCLUDED_FROM_DDA, data: &mut on as *mut i32 as _, size: 4 }) != 0);
        if !ok {
            let _ = SetWindowDisplayAffinity(h, if out { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE });
        }
        ok
    }
}

/// A device on the graphics card that drives this monitor; only that one may duplicate it.
pub(crate) fn device_for(monitor: isize) -> Result<(ID3D11Device, IDXGIOutput1, (i32, i32))> {
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        for a in (0..).map_while(|i| factory.EnumAdapters1(i).ok()) {
            for o in (0..).map_while(|i| a.EnumOutputs(i).ok()) {
                let d = o.GetDesc()?;
                if d.Monitor.0 as isize != monitor {
                    continue;
                }
                let mut dev = None;
                // A few small triangles: the threads and the memory a driver keeps for games would be wasted.
                let quiet = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS;
                D3D11CreateDevice(&a, D3D_DRIVER_TYPE_UNKNOWN, HMODULE::default(), quiet, None, D3D11_SDK_VERSION, Some(&mut dev), None, None)?;
                let name = a.GetDesc1()?.Description;
                eprintln!("liquid: {}", String::from_utf16_lossy(&name).trim_end_matches('\0'));
                return Ok((dev.ok_or(E_FAIL)?, o.cast()?, (d.DesktopCoordinates.left, d.DesktopCoordinates.top)));
            }
        }
        Err(E_FAIL.into())
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Params {
    canvas: [f32; 2],
    origin: [f32; 2],
    size: [f32; 2],
    radius: f32,
    scale: f32,
    blur_dir: [f32; 2],
    dark: f32,
    turn: f32,
    tint: [f32; 4],
    glow: [f32; 4],
    more: [f32; 4],
    cover: [f32; 4],
}

type Target = (ID3D11RenderTargetView, ID3D11ShaderResourceView);

/// The drawing, apart from where the picture comes from and goes to.
pub(crate) struct Lens {
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    vs: ID3D11VertexShader,
    blur: ID3D11PixelShader,
    glass: ID3D11PixelShader,
    early: OnceCell<ID3D11PixelShader>,
    bodies: body::Bodies,
    params: ID3D11Buffer,
    sampler: ID3D11SamplerState,
    raster: ID3D11RasterizerState,
    /// The desktop under the window, always up to date.
    behind: ID3D11Texture2D,
    behind_view: ID3D11ShaderResourceView,
    /// The same for glass that other windows can lie over: while they do, it stays as it was there.
    clean: Option<(ID3D11Texture2D, ID3D11ShaderResourceView)>,
    /// Our windows that are left out of the picture now.
    out: Vec<isize>,
    /// Half as wide and high.
    soft: [Target; 2],
    w: u32,
    h: u32,
    scale: f32,
}

fn shader(entry: PCSTR, target: PCSTR) -> Result<Vec<u8>> {
    compile(include_str!("liquid.hlsl"), entry, target)
}
pub(crate) fn compile(src: &str, entry: PCSTR, target: PCSTR) -> Result<Vec<u8>> {
    unsafe {
        let (mut code, mut errs) = (None, None);
        let r = D3DCompile(src.as_ptr() as _, src.len(), None, None, None, entry, target, 0, 0, &mut code, Some(&mut errs));
        let bytes = |b: &ID3DBlob| std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec();
        if let (Err(_), Some(e)) = (&r, &errs) {
            eprintln!("liquid: {}", String::from_utf8_lossy(&bytes(e)));
        }
        r?;
        Ok(bytes(&code.ok_or(E_FAIL)?))
    }
}

pub(crate) fn texture(d: &ID3D11Device, w: u32, h: u32, bind: D3D11_BIND_FLAG) -> Result<ID3D11Texture2D> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: w.max(1),
        Height: h.max(1),
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: bind.0 as u32,
        ..Default::default()
    };
    let mut t = None;
    unsafe { d.CreateTexture2D(&desc, None, Some(&mut t))? };
    t.ok_or(E_FAIL.into())
}
pub(crate) fn view(d: &ID3D11Device, t: &ID3D11Texture2D) -> Result<ID3D11ShaderResourceView> {
    let mut v = None;
    unsafe { d.CreateShaderResourceView(t, None, Some(&mut v))? };
    v.ok_or(E_FAIL.into())
}
pub(crate) fn target(d: &ID3D11Device, t: &ID3D11Texture2D) -> Result<ID3D11RenderTargetView> {
    let mut v = None;
    unsafe { d.CreateRenderTargetView(t, None, Some(&mut v))? };
    v.ok_or(E_FAIL.into())
}

/// `r` with `by` more on every side, in whole pixels of a `w`×`h` picture, divided by `div`.
pub(crate) fn cut(r: Rect, by: f32, w: u32, h: u32, div: f32) -> RECT {
    let q = |v: f32, max: u32| (v / div).clamp(0.0, max as f32 / div);
    RECT { left: q(r.x - by, w).floor() as i32, top: q(r.y - by, h).floor() as i32, right: q(r.right() + by, w).ceil() as i32, bottom: q(r.bottom() + by, h).ceil() as i32 }
}
fn empty(r: &RECT) -> bool {
    r.right <= r.left || r.bottom <= r.top
}
fn meet(a: &RECT, b: &RECT) -> bool {
    a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top
}
fn within(a: &RECT, b: &RECT) -> bool {
    a.left >= b.left && a.top >= b.top && a.right <= b.right && a.bottom <= b.bottom
}

impl Lens {
    pub(crate) fn new(d: &ID3D11Device, w: u32, h: u32, scale: f32) -> Result<Lens> {
        unsafe {
            let (mut vs, mut blur, mut glass, mut params, mut sampler, mut raster) = (None, None, None, None, None, None);
            d.CreateVertexShader(&shader(s!("vs_main"), s!("vs_4_0"))?, None, Some(&mut vs))?;
            d.CreatePixelShader(&shader(s!("ps_blur"), s!("ps_4_0"))?, None, Some(&mut blur))?;
            d.CreatePixelShader(&shader(s!("ps_glass"), s!("ps_4_0"))?, None, Some(&mut glass))?;
            d.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: size_of::<Params>() as u32, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, None, Some(&mut params))?;
            let clamp = D3D11_TEXTURE_ADDRESS_CLAMP;
            d.CreateSamplerState(
                &D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: clamp, AddressV: clamp, AddressW: clamp, ComparisonFunc: D3D11_COMPARISON_NEVER, MaxLOD: f32::MAX, ..Default::default() },
                Some(&mut sampler),
            )?;
            d.CreateRasterizerState(&D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, ScissorEnable: true.into(), ..Default::default() }, Some(&mut raster))?;
            let behind = texture(d, w, h, D3D11_BIND_SHADER_RESOURCE)?;
            let soft = || -> Result<Target> {
                let t = texture(d, w / 2, h / 2, D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE)?;
                Ok((target(d, &t)?, view(d, &t)?))
            };
            Ok(Lens {
                ctx: d.GetImmediateContext()?,
                vs: vs.ok_or(E_FAIL)?,
                blur: blur.ok_or(E_FAIL)?,
                glass: glass.ok_or(E_FAIL)?,
                early: OnceCell::new(),
                bodies: Default::default(),
                params: params.ok_or(E_FAIL)?,
                sampler: sampler.ok_or(E_FAIL)?,
                raster: raster.ok_or(E_FAIL)?,
                behind_view: view(d, &behind)?,
                behind,
                clean: None,
                out: vec![],
                soft: [soft()?, soft()?],
                w,
                h,
                scale,
                device: d.clone(),
            })
        }
    }

    unsafe fn pass(&self, to: &ID3D11RenderTargetView, from: [&ID3D11ShaderResourceView; 2], shader: &ID3D11PixelShader, p: Params, at: RECT, div: f32) {
        let c = &self.ctx;
        c.PSSetShaderResources(0, Some(&[None, None]));
        c.OMSetRenderTargets(Some(&[Some(to.clone())]), None);
        c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: (self.w as f32 / div).floor(), Height: (self.h as f32 / div).floor(), MaxDepth: 1.0, ..Default::default() }]));
        c.RSSetScissorRects(Some(&[at]));
        c.UpdateSubresource(&self.params, 0, None, &p as *const _ as _, 0, 0);
        c.PSSetShaderResources(0, Some(&from.map(|v| Some(v.clone()))));
        c.PSSetShader(shader, None);
        c.Draw(3, 0);
    }

    /// Take over what is behind from a picture of the same size.
    pub(crate) fn copy(&self, from: &ID3D11Texture2D, part: &D3D11_BOX) {
        unsafe { self.ctx.CopySubresourceRegion(&self.behind, 0, part.left, part.top, 0, from, 0, Some(part)) }
    }
    /// Made when it is first asked for: most never do.
    fn early(&self) -> &ID3D11PixelShader {
        self.early.get_or_init(|| {
            let mut glass = None;
            let made = shader(s!("ps_early"), s!("ps_4_0")).and_then(|b| unsafe { self.device.CreatePixelShader(&b, None, Some(&mut glass)) });
            if let Err(e) = made {
                eprintln!("liquid: early: {e}");
            }
            glass.unwrap_or_else(|| self.glass.clone())
        })
    }
    /// Every pane, onto a picture as large as the window. What is between them is left as it was.
    pub(crate) fn draw(&self, to: &ID3D11RenderTargetView, panes: &[Place], (shade, tint, early, bend): Theme, turn: f32) {
        let plain = if early { self.early() } else { &self.glass };
        unsafe {
            let c = &self.ctx;
            c.RSSetState(&self.raster);
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(&self.vs, None);
            let buffer = [Some(self.params.clone())];
            c.PSSetConstantBuffers(0, Some(&buffer));
            c.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            // The numbers the shader knows them by.
            let dark = match shade {
                Shade::Dark => 1.0,
                Shade::White => 0.0,
                Shade::Soft => -1.0,
                Shade::Strong => -2.0,
            };
            let base = Params { canvas: [self.w as f32, self.h as f32], scale: self.scale, dark, tint: [tint.r, tint.g, tint.b, 1.0], more: [bend, 0.0, 0.0, 0.0], ..Default::default() };
            let [a, b] = &self.soft;
            // Those that a program covers are behind everything, also behind what is on its way out.
            let hidden = |p: &&Place| p.under != 0 && !self.out.contains(&p.under);
            for Place { r, radius, rainbow, glow, bare, under, cover } in panes.iter().filter(hidden).chain(panes.iter().filter(|p| !hidden(p))) {
                let behind = self.clean.as_ref().filter(|_| *under != 0).map_or(&self.behind_view, |c| &c.1);
                let whole = cut(*r, 1.0, self.w, self.h, 1.0);
                if empty(&whole) {
                    continue;
                }
                // Its picture is an old one: only colours of it, or it would go on showing what has long gone.
                let old = *under != 0 && !self.out.contains(under);
                let near = cut(*r, if old { 120.0 } else { 44.0 } * self.scale, self.w, self.h, 2.0);
                let (x, y) = (2.0 * self.scale / self.w as f32, 2.0 * self.scale / self.h as f32);
                // A panel has more to read on it than an island, so what is behind it is softer.
                let large = ((r.w.min(r.h) / self.scale - 60.0) / 120.0).clamp(0.0, 1.0);
                let made = self.bodies.get(&self.device, cover.body);
                let (glass, soft) = made.map_or((plain, 1.0), |g| (g, cover.body.blur()));
                let (one, two) = if early && made.is_none() { (0.8, 1.7) } else { (0.35 + 0.55 * large, 0.5 + 1.15 * large) };
                let (one, two) = (one * soft, two * soft);
                for (from, to, dir) in [(behind, &a.0, [x * one, 0.0]), (&a.1, &b.0, [0.0, y * one]), (&b.1, &a.0, [x * two, 0.0]), (&a.1, &b.0, [0.0, y * two])] {
                    self.pass(to, [from, from], &self.blur, Params { blur_dir: dir, ..base }, near, 2.0);
                }
                if old {
                    for wide in [2.0, 4.0, 7.0] {
                        for (from, to, dir) in [(&b.1, &a.0, [x * wide, 0.0]), (&a.1, &b.0, [0.0, y * wide])] {
                            self.pass(to, [from, from], &self.blur, Params { blur_dir: dir, ..base }, near, 2.0);
                        }
                    }
                }
                self.pass(to, [&b.1, if old { &b.1 } else { behind }], glass, Params { origin: [r.x, r.y], size: [r.w, r.h], radius: *radius, turn: if *rainbow { turn } else { -1.0 }, glow: [glow.0 - r.x, glow.1 - r.y, glow.2, *bare as u8 as f32], cover: cover.top(), more: cover.more(bend), ..base }, whole, 1.0);
            }
            c.PSSetShaderResources(0, Some(&[None, None]));
            c.OMSetRenderTargets(None, None);
        }
    }
}

struct Worker {
    lens: Lens,
    swap: IDXGISwapChain1,
    output: IDXGIOutput1,
    dup: Option<IDXGIOutputDuplication>,
    /// Where the window starts on its monitor.
    offset: (i32, i32),
    /// Where the monitor starts on the desktop.
    corner: (i32, i32),
    rects: Vec<RECT>,
    moves: Vec<DXGI_OUTDUPL_MOVE_RECT>,
    /// Where the picture for glass under other windows stands still.
    holes: Vec<RECT>,
    /// Those of our windows that a whole picture has been taken without.
    known: Vec<isize>,
    /// The screen has changed since we last looked who lies over us.
    stirred: bool,
    /// Where glass was in the last picture.
    drawn: Vec<RECT>,
    fresh: bool,
}
// Everything in it is used by its thread alone from the moment it starts.
unsafe impl Send for Worker {}

impl Worker {
    fn run(mut self, rx: Receiver<Tx>) {
        let (mut panes, mut theme): Tx = (vec![], (Shade::Dark, Color::WHITE, false, 1.0));
        let (mut shown, mut missed, mut settling) = (Instant::now(), false, false);
        let mut again = Instant::now();
        // How far round the rainbow is, 0–1. It stops where it is.
        let mut turn = 0.0;
        loop {
            let mut wanted = false;
            // With nothing to show, or no way to see the desktop for now, sleep until there is news.
            let first = if panes.is_empty() {
                self.dup = None;
                rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
            } else {
                rx.recv_timeout(if self.dup.is_none() { again.saturating_duration_since(Instant::now()) } else { Duration::ZERO })
            };
            match first {
                Ok(m) => {
                    (panes, theme) = rx.try_iter().last().unwrap_or(m);
                    wanted = true;
                }
                Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {}
            }
            if panes.is_empty() {
                self.leave(vec![]);
                continue;
            }
            if wanted || std::mem::take(&mut self.stirred) {
                let now = Instant::now();
                let places: Vec<_> = panes.iter().map(|p| p.at(now)).collect();
                wanted |= self.step_aside(&places);
            }
            if self.dup.is_none() {
                if Instant::now() < again {
                    continue;
                }
                match unsafe { self.output.DuplicateOutput(&self.lens.device) } {
                    Ok(d) => (self.dup, self.fresh) = (Some(d), true),
                    Err(e) => {
                        eprintln!("liquid: no duplication: {e}");
                        again = Instant::now() + AGAIN;
                        continue;
                    }
                }
            }
            let start = Instant::now();
            let moving = panes.iter().any(|p| !p.settled(start));
            let turning = panes.iter().any(|p| p.turns);
            let patience = match () {
                _ if moving || wanted => 0,
                _ if turning => STEP.saturating_sub(start - shown).as_millis() as u32,
                _ if missed => SETTLE.saturating_sub(start - shown).as_millis() as u32,
                _ => 250,
            };
            let places: Vec<_> = panes.iter().map(|p| p.at(start)).collect();
            match self.take(patience, &places) {
                Ok(Seen::Beyond) => (wanted, settling) = (true, false),
                Ok(Seen::Under) if shown.elapsed() > ECHO => (wanted, settling) = (true, false),
                Ok(Seen::Under) => missed |= !settling,
                Ok(Seen::Nothing) => {}
                Err(e) => {
                    eprintln!("liquid: lost: {e}");
                    self.dup = None;
                    again = Instant::now() + AGAIN;
                    continue;
                }
            }
            if !(wanted || moving) && missed && shown.elapsed() >= SETTLE {
                (wanted, settling) = (true, true);
            }
            wanted |= turning && shown.elapsed() >= STEP;
            if wanted || moving {
                let now = Instant::now();
                let places: Vec<_> = panes.iter().map(|p| p.at(now)).collect();
                if turning {
                    turn = (turn + shown.elapsed().min(2 * STEP).as_secs_f32() / ROUND) % 1.0;
                }
                if let Err(e) = self.present(&places, theme, turn) {
                    // shortcut: after a driver reset the glass keeps its last picture until the screens are
                    // set up again; tell the shell if that turns out to happen in daily use.
                    eprintln!("liquid: stopped: {e}");
                    return;
                }
                (shown, missed) = (Instant::now(), false);
            }
            std::thread::sleep(if moving { PACE } else { CALM }.saturating_sub(start.elapsed()));
        }
    }

    /// Be left out of the picture where nothing lies over us, and only there; see `front`.
    fn step_aside(&mut self, panes: &[Place]) -> bool {
        let ours = panes.iter().filter(|p| p.under != 0);
        let (x, y) = (self.corner.0 + self.offset.0, self.corner.1 + self.offset.1);
        self.known.retain(|h| panes.iter().any(|p| p.under == *h));
        let mut out = vec![];
        for p in ours {
            let r = cut(p.r, 0.0, self.lens.w, self.lens.h, 1.0);
            // A new one needs one picture of what is behind it in any case.
            if !self.known.contains(&p.under) || !front::covered(p.under, &RECT { left: r.left + x, top: r.top + y, right: r.right + x, bottom: r.bottom + y }) {
                out.push(p.under);
            }
        }
        let other = out != self.lens.out;
        self.leave(out);
        other
    }
    fn leave(&mut self, out: Vec<isize>) {
        if out == self.lens.out {
            return;
        }
        let was = std::mem::replace(&mut self.lens.out, out);
        was.iter().filter(|h| !self.lens.out.contains(h)).for_each(|h| _ = leave_out_if(*h, false));
        let mut new = false;
        for h in self.lens.out.iter().filter(|h| !was.contains(h)) {
            leave_out_if(*h, true);
            new = true;
        }
        if new {
            // Only a whole new picture is sure to be without them.
            unsafe { drop(windows::Win32::Graphics::Dwm::DwmFlush()) };
            self.dup = None;
        }
    }

    /// Wait for the desktop to change and bring our copy of it up to date.
    fn take(&mut self, patience: u32, panes: &[Place]) -> Result<Seen> {
        let Some(dup) = self.dup.clone() else { return Ok(Seen::Nothing) };
        unsafe {
            let (mut info, mut res) = (DXGI_OUTDUPL_FRAME_INFO::default(), None);
            match dup.AcquireNextFrame(patience, &mut info, &mut res) {
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(Seen::Nothing),
                r => r?,
            }
            self.stirred = true;
            let seen = self.copy(&dup, &info, res, panes);
            dup.ReleaseFrame()?;
            seen
        }
    }
    unsafe fn copy(&mut self, dup: &IDXGIOutputDuplication, info: &DXGI_OUTDUPL_FRAME_INFO, res: Option<IDXGIResource>, panes: &[Place]) -> Result<Seen> {
        // Only the pointer moved.
        if info.LastPresentTime == 0 && !self.fresh {
            return Ok(Seen::Nothing);
        }
        let desktop: ID3D11Texture2D = res.ok_or(E_FAIL)?.cast()?;
        let (ox, oy) = self.offset;
        let all = RECT { left: ox, top: oy, right: ox + self.lens.w as i32, bottom: oy + self.lens.h as i32 };
        let mut changed = vec![];
        let bytes = info.TotalMetadataBufferSize as usize;
        if self.fresh || bytes == 0 {
            changed.push(all);
        } else {
            self.moves.resize(bytes / size_of::<DXGI_OUTDUPL_MOVE_RECT>() + 1, Default::default());
            self.rects.resize(bytes / size_of::<RECT>() + 1, Default::default());
            let mut got = 0;
            dup.GetFrameMoveRects((self.moves.len() * size_of::<DXGI_OUTDUPL_MOVE_RECT>()) as u32, self.moves.as_mut_ptr(), &mut got)?;
            changed.extend(self.moves[..got as usize / size_of::<DXGI_OUTDUPL_MOVE_RECT>()].iter().map(|m| m.DestinationRect));
            dup.GetFrameDirtyRects((self.rects.len() * size_of::<RECT>()) as u32, self.rects.as_mut_ptr(), &mut got)?;
            changed.extend_from_slice(&self.rects[..got as usize / size_of::<RECT>()]);
        }
        let k = self.lens.scale;
        let around: Vec<_> = panes.iter().map(|p| (cut(p.r, REACH * k, self.lens.w, self.lens.h, 1.0), cut(p.r, 40.0 * k, self.lens.w, self.lens.h, 1.0))).collect();
        let mut seen = Seen::Nothing;
        let mut parts = vec![];
        for r in changed {
            let r = RECT { left: r.left.max(all.left), top: r.top.max(all.top), right: r.right.min(all.right), bottom: r.bottom.min(all.bottom) };
            if empty(&r) {
                continue;
            }
            let from = D3D11_BOX { left: r.left as u32, top: r.top as u32, front: 0, right: r.right as u32, bottom: r.bottom as u32, back: 1 };
            let r = RECT { left: r.left - ox, top: r.top - oy, right: r.right - ox, bottom: r.bottom - oy };
            self.lens.ctx.CopySubresourceRegion(&self.lens.behind, 0, r.left as u32, r.top as u32, 0, &desktop, 0, Some(&from));
            parts.push(r);
            for ((near, own), p) in around.iter().zip(panes) {
                if p.under == 0 && meet(&r, near) {
                    seen = seen.max(if within(&r, own) { Seen::Under } else { Seen::Beyond });
                }
            }
        }
        if self.fresh {
            self.known.extend(self.lens.out.iter().filter(|h| !self.known.contains(h)).copied().collect::<Vec<_>>());
        }
        self.fresh = false;
        for r in self.clean(parts, panes)? {
            for ((near, own), _) in around.iter().zip(panes).filter(|x| x.1.under != 0) {
                if meet(&r, near) {
                    seen = seen.max(if within(&r, own) { Seen::Under } else { Seen::Beyond });
                }
            }
        }
        Ok(seen)
    }
    /// Bring the picture for glass that others can lie over up to date, and say what is new in it.
    unsafe fn clean(&mut self, mut parts: Vec<RECT>, panes: &[Place]) -> Result<Vec<RECT>> {
        let l = &mut self.lens;
        if panes.iter().all(|p| p.under == 0) {
            l.clean = None;
            self.holes.clear();
            return Ok(vec![]);
        }
        let all = RECT { left: 0, top: 0, right: l.w as i32, bottom: l.h as i32 };
        // One that is in the picture itself keeps what it has.
        let holes: Vec<RECT> = panes.iter().filter(|p| p.under != 0 && !l.out.contains(&p.under)).map(|p| cut(p.r, 1.0, l.w, l.h, 1.0)).collect();
        if l.clean.is_none() {
            // Whatever is there now is better than nothing.
            let t = texture(&l.device, l.w, l.h, D3D11_BIND_SHADER_RESOURCE)?;
            l.ctx.CopyResource(&t, &l.behind);
            l.clean = Some((t.clone(), view(&l.device, &t)?));
            parts = vec![all];
        } else {
            // Where one was.
            parts.extend(self.holes.iter().filter(|h| !holes.contains(h)));
        }
        let new: Vec<RECT> = parts.into_iter().flat_map(|r| front::without(r, &holes)).collect();
        self.holes = holes;
        if let Some((t, _)) = &l.clean {
            for r in &new {
                let from = D3D11_BOX { left: r.left as u32, top: r.top as u32, front: 0, right: r.right as u32, bottom: r.bottom as u32, back: 1 };
                l.ctx.CopySubresourceRegion(t, 0, r.left as u32, r.top as u32, 0, &l.behind, 0, Some(&from));
            }
        }
        Ok(new)
    }

    fn present(&mut self, panes: &[Place], theme: Theme, turn: f32) -> Result<()> {
        unsafe {
            let to = target(&self.lens.device, &self.swap.GetBuffer(0)?)?;
            self.lens.draw(&to, panes, theme, turn);
            let now: Vec<RECT> = panes.iter().map(|p| cut(p.r, 1.0, self.lens.w, self.lens.h, 1.0)).filter(|r| !empty(r)).collect();
            let first = self.drawn.is_empty();
            let mut dirty = std::mem::replace(&mut self.drawn, now.clone());
            dirty.extend(now);
            let p = if first { Default::default() } else { DXGI_PRESENT_PARAMETERS { DirtyRectsCount: dirty.len() as u32, pDirtyRects: dirty.as_mut_ptr(), ..Default::default() } };
            self.swap.Present1(0, DXGI_PRESENT(0), &p).ok()
        }
    }
}

/// Where the desktop changed: not near any glass, only below it, which may be ourselves, or beyond it too.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Seen {
    Nothing,
    Under,
    Beyond,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the processor, so that it runs anywhere. `LIQUID_OUT` keeps the picture as raw BGRA; `LIQUID_IN` brings one.
    #[test]
    fn glass_is_drawn_where_it_is_and_nowhere_else() {
        let (w, h) = (640u32, 200u32);
        unsafe {
            let mut dev = None;
            D3D11CreateDevice(None, D3D_DRIVER_TYPE_WARP, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, None).unwrap();
            let d = dev.unwrap();
            let lens = Lens::new(&d, w, h, 1.0).unwrap();
            let stripes = || (0..w * h).flat_map(|i| if (i % w / 20 + i / w / 20) % 2 == 0 { [250u8, 250, 250, 255] } else { [200, 90, 30, 255] }).collect();
            let px: Vec<u8> = std::env::var("LIQUID_IN").ok().map(|f| std::fs::read(f).unwrap()).unwrap_or_else(stripes);
            lens.ctx.UpdateSubresource(&lens.behind, 0, None, px.as_ptr() as _, w * 4, 0);
            let out = texture(&d, w, h, D3D11_BIND_RENDER_TARGET).unwrap();
            lens.ctx.UpdateSubresource(&out, 0, None, px.as_ptr() as _, w * 4, 0);
            let read = D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..Default::default() };
            let mut t = None;
            d.CreateTexture2D(&read, None, Some(&mut t)).unwrap();
            let t = t.unwrap();
            let pixels = || {
                lens.ctx.CopyResource(&t, &out);
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                lens.ctx.Map(&t, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap();
                let got: Vec<u8> = (0..h as usize).flat_map(|y| std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w as usize * 4).to_vec()).collect();
                lens.ctx.Unmap(&t, 0);
                got
            };
            let tinted = |shade: Shade, tint: Color, turn: f32, glow: f32, early: bool| {
                lens.draw(&target(&d, &out).unwrap(), &[Place { glow: (120.0, 92.0, glow), ..Place::new(rect(40.0, 60.0, 340.0, 64.0), 32.0, false) }, Place::new(rect(420.0, 60.0, 180.0, 46.0), 23.0, true)], (shade, tint, early, 1.0), turn);
                lens.ctx.CopyResource(&t, &out);
                let mut m = D3D11_MAPPED_SUBRESOURCE::default();
                lens.ctx.Map(&t, 0, D3D11_MAP_READ, 0, Some(&mut m)).unwrap();
                let got: Vec<u8> = (0..h as usize).flat_map(|y| std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w as usize * 4).to_vec()).collect();
                lens.ctx.Unmap(&t, 0);
                got
            };
            let blue = Color { r: 0.455, g: 0.706, b: 1.0, a: 1.0 };
            let shot = |turn: f32, glow: f32, early: bool| tinted(Shade::Dark, blue, turn, glow, early);
            let (got, later, pressed) = (shot(0.25, 0.0, false), shot(0.75, 0.0, false), shot(0.25, 1.0, false));
            let at = |x: usize, y: usize| { let i = (y * w as usize + x) * 4; (got[i..i + 4].to_vec(), px[i..i + 4].to_vec()) };
            for p in [(5, 5), (400, 80), (630, 190)] {
                assert_eq!(at(p.0, p.1).0, at(p.0, p.1).1);
            }
            let (glass, bare) = at(200, 92);
            assert!(glass != bare && glass[3] == 255, "{glass:?} {bare:?}");
            // Only the second one has the rainbow, and only at its edge.
            let moved = |x: usize, y: usize| { let i = (y * w as usize + x) * 4; (0..3).map(|c| got[i + c].abs_diff(later[i + c])).max().unwrap() };
            assert!(moved(510, 104) > 40 && moved(510, 83) == 0 && moved(200, 122) == 0, "{}", moved(510, 104));
            // Pressed, it is lit there and not at the far end, and nothing beside it changes.
            let green = |p: &[u8], x: usize, y: usize| p[(y * w as usize + x) * 4 + 1] as i32;
            assert!(green(&pressed, 120, 92) > green(&got, 120, 92) + 8 && (green(&pressed, 370, 92) - green(&got, 370, 92)).abs() < 8);
            assert!(green(&pressed, 400, 80) == green(&got, 400, 80));
            // White letters stay readable even over white. The bright line of the edge itself holds none.
            assert!((44..376).all(|x| at(x, 92).0[1] < 190));
            // The early glass is another one, in the same place and as readable.
            let before = shot(0.25, 0.0, true);
            assert!(green(&before, 400, 80) == green(&got, 400, 80) && (44..376).filter(|x| green(&before, *x, 92).abs_diff(green(&got, *x, 92)) > 12).count() > 100);
            assert!((44..376).all(|x| green(&before, x, 92) < 190));
            // Under another window it keeps the colours of its old picture and none of the pattern.
            let spread = |under: isize| {
                lens.draw(&target(&d, &out).unwrap(), &[Place { under, ..Place::new(rect(40.0, 20.0, 560.0, 160.0), 20.0, false) }], (Shade::Dark, Color::WHITE, false, 1.0), 0.0);
                let px = pixels();
                let row: Vec<i32> = (200..440).map(|x| green(&px, x, 100)).collect();
                row.iter().max().unwrap() - row.iter().min().unwrap()
            };
            let (clear, old) = (spread(0), spread(1));
            assert!(clear > 15 && old < 4, "{clear} {old}");
            // Where a panel lies over one that a program covers, there is only the panel, whichever comes first.
            let over = |all: &[Place]| {
                lens.ctx.UpdateSubresource(&out, 0, None, px.as_ptr() as _, w * 4, 0);
                lens.draw(&target(&d, &out).unwrap(), all, (Shade::Dark, Color::WHITE, false, 1.0), 0.0);
                pixels()
            };
            let (low, panel) = (Place { under: 1, ..Place::new(rect(300.0, 30.0, 300.0, 140.0), 20.0, false) }, Place::new(rect(40.0, 10.0, 400.0, 180.0), 20.0, false));
            let (alone, one, two) = (over(&[panel]), over(&[low, panel]), over(&[panel, low]));
            let inside = |p: &[u8]| (20..180).flat_map(|y| (50..430).map(move |x| (x, y))).map(|(x, y)| green(p, x, y)).collect::<Vec<_>>();
            assert!(inside(&alone) == inside(&one) && one == two);
            assert!(green(&one, 560, 100) != green(&alone, 560, 100), "the other is there beside it");
            // Light glass shows the colour that was chosen, and dark letters stay readable on it.
            let pink = Color { r: 0.97, g: 0.6, b: 0.73, a: 1.0 };
            let apart = |s: Shade| {
                let (a, b) = (tinted(s, blue, 0.25, 0.0, false), tinted(s, pink, 0.25, 0.0, false));
                assert!((44..376).all(|x| green(&a, x, 92) > 130 && green(&b, x, 92) > 130), "{s:?}");
                (44..376).map(|x| (0..3).map(|c| a[(92 * w as usize + x) * 4 + c].abs_diff(b[(92 * w as usize + x) * 4 + c]) as u32).sum::<u32>()).sum::<u32>() / 332
            };
            let (white, soft, strong) = (apart(Shade::White), apart(Shade::Soft), apart(Shade::Strong));
            assert!(soft > white * 2 && strong > white * 2, "{white} {soft} {strong}");
            if let Ok(f) = std::env::var("LIQUID_OUT") {
                std::fs::write(f, got).unwrap();
            }
        }
    }
    #[test]
    fn cuts_stay_on_the_picture() {
        let r = cut(rect(-5.0, 90.0, 30.0, 40.0), 4.0, 100, 100, 1.0);
        assert_eq!((r.left, r.top, r.right, r.bottom), (0, 86, 29, 100));
        assert!(empty(&cut(rect(200.0, 0.0, 10.0, 10.0), 1.0, 100, 100, 1.0)));
        assert!(Seen::Nothing < Seen::Under && Seen::Under < Seen::Beyond);
    }
}
