using System.Diagnostics;
using System.IO;
using System.Windows;
using System.Windows.Threading;
using Flow.Launcher.Plugin;
using Flow.Launcher.Plugin.SharedModels;

namespace Horizon.Flow;

/// Horizon dyes its themes in Flow's folder and then names the look of now in `horizon.look`; `tiling/toggle.ps1` writes `off`
/// there. Windows tells us when they do.
public class Follow : IPlugin, IDisposable
{
    const string Mark = "horizon.look";
    /// Horizon is off, so Flow wears `Own`, the theme from before. Without this file another theme is the user's choice and stays.
    const string Away = "horizon.away";
    const string Own = "horizon.own";
    IPublicAPI api = null!;
    string themes = "";
    FileSystemWatcher? watch;

    public void Init(PluginInitContext context)
    {
        api = context.API;
        themes = Path.GetFullPath(Path.Combine(context.CurrentPluginMetadata.PluginDirectory, "..", "..", "Themes"));
        if (!Directory.Exists(themes)) return;
        Alone();
        watch = new FileSystemWatcher(themes, Mark) { NotifyFilter = NotifyFilters.FileName | NotifyFilters.LastWrite };
        watch.Created += (_, _) => Later(true);
        watch.Changed += (_, _) => Later(true);
        watch.Renamed += (_, _) => Later(true);
        watch.EnableRaisingEvents = true;
        Later(false);
    }

    /// The PC was shut down with Horizon on: its look is still named there, but nobody wears it. Horizon names it again when it starts.
    void Alone()
    {
        var mark = Path.Combine(themes, Mark);
        if (Process.GetProcessesByName("vitral-shell").Length > 0) return;
        try { if (File.Exists(mark)) File.WriteAllText(mark, "off"); }
        catch (IOException) { }
        catch (UnauthorizedAccessException) { }
    }

    void Later(bool dyed) => Application.Current?.Dispatcher.BeginInvoke(DispatcherPriority.Background, () => Wear(dyed));

    void Wear(bool dyed)
    {
        try
        {
            var name = File.ReadLines(Path.Combine(themes, Mark)).FirstOrDefault()?.Trim() ?? "";
            var now = api.GetCurrentTheme()?.FileNameWithoutExtension ?? "";
            string away = Path.Combine(themes, Away), own = Path.Combine(themes, Own);
            if (name == "off")
            {
                if (!now.StartsWith("Horizon ")) return;
                var back = File.Exists(own) ? File.ReadAllText(own).Trim() : "";
                var to = api.GetAvailableThemes().FirstOrDefault(t => t.FileNameWithoutExtension == back)
                    ?? api.GetAvailableThemes().FirstOrDefault(t => t.FileNameWithoutExtension == "Win11Light");
                if (to is not null && api.SetCurrentTheme(to)) File.WriteAllText(away, "");
                return;
            }
            // A theme that is not there would bring up a message.
            if (!name.StartsWith("Horizon ") || !File.Exists(Path.Combine(themes, name + ".xaml"))) return;
            var ours = now.StartsWith("Horizon ");
            if (!ours && !File.Exists(away)) return;
            if (!ours) File.WriteAllText(own, now);
            if (dyed || now != name) api.SetCurrentTheme(new ThemeData(name, name));
            File.Delete(away);
        }
        catch (IOException) { }
        catch (UnauthorizedAccessException) { }
    }

    public List<Result> Query(Query query) => Paths.Is(query.Search) ? Paths.Look(query.Search, api) : [];

    public void Dispose() => watch?.Dispose();
}
