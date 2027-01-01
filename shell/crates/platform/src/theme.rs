//! The colour a wallpaper of Wallpaper Engine brings along, and hearing of another one at once.
use vitral_core::color::Color;
use vitral_core::sets::Belongs;
use vitral_core::theme;
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Threading::*;

/// What the wallpaper on the main display says it is, if Wallpaper Engine draws one that says it.
pub fn accent() -> (Option<Color>, Belongs) {
    file().map_or((None, None), |f| of(&f))
}
/// The same of a wallpaper that is not on the desktop yet, by one of its files.
pub fn of(file: &str) -> (Option<Color>, Belongs) {
    let shop = crate::wallpaper::workshop().map(|w| w.0);
    (theme::of(Path::new(file), shop.as_deref()), theme::belongs(Path::new(file), shop.as_deref()))
}
fn file() -> Option<String> {
    if !crate::wallpaper::engine_draws() {
        return None;
    }
    let (config, user) = crate::wallpaper::engine_config();
    let all = crate::wallpaper::screens();
    let main = all.iter().position(|s| (s.1 .0, s.1 .1) == (0, 0))?;
    let names: Vec<String> = all.into_iter().map(|s| s.0).collect();
    theme::shown(&config, &user, &names, main)
}

/// Whatever is written when the wallpaper changes, by whom it may be.
pub(crate) struct Changes(Vec<HANDLE>);
/// Wallpaper Engine writes its file several times in a row.
const QUIET: Duration = Duration::from_millis(400);
/// Nobody says when it is told to rest from its own menu.
const GLANCE: Duration = Duration::from_secs(60);
/// It draws nothing yet: this often somebody looks whether it does.
const AWAIT: Duration = Duration::from_secs(5);

impl Changes {
    pub(crate) fn new() -> Changes {
        let themes = std::env::var_os("APPDATA").map(|a| Path::new(&a).join(r"Microsoft\Windows\Themes"));
        Changes::of(crate::wallpaper::engine_home().into_iter().chain(themes))
    }
    fn of(dirs: impl IntoIterator<Item = PathBuf>) -> Changes {
        let one = |d: PathBuf| unsafe { FindFirstChangeNotificationW(&HSTRING::from(d.as_path()), false, FILE_NOTIFY_CHANGE_LAST_WRITE | FILE_NOTIFY_CHANGE_FILE_NAME) }.ok();
        Changes(dirs.into_iter().filter_map(one).collect())
    }
    /// Sleeps until one of them was written and has been left alone since, or Wallpaper Engine (`pid`) has ended, or it
    /// is time to look anyway.
    pub(crate) fn wait(&self, pid: Option<u32>) {
        let engine = pid.and_then(|p| unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, p) }.ok());
        let most = if self.0.is_empty() || pid.is_none() { AWAIT } else { GLANCE };
        let mut on = self.0.clone();
        on.extend(engine);
        if self.woken(&on, most) {
            // Not for ever: something else may be writing there all the time.
            for _ in 0..8 {
                if !self.woken(&self.0, QUIET) {
                    break;
                }
            }
        }
        if let Some(h) = engine {
            let _ = unsafe { CloseHandle(h) };
        }
    }
    fn woken(&self, on: &[HANDLE], most: Duration) -> bool {
        if on.is_empty() {
            std::thread::sleep(most);
            return false;
        }
        let r = unsafe { WaitForMultipleObjects(on, false, most.as_millis() as u32) };
        let i = r.0.wrapping_sub(WAIT_OBJECT_0.0) as usize;
        if let Some(h) = self.0.get(i) {
            let _ = unsafe { FindNextChangeNotification(*h) };
        } else if r == WAIT_FAILED {
            std::thread::sleep(most);
        }
        i < on.len()
    }
}
impl Drop for Changes {
    fn drop(&mut self) {
        for h in &self.0 {
            let _ = unsafe { FindCloseChangeNotification(*h) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;
    #[test]
    fn hears_of_a_file_that_was_written() {
        let dir = std::env::temp_dir().join(format!("horizon-changes-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let c = Changes::of([dir.clone(), dir.join("not there")]);
        assert_eq!(c.0.len(), 1);
        assert!(!c.woken(&c.0, Duration::from_millis(50)));
        let to = dir.join("config.json");
        let writer = std::thread::spawn(move || {
            for i in 0..3 {
                std::thread::sleep(Duration::from_millis(100));
                std::fs::write(&to, i.to_string()).unwrap();
            }
        });
        let t = Instant::now();
        // This process stands for Wallpaper Engine.
        c.wait(Some(std::process::id()));
        writer.join().unwrap();
        let took = t.elapsed();
        assert!(took > Duration::from_millis(500) && took < Duration::from_secs(4), "{took:?}");
        assert!(!c.woken(&c.0, Duration::from_millis(50)), "all three were one change");
        drop(c);
        let _ = std::fs::remove_dir_all(dir);
    }
    /// `--ignored --nocapture`: what this desktop shows. Changes nothing.
    #[test]
    #[ignore = "looks at this desktop"]
    fn what_this_desktop_says() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        println!("draws {} screens {:?}", crate::wallpaper::engine_draws(), crate::wallpaper::screens());
        println!("accent {:?}", (accent().0.map(|c| c.hex()), accent().1));
        println!("{}", crate::wallpaper::why());
    }
}
