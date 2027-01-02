//! A path that was typed or pasted into search: what is there, and what it may become.
use crate::files::Hit;
use std::path::Path;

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

/// What is there, then what begins like it: folders first, by name.
pub fn look(path: &str, max: usize) -> Vec<Hit> {
    let hit = |p: &Path, folder| {
        let path = p.to_string_lossy().into_owned();
        Hit { name: p.file_name().map_or(path.clone(), |n| n.to_string_lossy().into_owned()), path, folder }
    };
    let p = Path::new(path);
    let mut out: Vec<Hit> = std::fs::metadata(p).ok().map(|m| hit(p, m.is_dir())).into_iter().collect();
    let Some((dir, start)) = path.rsplit_once('\\') else { return out };
    let start = start.to_lowercase();
    let Ok(all) = std::fs::read_dir(format!("{dir}\\")) else { return out };
    let mut more: Vec<Hit> = all
        .take(MOST)
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            name.starts_with(&start) && name != start
        })
        .map(|e| hit(&e.path(), e.path().is_dir()))
        .collect();
    more.sort_by_cached_key(|h| (!h.folder, h.name.to_lowercase()));
    out.extend(more);
    out.truncate(max);
    out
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
    #[test]
    fn finds_it_and_what_it_may_become() {
        let dir = std::env::temp_dir().join(format!("horizon-typed-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Pad things")).unwrap();
        for f in ["Pad.exe", "Pad.exe.config", "other.txt"] {
            std::fs::write(dir.join(f), "").unwrap();
        }
        let names = |end: &str| look(&format!("{}{end}", dir.display()), 8).into_iter().map(|h| (h.name, h.folder)).collect::<Vec<_>>();
        let of = |v: &[(&str, bool)]| v.iter().map(|(n, f)| (n.to_string(), *f)).collect::<Vec<_>>();
        let (exact, part, all, none) = (names(r"\pad.exe"), names(r"\PAD"), names(r"\"), names(r"\nothing\x"));
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(exact[1..], of(&[("Pad.exe.config", false)]));
        assert!(exact[0].0.eq_ignore_ascii_case("pad.exe") && !exact[0].1);
        assert_eq!(part, of(&[("Pad things", true), ("Pad.exe", false), ("Pad.exe.config", false)]));
        assert_eq!((all.len(), all[0].1), (5, true), "the folder itself, then what is in it");
        assert!(none.is_empty());
    }
}
