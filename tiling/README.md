# Tiling

`toggle.ps1` turns Horizon and the tiling on and off. `start.ps1` writes the settings for GlazeWM and starts it; `-Animated` is for our own build.

Our build is [GlazeWM](https://github.com/glzr-io/glazewm) (GPL 3.0) at `4ebcd740`, from its pull request 1480, with `glazewm-horizon.patch` on top: windows glide between places and displays, a maximised window is one big tile, full screen by key covers everything, the free area is read again when displays change, and Flow Launcher keeps its keys.

```powershell
git clone https://github.com/glzr-io/glazewm D:\Apps\glazewm-horizon
cd D:\Apps\glazewm-horizon
git fetch origin pull/1480/head; git checkout 4ebcd740
git apply D:\Apps\Horizon\tiling\glazewm-horizon.patch
cargo build --release --locked
```
