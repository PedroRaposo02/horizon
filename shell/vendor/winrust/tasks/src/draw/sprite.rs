//! Pieces of the resting art, each made once: how much of what is below comes through, and the light on top of it. A window of
//! another size only puts them somewhere else.
use super::art::{Ink, grain};
use crate::ui::{R, plate::Plate};

pub struct Sprite {
    w: i32,
    h: i32,
    /// What does not come through, and red, green and blue of the light.
    px: Vec<u32>,
    /// Nothing comes through anywhere.
    whole: bool,
}

impl Sprite {
    /// `ink` gives the pixel (x, y).
    pub fn new(w: i32, h: i32, ink: impl Fn(&mut Ink, i32, i32) + Sync) -> Sprite {
        let (w, h) = (w.max(1), h.max(1));
        let mut px = vec![0u32; (w * h) as usize];
        let row = |y: i32, row: &mut [u32]| {
            for (x, px) in row.iter_mut().enumerate() {
                let mut c = [0.0, 0.0, 0.0, 1.0];
                ink(&mut c, x as i32, y);
                // or the gradients would show steps; where there is nothing there is no noise either
                let d = if c[3] == 1.0 && c[0].max(c[1]).max(c[2]) < 0.02 { 0.0 } else { grain(x as i32 + 31, y + 17) };
                let v = |c: f32| (c + d).round().clamp(0.0, 255.0) as u32;
                *px = ((1.0 - c[3]).clamp(0.0, 1.0) * 255.0).round() as u32 * (1 << 24) | v(c[0]) << 16 | v(c[1]) << 8 | v(c[2]);
            }
        };
        let lines = px.chunks_mut(w as usize).enumerate();
        if w * h < 20_000 {
            lines.for_each(|(y, l)| row(y as i32, l));
        } else {
            // every fourth line each: the hard parts are close together
            let mut parts: [Vec<(usize, &mut [u32])>; 4] = Default::default();
            lines.for_each(|(y, l)| parts[y % 4].push((y, l)));
            let row = &row;
            std::thread::scope(|sc| parts.into_iter().for_each(|p| { sc.spawn(move || p.into_iter().for_each(|(y, l)| row(y as i32, l))); }));
        }
        Sprite { w, h, px, whole: false }
    }

    /// Pixels that hide what is below; `row` fills the row `y`.
    pub fn solid(w: i32, h: i32, mut row: impl FnMut(i32, &mut [u32])) -> Sprite {
        let mut px = vec![0u32; (w * h) as usize];
        px.chunks_mut(w as usize).enumerate().for_each(|(y, l)| row(y as i32, l));
        Sprite { w, h, px, whole: true }
    }

    /// Lays it on `p`, its upper left corner at (x, y), within `r`.
    pub fn put(&self, p: &Plate, x: i32, y: i32, r: R) {
        p.rows(R::new(x, y, x + self.w, y + self.h).and(r), |l, t, row| {
            let from = ((t - y) * self.w + l - x) as usize;
            if self.whole {
                row.copy_from_slice(&self.px[from..from + row.len()]);
            } else {
                lay_all(row, &self.px[from..from + row.len()]);
            }
        });
    }
}

fn lay_all(under: &mut [u32], over: &[u32]) {
    use std::arch::x86_64::*;
    let ((four, rest), (four_over, rest_over)) = (under.as_chunks_mut::<4>(), over.as_chunks::<4>());
    // every x86-64 processor has these instructions
    unsafe {
        let (zero, most, half) = (_mm_setzero_si128(), _mm_set1_epi16(255), _mm_set1_epi16(128));
        for (u, o) in four.iter_mut().zip(four_over) {
            let (v, o) = (_mm_loadu_si128(u.as_ptr().cast()), _mm_loadu_si128(o.as_ptr().cast()));
            let two = |v, o| {
                let hidden = _mm_shufflehi_epi16::<0xff>(_mm_shufflelo_epi16::<0xff>(o));
                let m = _mm_add_epi16(_mm_mullo_epi16(v, _mm_sub_epi16(most, hidden)), half);
                _mm_srli_epi16(_mm_add_epi16(m, _mm_srli_epi16(m, 8)), 8)
            };
            let v = _mm_packus_epi16(two(_mm_unpacklo_epi8(v, zero), _mm_unpacklo_epi8(o, zero)), two(_mm_unpackhi_epi8(v, zero), _mm_unpackhi_epi8(o, zero)));
            _mm_storeu_si128(u.as_mut_ptr().cast(), _mm_adds_epu8(v, o));
        }
    }
    rest.iter_mut().zip(rest_over).for_each(|(u, o)| *u = lay(*u, *o));
}

pub fn lay(under: u32, over: u32) -> u32 {
    let through = 255 - (over >> 24);
    let (u, o) = (under.to_le_bytes(), over.to_le_bytes());
    let one = |i: usize| {
        let m = u[i] as u32 * through + 128;
        ((m + (m >> 8)) >> 8).min(255) as u8
    };
    u32::from_le_bytes([one(0).saturating_add(o[0]), one(1).saturating_add(o[1]), one(2).saturating_add(o[2]), 0])
}

#[cfg(test)]
mod tests {
    use super::{super::art::{add, mix}, *};
    use crate::ui::Rgb;

    #[test]
    fn a_piece_does_what_its_steps_would_do_one_after_the_other() {
        let (light, dark) = (Rgb(255, 180, 90), Rgb(10, 20, 30));
        let steps = |c: &mut Ink| {
            add(c, light, 0.3);
            mix(c, dark, 0.6);
            add(c, light, 0.1);
        };
        let p = Plate::new(8, 8).unwrap();
        let (mut row, over) = ([0x0f1632, 0xf4f2ed, 0x808080, 0, 0xffffff], [0x40203040, 0xff102030, 0x00ffffff, 0x80f0f0f0, 0x01000000]);
        let want: Vec<u32> = row.iter().zip(&over).map(|(u, o)| lay(*u, *o)).collect();
        lay_all(&mut row, &over);
        assert!(row.iter().zip(&want).all(|(a, b)| a & 0xffffff == b & 0xffffff), "{row:x?} for {want:x?}");
        for ground in [0x000000u32, 0x0f1632, 0xf4f2ed] {
            p.rows(R::new(0, 0, 8, 8), |_, _, row| row.fill(ground));
            Sprite::new(4, 4, |c, _, _| steps(c)).put(&p, 2, 2, R::new(0, 0, 8, 5));
            let mut want = [(ground >> 16 & 255) as f32, (ground >> 8 & 255) as f32, (ground & 255) as f32, 1.0];
            steps(&mut want);
            p.rows(R::new(0, 0, 8, 8), |_, y, row| {
                for (x, px) in row.iter().enumerate() {
                    if (2..6).contains(&x) && (2..5).contains(&y) {
                        for i in 0..3 {
                            let got = (px >> (16 - i * 8) & 255) as f32;
                            assert!((got - want[i].min(255.0)).abs() <= 1.6, "{ground:x} {i}: {got} for {}", want[i]);
                        }
                    } else {
                        assert_eq!(px & 0xffffff, ground);
                    }
                }
            });
        }
    }
}
