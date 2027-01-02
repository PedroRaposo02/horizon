//! The looks, and which goes with a set of wallpapers.
use super::*;
use vitral_core::sets::Set;

pub(super) fn skins(on: Skin, put: impl Fn(&mut Config, Skin) + Clone + 'static) -> Vec<Pick<'static>> {
    let name = |s: Skin| match s {
        Skin::Orbit => tr("Orbit"),
        Skin::Cockpit => tr("Cockpit"),
        Skin::Eclipse => tr("Eclipse"),
        Skin::Seasons => tr("Seasons"),
    };
    let one = |s: &Skin| {
        let (s, put) = (*s, put.clone());
        (name(s), s == on, Rc::new(move |c: &mut Config| put(c, s)) as Change)
    };
    Skin::ALL.iter().map(one).collect()
}
pub(super) fn rows(l: &mut List) {
    let look = &l.ui.st.cfg.look;
    let sub = tr("Wallpapers belong to sets. One of another set brings the look of that set with it.");
    l.parent(tr("The look follows the wallpapers"), sub, look.follow, |c| c.look.follow_sets(!c.look.follow), |l| {
        for s in Set::ALL {
            let (title, sub) = match s {
                Set::Space => (tr("Space"), tr("Black holes, stars and nebulas")),
                Set::Seasons => (tr("Seasons"), tr("Spring, summer, autumn and winter")),
                Set::Other => (tr("Other"), tr("Everything that is neither")),
            };
            let on = look.sets.get(s).map_or(Skin::default(), |w| w.look);
            l.pick(title, sub, &skins(on, move |c, k| c.look.dress(*s, k)));
        }
    });
}
