//! Ctrl and the left button, in the dock and in the switcher: that window fills the screen that the mouse is on,
//! or goes back to its place if it does that already.
use crate::app::{App, Tick};
use crate::state::Act;
use crate::surface::{Poke, STEP};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use vitral_platform::{tiles, util, wins};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// Programs that need longer than this open as they like.
const PATIENCE: u64 = 20_000;

/// The right Alt comes with a left Ctrl that nobody presses.
fn means(left: bool, right: bool, signs: bool) -> bool {
    right || left && !signs
}
pub fn held() -> bool {
    let down = |k: VIRTUAL_KEY| unsafe { GetAsyncKeyState(k.0 as i32) } < 0;
    means(down(VK_LCONTROL), down(VK_RCONTROL), down(VK_RMENU))
}
static PRESSED: AtomicBool = AtomicBool::new(false);
pub fn press() {
    PRESSED.store(held(), Relaxed);
}
/// Whether Ctrl was down when the button went down, or is now that it goes up.
pub fn release() -> bool {
    PRESSED.swap(false, Relaxed) || held()
}

/// A program that was started for this.
pub struct Coming {
    id: String,
    /// The windows that were open then.
    known: Vec<isize>,
    at: (i32, i32),
}
impl Coming {
    fn is(&self, w: &wins::Win, owner: Option<&String>) -> bool {
        owner == Some(&self.id) && !w.minimized && !self.known.contains(&w.hwnd)
    }
}

impl App {
    /// `false`: for this it means nothing.
    pub fn big_click(&mut self, act: &Act) -> bool {
        match act {
            Act::Window(h) => {
                self.close(false);
                self.make_big(*h);
            }
            Act::App(id) => self.big_app(id),
            _ => return false,
        }
        true
    }
    pub fn make_big(&self, h: isize) {
        // Our own window changes screens in its own way.
        let at = (!self.st.is_own(h)).then(util::cursor);
        // Behind another one it comes forward first.
        tiles::widen(h, at, false, self.st.active == h);
    }
    fn big_app(&mut self, id: &str) {
        // On whatever screen it is.
        let all: Vec<isize> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd).is_some_and(|o| o == id)).map(|w| w.hwnd).collect();
        if let Some(h) = vitral_core::tasks::to_show(&all, self.st.active) {
            self.close(false);
            self.poke(id, Poke::Hop(STEP));
            return self.make_big(h);
        }
        self.coming = Some(Coming { id: id.into(), known: self.st.wins.iter().map(|w| w.hwnd).collect(), at: util::cursor() });
        self.later(Tick::Coming, PATIENCE);
        self.launch(id.into(), false);
    }
    /// The windows are known anew: is the one that was waited for among them?
    pub fn came(&mut self) {
        let Some(c) = &self.coming else { return };
        // A picture shown while a program loads cannot be maximised; its window comes after it.
        let Some(w) = self.st.wins.iter().find(|w| c.is(w, self.st.owner.get(&w.hwnd)) && wins::can_maximise(w.hwnd)) else { return };
        // Games are about to choose their own place and size.
        if !wins::listed_game(&w.exe.to_lowercase()) {
            tiles::widen(w.hwnd, Some(c.at), true, false);
        }
        self.coming = None;
        self.cancel(Tick::Coming);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_right_alt_is_no_ctrl() {
        assert!(means(true, false, false) && means(false, true, false) && means(false, true, true));
        assert!(!means(true, false, true) && !means(false, false, false));
    }
    #[test]
    fn only_a_new_window_of_that_program_was_waited_for() {
        let c = Coming { id: "code".into(), known: vec![1], at: (0, 0) };
        let w = |hwnd, minimized| wins::Win { hwnd, title: "Window".into(), aumid: String::new(), exe: String::new(), pid: 1, minimized, monitor: 0 };
        let (code, other) = ("code".to_string(), "mail".to_string());
        assert!(c.is(&w(2, false), Some(&code)));
        assert!(!c.is(&w(1, false), Some(&code)), "it was open before");
        assert!(!c.is(&w(2, true), Some(&code)));
        assert!(!c.is(&w(2, false), Some(&other)) && !c.is(&w(2, false), None));
    }
}
