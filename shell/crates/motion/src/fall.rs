//! What comes down over a sheet of Seasons while it opens: six ways in turns, and little of it where several open at once.
use std::f32::consts::TAU;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fall {
    /// Down slowly, swaying.
    Drift,
    /// The wind carries them across.
    Gust,
    /// Two or three large ones that rock from side to side.
    Rock,
    /// Out of what was clicked, and then they sink.
    Scatter,
    /// Round each other, closer and closer.
    Whirl,
    /// To the foot of the sheet, where they stay lying.
    Settle,
}
impl Fall {
    /// Neighbours look as different as they can.
    pub const ALL: [Fall; 6] = [Fall::Drift, Fall::Gust, Fall::Rock, Fall::Scatter, Fall::Whirl, Fall::Settle];
    /// How long it takes, in the time of `Motion::glow`.
    pub fn lasts(self) -> f32 {
        match self {
            Fall::Gust | Fall::Scatter => 1.0,
            Fall::Drift | Fall::Whirl => 1.25,
            Fall::Rock | Fall::Settle => 1.4,
        }
    }
}
/// What one sheet gets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cast {
    pub fall: Fall,
    pub pieces: usize,
    pub after: Duration,
    seed: u32,
}
/// Where one piece is at a moment, and how it is turned, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub at: f32,
    pub x: f32,
    pub y: f32,
    pub turn: f32,
}

/// Sheets that open this soon after each other belong together.
const TOGETHER: Duration = Duration::from_millis(250);
/// No sheet has more than this.
pub const MOST: usize = 7;
const STEPS: usize = 16;

/// Whose turn it is.
#[derive(Default)]
pub struct Turns {
    turn: u32,
    /// When the last one opened, and how many there were in its company.
    last: Option<(Instant, usize)>,
}
impl Turns {
    /// For a sheet of this size that opens now.
    pub fn next(&mut self, now: Instant, (w, h): (f32, f32)) -> Cast {
        let nth = self.last.filter(|l| now.saturating_duration_since(l.0) < TOGETHER).map_or(0, |l| l.1 + 1);
        self.last = Some((now, nth));
        let fall = Fall::ALL[self.turn as usize % Fall::ALL.len()];
        let room = ((w * h / 14_000.0) as usize).clamp(2, if fall == Fall::Rock { 3 } else { MOST });
        // Of those that come along, one in two stays still.
        let pieces = match nth {
            0 => room,
            n if n % 2 == 1 => 0,
            n if n < 7 => room.min(2),
            _ => 0,
        };
        let cast = Cast { fall, pieces, after: Duration::from_millis(70 * nth.min(6) as u64), seed: self.turn };
        if pieces > 0 {
            self.turn = self.turn.wrapping_add(1);
        }
        cast
    }
}

