# Horizon: make these wallpapers come alive

Horizon is a personal desktop shell for Windows 11 (glass bar, dock, panels, Alt+Tab). Its wallpapers are small web pages that Wallpaper Engine shows behind everything. One scene runs across **two displays**: a laptop on the left and a bigger main display on the right.

## The problem
The season wallpapers are good pictures, but as wallpapers they are stale. All 16 use one shared script that puts petals, rain, snow or steam over **one flat picture**. The person, hair, clothes, curtains, branches and clouds never move. Open both to compare:

- `look.html?w=example-good`: the quality wanted. Sky, clouds, hair, dress and water are separate layers, and each moves in its own way.
- `look.html?w=example-stale`: one of those to fix.

`look.html` shows both displays as they stand on the desk. `&t=12.5` freezes one moment. Use a browser with WebGL2 (headless Chromium works; start it with `--allow-file-access-from-files`).

## What to make
Rebuild each scene from its picture in `pictures/` as a layered, living scene. Keep the composition, the character and the drawing style.

1. **Cut it into layers:** at least background, middle, person, hair, loose cloth, and foreground. Fill in what was hidden behind each layer, so that no hole or double edge shows when it moves. Soft, clean masks, no halos.
2. **Move the person gently:** breathing, hair strands and hems that follow the wind with a delay (roots fixed, tips move most), now and then a blink where the eyes are open. Faces, hands and feet must never warp.
3. **Move the world:** branches sway from where they grow, curtains billow, clouds drift, water has real waves and broken reflections, grass moves in gusts, rain has depth and splashes, snow has near and far flakes, steam curls, lamps glow and flicker a little.
4. **One wind:** everything in a scene answers the same gusts, a little later the further away it is.
5. **Depth:** near things move more than far ones. Particles pass behind and in front of things, never over a face.
6. **Night is its own scene:** the night pictures are mostly darker copies of the day. Give them their own light: moon, lamps, lit windows, reflections, fireflies, aurora.
7. **Calm:** it lies behind windows all day. No camera moves, no flashing, nothing that calls for attention.
8. **Sharp:** the pictures were enlarged; their real detail is about 1800 pixels across. Do not blur them further. Clean edges and lines where you can, and draw new things (petals, rain, light) at full resolution in the shader. Do not invent a new face.

### The scenes
Each has a `-day` and a `-night` version.

| Name | Title | What should live |
|---|---|---|
| `spring` | Spring Blossom Room | curtain, cherry branch, falling petals, her hair, light on the floor |
| `summer` | Summer Sea Breeze | sea and its glitter, curtain, hair, breathing, clouds, boats |
| `autumn` | Autumn Rainy Pages | rain on the glass with running drops, leaves, lamp light, breathing, fringe of the blanket |
| `winter` | Winter First Snow | snow in depth, steam, firs, lit huts, breathing, ponytail |
| `spring-vista` | Spring Petal Canal | water with petals, willow, blossom, skirt and hair, lanterns at night |
| `summer-vista` | Summer Cape Wind | dress, hair, hat ribbon, grass in gusts, waves, clouds |
| `autumn-vista` | Autumn Maple Steps | rain and splashes, fog between the hills, coat hem, braid, wet reflections |
| `winter-vista` | Winter Aurora Lodge | steam, village lights, snow, aurora at night, breathing |

If there is time afterwards: `cat` (tail, ears, breathing, rain in the city), `dragon` (clouds and light flowing around it, the eye), `thread` (scarf, hair, the red thread, snow, the small cat). These three have no day and night.

## Format of a wallpaper
One folder `horizon-<name>` each, for example `horizon-spring-vista-day`, with exactly these files:

| File | |
|---|---|
| `scene.js` | **yours.** Sets `window.SCENE = { drift: 0, glsl, left: { glsl } }` |
| `data.js` | **yours.** `window.DATA = {...}`: the pictures for the main display |
| `data-left.js` | **yours.** `window.DATA_LEFT = {...}`: those for the laptop |
| `data-two.js` | **yours.** `window.DATA_TWO = {...}`: shared by both, or `{}` |
| `preview.jpg` | **yours.** 512 x 512, the best part of the scene |
| `vitral.json` | `{"accent":"#rrggbb","second":"#rrggbb","surface":"#rrggbb","set":"seasons","mood":"spring"}`. Mood is spring, summer, autumn or winter. For cat, dragon and thread: `"set":"other"` and no mood |
| `engine.js`, `index.html`, `project.json` | copy from `example-stale`. **Do not change `engine.js`.** In the other two change only the title, like `Horizon - Spring Petal Canal Night` |

