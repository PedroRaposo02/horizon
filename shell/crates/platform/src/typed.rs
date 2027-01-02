//! A path that was typed or pasted into search: what is there, and what it may become.
use crate::files::Hit;
use std::path::{Path, PathBuf};
use vitral_core::search::fold;

/// A folder with more in it than this is not read to its end.
const MOST: usize = 20_000;

/// The path that is meant, if it is one: with quotation marks, `/` for `\`, `%NAME%`, `~` or `file:///` too.
pub fn path(q: &str) -> Option<String> {
    let q = q.trim().trim_matches('"').trim();
    let q = q.strip_prefix("file:///").unwrap_or(q).replace('/', r"\");
    let q = match q.strip_prefix('~') {
        Some(rest) if rest.starts_with('\\') => std::env::var("USERPROFILE").ok()? + rest,
        _ => named(&q),
    };
    let b = q.as_bytes();
    let disk = b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\';
    // Another computer is only asked once it is clear which folder of it is meant.
    let net = q.strip_prefix(r"\\").is_some_and(|r| r.split('\\').filter(|p| !p.is_empty()).count() > 1 && !r.starts_with(['.', '?']));
    (disk || net).then_some(q)
}
fn named(q: &str) -> String {
    let known = || {
        let (name, rest) = q.strip_prefix('%')?.split_once('%')?;
        Some(std::env::var(name).ok()? + rest)
    };
    known().unwrap_or_else(|| q.into())
}

/// How many folders one part of the path may stand for, if none is called just that.
const GUESSES: usize = 3;

/// How much a name is like what was typed, the best first: how it is like it, then how much longer it is. `None`: not at all.
fn like(typed: &str, name: &str) -> Option<(u8, usize)> {
    let letters: Vec<char> = name.chars().collect();
    let (q, low): (Vec<char>, Vec<char>) = (typed.chars().map(fold).collect(), letters.iter().map(|c| fold(*c)).collect());
    let word = |i: usize| !low[i - 1].is_alphanumeric() || letters[i].is_uppercase() && letters[i - 1].is_lowercase() || low[i].is_ascii_digit() && !low[i - 1].is_ascii_digit();
    let at = |i: usize| low[i..].starts_with(&q);
    let how = if name.to_lowercase() == typed.to_lowercase() {
        0
    } else if low == q {
        1
    } else if at(0) {
        2
    } else if (1..low.len()).any(|i| at(i) && word(i)) {
        3
    } else if (1..low.len()).any(at) {
        4
    } else {
        let mut rest = low.iter();
        if q.len() < 2 || !q.iter().all(|c| rest.any(|l| l == c)) {
            return None;
        }
        5
    };
    Some((how, low.len().abs_diff(q.len())))
}
/// The names in a folder that are like this, and whether each is a folder. `left`: how many may still be read.
fn names(dir: &Path, typed: &str, left: &mut usize) -> Vec<((u8, usize), bool, String)> {
    let Ok(all) = std::fs::read_dir(dir) else { return vec![] };
    let mut out = vec![];
    for e in all.take(*left).flatten() {
        *left -= 1;
        let name = e.file_name().to_string_lossy().into_owned();
        if let Some(how) = like(typed, &name) {
            // A link says of itself only that it is one.
            let folder = e.file_type().is_ok_and(|t| t.is_dir() || t.is_symlink() && e.path().is_dir());
            out.push((how, folder, name));
        }
    }
    out
}
/// The disk or the shared folder that it begins with, and the parts after that.
fn parts(path: &str) -> Option<(String, Vec<&str>)> {
    match path.strip_prefix(r"\\") {
        Some(net) => {
            let mut all = net.split('\\').filter(|p| !p.is_empty());
            let root = format!(r"\\{}\{}\", all.next()?, all.next()?);
            Some((root, all.collect()))
        }
        None => Some((path.get(..3)?.into(), path[3..].split('\\').filter(|p| !p.is_empty()).collect())),
    }
}

/// What is there and what it may become, most like it first. Some letters of a name are enough, also for the folders on
/// the way; what is called just like that always comes before a guess.
pub fn look(path: &str, max: usize) -> Vec<Hit> {
    let hit = |p: &Path, folder| {
        let path = p.to_string_lossy().into_owned();
        Hit { name: p.file_name().map_or(path.clone(), |n| n.to_string_lossy().into_owned()), path, folder }
    };
    let Some((root, mut way)) = parts(path) else { return vec![] };
    let end = if path.ends_with('\\') { None } else { way.pop() };
    let (mut dirs, mut left) = (vec![PathBuf::from(&root)], MOST);
    for part in way {
        let just: Vec<PathBuf> = dirs.iter().map(|d| d.join(part)).filter(|d| d.is_dir()).collect();
        dirs = if just.is_empty() {
            let mut all: Vec<_> = dirs.iter().enumerate().flat_map(|(i, d)| names(d, part, &mut left).into_iter().filter(|n| n.1).map(move |n| (n.0 .0, i, n.0 .1, n.2.to_lowercase(), d.join(n.2)))).collect();
            all.sort();
            all.into_iter().take(GUESSES).map(|x| x.4).collect()
        } else {
            just
        };
    }
    let mut out: Vec<Hit> = vec![];
    match end {
        // The folder itself, then what is in the best one.
        None => {
            out.extend(dirs.iter().filter(|d| d.is_dir()).map(|d| hit(d, true)));
            if let Some(d) = dirs.first() {
                let mut all = names(d, "", &mut left);
                all.sort_by_cached_key(|n| (!n.1, n.2.to_lowercase()));
                out.extend(all.into_iter().take(max).map(|n| hit(&d.join(n.2), n.1)));
            }
        }
        Some(end) => {
            let mut all: Vec<_> = dirs.iter().enumerate().flat_map(|(i, d)| names(d, end, &mut left).into_iter().map(move |n| (n.0 .0, i, n.0 .1, !n.1, n.2.to_lowercase(), d.join(n.2)))).collect();
            all.sort();
            // Not among them: the folder may not be read, or has too much in it.
            if all.first().is_none_or(|x| x.0 > 0) {
                out.extend(dirs.iter().map(|d| d.join(end)).filter_map(|p| Some(hit(&p, std::fs::metadata(&p).ok()?.is_dir()))));
            }
            out.extend(all.into_iter().take(max).map(|x| hit(&x.5, !x.3)));
        }
    }
    out.truncate(max);
    out
}
/// The text for one of these: a folder is ready for what comes in it.
pub fn whole(path: &str, folder: bool) -> String {
    if folder { format!(r"{}\", path.trim_end_matches('\\')) } else { path.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_path() {
        let exe = r"D:\Apps\SwiftPad\dist\SwiftPad-Without-Updater\SwiftPad.exe";
        for q in [exe.to_string(), format!(" \"{exe}\" "), exe.replace('\\', "/"), format!("file:///{}", exe.replace('\\', "/"))] {
            assert_eq!(path(&q).as_deref(), Some(exe), "{q}");
        }
        assert_eq!(path(r"\\nas\films\a").as_deref(), Some(r"\\nas\films\a"));
        let home = std::env::var("USERPROFILE").unwrap();
        assert_eq!([path(r"%userprofile%\x"), path("~/x")], [Some(format!(r"{home}\x")), Some(format!(r"{home}\x"))]);
        for q in ["notepad", "d:", "1/2", "example.com/x", "50% of 8", r"\\nas", r"\\.\pipe\x", "timer 10", "", "~"] {
            assert_eq!(path(q), None, "{q}");
        }
    }
    /// Folders end with a backslash.
    fn with(name: &str, all: &[&str], f: impl FnOnce(&str)) {
        let dir = std::env::temp_dir().join(format!("horizon-{name}-{}", std::process::id()));
        for x in all {
            let p = dir.join(x);
            std::fs::create_dir_all(if x.ends_with('\\') { &p } else { p.parent().unwrap() }).unwrap();
            if !x.ends_with('\\') {
                std::fs::write(p, "").unwrap();
            }
        }
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&dir.to_string_lossy())));
        std::fs::remove_dir_all(&dir).unwrap();
        done.unwrap();
    }
    fn found(path: String) -> Vec<String> {
        let dir = std::env::temp_dir().to_string_lossy().into_owned();
        // Without the folder of the test.
        look(&path, 8).into_iter().map(|h| whole(&h.path, h.folder)[dir.len()..].trim_start_matches('\\').split_once('\\').unwrap().1.to_string()).collect()
    }
    #[test]
    fn a_few_letters_are_enough() {
        let order = ["pad", "pád", "Pad.exe", "Padlock", "SwiftPad", "my-pad two", "notepad", "Paint and draw"];
        let mut v: Vec<_> = order.iter().map(|n| (like("pad", n).unwrap(), *n)).collect();
        v.sort();
        assert_eq!(v.iter().map(|x| x.1).collect::<Vec<_>>(), order);
        assert_eq!([like("pad", "dap"), like("x", "a box"), like("z", "box")].map(|l| l.map(|l| l.0)), [None, Some(4), None]);
        assert_eq!(like("", "anything").map(|l| l.0), Some(2));
    }
    #[test]
    fn finds_it_and_what_it_may_become() {
        with("typed", &[r"Pad things\", "Pad.exe", "Pad.exe.config", "other.txt", r"SwiftPad\"], |d| {
            assert_eq!(found(format!(r"{d}\pad.exe")), ["Pad.exe", "Pad.exe.config"]);
            assert_eq!(found(format!(r"{d}\PAD")), ["Pad.exe", r"Pad things\", "Pad.exe.config", r"SwiftPad\"]);
            assert_eq!(found(format!(r"{d}\")), ["", r"Pad things\", r"SwiftPad\", "other.txt", "Pad.exe", "Pad.exe.config"]);
            assert!(look(&format!(r"{d}\nothing\x"), 8).is_empty());
        });
    }
    #[test]
    fn guesses_the_folders_on_the_way() {
        with("way", &[r"SwiftPad\dist\", r"SwiftPad\docs\", r"Notepads\disc\", r"Pod\dist\"], |d| {
            assert_eq!(found(format!(r"{d}\pad\di")), [r"SwiftPad\dist\", r"Notepads\disc\"]);
            assert_eq!(found(format!(r"{d}\pad\")), [r"SwiftPad\", r"Notepads\", r"SwiftPad\dist\", r"SwiftPad\docs\"]);
            // What is there is no guess.
            std::fs::create_dir_all(format!(r"{d}\Pad")).unwrap();
            assert!(found(format!(r"{d}\pad\di")).is_empty());
        });
    }
    #[test]
    fn nobody_guesses_at_computers() {
        assert_eq!(parts(r"\\nas\films\a\b"), Some((r"\\nas\films\".into(), vec!["a", "b"])));
        assert_eq!(parts(r"D:\Apps\Pad"), Some((r"D:\".into(), vec!["Apps", "Pad"])));
        assert_eq!([whole(r"D:\Apps", true), whole(r"D:\", true), whole(r"D:\a.txt", false)], [r"D:\Apps\", r"D:\", r"D:\a.txt"]);
    }
}
