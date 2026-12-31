//! The recycle bin.
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::SHEmptyRecycleBinW;

/// Empties it on all drives. Windows asks first, and says it if there is nothing in it.
pub fn empty() {
    std::thread::spawn(|| unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let _ = SHEmptyRecycleBinW(None, None, 0);
    });
}
