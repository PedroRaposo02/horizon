# Horizon: stages

Each stage works alone and ends with Pedro trying it. Before a stage with code, read the files it names, write a short detailed plan (superpowers:writing-plans if it is there) and show it to him. Say so if the code is not as described here.

Pedro has two displays. Every stage is tried on both before it is done.

Order changed by Pedro on 30 December 2026: the wallpaper across both displays and tiling come before any change to Vitral.

Changed again the same day: the looks (stage 8), the shortcuts and the notification area come now, then tiling (stage 2).

Done ahead of their stage:

- [x] Orbit, Cockpit and Eclipse in Settings > Appearance, with corners, edges and refraction to set one by one (`core/src/skin.rs`, `shapes/src/skin.rs`, `shell/src/views/look.rs`). Pedro has not judged them yet.
- [x] Win + Ctrl + V opens the volume of each app. Tried only in tests: the try-out mode takes no keys.
- [ ] Which other Windows shortcuts he uses still work with the Windows taskbar hidden.
- [ ] The notification area with his own programs. The try-out mode has none, since the Windows taskbar keeps them.
- [x] Spotify goes before browsers and other players (`platform/src/media.rs`).

## Where we are (31 December 2026)

Turn everything on or off: "Horizon on-off" in the Start menu or Flow Launcher (`tiling/toggle.ps1`). Wallpaper Engine is left alone. The program that runs is `D:\Apps\Horizon\home\app\vitral-shell.exe`, its settings are in `D:\Apps\Horizon\home`. After a build, turn it off, run `setup\install.ps1` and turn it on. A copy of his settings is `setup/config.toml`; the README has the whole setup and pictures (`docs/horizon`), to be renewed when a look changes.

The tiling is our own build of GlazeWM (`D:\Apps\glazewm-horizon`, pull request 1480 and our changes, nothing committed there; the changes are kept here as `tiling/glazewm-horizon.patch`). It runs from `target\release`, is built with `cargo build --release --locked --target-dir target-next`, and the one before is in `last-good`. Horizon's own one before is `D:\Apps\Horizon\home\app\vitral-shell.last-good.exe`. Two of its animation tests wait a fixed time and may fail while the PC is busy: run them again.

Done, and Pedro has seen it: three looks, tiling, the four wallpapers over both displays, the picker with sharp covers, emptying the bin, frames around tiled windows, the toggle, Flow Launcher in the three looks, panels and the tray arrow that open in the way of the look, the menu of Windows left alone, the tray that opens at once, minimised windows that stay minimised, Flow Launcher with its own keys and folders written `D:/Apps`.

Done and tested, but not yet judged by Pedro:

- Eclipse's Alt+Tab with the light of every app (`4b162db`): better, he wants to come back to it later. Orbit's and Cockpit's are slow on the Intel display: 38 and 18 ms per picture.
- The outline no longer flashes: only Horizon's frames draw it now (`tiling/start.ps1`), not GlazeWM as well. Floating windows have none for that reason.
- Maximised (Alt+M) is one big tile in front of the others (Pedro: "pretty good", leave it as it is); Alt+F is real full screen.
- Windows glide in all directions, between displays, and when minimised and brought back.
- Open panels let a little less through (`ground` in `shell/src/surface.rs`, `large` in `compose/src/liquid.rs`).

To do, in this order:

- [x] Glass with a body: Drop (default), Slab, Cast and the flat one of before (`compose/src/body.hlsl`, `body.rs`, `look.body`). Pedro likes all three.
- [x] The Task Manager in the three looks (`shell/vendor/winrust/tasks/src/draw`). Pedro likes all three.
- [ ] The Task Manager extremely responsive: built (`shell/vendor/winrust/README.md`), most answers within 1 to 10 ms. Pedro has not tried it yet.
- [x] Eclipse's Alt+Tab: Fourth wall is the default, then Corona wheel, Totality and Rows of light (`core/src/scenes*`, `compose/src/scenes*`). Pedro tried them after the icons were mended that ended every scene when the look changed.
- [x] Seven more wallpapers, from Crimson Pillars to Star Birth (`wallpapers/src/list.json`).
- [x] The recycle bin in the dock shows whether it is empty. The Task Manager counts the Intel card once.
- [ ] Measure the scenes of Eclipse on the Intel display while nothing is being built: Totality seemed the heaviest, about 10 ms per picture against 6 for today's.
- [x] Sets of wallpapers: every set has its look, and a wallpaper of another set brings it (`core/src/sets.rs`, `shell/src/views/settings/sets.rs`, `wallpapers/README.md`).
- [x] The look Seasons with four moods (`shapes/src/season.rs`, `core/src/seasons.rs`, `compose/src/painter/ink.rs`, `compose/src/scenes/seasons.hlsl`, `shell/src/views/seasons.rs`, `shell/vendor/winrust/tasks/src/draw/seasons.rs`). On his desktop since 2 January 2027; the look follows the wallpaper there.
- [x] The theme picker on Win + Shift + T (`shell/src/themes.rs`, `shell/src/views/themes.rs`), and the wallpaper picker set by set with Tab (`shell/src/fan_sets.rs`).
- [x] Twenty wallpapers more: sixteen of the seasons, Eclipse, and the set "other" with Cat, Starlight Dragon and Red Thread.
- [ ] Better wallpapers for the seasons: these are flat pictures with particles, and Pedro finds them stale and soft. He has them remade with `wallpapers/kit/BRIEF.md`, Petal Canal first; then they are built here and take the place of the old ones. Petal Canal and Blossom Room are done, day and night; six scenes are left.
- [ ] The dock: what is around an open app moves with its icon, Eclipse and Cockpit mark open apps in their own way (`around` in `shell/src/views/look.rs`). Pedro has not judged it yet.
- [x] Vitral 2.4.0: merged. Its page about what is new took no clicks when it opened while the bar was made; mended in `win.rs`.
- [x] Vitral 2.4.2: merged, in two steps, because upstream renamed its crates (`smooth_*` is `vitral_*` now). Ours stayed: Win + Shift + F for the wallpapers, the signature of every program in the Task Manager, all looks. Frosted glass has no body of ours (`Look::body`).
- [x] Vitral 2.5.1: merged and tried by Pedro on 2 January 2027. His glass stays (Vitral's is a switch in Appearance), its tiling cannot be reached because GlazeWM does that, its tools are off until switched on.
- [x] Version 1.0.0, a setup that asks for the folder, updates from Pedro's repository and a workflow that builds releases.
- [ ] The first release is published, and an update from it to the next one works.
- [ ] Orbit's and Cockpit's Alt+Tab on the Intel display: the background at half size, as Eclipse does it.
- [ ] Measure the four wallpapers again while nothing is being built.
- [ ] More of each look: Start, volume and notifications.
- [ ] Orbit's and Cockpit's light mode; warm accents turn brown there.
- [ ] Wide films of Wallpaper Engine over both displays; only scenes work.
- [ ] Which other Windows shortcuts need a Horizon answer; are all tray icons there?
- [ ] Keyboard colours (RippleStudio): only looked into.
- [x] Lighter glass over moving wallpapers: tried and left out (branch `wip/lighter-glass`, b96714c). Processor 11.1% to 9.2% of one core, no difference on the graphics cards.

## Later (1 January 2027)

Pedro stopped here. Nothing of this starts without his word.

**The release:** 1.0.0 was tagged and never published. 1.1.0 took its place and is public since 2 January 2027. For the next one: the tag lets GitHub build a draft with the files, and Pedro publishes that draft instead of making a release by hand. Updates can only be tried with a second release.

**Pedro still has to try:** the faster Task Manager, the marks around open apps in the dock, Restart Horizon, shortcuts of his own, full-screen games.

**Ours, suggested order:** Orbit's and Cockpit's Alt+Tab on the Intel display; then the open points of the list above, and fewer pictures of the wallpaper while windows cover both displays, smooth colour changes (stage 5), `theme.toml` (stage 6), more light in Eclipse's Alt+Tab.

**A file explorer in Horizon's looks** (Pedro's wish, 2 January 2027): in Rust, all that Windows' explorer does, folders and Win+E open in it, a command of its own. He likes Glint (https://github.com/shadijhade/glint, MIT, Rust on GPUI): themes as files, `Glint.exe <folder>` and Win+E are there; while *Edit the file* is on (Settings, Themes) it follows `data\theme.json`, which Horizon could write; that has to be switched on again at every start, or by a small fork. Pedro tried the portable 1.3.2 (`D:\Apps\glint-try`) on 2 January and likes it; it has some problems he wants mended later (he has not said which). Next, when he says so: an Orbit theme, then following Horizon.

