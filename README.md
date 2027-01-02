# Horizon

A black hole desktop for Windows 11: glass islands instead of the taskbar, tiled windows, 34 moving wallpapers that run over two displays, and four looks that everything wears.

![The desktop in Eclipse: islands above, the dock below, the black hole behind](docs/horizon/desk.jpg)

Horizon is my own desktop shell, built on [**Vitral**](https://github.com/1iFabi/vitral), a liquid glass desktop shell written in Rust. I make it for my own PC and share it as it is; the two-display wallpapers are made for my desk, and everything works on one display too. What Vitral itself can do is in [its README](https://github.com/1iFabi/vitral#readme).

**[Two displays](#two-displays)** · **[Wallpapers](#wallpapers)** · **[Looks](#four-looks)** · **[Alt+Tab](#alttab)** · **[Task Manager](#task-manager)** · **[Tiling](#tiling)** · **[Flow Launcher](#flow-launcher)** · **[Keys](#keys)** · **[Set it up](#set-it-up)** · **[Where things are](#where-things-are)**

## How it fits together

| Part | What it does | Where |
|---|---|---|
| **Horizon** | The islands, dock, panels, Alt+Tab, Task Manager and wallpaper picker | [`shell/`](shell) |
| **GlazeWM** | Puts the windows side by side. My own build, in which they glide | [`tiling/`](tiling) |
| **Wallpaper Engine** | Runs the wallpapers, one part on each display | [`wallpapers/`](wallpapers) |
| **Flow Launcher** | The search, in the look of Horizon | [`flow/`](flow) |

Choose a look in Horizon and the window frames, the Task Manager and Flow Launcher follow. Choose a wallpaper and its colour goes to all of them. One shortcut, *Horizon on-off*, turns Horizon and the tiling on and off and brings the Windows taskbar back.

## Two displays

![Red Quasar over both displays: the jet leaves the black hole on the large one, crosses the gap and ends in a cloud on the laptop](docs/horizon/displays.jpg)

Horizon is made for a laptop with a larger display on its right. Together they are one desk:

- **One scene, in real sizes.** The wallpapers know how large each display is in millimetres and how wide the gap between them is. What crosses the gap goes on at the right height and in the same size, and both show the same moment.
- **Islands on both.** *Settings > Bar > On every screen* puts them on each display, with all open apps or only those that are there.
- **Windows go across.** <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>←</kbd> <kbd>→</kbd> sends what you work on to the other display, and it glides there.

**My desk, which the wallpapers are painted for:**

| | Laptop, left | Main display, right |
|---|---|---|
| Picture | 344 × 194 mm | 597 × 336 mm |
| Pixels | 1920 × 1080 at 125 % | 1920 × 1080 at 100 % |
| Place | Left of the main one in Windows | The main display |

The lower edges are level, with 20 mm between the two pictures. Each display finds its part by itself: what lies left of the main display is the laptop. With one display, the same scenes fill it alone.

**Is yours different?**

| You have | What to do |
|---|---|
| One display | Nothing. |
| A laptop on the left, other sizes or another gap | Change `DESK` in [`wallpapers/src/engine.js`](wallpapers/src/engine.js) and build. If the laptop's part moves by more than about 4 mm, paint it again. |
| The second display on the right, or three of them | The moving scenes do not know this yet. Each display shows the whole scene. |
| A wide picture of your own | Describe your displays in [`wallpapers/desk.json`](wallpapers/desk.json), then `node wide.mjs <name>`. |
| A wide scene from the Wallpaper Engine workshop | Turn on *One wallpaper across all displays* in Settings. Horizon reads the sizes from the displays. |

The details are in [`wallpapers/README.md`](wallpapers/README.md).

## Wallpapers

![Ten of the wallpapers, each over the laptop and the main display](docs/horizon/wallpapers.jpg)

From the top left, and Red Quasar above. Silver Rings is there as it was before, with two beams, and those from Comet on are not in the picture yet:

**Space**

| | |
|---|---|
| **Black Hole** | Glowing gas streams around the hole, and a thread of it reaches a small planet |
| **Blue Galaxy** | A thick disk of stars and dark dust that turns; now and then a star explodes |
| **Violet Nebula** | Clouds with depth, lit by newborn stars |
| **Aurora** | Curtains of light over the edge of a planet |
| **Crimson Pillars** | Towers of dust in front of a red cloud |
| **Dying Red Star** | A boiling surface with arches and flares |
| **Star Birth** | A young star in its disk, with planets in the gaps |
| **Silver Rings** | Rings of wind that leave a dead star |
| **Supernova Remnant** | What is left of a star, still flying apart |
| **Ringed Giant** | A blue planet with storms, moons and wide rings |
| **Red Quasar** | A black hole that fires a jet across to the other display |
| **Comet** | A blue and a golden tail that stream over both displays |
| **Broken Moon** | A moon torn open, its core beating, and its stones adrift |
| **Ivory** | A woman in white before a pale black hole, over a still sea |
| **Eclipse** | A huge covered sun over a black floor, with swords of light |

**Seasons**, each by day and by night

| | |
|---|---|
| **Spring** | *Blossom Room*, by an open window; *Petal Canal*, in an old town |
| **Summer** | *Sea Breeze*, a nap by the sea; *Cape Wind*, on a green cliff |
| **Autumn** | *Rainy Pages*, a book on the sofa; *Maple Steps*, in the rain |
| **Winter** | *First Snow*, a warm cup by the window; *Aurora Lodge*, over a frozen lake |

**Other**

| | |
|---|---|
| **Cat** | It sleeps over both displays, in front of a city at night |
| **Starlight Dragon** | A dragon of dark clouds and blue light |
| **Red Thread** | A thread in the snow, from a girl to a small cat on the other display |

They run in Wallpaper Engine. <kbd>Win</kbd> + <kbd>Shift</kbd> + <kbd>F</kbd> opens the picker with the set of the wallpaper you have (space, seasons or the others), and <kbd>Tab</kbd> goes on to the next set. Only these sets are offered, without the wallpaper that is already there, and the whole desktop takes the colour of the one you choose. They stand still while Rubylight streams the PC to another device and after five minutes without input; both can be changed in *Settings > Appearance > Wallpapers*.

Most of those of space are painted by the code in this repository; the others are pictures that this code sets in motion. The heavy work is done once, beforehand, so little runs while you use the PC.

## Four looks

![The main panel in Orbit, Cockpit and Eclipse](docs/horizon/looks.jpg)

- **Orbit:** deep blue glass, round corners, and small planets as switches and sliders.
- **Cockpit:** painted metal with cut corners, scales and lamps, and the letters of instruments.
- **Eclipse:** black and warm light, thin strands, and a covered sun wherever something is chosen.
- **Seasons:** paper and watercolour, thin lines of ink, and hills at the foot of every panel. It has four moods, by the wallpaper or else by the date: cherry petals in spring, sun and leaves in summer, maple in autumn, snow and lamp light in winter.

Wallpapers belong to sets (space, seasons and other), and every set has its look: a wallpaper of another set brings the look of that set with it. *The look follows the wallpapers*, under *Settings > Appearance* and in the theme picker, turns this off. In the settings each set can have another look. How a wallpaper joins a set is in [`wallpapers/README.md`](wallpapers/README.md).

![The theme picker: a card for each look, and what the choice will change](docs/horizon/themes.jpg)

<kbd>Win</kbd> + <kbd>Shift</kbd> + <kbd>T</kbd> shows them side by side, and a number, Enter or a click changes to another. They are also under *Settings > Appearance* and change at once. Corners, edges, tint and how much the glass bends can then be set one by one.

The glass has a body of its own. **Drop** is curved from edge to edge, **Slab** is a thick plate that catches the light of a window, and **Cast** has a raised lip around a sunken face. *Body of the glass* on the same page chooses one, and *Flat* is the glass of Vitral.

![The sound and tray panels in Drop, Slab and Cast](docs/horizon/glass.jpg)

The dock shows what is open in the way of the look: rings with a moon for every window, lamps on a panel, small eclipses, or petals, leaves and flakes.

![The dock in Orbit, Cockpit and Eclipse](docs/horizon/dock.jpg)

## Alt+Tab

Each look has a scene of its own.

| Orbit | Cockpit | Eclipse |
|---|---|---|
| ![Windows circle a black hole](docs/horizon/alttab-orbit.jpg) | ![Windows as targets on a head-up display](docs/horizon/alttab-cockpit.jpg) | ![Windows as walls of a room around a covered sun](docs/horizon/scene-walls.jpg) |
| Windows circle a black hole. | Windows are targets on an instrument. | The windows are walls of a cube that turns. |

Eclipse starts with *Fourth wall* and has three more, under *Settings > Tools > Alt+Tab*:

| Corona wheel | Totality | Rows of light |
|---|---|---|
| ![Windows on the edge of a huge black sun](docs/horizon/scene-wheel.jpg) | ![A moon beside a shining window over the sea](docs/horizon/scene-totality.jpg) | ![Windows as walls of light around an eclipse](docs/horizon/alttab-eclipse.jpg) |
| A black sun carries the windows round its edge. | The moon passes over the window, and the next one comes out behind it. | Every window throws its own light into the walls. |

Type to filter, point and click, or close a window from there. Vitral's other kinds of Alt+Tab are still under *Settings > Tools*.

In Seasons the windows are pictures taped to a painted country, with petals, leaves or snow falling.

![Alt+Tab in Seasons: spring, summer, autumn and winter](docs/horizon/alttab-seasons.jpg)

## Task Manager

<kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Esc</kbd>.

| Orbit | Cockpit | Eclipse |
|---|---|---|
| ![Task Manager in Orbit](docs/horizon/tasks-orbit.jpg) | ![Task Manager in Cockpit](docs/horizon/tasks-cockpit.jpg) | ![Task Manager in Eclipse](docs/horizon/tasks-eclipse.jpg) |
| Each load is an orbit, lit as far as it goes. The busiest programs circle outside. | Five gauges with a red zone. Lamps turn red from 90 %. | The last minute runs as strands of light into the black disc. |

In Seasons every load is a stroke of the brush around a petal, a leaf or a flake, and the wind carries the busiest programs over the hills.

![Task Manager in Seasons, in spring](docs/horizon/tasks-seasons.jpg)

It moves only for a moment when a new reading arrives, and only while it is in front. A click, a turn of the wheel or a letter in the search paints only what changed, within a few milliseconds.

## Tiling

![Three tiled windows with the frame of each look](docs/horizon/tiles.jpg)

Windows share the free space between the islands and the dock and glide to their places, also from one display to the other. Horizon draws the frames, in the colour of the wallpaper. A maximised window is one big tile in front of the others; full screen covers everything. Games in full screen are left alone, and the mouse is never moved.

It is [GlazeWM](https://github.com/glzr-io/glazewm) with my changes, kept here as a patch. [`tiling/README.md`](tiling/README.md) says how to build it. The normal GlazeWM works too, without the gliding and the big tile.

## Flow Launcher

![Flow Launcher in Orbit, Cockpit and Eclipse](docs/horizon/flow.jpg)

Four themes and a small plugin that changes them along with Horizon. It also opens folders written like `D:/Apps`. While Flow Launcher is open, its keys go to it and not to the tiling. More in [`flow/README.md`](flow/README.md).

## Keys

**Horizon**

| Keys | |
|---|---|
| <kbd>Win</kbd> | Search. It takes paths too: some letters of each name are enough, and <kbd>Tab</kbd> or <kbd>→</kbd> writes out the chosen one |
| <kbd>Win</kbd> + <kbd>N</kbd> | Main panel |
| <kbd>Win</kbd> + <kbd>A</kbd> | Quick settings |
| <kbd>Win</kbd> + <kbd>B</kbd> | Background apps |
| <kbd>Win</kbd> + <kbd>V</kbd> | What you copied. <kbd>Del</kbd> deletes one, <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Del</kbd> or *Clear everything* all but the pinned |
| <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>V</kbd> | Volume of each app |
| <kbd>Win</kbd> + <kbd>Shift</kbd> + <kbd>F</kbd> | Choose a wallpaper; <kbd>Tab</kbd> for the next set |
| <kbd>Win</kbd> + <kbd>Shift</kbd> + <kbd>T</kbd> | Choose a look |
| <kbd>Win</kbd> + <kbd>1</kbd>…<kbd>9</kbd> | That app on the dock |
| Right click on a preview above the dock | That window fills its screen |
| <kbd>Ctrl</kbd> + click in the dock, its previews or <kbd>Alt</kbd> + <kbd>Tab</kbd> | It opens filling the screen the mouse is on, or goes back to its place if it does that already |
| <kbd>Alt</kbd> + <kbd>Tab</kbd> | Switch windows |
| <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Esc</kbd> | Task Manager |
| <kbd>Space</kbd> | Look at the chosen file |

Nine of them, with those of the tools below, can be changed under *Settings > Shortcuts*.

**Tools that are off until you switch them on** in *Settings > Tools*. They come from Vitral 2.5.

| | |
|---|---|
| <kbd>Win</kbd> + <kbd>Shift</kbd> + <kbd>S</kbd> or <kbd>Print Screen</kbd> | Screenshot of an area, a window or the screen, with a pencil |
| <kbd>Win</kbd> + <kbd>Shift</kbd> + <kbd>E</kbd> | Copy the words in a piece of the screen |
| <kbd>Win</kbd> + <kbd>Shift</kbd> + <kbd>Z</kbd> | Keep the window in front on top |
| <kbd>Shift</kbd>, <kbd>Ctrl</kbd> or <kbd>Alt</kbd> while you drag a file | The file wheel: convert, compress or send it |

What Windows cannot convert is done by programs that the wheel downloads the first time, after a yes. Vitral's own tiling is left out, because GlazeWM does that here.

**Tiling**

| Keys | |
|---|---|
| <kbd>Alt</kbd> + <kbd>H</kbd> <kbd>J</kbd> <kbd>K</kbd> <kbd>L</kbd> | Go to the window on the left, below, above, on the right |
| <kbd>Alt</kbd> + <kbd>Shift</kbd> + the same, or arrows | Move the window there |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>←</kbd> <kbd>→</kbd> | Send it to the other display |
| <kbd>Alt</kbd> + <kbd>U</kbd> <kbd>P</kbd> / <kbd>I</kbd> <kbd>O</kbd> | Narrower, wider / lower, higher |
| <kbd>Alt</kbd> + <kbd>M</kbd> | One big tile |
| <kbd>Alt</kbd> + <kbd>F</kbd> | Full screen |
| <kbd>Alt</kbd> + <kbd>T</kbd> | Let it float |
| <kbd>Alt</kbd> + <kbd>V</kbd> | Next window beside or below |
| <kbd>Alt</kbd> + <kbd>1</kbd>…<kbd>9</kbd> | Workspace; with <kbd>Shift</kbd> the window goes along |
| <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>Q</kbd> | Close the window |
| <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>P</kbd> | Pause all tiling keys, and again to resume |
| <kbd>Alt</kbd> + <kbd>Shift</kbd> + <kbd>E</kbd> | End the tiling |

They are in [`tiling/glazewm.yaml`](tiling/glazewm.yaml).

## Set it up

You need Windows 11. Wallpaper Engine and Flow Launcher are optional.

1. Download `Horizon-<version>.zip` from the [releases](https://github.com/PedroRaposo02/horizon/releases) and extract it.
2. Open `Install Horizon.cmd`, choose a folder and what you want: tiling, wallpapers, Flow Launcher.
3. *Horizon on-off* in the Start menu turns everything on and off.

Everything stays in the folder you chose, with your settings in `home/`. Horizon can tell you about new versions and fetch them itself (*Settings > Horizon and you*). The tiling and the wallpapers are updated by opening a newer zip; your settings stay. `Remove Horizon.cmd` takes the shortcuts and wallpapers away again.

### From the source

You also need Git and [Rust](https://rustup.rs) with the MSVC build tools. The repository can be anywhere.

```powershell
git clone -b horizon https://github.com/PedroRaposo02/horizon
cd horizon\shell
cargo build --locked --profile fast
```

**Only look at it first.** This runs beside the Windows taskbar, hides nothing and takes no keys:

```powershell
.\target\fast\vitral-shell.exe --home "$PWD\..\home-try" --try
.\target\fast\vitral-shell.exe --home "$PWD\..\home-try" --quit
```

**The whole setup,** from the folder of the repository:

```powershell
powershell -ExecutionPolicy Bypass -File setup\install.ps1            # program, settings, shortcut
powershell -ExecutionPolicy Bypass -File wallpapers\install.ps1       # into Wallpaper Engine
powershell -ExecutionPolicy Bypass -File flow\install.ps1 -Follow     # themes and plugin, needs the .NET 9 SDK
```

For windows that glide, build GlazeWM beside the repository as in [`tiling/README.md`](tiling/README.md). The normal [GlazeWM](https://github.com/glzr-io/glazewm) 3.10 works too.

- The first settings are in [`setup/config.toml`](setup/config.toml) and go to `home/`, which Git ignores. Settings that are already there are not replaced.
- Other displays than mine: see [Two displays](#two-displays).

### A new release

Write the number into [`shell/horizon.version`](shell/horizon.version) and what is new into `docs/releases/<version>.md`, then push a tag with that number, without a `v`. GitHub tests and builds everything and leaves a draft on the releases page. It is public once you press *Publish*.

**If something goes wrong,** this brings the Windows taskbar back:

```powershell
& "<the folder you chose>\home\app\vitral-shell.exe" --restore
```

Microsoft Defender has flagged builds of Vitral before. Leave it on, and only allow a file that you built yourself or that comes from the releases here.

## Where things are

| | |
|---|---|
| [`shell/crates`](shell/crates) | `core` settings and logic, `shapes` colours, `motion` springs, `compose` drawing and glass, `platform` Windows, `shell` the program |
| [`shell/vendor/winrust`](shell/vendor/winrust) | The Task Manager |
| [`setup`](setup) | My settings and the script that puts everything in place |
| [`docs/superpowers`](docs/superpowers) | The design, and the plan with what is done and what comes next |

To take in news from Vitral: `git fetch upstream`, then `git merge upstream/main` into `horizon`. The code inside keeps Vitral's names for that reason.

## Credits

Everything here stands on [**Vitral**](https://github.com/1iFabi/vitral) by 1iFabi and its contributors, which is itself built on [Smooth](https://github.com/fursonek/smooth), [Lucid](https://github.com/Sn3akyy1/lucid), [puw_notch](https://github.com/erikpuw/puw_notch), [liquid-glass-react](https://github.com/rdev/liquid-glass-react), [WinRust](https://github.com/HuhDept/WinRust) and [Mandara](https://github.com/theHamdiz/mandara). The tiling is [GlazeWM](https://github.com/glzr-io/glazewm). Full texts are in [THIRD-PARTY.md](THIRD-PARTY.md).

The pictures are drawn by the programs and wallpapers themselves, with made-up contents; those of Flow Launcher show its themes outside of it.

[GPL 3.0](LICENSE), like Vitral. Not connected with Microsoft or any of the apps shown.
