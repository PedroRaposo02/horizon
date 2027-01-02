# Tiling

`toggle.ps1` turns Horizon and the tiling on and off. `start.ps1` writes the settings for GlazeWM and starts it. `find.ps1` says which one: the one that came with a release (`tiling\glazewm`), our build in `glazewm-horizon` beside the repository, or the installed one.

Our build is [GlazeWM](https://github.com/glzr-io/glazewm) (GPL 3.0) at `4ebcd740`, from its pull request 1480, with `glazewm-horizon.patch` on top: windows glide between places and displays, a maximised window is one big tile, full screen by key covers everything, the free area is read again when displays change, Flow Launcher keeps its keys, new windows open on the display the mouse is on, a window that was minimised goes back to its tile, a window that goes to full screen by itself is asked to paint once more (Stremio needs it), workspaces go back to the display they were on once it returns (after streaming, unplugging or sleep), Steam games are never tiled and lose their title bar in full screen by key, and a game in its own full screen is left alone by that key, also one like Age of Empires II that is a maximised window without a frame.

```powershell
# In the folder that the repository is in, here called Horizon
git clone https://github.com/glzr-io/glazewm glazewm-horizon
cd glazewm-horizon
git fetch origin pull/1480/head; git checkout 4ebcd740
git apply ..\Horizon\tiling\glazewm-horizon.patch
cargo build --release --locked -p wm -p wm-cli -p wm-watcher
```