- [ ] Backburner: previews of Nextcloud photos that are not downloaded. Nextcloud registers a provider of previews with Windows (`CfApiShellExtensions.dll`) that asks the server. On 2 January it failed for every file in the folder, downloaded or not, after up to 10 s, while the VPN was off. First try it in Windows' explorer with the VPN on.

**Ideas from Vitral's issues** (https://github.com/1iFabi/vitral/issues; look first whether upstream has built them):

- [ ] #16 A resting screen: clock, music and wallpapers over both displays
- [ ] #13 Connect Bluetooth headphones from quick settings
- [ ] #11 Several saved bars: Work, Gaming, Presenting
- [ ] #8 An island that shows whether the microphone is muted
- [ ] #19 A wallpaper for the day and one for the night
- Maybe: #14 eject USB sticks, #15 hide private things on a shared screen, #10 corners that do something, #12 lyrics like a wheel, #9 a colour for each calendar
- Rather not: #17 a wallpaper for each screen, #18 a clock behind mountains

## Stage 0: it runs, with nothing changed

No code. This tells us whether the wallpapers are light enough and whether we like the shell.

- [x] `git remote -v`: `origin` is his fork, `upstream` is 1iFabi/vitral. On the branch `horizon`.
- [x] Rust and the MSVC build tools are there. If not, say what to install and wait.
- [x] Tests and the `fast` build pass, before any change. Note failures that were there already. (30 December 2026: 307 passed, none failed, 26 ignored by upstream because they need a desktop or are run by hand.)
- [x] `wallpapers\install.ps1`. All six show in Wallpaper Engine.
- [ ] With each playing: GPU use in Task Manager on the empty desktop, at 30 fps and Quality "Balanced". Write the numbers below.
- [x] Wallpaper Engine's performance settings: pause for full-screen programs.
- [ ] Vitral with `--home D:\Apps\Horizon\home --try`: Win + Shift + F takes no keys in this mode, so open the picker in Settings. Choosing a wallpaper in Wallpaper Engine itself does not change the colours in this mode either: `keep` is not running. Choose each of the six. The UI changes colour.
- [ ] Both displays: a bar on each, the wallpaper on each, panels open on the display where he clicks. Note what is wrong.
- [ ] GPU use with the glass kinds `live`, `wallpaper` and `liquid`.

**Done when** Pedro has seen it and the numbers are here:

| | Wallpaper alone | + live | + wallpaper | + liquid |
|---|---|---|---|---|
| GPU % (GTX, Ember, OMEN Full, laptop Balanced) | 14.9 | | | |

Readings on the GTX, busiest engine, average of 15 s, desktop in front, both displays at 1080p and 30 fps:

- 30 December 2026, Ember, the OMEN at Full and the laptop at Balanced (he keeps it like that): 14.9% in all. The pages took 8.8% (Full) and 4.2% (Balanced), Windows' own drawing 2%. The Intel graphics had 10.7%, all of it Windows' own drawing.

If the wallpaper alone is over 15%: Quality "Light" first, then fewer sheets of gas (`L` in the `disk` function of `engine.js`), before anything else.

Beside the stages, no code: draw two or three directions for a space themed UI together with tiled windows (corners, gaps, borders) and let him pick. Stage 2 takes its corners and gaps from it, stage 8 builds it.

## Stage 1: one wallpaper across both displays

Only in `wallpapers/`, no code of Vitral. A setting of our wallpapers in Wallpaper Engine, off unless switched on.

- [ ] A small trial first: one page for each display against one wide page. Do they stay in step, does one rest while the other goes on, what does each cost. Show him the numbers.
- [ ] The desk in millimetres in one small file: sizes read from the displays, the gap and the height set by him. With a check for a display that reports no size and for one unplugged.
- [ ] A setting "Across the displays" in each of our wallpapers. The hole may lie on either display or over the border.
- [ ] Other animated ones: Wallpaper Engine's own stretching, by pixels. Show him how it looks.
- [ ] A game or video in full screen on one display: its part of the wallpaper rests, the other display goes on. Measured.

**Done when** a straight line through both displays looks straight to him and nothing jumps in size at the border.

## Stage 2: tiling

GlazeWM is what we try first. Its settings are in `tiling/glazewm.yaml`; it is not installed yet. Its corners follow the look by hand for now. If he keeps it, Horizon writes them.

