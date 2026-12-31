//! A picture that moves, one step after the other. Only the last step is kept.
use crate::image::{self, Pixels};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;

/// No side may be longer: these are small pictures.
const SIDE: u32 = 1024;

pub struct Gif {
    wic: IWICImagingFactory,
    file: IWICBitmapDecoder,
    count: u32,
    next: u32,
    now: Pixels,
    /// What the last step wants done before the next one: the part it covered, and what was there before.
    after: Option<((u32, u32, u32, u32), Option<Vec<u8>>)>,
}
fn number(q: &IWICMetadataQueryReader, name: PCWSTR) -> Option<u32> {
    let mut v = PROPVARIANT::default();
    unsafe { q.GetMetadataByName(name, &mut v) }.ok()?;
    u16::try_from(&v).ok().map(|n| n as u32)
}
impl Gif {
    /// Fails if nothing in it moves.
    pub fn open(path: &str) -> Result<Gif> {
        unsafe {
            let wic = image::wic()?;
            let file = wic.CreateDecoderFromFilename(&HSTRING::from(path), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
            let (q, count) = (file.GetMetadataQueryReader()?, file.GetFrameCount()?);
            let side = |n| number(&q, n).filter(|n| (1..=SIDE).contains(n)).ok_or(E_FAIL);
            let (w, h) = (side(w!("/logscrdesc/Width"))?, side(w!("/logscrdesc/Height"))?);
            if count < 2 {
                return Err(E_FAIL.into());
            }
            Ok(Gif { wic, file, count, next: 0, now: Pixels { w, h, bgra: [0, 0, 0, 255].repeat((w * h) as usize) }, after: None })
        }
    }
    pub fn now(&self) -> &Pixels {
        &self.now
    }
    /// Goes on by one, from the last to the first. Says how long this one stays, in milliseconds.
    pub fn step(&mut self) -> Result<u32> {
        let row = self.now.w as usize * 4;
        if self.next == 0 {
            self.now.bgra.as_chunks_mut::<4>().0.fill([0, 0, 0, 255]);
            self.after = None;
        }
        match self.after.take() {
            Some((_, Some(before))) => self.now.bgra = before,
            Some(((x, y, w, h), None)) => (y..y + h).for_each(|y| self.now.bgra[y as usize * row..][x as usize * 4..][..w as usize * 4].as_chunks_mut::<4>().0.fill([0, 0, 0, 255])),
            None => {}
        }
        let f = unsafe { self.file.GetFrame(self.next)? };
        self.next = (self.next + 1) % self.count;
        let q = unsafe { f.GetMetadataQueryReader()? };
        let get = |n| number(&q, n).unwrap_or(0);
        let p = image::copy_out(&self.wic, &f.cast()?, 0)?;
        let (x, y) = (get(w!("/imgdesc/Left")).min(self.now.w), get(w!("/imgdesc/Top")).min(self.now.h));
        let (w, h) = (p.w.min(self.now.w - x), p.h.min(self.now.h - y));
        self.after = match get(w!("/grctlext/Disposal")) {
            2 => Some(((x, y, w, h), None)),
            3 => Some(((x, y, w, h), Some(self.now.bgra.clone()))),
            _ => None,
        };
        for l in 0..h as usize {
            let from = &p.bgra[l * p.w as usize * 4..][..w as usize * 4];
            let to = &mut self.now.bgra[(y as usize + l) * row + x as usize * 4..][..w as usize * 4];
            for (t, f) in to.as_chunks_mut::<4>().0.iter_mut().zip(from.as_chunks::<4>().0).filter(|p| p.1[3] > 127) {
                *t = *f;
            }
        }
        // As browsers do: those that say nothing do not run as fast as they can.
        Ok(match get(w!("/grctlext/Delay")) {
            0 | 1 => 100,
            n => n * 10,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 2 x 1 points: red and red, then blue on the right alone, then a step that leaves all as it is.
    fn sample(dispose: u8) -> Vec<u8> {
        let mut b = b"GIF89a\x02\0\x01\0\x91\0\0".to_vec();
        b.extend([255, 0, 0, 0, 0, 255, 0, 255, 0, 0, 0, 0]);
        let mut frame = |x: u8, w: u8, dispose: u8, delay: u8, see: bool, data: &[u8]| {
            b.extend([0x21, 0xF9, 4, dispose << 2 | see as u8, delay, 0, 3, 0, 0x2C, x, 0, 0, 0, w, 0, 1, 0, 0, 2]);
            b.push(data.len() as u8);
            b.extend(data);
            b.push(0);
        };
        // Codes of three bits: clear (4), the points, end (5).
        frame(0, 2, 1, 7, false, &[0b00_000_100, 0b1010]);
        frame(1, 1, dispose, 0, false, &[0b01_001_100, 0b1]);
        frame(0, 1, 1, 5, true, &[0b01_011_100, 0b1]);
        b.push(0x3B);
        b
    }
    #[test]
    fn steps_lie_over_each_other() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        const RED: [u8; 4] = [0, 0, 255, 255];
        const BLUE: [u8; 4] = [255, 0, 0, 255];
        for (dispose, last) in [(1, BLUE), (2, [0, 0, 0, 255]), (3, RED)] {
            let path = std::env::temp_dir().join(format!("horizon-{}-{dispose}.gif", std::process::id()));
            std::fs::write(&path, sample(dispose)).unwrap();
            let mut g = Gif::open(&path.to_string_lossy()).unwrap();
            for _ in 0..2 {
                assert_eq!((g.step().unwrap(), &g.now.bgra[..]), (70, &[RED, RED].concat()[..]));
                assert_eq!((g.step().unwrap(), &g.now.bgra[..]), (100, &[RED, BLUE].concat()[..]));
                assert_eq!((g.step().unwrap(), &g.now.bgra[..]), (50, &[RED, last].concat()[..]), "{dispose}");
            }
            drop(g);
            let _ = std::fs::remove_file(path);
        }
    }
}
