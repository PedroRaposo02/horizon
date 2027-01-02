//! When the wallpaper stands still: while the PC is streamed to another device, and while nobody is there.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Calm {
    /// While Rubylight shows the desktop on a display of its own.
    pub stream: bool,
    /// After so many minutes without input; 0: never.
    pub idle: u32,
}
impl Default for Calm {
    fn default() -> Self {
        Calm { stream: true, idle: 5 }
    }
}

/// A new wallpaper, or one on a new display, comes out of the dark first. Until then it has to move, in seconds.
pub const HOLD: u64 = 12;
/// How often to try again while the wallpaper stands still for a reason that is not ours, in seconds.
pub const AGAIN: u64 = 120;
/// How often to look at a controller that is there, while nobody is, in seconds: it does not say when it is touched.
pub const PAD: u64 = 2;

/// How things are. Times in seconds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    pub streams: bool,
    pub idle: u64,
    /// How much of `HOLD` is left.
    pub hold: u64,
    /// The wallpaper stands still because of us.
    pub still: bool,
    /// A controller is there.
    pub pad: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Verdict {
    pub still: bool,
    /// The first input ends it.
    pub listen: bool,
    /// Look again in so many seconds. `None`: only when something happens.
    pub again: Option<u64>,
}
impl Calm {
    pub fn judge(&self, n: Now) -> Verdict {
        if *self == (Calm { stream: false, idle: 0 }) {
            return Verdict { still: false, listen: false, again: None };
        }
        if n.hold > 0 {
            return Verdict { still: false, listen: false, again: Some(n.hold) };
        }
        let limit = self.idle as u64 * 60;
        let streams = self.stream && n.streams;
        let alone = limit > 0 && n.idle >= limit;
        let still = streams || alone;
        let listen = alone && !streams;
        let again = match still {
            true if listen && n.pad => Some(PAD),
            true => (!n.still).then_some(AGAIN),
            false => (limit > 0).then(|| limit - n.idle),
        };
        Verdict { still, listen, again }
    }
}
/// The name Windows has for the graphics card of a display: is it that of Rubylight?
pub fn streams(card: &str) -> bool {
    card.to_lowercase().contains("rubylight")
}

#[cfg(test)]
mod tests {
    use super::*;
    const BOTH: Calm = Calm { stream: true, idle: 5 };

    #[test]
    fn stands_still_when_nobody_is_there() {
        let v = |idle| BOTH.judge(Now { idle, ..Now::default() });
        assert_eq!(v(0), Verdict { still: false, listen: false, again: Some(300) });
        assert_eq!(v(299).again, Some(1), "one timer, for the moment it is due");
        assert_eq!(v(300), Verdict { still: true, listen: true, again: Some(AGAIN) });
        let done = Now { idle: 900, still: true, ..Now::default() };
        assert_eq!(BOTH.judge(done).again, None, "then the input says so");
        assert_eq!(BOTH.judge(Now { pad: true, ..done }).again, Some(PAD));
        assert!(!Calm { idle: 0, ..BOTH }.judge(done).still);
    }
    #[test]
    fn stands_still_while_streaming_whoever_is_there() {
        let n = Now { streams: true, still: true, ..Now::default() };
        assert_eq!(BOTH.judge(n), Verdict { still: true, listen: false, again: None });
        // An input does not end it, and the end of the stream does not while nobody is there.
        assert!(BOTH.judge(Now { idle: 900, ..n }).still && BOTH.judge(Now { idle: 900, streams: false, ..n }).still);
        assert!(!Calm { stream: false, ..BOTH }.judge(n).still);
    }
    #[test]
    fn a_new_wallpaper_comes_out_first() {
        let n = Now { streams: true, idle: 900, hold: 7, ..Now::default() };
        assert_eq!(BOTH.judge(n), Verdict { still: false, listen: false, again: Some(7) });
        assert_eq!(Calm { stream: false, idle: 0 }.judge(n).again, None, "nothing to wait for");
    }
    #[test]
    fn knows_the_display_of_rubylight() {
        assert!(streams("Rubylight Virtual Display"));
        assert!(!streams("Parsec Virtual Display Adapter") && !streams("NVIDIA GeForce GTX 1650 Ti"));
    }
}
