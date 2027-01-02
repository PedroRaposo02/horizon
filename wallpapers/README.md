# Horizon wallpapers

34 moving wallpapers for Wallpaper Engine and Horizon's picker: Black Hole, Violet Nebula, Blue Galaxy, Aurora, Crimson Pillars, Dying Red Star, Red Quasar, Star Birth, Supernova Remnant, Ringed Giant, Comet, Broken Moon (`shatter`), Silver Rings (`silver`), Ivory (`ivory-girl`) and Eclipse (`eclipse-swords`). For the seasons, each as `-day` and `-night`: `spring`, `summer`, `autumn`, `winter` and `spring-vista`, `summer-vista`, `autumn-vista`, `winter-vista`. Others: `cat`, `dragon`, `thread`. Open any `ready\horizon-*\index.html` in a browser to look at one.

## How it works, and why it is light

The heavy work is done once, beforehand, and not on your PC all the time:

- `bake/` has the real scenes: light bent by the hole, gas and clouds as volumes. `bake/bake.py` paints pictures and maps from them (slow, minutes for each), `bake/pack.py` puts those into `src/data/<name>.js`.
- `src/engine.js` and `src/scenes/<name>.js` are what runs: one pass over the screen that reads those pictures a few times. In the black hole a map says how the gas moves, so it really streams between two pictures and does not just fade. The galaxy is eight pictures of a thick disk, each turned on in its own plane until the next one takes over. The nebula and the pillars have a map of depth. The ringed giant is worked out on the spot: a ball, a map of its clouds and one line of numbers for the rings.

Everything comes from this code. There are no pictures from anywhere else.

## Two displays

Each display runs its own copy of the page. **Display** in the settings of the wallpaper is Automatic: what lies left of the main display is the laptop, anything else is the main one, and with no other display it is Single. Main, Left laptop and Single set it by hand.

- The sizes of the displays and the gap are in `DESK`, at the top of `src/engine.js`, in millimetres. The laptop's pictures were painted for the place it has now, with a small margin. If it moves by more than about 4 mm, change `LEFT` in `bake/bake.py` and `PAINTED` in `src/engine.js`, and bake its parts again (`LEFT=1`).
- Both copies take the time from the clock, so they show the same moment. Speed has to be the same on both.
- With two displays nothing follows the pointer, because only one copy would know where it is.
- `?display=main` and `?display=left` in the address choose one in a browser. `&grid=1` draws millimetres and one straight line that must run on across the gap.
- `data.js` is for Main and Single, `data-left.js` for the laptop, `data-two.js` for what joins them (empty in the ten newer ones: there one scene simply goes on over both displays). Each copy loads only its own.

## What moves

`src/engine.js`: `flicker` (stars), `sliding` (the starfield drifts), `motes` (dust close by), `meteor` (`T` is the time between two), `stream` (what joins the displays). The rest is in each scene: heat in the black hole, light from the newborn star, curtains that sway, stars that explode in the galaxy, flares on the red star, the silver rings that leave their star, planets that run in the gaps of the disk, moons and lightning at the ringed giant.

## Changing things

- Movement, twinkling, how the view sways: `src/scenes/<name>.js`, then `node build.mjs`.
- What it looks like (shape, colours, camera): `bake/scenes/<name>.js`, then bake and pack again, then build. Needs Python with `playwright numpy scipy pillow`:

```
python bake/bake.py blackhole flow
python bake/bake.py blackhole sky
python bake/bake.py blackhole gas 0 8
python bake/pack.py blackhole
```

nebula: `flow`, `gas`, `sky`. aurora: `all 0 6`. For the galaxy and the seven newer ones `bash bake/all.sh <name>` does every step, the laptop's part included. `SAMPLES` sets how clean the pictures get (56 for the newer ones). For a quick look: `DRAFT=1 SIZE=1280x720 SAMPLES=10`. Comet, Broken Moon, Ivory, Eclipse, the seasons and the others came painted: their `bake/scenes/` files are not here, so only their movement can be changed. Silver Rings took the place of the pulsar and has its pictures (`bake/scenes/pulsar.js`); its `wind` is painted with `jets=0` in the address.

- Titles and the colours for the UI: `src/list.json`. `ready/` is built, never edit it by hand.
- For the laptop's parts set `LEFT=1` first. The small worlds and the streams: `extras 10` to `13` (`SIZE=512x512`) and `20` to `23` (`SIZE=2048x512`).
- In the address: `?fps=60`, `?scale=0.5`.

- `build.mjs` also paints `cover-main.jpg`, `cover-left.jpg` and `cover-single.jpg` (for one display) with the page itself, in Chrome or Edge without a window: the picker shows them until Wallpaper Engine has read the page. Without a browser it builds without covers.

**Horizon does not list a wallpaper without `previews/<name>.jpg`.**

## One picture over both displays

1. Save a wide picture as `wide\name.png` or `.jpg` (`-` and small letters). 2.86 : 1, best 5364 x 1876 or larger.
2. `node wide.mjs name` writes `ready\horizon-name-wide`. Without a name it builds all.
3. Open its `index.html?display=all` in a browser: both displays, small, in their real sizes. `&align=top` and `&reveal=0` try the settings.
4. In Wallpaper Engine, open it on each display. Each one finds its own part. If one shows the wrong part, set "This display is" there.

`desk.json` is the desk, from left to right: the size of each picture in millimetres, its pixels, its position (`x`) and scaling in Windows, and the `gap` between the pictures. `align` says what touches: `bottom`, `top`, `center`, or `windows` for equal parts without real sizes. `reveal` false: it is there at once. Build again after a change.

Title and colours are taken from the picture. To choose them, write `wide\name.json`: `{ "title": "...", "accent": "#f0a24c", "second": "#7f9fd8", "surface": "#170e08" }`, any of them.

**Sets.** A wallpaper says where it belongs in its `vitral.json`: `"set": "space"`, `"seasons"` or `"other"` (everything else), and for the seasons `"mood": "spring"`, `"summer"`, `"autumn"` or `"winter"` (without one, the season of today). Horizon puts on the look of a set when its first wallpaper comes onto the desktop: Settings, Appearance. For the painted ones it is written in `src\list.json`, for a picture in `wide\name.json`: `{ "set": "seasons", "mood": "spring" }`. Any other project of Wallpaper Engine can have a `vitral.json` too; only `accent` is needed beside it if the colour is to be exact. Horizon's picker shows only projects in folders named `horizon-...` that say their set.

**Made by somebody else.** `kit/BRIEF.md` says all that is needed to make a moving wallpaper for this player: the two displays, the shader, the pictures, the limits and the files to return. `kit/look.html?w=<folder>` beside finished folders shows both displays at once. A kit to send is these two, `ready/horizon-ivory-girl` as `example-good`, `ready/horizon-spring-vista-day` as `example-stale`, and the wide pictures in `pictures/`. What comes back goes into `src/scenes`, `src/data` (three files), `previews` and `src/list.json`; then `node build.mjs <name>`.

It appears once from the left, over both displays, and then nothing runs. Both start on the same tick of the clock, so it can take up to three seconds to begin. Building needs Edge or Chrome, which reads the picture without a window.
