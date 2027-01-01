//! Small pieces that are drawn again and again but never change, such as names that move: drawn once, and then only copied.
use crate::painter::Painter;
use vitral_shapes::Rect;
use std::cell::RefCell;
use std::collections::HashMap;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows_numerics::Matrix3x2;

/// The pieces of one graphics card.
#[derive(Default)]
pub(crate) struct Kept(RefCell<HashMap<String, ID2D1Bitmap1>>);
const MOST: usize = 96;

impl Painter<'_> {
    /// What `draw` draws from 0, 0 on, put at `r`; `key` says all that it depends on.
    pub fn keep(&self, key: &str, r: Rect, a: f32, draw: impl FnOnce(&mut Painter)) {
        let k = self.scale;
        let (w, h) = ((r.w * k).ceil().max(1.0), (r.h * k).ceil().max(1.0));
        let Some(kept) = self.kept else { return };
        let mut kept = kept.0.borrow_mut();
        if !kept.contains_key(key) {
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
                ..Default::default()
            };
            unsafe {
                let Ok(b) = self.dc.CreateBitmap(D2D_SIZE_U { width: w as u32, height: h as u32 }, None, 0, &props) else { return };
                let (Ok(was), mut base) = (self.dc.GetTarget(), Matrix3x2::default()) else { return };
                self.dc.GetTransform(&mut base);
                self.dc.SetTarget(&b);
                self.dc.Clear(None);
                draw(&mut Painter::new(self.dc, self.gfx, Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: 0.0, M32: 0.0 }, k, (w / k, h / k)));
                self.dc.SetTarget(&was);
                self.dc.SetTransform(&base);
                if kept.len() >= MOST {
                    kept.clear();
                }
                kept.insert(key.into(), b);
            }
        }
        // On whole pixels, so that it stays as sharp as it was drawn.
        let (x, y) = ((r.x * k).round() / k, (r.y * k).round() / k);
        let to = D2D_RECT_F { left: x, top: y, right: x + w / k, bottom: y + h / k };
        unsafe { self.dc.DrawBitmap(&kept[key], Some(&to), a, D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR, None, None) }
    }
}
