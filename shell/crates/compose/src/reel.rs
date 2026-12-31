//! What the compositor makes of our visuals, picture by picture and without a window: to look at what moves while
//! working on it. See `film` in the shell.
use crate::fan::any_device;
use std::time::Duration;
use windows::core::*;
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::WinRT::Direct3D11::*;
use windows::UI::Composition::*;
use windows_numerics::Vector2;

pub struct Reel {
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    device: ID3D11Device,
    pub size: (u32, u32),
    /// When, by `now`, and its pixels, BGRA.
    pub seen: Vec<(Duration, Vec<u8>)>,
}
impl Reel {
    pub fn new(root: &ContainerVisual, (w, h): (u32, u32)) -> Result<Reel> {
        root.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        let device = any_device(D3D_DRIVER_TYPE_HARDWARE)?;
        let d: IDirect3DDevice = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&device.cast::<IDXGIDevice>()?)? }.cast()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&d, DirectXPixelFormat::B8G8R8A8UIntNormalized, 3, SizeInt32 { Width: w as i32, Height: h as i32 })?;
        let session = pool.CreateCaptureSession(&GraphicsCaptureItem::CreateFromVisual(root)?)?;
        let _ = session.SetIsCursorCaptureEnabled(false);
        let _ = session.SetIsBorderRequired(false);
        session.StartCapture()?;
        Ok(Reel { pool, session, device, size: (w, h), seen: vec![] })
    }
    /// On the clock the pictures are dated with.
    pub fn now() -> Duration {
        let (mut t, mut f) = (0, 1);
        unsafe {
            let _ = (QueryPerformanceCounter(&mut t), QueryPerformanceFrequency(&mut f));
        }
        Duration::from_secs_f64(t as f64 / f as f64)
    }
    /// Take what has come since the last time.
    pub fn wind(&mut self) -> Result<()> {
        while let Ok(f) = self.pool.TryGetNextFrame() {
            let at = Duration::from_nanos(f.SystemRelativeTime()?.Duration as u64 * 100);
            unsafe {
                let t: ID3D11Texture2D = f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()?;
                let mut desc = D3D11_TEXTURE2D_DESC::default();
                t.GetDesc(&mut desc);
                (desc.Usage, desc.BindFlags, desc.MiscFlags, desc.CPUAccessFlags) = (D3D11_USAGE_STAGING, 0, 0, D3D11_CPU_ACCESS_READ.0 as u32);
                let (mut read, mut m, c) = (None, D3D11_MAPPED_SUBRESOURCE::default(), self.device.GetImmediateContext()?);
                self.device.CreateTexture2D(&desc, None, Some(&mut read))?;
                let read = read.unwrap();
                c.CopyResource(&read, &t);
                c.Map(&read, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                let (w, h) = (self.size.0 as usize * 4, self.size.1 as usize);
                let mut px = Vec::with_capacity(w * h);
                for y in 0..h {
                    px.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w));
                }
                c.Unmap(&read, 0);
                self.seen.push((at, px));
            }
            f.Close()?;
        }
        Ok(())
    }
}
impl Drop for Reel {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}
