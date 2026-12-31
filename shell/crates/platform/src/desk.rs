//! What the picker over several displays asks about them: how large they really are, and where a game or a film is.
use crate::util::Monitor;
use crate::wins::{self, Lister};
use smooth_core::desk::{believed, Screen};
use windows::core::*;
use windows::Win32::Graphics::Gdi::*;

pub fn screen(m: &Monitor) -> Screen {
    let mm = unsafe {
        let dc = CreateDCW(None, &HSTRING::from(m.name.as_str()), None, None);
        let mm = (GetDeviceCaps(Some(dc), HORZSIZE) as f32, GetDeviceCaps(Some(dc), VERTSIZE) as f32);
        let _ = DeleteDC(dc);
        mm
    };
    Screen { x: m.x, y: m.y, w: m.w, h: m.h, mm: believed((m.w, m.h), mm) }
}
/// The displays that something fills completely, also with another window over it.
pub fn taken() -> Vec<isize> {
    Lister::default().list().iter().filter(|w| !w.minimized).filter_map(|w| wins::fullscreen(w.hwnd)).collect()
}

#[cfg(test)]
mod tests {
    /// What this computer says.
    #[test]
    #[ignore]
    fn here() {
        let t = std::time::Instant::now();
        println!("taken: {:?} in {:?}", super::taken(), t.elapsed());
        for m in crate::util::monitors() {
            println!("{} {} scale {} {:?}", m.id, m.name, m.scale, super::screen(&m));
        }
    }
}
