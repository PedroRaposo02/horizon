# Horizon: design

Written 30 December 2026 with Pedro, against Vitral 2.3.3 (commit `6df56be`). Facts about the code were read from that commit. Check them again if upstream has moved.

## Why

Pedro saw a black hole simulation and wants his Windows to feel like that: riced like Hyprland, dynamic and beautiful, clean opaque glass, not heavy, and still able to do everything Windows does. An earlier attempt with Komorebi and YASB was never finished and ended as a mess. So this is one program and one set of wallpapers, built in stages that each work alone.

## Decided by Pedro

- A personal fork of Vitral, because he wants control and easy changes.
- Moving wallpapers for Vitral's own picker, different from each other in shape and in colour.
- Changing the wallpaper changes the colours of the whole UI.
- The clean, opaque glass look of Vitral's screenshots.
- Built with Claude Code from these files.
- It has to work on several displays. He has two.
- The six wallpapers are only themes. Everything has to work with any other wallpaper too.
- One wallpaper across both displays, in their real sizes and positions, and the picker's animation running over both.
- The UI itself has to feel like space, not only the wallpaper. Vitral as it comes is "very basic" to him (30 December 2026).
- The corners of the UI and of the tiled windows have to match: round islands over hard-edged windows look wrong.
- The name is Horizon everywhere he sees one. He does not like "Vitral".
- Different looks to choose from in Settings.
- He would love tiling with the feel of Hyprland. How is still open, see "Tiling".

## Goals

1. Pick a wallpaper, and within a second or two the desktop has moved smoothly to its colours.
2. Changing the look takes one text file and no build.
3. Upstream's updates can still be merged.
4. Idle desktop: wallpaper and shell together under about 15% of the GTX 1650 Ti, and nearly nothing in a full-screen game. The number is a target, not a measurement.
5. Everything holds on every display: each stage is tried on both, also with one unplugged and plugged in again.

## Not now

A lock screen, publishing the fork, other computers. **It has failed if** it is heavy, if it breaks games, or if he stops changing it because that is too much work.

## What exists already

**In this package, finished:** six wallpapers in `wallpapers/`: Ember (gold), Abyss (blue), Nocturne (violet, with jets), Verdigris (green, ringed, close up), Eclipse (red, over a planet), Ivory (warm white, from above). One WebGL2 renderer, one set of numbers per wallpaper.

Checked on Linux with software rendering: all six draw, move, resize, pause and take their settings without errors, and Vitral's own `Live::read` accepts them. **Not checked:** Windows, Wallpaper Engine itself, and speed on the real graphics card.

**In Vitral, already working:** the picker lists projects from `wallpaper_engine\projects\myprojects`, plays them through Wallpaper Engine and takes a colour. So goal 1 mostly works before any change to the code.

**What is missing:**

- The colour is guessed. The picker sends one from the small preview, then `jobs::wallpaper` reads the screen and may send another. With Vitral's own code Ember comes out salmon (`#e66c41`) and not gold, and Ivory sand (`#d3b370`) and not near-white.
- There is one seed colour. Everything else is derived from its hue.
- The colours jump. `App::restyle` rebuilds every surface at once.
- Changes by hand to `config.toml` are only read at the start, and the program writes that file itself.

## Approaches considered

| | For | Against |
|---|---|---|
| Vitral as it is, plus wallpapers | Nothing to maintain | No exact colours, only its own settings |
| **A fork of Vitral (chosen)** | Full control, the glass exists | Rust, merging upstream |
| A new shell in Tauri | A stack he knows | Months, heavier, that glass is hard in a web view |

## Design

### Exact colours: `vitral.json`

A wallpaper may have a `vitral.json` beside its `project.json`. The six have one:

```json
{ "accent": "#f2a65a", "second": "#7fa8e8", "surface": "#17100b" }
```

- `accent`: the seed. Required. `second`: a companion for rings, graphs and the music bar. `surface`: the body of the glass. Both optional.
- A missing file, a wrong one or an invalid colour means the guess, as today. It is a separate file because Wallpaper Engine may rewrite `project.json`.
- It has to win on every path: the colour the picker sends early, the reading of the screen afterwards, a change made in Wallpaper Engine itself (`wallpaper::keep`), and a restart.
- A colour that the user fixed in Settings still wins over everything.

