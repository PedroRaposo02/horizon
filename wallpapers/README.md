# Event Horizon wallpapers

Six moving black holes for Wallpaper Engine and Vitral's picker. Open any `ready\horizon-*\index.html` in a browser to look at one.

- `src/engine.js`: the renderer, shared by all. `src/scenes.json`: the numbers of each one. `previews/`: the small pictures for the picker.
- `node build.mjs` builds all, `node build.mjs ember` one. `install.ps1` copies them to Wallpaper Engine, `install.ps1 -Remove` takes them away.

## A new one

1. Copy an entry in `scenes.json`, give it another name (`-` and small letters) and change its numbers.
2. `node build.mjs name`, then open its `index.html`. `?t=90` starts at another moment, `?fps=60` and `?scale=1` change speed and sharpness.
3. Save a square picture of it as `previews/name.jpg`, 512 x 512, and build again. **Vitral does not list a wallpaper without one.**
4. `install.ps1`.

## The numbers

| Name | What it does |
|---|---|
| `tilt` | From where we look: 0 is the edge of the disk, 90 straight from above |
| `roll`, `x`, `y` | Turn it, and move it on the screen (0 is the middle, 1 a whole screen height) |
| `distance`, `fov` | How far away, and how wide the view is |
| `inner`, `outer`, `thickness` | The disk. The horizon is at 1; below about 2.4 inside looks wrong |
| `density`, `streaks`, `clumps`, `gaps` | Full or thin, threads, torn patches, rings with space between them |
| `spiral` | In steps of 0.25. Other values are rounded, or there would be a seam |
| `spin`, `beaming` | Speed, and how much brighter the side is that comes towards us |
| `ramp` | Four colours from cold to hot |
| `stars`, `starTint`, `nebula`, `nebulaA`, `nebulaB` | The sky |
| `jets`, `jetColor`, `planet`, `planetColor` | Extras, 0 is off |
| `exposure`, `glow`, `bloom` | Light |

`theme` is for the fork: it becomes `vitral.json`, the exact colours of the UI. Vitral without our changes ignores it and guesses.

## Why it is light

The path of light around the hole is worked out once and kept in textures. Each frame only looks it up and moves gas and stars. Changing the size of the window or Quality works it out again, so expect a short hitch then. It keeps to Wallpaper Engine's fps limit and stops while paused.

The textures take roughly 85 MB of graphics memory at 1080p and Balanced (an estimate from their sizes).