- [ ] Pedro chooses which tiling program to try. Nothing is installed without his yes.
- [ ] It runs on both displays: windows stay on their display, no key is taken twice, games and full screen are left alone.
- [ ] Gaps and how windows move, to his taste.
- [ ] Beside Vitral in its try-out mode: the bar keeps its space, the keys do not clash.
- [ ] After some days: keep it, or write a design for our own.

**Done when** he has used it for some days and decided.

## Stage 3: it is ours

- [ ] It never updates itself from upstream. `REPO` is in `core/src/release.rs`, the switch is `general.updates` in `core/src/config.rs`, the rest is in `shell/src/update.rs`. The smallest safe change; tests that name the repository follow.
- [ ] The name he sees is Horizon everywhere: `APP` in `core/src/lib.rs`, and the texts that spell it out. Names inside the code stay, for merging. About and `--version` say which version of Vitral it comes from, and the licence and credits stay.
- [ ] Settings can be read over any wallpaper, and does not glitch under another window (see "Which glass" in the design).
- [x] No white outline: every piece of glass like the music on the desktop (`Glass::bare`), and small pieces bend more (`liquid.hlsl`).
- [ ] A copy installed for daily use and one for trying things do not share settings.

**Done when** the tests pass and no path can fetch upstream's program.

## Stage 4: exact colours

- [ ] `vitral.json` read in `core`, in a new file, with tests: right, missing, broken, only `accent`, bad colour, very large file.
- [ ] `walls::Live` knows its theme, so that the picker (`fan.rs`, `take`) sends the exact colour at once.
- [ ] The reading of the screen (`jobs::wallpaper`) uses the theme of the project that Wallpaper Engine shows now, and only guesses without one. `platform/src/wallpaper.rs` already knows which project that is (`engine_set`).
- [ ] Two displays with different wallpapers: the main display's decides, whichever Wallpaper Engine lists first. With a test.
- [ ] It also holds after a change made in Wallpaper Engine itself and after a restart.
- [ ] `second` and `surface` reach the palette. Without them everything looks as before: a test compares `Palette::new` before and after.
- [ ] A colour fixed in Settings still wins.

**Done when** all six give their own colours, Ember is gold and Ivory nearly white, and a wallpaper without the file behaves as before.

## Stage 5: the colours move

- [ ] Measure how long `restyle` takes on his PC, with a panel open and closed.
- [ ] Choose the way (see the design) and show him the numbers.
- [ ] Mixing in OKLCH, the shorter way around, with a test that it does not go grey between two colours.
- [ ] A new change in the middle of one starts from what is on the screen.
- [ ] Nothing runs once it has arrived. With animations off it jumps.
- [ ] The keyboard goes along (see "The keyboard" in the design), in a new file in `platform`: a few steps at most for each change, never saved in it, put back at the end, and nothing breaks when it is unplugged.

**Done when** going from Ember to Abyss looks smooth to Pedro and the idle numbers of stage 0 have not moved.

## Stage 6: `theme.toml`

- [ ] Reading and checking in `core`, in a new file, with tests for every wrong kind of value.
- [ ] Applied at the start and as soon as the file is saved. Editors save in different ways (rename, write twice): wait for a short pause.
- [ ] A mistake keeps the last good look and says which line.
- [ ] Without the file, one is written with every option as a comment. Never write over his.
- [ ] A `docs/theme.md` with each option, in one line.

**Done when** he changes the opacity and the roundness in his editor and sees it on saving, with no build and no restart.

## Stage 7: the picker over both displays

- [ ] Pictures: cut for each display, from the same file of stage 1, with a switch in Settings.
- [ ] The picker opens at the outer left edge and the new wallpaper grows over both.
- [ ] Nothing of ours moves on a display with something in full screen.

**Done when** changing the wallpaper looks like one movement over both displays.

## Stage 8: black hole touches

- [ ] Orbit, Cockpit and Eclipse to choose from in Settings, changed at once and without a restart. One after the other, each works alone.
- [ ] Build that one, with a switch in `theme.toml`. Measure. Then ask about the next.

If it is the disk that follows music or load: Wallpaper Engine can be told a setting from the command line (`-control applyProperties`, https://help.wallpaperengine.io/en/functionality/cli.html). That starts a process each time, so only on real changes, every few seconds at most.

## Stage 9: every day

- [ ] The release build, installed with his yes, starting with Windows if he wants that.
- [ ] A day of normal use and one game. Fix what annoys him before anything new.
- [ ] A short note on how to go back: `--restore`, `--uninstall`, `install.ps1 -Remove`.
