//! Text that is typed and breaks into lines: where a character is, and which one is at a point.
use crate::painter::Shared;
use vitral_shapes::{rect, Rect};
use windows::core::BOOL;
use windows::Win32::Graphics::DirectWrite::*;

fn units(text: &str, chars: usize) -> u32 {
    text.chars().take(chars).map(char::len_utf16).sum::<usize>() as u32
}

impl Shared {
    /// The left edge of the character at `at`, and its line: `x`, `y` and `h` count.
    pub fn place_in(&self, text: &str, size: f32, width: f32, at: usize) -> Rect {
        let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
        // What is after the last character has no place of its own, but the trailing edge of that one has.
        let found = self.layout(text, size, 400, Some(width)).and_then(|l| unsafe { l.HitTestTextPosition(units(text, at), false, &mut x, &mut y, &mut m) });
        match found {
            Ok(()) => rect(x.min(width), m.top, 0.0, m.height),
            Err(_) => Rect::default(),
        }
    }
    /// Which character is at that point.
    pub fn char_in(&self, text: &str, size: f32, width: f32, (x, y): (f32, f32)) -> usize {
        let (mut trail, mut inside, mut m) = (BOOL(0), BOOL(0), DWRITE_HIT_TEST_METRICS::default());
        let found = self.layout(text, size, 400, Some(width)).and_then(|l| unsafe { l.HitTestPoint(x, y, &mut trail, &mut inside, &mut m) });
        if found.is_err() {
            return 0;
        }
        let end = m.textPosition + if trail.as_bool() { m.length } else { 0 };
        let mut n = 0;
        text.chars()
            .take_while(|c| {
                n += c.len_utf16() as u32;
                n <= end
            })
            .count()
    }
    /// What lies behind the characters from `a` to `b`, a piece for each line.
    pub fn marked_in(&self, text: &str, size: f32, width: f32, (a, b): (usize, usize)) -> Vec<Rect> {
        let (from, to) = (units(text, a), units(text, b));
        let mut all = vec![DWRITE_HIT_TEST_METRICS::default(); 256];
        let mut n = 0;
        let found = self.layout(text, size, 400, Some(width)).and_then(|l| unsafe { l.HitTestTextRange(from, to - from, 0.0, 0.0, Some(&mut all), &mut n) });
        if a == b || found.is_err() {
            return vec![];
        }
        all[..n as usize].iter().map(|m| rect(m.left, m.top, m.width.min(width - m.left).max(0.0), m.height)).collect()
    }
}
