//! The looks side by side, under Win+Shift+T: what its keys do. How it is drawn is in `views/themes`.
use crate::app::App;
use crate::state::*;
use crate::ui::Role;
use crate::views::topic;
use vitral_core::config::Skin;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

#[derive(Debug, PartialEq)]
enum Press {
    /// Only the choice moves.
    To(usize),
    Wear(Skin),
}
fn press(k: VIRTUAL_KEY, shift: bool, at: usize) -> Option<Press> {
    let n = Skin::ALL.len();
    let nth = |i: usize| Skin::ALL.get(i).map(|s| Press::Wear(*s));
    match k {
        VK_LEFT => Some(Press::To((at + n - 1) % n)),
        VK_TAB if shift => Some(Press::To((at + n - 1) % n)),
        VK_RIGHT | VK_TAB => Some(Press::To((at + 1) % n)),
        VK_RETURN => nth(at),
        VIRTUAL_KEY(d @ 0x31..=0x39) => nth(d as usize - 0x31),
        VIRTUAL_KEY(d @ 0x61..=0x69) => nth(d as usize - 0x61),
        _ => None,
    }
}

impl App {
    /// The keyboard among the looks; `false` when the key means nothing there.
    pub fn themes_key(&mut self, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool {
        if ctrl || self.panel() != Some(&What::Themes) || self.shown.menu.is_some() {
            return false;
        }
        match k {
            // The switch below the looks, and back to them.
            VK_DOWN => {
                let Some((n, slot)) = self.front() else { return false };
                let place = self.screens[n].surface(slot).and_then(|s| s.page.order().into_iter().find(|p| s.page.spot(*p).is_some_and(|s| matches!(s.role, Role::Toggle(_)))));
                self.show_focus(place.map(|p| (self.screens[n].input, slot, p)));
                return true;
            }
            VK_UP => {
                self.show_focus(None);
                return true;
            }
            VK_RETURN if self.focus.is_some() => return false,
            _ => {}
        }
        match press(k, shift, self.st.selected) {
            Some(Press::To(i)) => {
                self.show_focus(None);
                self.st.selected = i;
                self.dirty |= topic::VIEW;
            }
            Some(Press::Wear(s)) => self.wear_look(s),
            None => return false,
        }
        true
    }
    pub fn wear_look(&mut self, s: Skin) {
        self.close(true);
        // The one that is on keeps what was changed in it by hand.
        if s != self.st.cfg.look.skin {
            self.set(|c| s.put_on(&mut c.look));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_choice_goes_round_and_numbers_choose_at_once() {
        let last = Skin::ALL.len() - 1;
        assert_eq!((press(VK_RIGHT, false, 0), press(VK_TAB, false, 1)), (Some(Press::To(1)), Some(Press::To(2))));
        assert_eq!((press(VK_RIGHT, false, last), press(VK_TAB, false, last)), (Some(Press::To(0)), Some(Press::To(0))));
        assert_eq!((press(VK_LEFT, false, 0), press(VK_TAB, true, 0), press(VK_TAB, true, last)), (Some(Press::To(last)), Some(Press::To(last)), Some(Press::To(last - 1))));
        for (i, s) in Skin::ALL.iter().enumerate() {
            let on = Some(Press::Wear(*s));
            assert_eq!((press(VK_RETURN, false, i), press(VIRTUAL_KEY(0x31 + i as u16), false, 0), press(VIRTUAL_KEY(0x61 + i as u16), false, 0)), (Some(Press::Wear(*s)), on, Some(Press::Wear(*s))));
        }
        for k in [0x30, 0x31 + Skin::ALL.len() as u16, 0x60, 0x41] {
            assert_eq!(press(VIRTUAL_KEY(k), false, 0), None, "{k:x}");
        }
    }
}