Everything works offline: no libraries, no links, no other files.

### How the engine works
- One WebGL2 fragment shader over the whole screen. Your `glsl` text brings `vec3 scene(vec2 uv, vec2 s)` and returns the colour, 0 to 1.
- `s` is the place on the desk, the same on both displays: 1 is half the height of the main display, 0,0 is its middle, y points up. The main display is x -1.777 to 1.777 and y -1 to 1. The laptop is x about -3.94 to -1.90 and y -1 to 0.155. Between them is a gap of 20 mm that nobody sees.
- From `s` to a place in the wide picture, 0 to 1 from the top left: `vec2 p = vec2((s.x + 662.5/168.) * 168./961., .5 - .5*s.y);` and then `texture(pic, vec2(p.x, 1. - p.y))`.
- In the wide pictures (5364 x 1876) the laptop shows x 0 to 1920 and y 793 to 1876. The main display shows x 2032 to 5364 at full height. The rest is never seen.
- `time` runs in seconds and starts again at 14400. It is the same on both displays, so motion has to come from `time` and `s` alone. Write swings as `sin(time*W(1.3))`: `W` picks the nearest speed that fits the loop. For repeating things use `fract(time/T)` with a T that divides 14400.
- Ready to use: `hash(vec2)`, `soft(vec2)` (smooth noise), `rot(a)`, `over(a,b)` (adds light), `blend(a,b,k)`, `dim(c,k,last)`, `motes(s,go)` (drifting dust). `LEFT` is 1 on the laptop. `engine.js` has them all.
- The engine already adds a vignette, and shade at the top and bottom for the bar and dock. Do not add another.

### Pictures and maps
- A picture is a text: `"name": "data:image/jpeg;base64,..."`. It arrives in the shader as `uniform sampler2D name`, declared for you, with `HAS_name` defined where it exists.
- **No transparency:** the alpha channel is dropped. Put masks in a picture of their own, up to three in its red, green and blue.
- **No name may end in a digit**, such as `hair2`. Those are kept for something else and are not declared.
- Small maps with fine steps, such as wind: `{"w":W,"h":H,"half":"<base64>"}`, four half floats for each point, first row at the bottom. In Python: `base64.b64encode(a.astype(np.float16).tobytes()).decode()` with `a` of the shape H, W, 4.
- `example-good/scene.js` packs 72 moments of a simulated wind for hair and dress into one such map. That is a good way to do hair and cloth.
- No backticks inside the GLSL text, also not in comments.

### Limits
- It has to run at 30 frames a second on a GTX 1650 Ti and on weak Intel graphics, with both displays at 1920 x 1080. About 12 texture reads for each pixel, loops of at most 3 rounds, and no simulation at run time.
- At most 6 MB for `data.js` and 3 MB for `data-left.js`. Crop layers to where something is, as `BOX` does in `example-good`.

## The look around it
When one of these is on, the desktop changes to the look **Seasons**: paper and watercolour, thin lines of ink, soft hills at the foot of every panel. Petals, sun and leaves, maple leaves or snowflakes mark what is chosen, by the mood.

- The whole desktop takes the `accent` from `vitral.json`: pick a clear, lively colour out of the scene, not grey. `second` is a colour that goes beside it, `surface` a very dark tone.
- Papers of the moods, light and dark: spring `#fdeff1` `#35242e`, summer `#e3f1fb` `#12283f`, autumn `#fdf0dc` `#38221a`, winter `#e9f1f8` `#1a2738`.
- A thin bar lies along the top and a dock at the bottom in the middle. Panels open near the edges. Keep these places calm and the person clear of them.

## Check before you hand it over
1. Both displays open without an error in the console, and no fallback picture is shown.
2. Lines run on across the gap at the same height (`index.html?display=main&grid=1` draws a ruler).
3. Look at stills at several times, such as t = 3, 12.5, 40 and 700, and at the difference between them: no holes, no double edges, no bent faces, no jumps when a loop starts again.
4. Hair, cloth and background clearly move between two stills a second apart.

## What to return
One ZIP with the finished folders `horizon-<name>` at its top level, and nothing else in it. Keep the names exactly. Say in a few lines what moves in each, and what you could not check.
