# Glint in the looks of Horizon

[Glint](https://github.com/shadijhade/glint) is a file explorer in Rust (MIT), a program of its own. Here are themes for it, as Horizon has them for Flow Launcher in `flow/`. Written for Glint 1.3.2 from its documentation and source; the drawings are our own.

- `themes/horizon-orbit.json`: Orbit, dark only.

**Put it on.** In Glint: Settings, Themes, Your themes, *Somebody's theme*, **Import**, and choose the file. That puts it on too. Without a theme: the same page has Glint's own.

**The colour.** `accent` is what Horizon makes of the wallpaper `horizon-thread` (`#ef3c46`, in `Palette::new`: `#ff8581`). It does not follow the wallpaper yet: for another one, change that line and import again. The drawings take their colours from the theme (`@accent`, and `@second`, which is the colour of `folder`).

Nothing in it moves. Text, accent and the colours of files have at least 4.5:1 on every ground, worked out from the plain colours of the theme, not measured on the screen.