impl Cast {
    /// 0 to 1, always the same for the same piece.
    fn luck(&self, i: usize, salt: u32) -> f32 {
        let mut x = (i as u32 + 1).wrapping_mul(0x9E37_79B9) ^ (self.seed + 1).wrapping_mul(0x85EB_CA6B) ^ salt.wrapping_mul(0xC2B2_AE35);
        x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
        x = (x ^ (x >> 12)).wrapping_mul(0x297A_2D39);
        (x ^ (x >> 15)) as f32 / u32::MAX as f32
    }
    /// How large this piece is, where 1 is the usual.
    pub fn size(&self, i: usize) -> f32 {
        if self.fall == Fall::Rock { 1.2 + 0.25 * self.luck(i, 9) } else { 0.7 + 0.4 * self.luck(i, 9) }
    }
    /// The way of a piece over a sheet of `w` by `h`. `from`: where it opens, seen from its corner.
    pub fn path(&self, i: usize, (w, h): (f32, f32), from: (f32, f32)) -> Vec<Pose> {
        let luck = |salt| self.luck(i, salt);
        // Evenly over the sheet, but never in the same places.
        let n = self.pieces.max(1) as f32;
        let side = (i as f32 + 0.2 + 0.6 * luck(1)) / n;
        let way = if self.seed % 2 == 0 { 1.0 } else { -1.0 };
        let (tall, turned, phase) = (h.min(420.0), luck(2) * 360.0, luck(3) * TAU);
        let (from, edge) = ((from.0.clamp(0.0, w), from.1.clamp(0.0, h)), 7.0f32);
        (0..=STEPS)
            .map(|s| {
                let u = s as f32 / STEPS as f32;
                let soft = u * u * (3.0 - 2.0 * u);
                let out = 1.0 - (1.0 - u).powi(3);
                let (x, y, turn) = match self.fall {
                    Fall::Drift => {
                        let y = tall * (0.05 + 0.25 * luck(4) + (0.28 + 0.25 * luck(5)) * u);
                        (w * (0.08 + 0.84 * side) + (10.0 + 12.0 * luck(6)) * (u * 5.0 + phase).sin(), y, turned + 70.0 * (u * 4.0 + phase).sin())
                    }
                    Fall::Gust => {
                        let over = 0.03 + 0.26 * luck(4) + (0.55 + 0.12 * luck(5)) * soft;
                        let y = tall * (0.12 + 0.66 * side) + tall.min(200.0) * 0.07 * (u * 6.0 + side * 3.0).sin();
                        (w * if way > 0.0 { over } else { 1.0 - over }, y, turned + way * (200.0 + 160.0 * luck(6)) * soft)
                    }
                    Fall::Rock => {
                        let a = u * TAU * 1.25 + phase;
                        // It is lowest in the middle of each swing.
                        let y = tall * (0.12 + 0.18 * luck(4) + 0.42 * u) + tall.min(200.0) * 0.045 * (2.0 * a).cos();
                        (w * (0.12 + 0.76 * side) + w.min(300.0) * 0.10 * a.sin(), y, 90.0 * way - 38.0 * a.sin())
                    }
                    Fall::Scatter => {
                        // Towards the middle of the sheet, in a fan.
                        let to = (h / 2.0 - from.1).atan2(w / 2.0 - from.0) + (side - 0.5) * 2.1;
                        let far = (0.35 + 0.35 * luck(4)) * out;
                        (from.0 + to.cos() * far * w.min(460.0), from.1 + to.sin() * far * tall + tall * 0.12 * u * u, turned + way * 220.0 * out)
                    }
                    Fall::Whirl => {
                        let a = side * TAU + way * TAU * (0.15 * u + 0.75 * soft);
                        let r = (1.0 - 0.55 * u) * (0.75 + 0.25 * luck(4));
                        (w * 0.5 + w.min(420.0) * 0.36 * r * a.cos(), tall * (0.42 + 0.12 * u) + tall * 0.32 * r * a.sin(), turned + a.to_degrees())
                    }
                    Fall::Settle => {
                        let down = (u / (0.55 + 0.2 * luck(4))).min(1.0);
                        let (foot, high) = (h - 9.0 - 5.0 * luck(5), (h * 0.7).min(230.0) * (0.7 + 0.3 * luck(6)));
                        let sway = 14.0 * (1.0 - down) * (u * 7.0 + phase).sin();
                        (w * (0.08 + 0.84 * side) + sway + 8.0 * way * down, foot - high * (1.0 - down.powf(1.5)), 90.0 * way + (turned - 180.0) * (1.0 - down))
                    }
                };
                Pose { at: u, x: x.clamp(edge, (w - edge).max(edge)), y: y.clamp(edge, (h - edge).max(edge)), turn }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PANE: (f32, f32) = (360.0, 72.0);
    const SHEET: (f32, f32) = (384.0, 420.0);

    #[test]
    fn six_panes_at_once_are_calm_and_none_is_like_another() {
        let (now, mut t) = (Instant::now(), Turns::default());
        let all: Vec<_> = (0..6).map(|i| t.next(now + Duration::from_millis(i), PANE)).collect();
        let some: Vec<_> = all.iter().filter(|c| c.pieces > 0).collect();
        assert!(some.len() == 3 && all.iter().map(|c| c.pieces).sum::<usize>() <= 8, "{all:?}");
        for (i, a) in some.iter().enumerate() {
            assert!(some[..i].iter().all(|b| a.fall != b.fall && a.after != b.after), "{all:?}");
        }
    }
    #[test]
    fn one_after_another_each_way_has_its_turn() {
        let (now, mut t) = (Instant::now(), Turns::default());
        let all: Vec<_> = (0..12).map(|i| t.next(now + Duration::from_secs(i), SHEET)).collect();
        assert!(all.windows(6).all(|six| Fall::ALL.iter().all(|f| six.iter().any(|c| c.fall == *f))));
        assert!(all.iter().all(|c| c.pieces >= 2 && c.pieces <= MOST && c.after.is_zero()));
        // The same way again, and still not the same.
        assert!(all[0].fall == all[6].fall && all[0].path(0, SHEET, (0.0, 0.0)) != all[6].path(0, SHEET, (0.0, 0.0)));
    }
    /// Nothing leaves its sheet, jumps or stands still.
    #[test]
    fn they_stay_on_their_sheet_and_move_softly() {
        for seed in 0..60 {
            for (size, pieces) in [(PANE, 2), (SHEET, MOST), ((900.0, 620.0), MOST), ((120.0, 40.0), 2)] {
                let c = Cast { fall: Fall::ALL[seed as usize % 6], pieces, after: Duration::ZERO, seed };
                for i in 0..pieces {
                    let p = c.path(i, size, (size.0, 0.0));
                    assert!(p[0].at == 0.0 && p[STEPS].at == 1.0);
                    assert!(p.iter().all(|p| p.x >= 0.0 && p.x <= size.0 && p.y >= 0.0 && p.y <= size.1), "{c:?} {size:?} {p:?}");
                    let step = |w: &[Pose]| (w[1].x - w[0].x).hypot(w[1].y - w[0].y);
                    let (most, way) = (p.windows(2).map(step).fold(0.0, f32::max), p.windows(2).map(step).sum::<f32>());
                    assert!(most < 75.0 && way > 8.0, "{c:?} {size:?} {most} {way}");
                }
            }
        }
    }
}
