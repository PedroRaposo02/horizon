# Task Manager from WinRust

`tasks/` and `common/` come from https://github.com/HuhDept/WinRust, commit 366da6873832355178cf9651252a0869ba967053
(`plugins/rtaskmgr-win32` and `common`), MIT or Apache-2.0: `LICENSE-MIT`, `LICENSE-APACHE`. Used here under MIT.

Changed for Vitral:
- `tasks` is a library; `vitral-shell.exe --tasks` runs it in a process of its own.
- Without the "Speed" page (`boost/`): it changed Windows itself, through another program of WinRust.
- It does not replace `taskmgr.exe` in the registry, has no scheduled task to run as administrator, and no entry of its own to start with Windows.
- Its files are in `tasks` in the data folder of Vitral. Closing the window ends it; staying in the tray is a setting.
- The file dialog is the one of Windows.
- It looks like Vitral's settings: Vitral's palette and typeface (`ui/mod.rs`; Vitral leaves its colour in `tasks/look.txt`),
  pages with names in groups, tables and figures on cards, no title bar of Windows (`app/frame.rs`), soft edges
  (`ui/canvas.rs`). No theme setting of its own: it follows Vitral's.
- It wears Horizon's four looks (`ui/skin.rs`, the fourth line of `look.txt`; without it, Orbit), and changes them, the
  colour and the typeface while it is open: instruments above the processes (`draw/strip.rs`), graphs and what is behind
  the pages (`draw/orbit.rs`, `cockpit.rs`, `eclipse.rs`, `seasons.rs`, `art.rs`), cards and what is chosen (`ui/surface.rs`). The
  instruments move for a quarter of a second after a reading, only in the window in front.
- It paints only what looks different (`app/looks.rs`, `app/ask.rs`), on a picture that is kept (`ui/plate.rs`). Surfaces,
  lines and light go straight into the pixels (`ui/light.rs`), without GDI+; what rests is made of ready pieces (`draw/sprite.rs`).
- The names of the video cards come from the registry (`gpu.rs`): asked otherwise, Windows read the whole file of the
  driver at every start, more than ten seconds of one core with NVIDIA's.
- Services are read every 5 seconds on their page, every 30 elsewhere.
- `--tasks --still out.png` draws it into a picture, `idle=20` measures it at rest (`still.rs`), and `--still times` how
  long it takes to answer (`times.rs`).
- Columns fill the table; those that do not fit are left out from the right (`fit_columns`).
- In its own list it has a name and a row apart from the rest of Horizon (`model/rows.rs`).
- `common` has only the modules this needs.

The rules it keeps: `tasks/RULES.md`.
