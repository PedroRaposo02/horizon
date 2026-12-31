//! The recycle bin.
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use std::sync::Mutex;
use std::time::Instant;
use windows::Win32::UI::Shell::{SHEmptyRecycleBinW, SHQueryRecycleBinW, SHQUERYRBINFO};

/// Is there anything in it? A menu asks every time it is drawn, so the answer holds for a second.
pub fn full() -> bool {
    static KNOWN: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap();
    if let Some((_, full)) = known.filter(|k| k.0.elapsed().as_millis() < 1000) {
        return full;
    }
    let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    // Not knowing it is no reason to hide the way to empty it.
    let full = unsafe { SHQueryRecycleBinW(None, &mut info) }.is_err() || info.i64NumItems > 0;
    *known = Some((Instant::now(), full));
    full
}

/// Empties it on all drives. Windows asks first, and says it if there is nothing in it.
pub fn empty() {
    std::thread::spawn(|| unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = SHEmptyRecycleBinW(None, None, 0);
    });
}
