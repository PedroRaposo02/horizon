//! The looks, and which goes with a set of wallpapers.
use super::*;
use crate::views::themes::{set_name, skin_name};
use vitral_core::sets::Set;

pub(super) fn skins(on: Skin, put: impl Fn(&mut Config, Skin) + Clone + 'static) -> Vec<Pick<'static>> {
    let one = |s: &Skin| {
        let (s, put) = (*s, put.clone());
        (skin_name(s), s == on, Rc::new(move |c: &mut Config| put(c, s)) as Change)
    };
    Skin::ALL.iter().map(one).collect()
}
pub(super) fn rows(l: &mut List) {
    let look = &l.ui.st.cfg.look;
    let sub = tr("Wallpapers belong to sets. One of another set brings the look of that set with it.");
    l.parent(tr("The look follows the wallpapers"), sub, look.follow, |c| c.look.follow_sets(!c.look.follow), |l| {
        for s in Set::ALL {
            let sub = match s {
                Set::Space => tr("Black holes, stars and nebulas"),
                Set::Seasons => tr("Spring, summer, autumn and winter"),
                Set::Other => tr("Everything that is neither"),
            };
            let on = look.sets.get(s).map_or(Skin::default(), |w| w.look);
            l.pick(set_name(*s), sub, &skins(on, move |c, k| c.look.dress(*s, k)));
        }
    });
}