### Smooth change

From the old colours to the new over about 600 ms, in OKLCH so that it does not pass through grey. `restyle` is expensive, so calling it on every frame is probably wrong. Measure it first. Then either a few steps, or animate only the brushes that hold colours. If Windows' animations are off, it jumps.

### `theme.toml`: the file to play with

In the data folder, beside `config.toml`. Only Pedro writes it; the program only reads it, and applies it as soon as it is saved. Anything missing keeps Vitral's own value. A mistake keeps the last good look and shows a short message with the line.

First version (names are a proposal):

```toml
[glass]
kind = "live"        # liquid | live | wallpaper | solid
opacity = 0.6        # 0.3 clear, 0.95 nearly solid
rim = 1.0            # light along the edge
shadow = true

[shape]
roundness = 1.0      # times Vitral's own
gap = 1.0

[colour]
follow = "wallpaper" # or "#rrggbb"
second = true        # use the wallpaper's second colour
strength = 1.0       # how much colour the glass takes

[motion]
speed = 1.0
colour_ms = 600
```

Watch the folder with a notification from Windows, not by looking again and again.

### Which glass

Reported in stage 0, with `liquid`: Settings glitches with another window in front of it and the wallpaper behind, and is too transparent to read at 0.3. Likely cause, read from the code and not yet proven: `compose/src/liquid.rs` takes the picture of the whole screen without our own windows, so what lies in front of Settings is bent into its glass as well. Also, changes right under the glass are drawn at most every 80 ms (`ECHO`), slower than a wallpaper at 30 fps.

With `live` at 0.5 he saw no glitch, but no glass either, so that proves nothing about the cause.

Decided by Pedro: `liquid` everywhere, toned down, and without the white outline. So the glitch has to be repaired in the liquid glass itself. To try: where another window lies over Settings, the glass there keeps its last picture instead of taking in that window.

Seen in stage 0: with "Transparency effects" off in Windows every kind is one solid colour (`App::solid` in `shell/src/app.rs`). `live` at 0.6 did not look like glass to him over Ember; probably because blurred black under a dark tint is only dark.

`live` is frosted and blurred by Windows, the closest to the opaque look he asked for. Start with it at 0.6. The clear liquid kind redraws whenever something near it moves, which over a moving wallpaper is always. `wallpaper` uses one blurred still picture: the cheapest, but the glass does not move. Measure all three on his PC before settling.

### Several displays

What the code does today (read, not yet tried on his PC):

- A bar on each screen (`bar.all_screens`, on by default), with all apps or only its own (`bar.apps_on`).
- The picker plays the same wallpaper on every place Wallpaper Engine draws on (`wallpaper::play`).
- One colour for everything, read from the main screen (`jobs::wallpaper`). `walls::selected` only gives the file of the first place.

So with a different wallpaper on each display, both get the colours of one. First version: one theme, from the main display's wallpaper. Colours for each display would mean a palette for each surface: only if he misses it.

GPU numbers are measured with both displays on.

### One wallpaper across the displays

His displays, from what they report (EDID): laptop on the left, 344 x 194 mm; OMEN 27 on the right, main, 597 x 336 mm. Both 1920 x 1080, so a pixel on the OMEN is 1.74 times as large. A picture spread by pixels jumps in size at the border.

The desk is laid out in millimetres: the size of each display, the gap between the pictures (frames included) and how high one stands against the other. Windows knows the sizes, not the gap or the height: he sets those once. Each display then shows its own part.

| Wallpaper | Way | Real sizes |
|---|---|---|
| Picture | Cut one for each display, `IDesktopWallpaper::SetWallpaper` with its path (today `wallpaper::fill` gives all the same) | Yes |
| Ours (web) | Our renderer is told the layout and draws each display's part | Yes |
| Other animated ones | Wallpaper Engine's own stretching, by pixels. Its developer says it cannot take the size of the screens into account | No |

To try first: whether Wallpaper Engine's stretching can be switched on by a program, and whether one wide page or one page for each display is lighter and stays in step.

