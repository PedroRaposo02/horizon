//! Flow Launcher in the look of Horizon. Only the files that `flow\install.ps1` has put there; without them nothing happens.
use crate::util::thread;
use vitral_core::color::Color;
use vitral_core::config::Skin;
use vitral_core::flow::{dyed, theme, MARK};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

/// A colour that is still being chosen changes many times.
const SETTLE: Duration = Duration::from_millis(900);
static WISH: Mutex<Option<(Skin, Color)>> = Mutex::new(None);

pub fn wear(skin: Skin, accent: Color) {
    let Some(dir) = themes().filter(|d| d.join(format!("{}.xaml", theme(skin))).is_file()) else { return };
    if WISH.lock().unwrap_or_else(|e| e.into_inner()).replace((skin, accent)).is_none() {
        thread("flow", move || {
            std::thread::sleep(SETTLE);
            let wish = WISH.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(Err(e)) = wish.map(|(s, c)| put(&dir, s, c)) {
                eprintln!("flow: {e}");
            }
        });
    }
}
fn themes() -> Option<PathBuf> {
    Some(Path::new(&std::env::var_os("APPDATA")?).join(r"FlowLauncher\Themes"))
}
/// The themes first: Flow reads them as soon as the mark is there.
fn put(dir: &Path, skin: Skin, accent: Color) -> io::Result<()> {
    let mut news = false;
    for &s in Skin::ALL {
        let file = dir.join(format!("{}.xaml", theme(s)));
        if let Some(t) = fs::read_to_string(&file).ok().and_then(|t| dyed(&t, accent)) {
            whole(&file, &t)?;
            news = true;
        }
    }
    let (mark, name) = (dir.join(MARK), theme(skin));
    if news || fs::read_to_string(&mark).ok().as_deref() != Some(name) {
        whole(&mark, name)?;
    }
    Ok(())
}
/// Nobody reads half a file.
fn whole(to: &Path, text: &str) -> io::Result<()> {
    let part = to.with_extension("new");
    fs::write(&part, text)?;
    fs::rename(&part, to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vitral_core::color::rgb;
    #[test]
    fn a_look_reaches_the_folder_of_flow_once() {
        let dir = std::env::temp_dir().join(format!("horizon-flow-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let one = dir.join("Horizon Orbit.xaml");
        fs::write(&one, "<Color x:Key=\"HzAccent40\">#40F2A65A</Color>\n").unwrap();
        fs::write(dir.join("Mine.xaml"), "<Color x:Key=\"HzAccent40\">#40F2A65A</Color>\n").unwrap();
        put(&dir, Skin::Cockpit, rgb(0x102030)).unwrap();
        assert_eq!(fs::read_to_string(&one).unwrap(), "<Color x:Key=\"HzAccent40\">#40102030</Color>\n");
        assert!(fs::read_to_string(dir.join("Mine.xaml")).unwrap().contains("F2A65A"));
        assert_eq!(fs::read_to_string(dir.join(MARK)).unwrap(), "Horizon Cockpit");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
        let when = fs::metadata(dir.join(MARK)).unwrap().modified().unwrap();
        put(&dir, Skin::Cockpit, rgb(0x102030)).unwrap();
        assert_eq!(fs::metadata(dir.join(MARK)).unwrap().modified().unwrap(), when);
        fs::remove_dir_all(&dir).unwrap();
    }
}
