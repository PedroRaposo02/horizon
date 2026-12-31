using System.IO;
using System.Windows;
using System.Windows.Threading;
using Flow.Launcher.Plugin;
using Flow.Launcher.Plugin.SharedModels;

namespace Horizon.Flow;

/// Horizon dyes its themes in Flow's folder and then names the look of now in `horizon.look`. Windows tells us when it does.
public class Follow : IPlugin, IDisposable
{
    const string Mark = "horizon.look";
    IPublicAPI api = null!;
    string themes = "";
    FileSystemWatcher? watch;

    public void Init(PluginInitContext context)
    {
        api = context.API;
        themes = Path.GetFullPath(Path.Combine(context.CurrentPluginMetadata.PluginDirectory, "..", "..", "Themes"));
        if (!Directory.Exists(themes)) return;
        watch = new FileSystemWatcher(themes, Mark) { NotifyFilter = NotifyFilters.FileName | NotifyFilters.LastWrite };
        watch.Created += (_, _) => Later(true);
        watch.Changed += (_, _) => Later(true);
        watch.Renamed += (_, _) => Later(true);
        watch.EnableRaisingEvents = true;
        Later(false);
    }

    void Later(bool dyed) => Application.Current?.Dispatcher.BeginInvoke(DispatcherPriority.Background, () => Wear(dyed));

    void Wear(bool dyed)
    {
        try
        {
            var name = File.ReadLines(Path.Combine(themes, Mark)).FirstOrDefault()?.Trim() ?? "";
            var now = api.GetCurrentTheme()?.FileNameWithoutExtension ?? "";
            // Whoever chose another theme keeps it. A theme that is not there would bring up a message.
            if (!now.StartsWith("Horizon ") || !name.StartsWith("Horizon ") || !File.Exists(Path.Combine(themes, name + ".xaml"))) return;
            if (dyed || now != name) api.SetCurrentTheme(new ThemeData(name, name));
        }
        catch (IOException) { }
    }

    public List<Result> Query(Query query) => [];

    public void Dispose() => watch?.Dispose();
}
