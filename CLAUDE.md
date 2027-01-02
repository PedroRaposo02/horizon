# Horizon: Pedro's own desktop shell, built on Vitral

Vitral is a liquid glass desktop shell for Windows 11, in Rust (upstream: https://github.com/1iFabi/vitral, GPL 3.0). Horizon turns it into a black hole desktop that Pedro can change easily. It is for his own PC, not a product.

- What we are building and why: `docs/superpowers/specs/2026-12-30-horizon-design.md`
- What to do, in which order: `docs/superpowers/plans/2026-12-30-horizon-stages.md`
- The wallpapers and how to change them: `wallpapers/README.md`

Read the first two before any work. Tick a stage's boxes in the plan when they are really done.

## Working with Pedro

- The product is called **Horizon**, in answers and in everything he sees. "Vitral" only for upstream, its files and its credits.
- Short, direct answers. He writes in English and Portuguese, mixed. Answer in the language he used.
- He is a developer (Python/Django, Next.js, Docker, some Tauri), and new to this codebase. Say where things are when you change them.
- Never say something was built, run or seen if it was not. You cannot judge how glass looks: build it, tell him exactly what to look at, and wait for his answer.
- One stage at a time. Stop at the end of each and let him try it.

## Machine

- Windows 11, laptop, GTX 1650 Ti. Light matters: he games on it.
- Wallpaper Engine is installed and must keep working.
- Never turn Microsoft Defender off or exclude folders. It has flagged Vitral builds before. If it blocks ours, tell Pedro and let him decide about that one item.

## Commands (PowerShell)

```powershell
cd shell
$env:VITRAL_TEST = "1"; cargo test --locked --workspace --profile fast; Remove-Item Env:VITRAL_TEST
cargo build --locked --profile fast
# Try it with its own settings, beside the Windows taskbar. Nothing is hidden and no keys are taken:
.\target\fast\vitral-shell.exe --home D:\Apps\Horizon\home-try --try
.\target\fast\vitral-shell.exe --quit       # end the running copy
.\target\fast\vitral-shell.exe --restore    # bring the Windows taskbar back if anything goes wrong
```

`--home` has to be the first argument. His own settings and the program he runs are in `home/`, which git ignores: never commit it. Without `--home` the settings are in `%LOCALAPPDATA%\Vitral Shell`. `--help` lists the rest.

```powershell
node wallpapers\build.mjs            # after changing wallpapers\src
powershell -ExecutionPolicy Bypass -File wallpapers\install.ps1
```

Ask before `--install`, and before anything that replaces the shell he is using.

## Where things are

Everything is in `shell/crates`: `core` (logic and settings, no Windows), `shapes` (colours), `motion` (springs), `compose` (drawing, glass, shaders), `platform` (talks to Windows), `shell` (the program).

| Subject | File |
|---|---|
| All colours of the UI, made from one seed colour | `shapes/src/color.rs`: `Palette::new`, `accent` |
| Settings and their defaults | `core/src/config.rs`: `Look`, `Bar` |
| When a new look is applied | `shell/src/app.rs`: `look`, `restyle`, `wallpaper`, `Ev::Colour`, `Msg::Wallpaper` |
| The colour taken from the screen | `shell/src/jobs.rs`: `accent`, `wallpaper` |
| Wallpaper picker (Win + Shift + F), one set at a time | `shell/src/fan.rs`, `shell/src/fan_sets.rs`, `compose/src/fan.rs` |
| Theme picker (Win + Shift + T) | `shell/src/themes.rs`, `shell/src/views/themes.rs` |
| Sets of wallpapers and the look of each | `core/src/sets.rs`, `wallpapers/README.md` |
| The look Seasons and its moods | `shapes/src/season.rs`, `core/src/seasons.rs`, `shell/src/views/seasons.rs` |
| Wallpaper Engine projects | `core/src/walls.rs`: `Live`; `platform/src/wallpaper.rs`: `engine_has`, `play`, `keep` |
| Flow Launcher in our looks | `flow/README.md`, `core/src/flow.rs`, `platform/src/flow.rs` |
| Glass | `compose/src/glass.rs`, `liquid.rs`, `liquid.hlsl` |
| Islands, dock, panels | `shell/src/views/*.rs`, `shell/src/layout.rs` |

## Rules of the code

Upstream's `CONTRIBUTING.md` says how the code is written. Keep "Rules of the code". Its rules about issues and pull requests only matter if Pedro wants to send something back.

- **Stay easy to merge.** New things go in new files; touch upstream files in as few lines as possible. Never run `cargo fmt`, reformat, or rename on the way.
- **Light.** Nothing moves or polls when nobody looks. Measure before and after anything that draws.
- New text in the UI also goes in `core/src/es.txt` and `core/src/fr.txt`.
- New logic brings a small test. Avoid new dependencies.
- Never edit `wallpapers/ready/` by hand: it is built.
- Wallpapers are original work. Do not copy art, films or games into them.
- Keep `LICENSE` and `THIRD-PARTY.md`. If a build is ever shared, its source has to be too (GPL 3.0).

## Git

- `origin` is Pedro's own repo (on GitHub no fork since 2 January 2027; the licence and the credit to Vitral stay), `upstream` is 1iFabi/vitral, only to fetch from. Work on the branch `horizon`; `main` only follows upstream.
- Small commits, one subject each. Commit when a stage's step works. Push, or open anything on GitHub, only when he asks.
- Getting upstream's news: `git fetch upstream`, then `git merge upstream/main` into `horizon`, build, test, let him try it.
