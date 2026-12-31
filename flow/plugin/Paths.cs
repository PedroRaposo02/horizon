using System.Diagnostics;
using System.IO;
using Flow.Launcher.Plugin;

namespace Horizon.Flow;

/// `D:/Apps`: Flow's own folder search only knows paths with `\`.
public static class Paths
{
    const int Most = 60;

    public static bool Is(string s) => s.Length >= 3 && char.IsAsciiLetter(s[0]) && s[1] == ':' && s[2] == '/';

    /// The folder to look in, and how the names in it have to begin.
    public static (string Folder, string Begin) Split(string s)
    {
        var path = s.Trim().Replace('/', '\\');
        var cut = path.LastIndexOf('\\') + 1;
        return (path[..cut], path[cut..]);
    }

    public static List<Result> Look(string search, IPublicAPI api)
    {
        var (folder, begin) = Split(search);
        List<Result> all = [];
        try
        {
            if (!Directory.Exists(folder)) return all;
            var whole = Path.Combine(folder, begin);
            // A whole name shows what is inside.
            if (begin != "" && Directory.Exists(whole)) (folder, begin) = (whole, "");
            if (begin == "") all.Add(Folder(folder, "Open this folder", api));
            var each = new EnumerationOptions { AttributesToSkip = FileAttributes.Hidden | FileAttributes.System };
            var inside = new DirectoryInfo(folder);
            all.AddRange(inside.EnumerateDirectories("*", each).Where(d => Fits(d.Name, begin)).Take(Most).Select(d => Folder(d.FullName, "Enter opens it, Tab goes in", api)));
            all.AddRange(inside.EnumerateFiles("*", each).Where(f => Fits(f.Name, begin)).Take(Most).Select(f => new Result
            {
                Title = f.Name,
                SubTitle = f.FullName,
                IcoPath = f.FullName,
                CopyText = f.FullName,
                AutoCompleteText = f.FullName.Replace('\\', '/'),
                Action = _ => { Process.Start(new ProcessStartInfo(f.FullName) { UseShellExecute = true, WorkingDirectory = folder })?.Dispose(); return true; },
            }));
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or ArgumentException) { }
        for (var i = 0; i < all.Count; i++) all[i].Score = 100_000 - i * 100;
        return all;
    }

    static bool Fits(string name, string begin) => name.Contains(begin, StringComparison.OrdinalIgnoreCase);

    static Result Folder(string path, string what, IPublicAPI api) => new()
    {
        Title = Path.GetFileName(path.TrimEnd('\\')) is { Length: > 0 } name ? name : path,
        SubTitle = $"{path}  ·  {what}",
        IcoPath = path,
        CopyText = path,
        AutoCompleteText = path.TrimEnd('\\').Replace('\\', '/') + "/",
        Action = _ => { api.OpenDirectory(path); return true; },
    };
}