The picker (`shell/src/fan.rs`) is made for one `Monitor`. It would open at the outer left edge of the left display and the chosen picture would grow over both. The two have different scaling (125% and 100%).

It is a setting, and it comes before any change to Vitral: a setting of our own wallpapers in Wallpaper Engine first, then the picker and plain pictures in Vitral.

Scope, decided by Pedro: only the wallpaper and what belongs to the desktop goes across. Every program's window, and every panel, stays on its one display. The mouse is never touched: Little Big Mouse did that, and he stopped using it because games jumped to the other display in the middle of a session.

A display with something in full screen gets no animation from us, and its part of the wallpaper rests while the other goes on. He has Wallpaper Engine pause for each display on its own, and also while another program has the focus. Both stay as they are. One wide page may not be able to rest on one display only: that speaks for one page for each display, and the trial has to show it.

### Tiling

Vitral has none. It lists, moves and activates windows (`platform/src/wins.rs`), which is not a tiling engine.

| | For | Against |
|---|---|---|
| **A tiling program beside Horizon (proposed)**: GlazeWM or komorebi | Exists, handles the odd windows, no code to maintain | A second program; keys and bar space must not clash; his earlier try with Komorebi and YASB ended as a mess |
| Our own in the fork | One program, gaps and motion from `theme.toml` | Large: every program's windows behave differently. Harder to merge |

Horizon would be the only bar, which the earlier try did not have. Try it first, and only build our own if that falls short.

### The keyboard

His keyboard, a Keychron V3 ANSI with knob (USB 3434:0331), takes the wallpaper's colours. It runs his own firmware from Ripple Studio (`D:\Programming\Projects\RippleStudio`, `firmware/ripple.h`), which paints every key itself. So VIA's usual colour (`07 03 04`) is accepted and never seen: tried on 30 December 2026.

Read from its source, nothing sent yet. 32 bytes over HID, usage page FF60, usage 61:

- Byte 0 is 08 to read, 07 to show, 09 to save. Then 52, 03, a number that comes back in the answer, the profile 0 to 3, 16 values, and "LIVE" at byte 21. The answer has "RPL3" there.
- The 16 values: three colours as RGB (base, crest, trail), travel, trail length, brightness, crest width, waves, effect, and what Alt + Mic does.
- Showing (07) does not write to its memory. Saving (09) does, and Horizon never sends it.

So Horizon reads what is shown, changes only the nine colour bytes, and leaves the effect, the speeds and Alt + Mic as they are: surface or black as the base, accent as the crest, `second` as the trail. At the end it puts back what it read. Ripple Studio has to be disconnected meanwhile, since both would talk over the same channel; adjustments to it are possible. A setting, off unless switched on.

### Black hole touches

More than touches, since 30 December 2026: the theme of the whole UI. Whole directions are drawn first, each with tiled windows beside the islands, so that corners, gaps and borders are judged together. He picks one before any of it is built.

Drawn on 30 December 2026: Orbit (soft, no outline), Cockpit (nearly square, thin lines in the wallpaper's colour), Eclipse (black, small corners, light over one side). He wants all three in Settings, to change between whenever he likes, so a look is a named set of values (corners, gaps, glass, edge, clock, marker of the dock), and `theme.toml` changes single ones of them.

The white outline goes. He likes the music on the desktop and not the rest, because only that one is drawn without an edge: `Glass::bare` in `compose/src/glass.rs`, and `glow.w` in `liquid.hlsl`. The edge becomes one of the values of a look.

After the rest works, one at a time, and he picks: a thin glowing ring around the clock or the user button that fills with the minute or the CPU, a dock marker like a photon ring, a panel that opens as if it came out of the horizon, the disk running hotter with music or load (the wallpapers have a `heat` setting for that). Show him a sketch before building any of them.

## Risks

- **Wallpaper Engine pauses** when a window is maximised, depending on its settings. That is wanted.
- **Updates:** Vitral can update itself from upstream, which would replace the fork. It is off by default. Stage 3 makes sure.
- **Defender** may block an unsigned program. See `CLAUDE.md`.
- **The glass and the colours in a merge:** upstream changes these often. New files, few touched lines.
