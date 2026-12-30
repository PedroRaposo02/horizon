# Start here

You need Git, [Rust](https://rustup.rs) with the MSVC build tools, Node, and Wallpaper Engine.

1. Fork https://github.com/1iFabi/vitral on GitHub, then in PowerShell:

   ```powershell
   git clone https://github.com/PedroRaposo02/vitral horizon
   cd horizon
   git remote add upstream https://github.com/1iFabi/vitral
   git switch -c horizon
   ```

2. Copy everything from this package into that folder. `CLAUDE.md` replaces the one that is there; nothing else is overwritten.

3. Commit it: `git add -A; git commit -m "Horizon: design, stages and wallpapers"`

4. Want to see the wallpapers right away?
   `powershell -ExecutionPolicy Bypass -File wallpapers\install.ps1`

5. Open Claude Code in the folder and paste:

> Read CLAUDE.md, the design in docs/superpowers/specs and the stages in docs/superpowers/plans. The design is approved: don't brainstorm it again. Do stage 0 only. Run what you can yourself, and tell me exactly what to click and look at for the rest, one thing at a time. Write the GPU numbers I give you into the plan. Don't change any code, don't run --install, and stop when stage 0 is done.

For each stage after that:

> Stage 0 is done. Go on with stage 1. Read the files it names, show me a short plan first and wait for my yes. Then build it with tests and commit in small steps. At the end tell me what you checked, what you could not check, and what I should try.

To only play with a wallpaper:

> Read wallpapers/README.md. I want a new wallpaper: [what it looks like, which colours]. Change only scenes.json, build it, and open it in the browser so that I can look.
