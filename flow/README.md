# Flow Launcher in the looks of Horizon

Four themes: **Horizon Orbit**, **Horizon Cockpit**, **Horizon Eclipse** and **Horizon Seasons**, in `themes/`. Made for Flow Launcher 2.1.4, dark only.

```powershell
powershell -ExecutionPolicy Bypass -File flow\install.ps1           # the themes
powershell -ExecutionPolicy Bypass -File flow\install.ps1 -Follow   # and the plugin that follows Horizon
```

Then choose one in Flow: Settings, Appearance, Theme. Sizes and fonts stay those of Flow's settings: Bahnschrift goes well with Cockpit, which is also a little narrower (`Ctrl + ]` widens). Orbit and Eclipse are glass and want the backdrop Acrylic.

**Following.** When the look or the colour changes, Horizon writes its colour into the three files (`HzAccent`, `HzHot`) and the name of the look into `horizon.look` beside them. Flow reads a theme only when it is set, so the plugin (`plugin/`) sets it again. It waits for Windows to say that the file changed, and only acts while a Horizon theme is chosen. Flow has to be restarted once after installing it.

**On and off.** `tiling/toggle.ps1` writes `off` into `horizon.look` when it turns Horizon off, and Flow gets its own theme back (`horizon.own`). When Horizon starts again, so does its theme. If the PC was shut down with Horizon on, the plugin sees at its next start that Horizon is not running and does the same.

**Folders.** `D:/Apps` lists what is inside: Enter opens, Tab goes in. Flow itself only knows `D:\Apps`. (`plugin/Paths.cs`)

To remove: choose another theme, delete the three files and `horizon.*` in `%APPDATA%\FlowLauncher\Themes`, and uninstall the plugin in Flow.
