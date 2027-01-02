//! Lets Wallpaper Engine stand still and go on again, and remembers that it was us. Whoever else has paused it, be it the
//! user, its own rules or a picture chosen instead, is left alone.
use crate::util::{hwnd, text};
use crate::wallpaper::{engine, engine_exe, engine_home, stopped_by_us, tell_engine};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::XboxController::*;
use windows::Win32::UI::Input::*;

/// Does Rubylight have a display that is in use? One that is only installed does not count.
pub fn streams() -> bool {
    (0..).map_while(|i| {
        let mut d = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        unsafe { EnumDisplayDevicesW(None, i, &mut d, 0) }.as_bool().then_some(d)
    })
    .any(|d| d.StateFlags.contains(DISPLAY_DEVICE_ATTACHED_TO_DESKTOP) && vitral_core::calm::streams(&text(&d.DeviceString)))
}

/// The process that stands still because of us, and whether its windows were still there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    pid: u32,
    drawn: bool,
}
impl Mark {
    fn file() -> std::path::PathBuf {
        crate::util::data_dir().join("calm.txt")
    }
    fn parse(s: &str) -> Option<Mark> {
        let (pid, drawn) = s.trim().split_once(' ')?;
        Some(Mark { pid: pid.parse().ok()?, drawn: drawn == "1" })
    }
    fn read() -> Option<Mark> {
        Mark::parse(&std::fs::read_to_string(Mark::file()).ok()?)
    }
    fn write(self) -> bool {
        std::fs::write(Mark::file(), format!("{} {}\n", self.pid, self.drawn as u8)).is_ok()
    }
}
/// What is wanted, when that was tried last, and since when it has been told to stand still.
struct State {
    still: bool,
    turn: u32,
    tried: Option<Instant>,
    told: Option<Instant>,
}
/// One after the other.
static WAKE: Mutex<()> = Mutex::new(());
static STATE: Mutex<State> = Mutex::new(State { still: false, turn: 0, tried: None, told: None });

/// Does it stand still because of us?
pub fn is_still() -> bool {
    Mark::read().is_some()
}
/// Say as often as you like what is wanted.
pub fn want(still: bool) {
    let mut s = STATE.lock().unwrap();
    if still {
        let soon = Duration::from_secs(vitral_core::calm::AGAIN - 10);
        if s.still && (is_still() || s.tried.is_some_and(|t| t.elapsed() < soon)) {
            return;
        }
        s.still = true;
        s.turn += 1;
        s.tried = Some(Instant::now());
        let turn = s.turn;
        crate::util::thread("calm", move || rest(turn));
    } else if s.still || is_still() {
        s.still = false;
        s.turn += 1;
        if is_still() {
            crate::util::thread("calm", wake);
        }
    }
}
fn rest(turn: u32) {
    // One that stands still already does so for somebody else, who will want it to stay that way.
    let Some(pid) = engine().filter(|_| !is_still() && moves()) else { return };
    let mut s = STATE.lock().unwrap();
    if s.turn != turn || !(Mark { pid, drawn: false }).write() {
        return;
    }
    tell_engine("pause");
    s.told = Some(Instant::now());
    drop(s);
    std::thread::sleep(Duration::from_secs(1));
    let s = STATE.lock().unwrap();
    if s.turn == turn && engine() == Some(pid) {
        Mark { pid, drawn: true }.write();
    }
}
/// It goes on if it was us. Also for what comes after us, when we ended in the middle.
pub fn wake() {
    let _one = WAKE.lock().unwrap();
    let told = {
        let mut s = STATE.lock().unwrap();
        (s.still, s.turn) = (false, s.turn + 1);
        s.told
    };
    let Some(m) = Mark::read() else { return };
    // Both are programs of their own: the later one must not come first.
    if let Some(t) = told {
        std::thread::sleep(Duration::from_millis(700).saturating_sub(t.elapsed()));
    }
    let same = ours().iter().any(|p| *p == m.pid);
    let stopped = stopped_by_us(m.pid) || m.drawn && engine().is_none();
    if same && !stopped {
        tell_engine("play");
    }
    let _ = std::fs::remove_file(Mark::file());
}

/// All processes of Wallpaper Engine.
fn ours() -> Vec<u32> {
    let Some(home) = engine_exe().and_then(|_| engine_home()).map(|h| h.to_string_lossy().to_lowercase()) else { return vec![] };
    let mut out = vec![];
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(s, &mut e).is_ok();
        while more {
            let near = text(&e.szExeFile).to_lowercase().contains("wallpaper");
            if near && crate::util::process_path(e.th32ProcessID).is_some_and(|p| p.to_lowercase().starts_with(&home)) {
                out.push(e.th32ProcessID);
            }
            more = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
    }
    out
}
/// How long they have kept the processor busy, in ms.
fn busy() -> u64 {
    let one = |pid: u32| unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut a, mut b, mut kernel, mut user) = Default::default();
        let r = GetProcessTimes(p, &mut a, &mut b, &mut kernel, &mut user);
        let _ = CloseHandle(p);
        let ms = |t: FILETIME| ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) / 10_000;
        r.ok().map(|_| ms(kernel) + ms(user))
    };
    ours().into_iter().filter_map(one).sum()
}
/// It does not say whether it is paused. Drawing took 400 to 1500 ms in this time (January 2027, a page on two displays).
fn moves() -> bool {
    let before = busy();
    std::thread::sleep(Duration::from_secs(2));
    busy().saturating_sub(before) > 120
}

/// Tell this window of every input, whoever it is for, or no longer.
pub fn listen(window: isize, on: bool) {
    let (flags, to) = if on { (RIDEV_INPUTSINK, hwnd(window)) } else { (RIDEV_REMOVE, HWND::default()) };
    const DESKTOP: u16 = 1;
    const MOUSE: u16 = 2;
    const KEYBOARD: u16 = 6;
    let all = [MOUSE, KEYBOARD].map(|usage| RAWINPUTDEVICE { usUsagePage: DESKTOP, usUsage: usage, dwFlags: flags, hwndTarget: to });
    if let Err(e) = unsafe { RegisterRawInputDevices(&all, size_of::<RAWINPUTDEVICE>() as u32) } {
        eprintln!("calm: {e}");
    }
}

/// The controllers that are there, and how they are held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pads([Option<(u16, [i32; 6])>; 4]);
impl Pads {
    /// `known`: look only at those that were there.
    pub fn now(known: Option<&Pads>) -> Pads {
        let mut out = Pads::default();
        for (i, pad) in out.0.iter_mut().enumerate().filter(|(i, _)| known.is_none_or(|k| k.0[*i].is_some())) {
            let mut s = XINPUT_STATE::default();
            if unsafe { XInputGetState(i as u32, &mut s) } == 0 {
                let g = s.Gamepad;
                let side = |v: i16| v as i32;
                *pad = Some((g.wButtons.0, [side(g.sThumbLX), side(g.sThumbLY), side(g.sThumbRX), side(g.sThumbRY), g.bLeftTrigger as i32 * 128, g.bRightTrigger as i32 * 128]));
            }
        }
        out
    }
    pub fn any(&self) -> bool {
        self.0.iter().any(|p| p.is_some())
    }
    /// Somebody has touched one: sticks tremble a little by themselves.
    pub fn touched(&self, was: &Pads) -> bool {
        self.0.iter().zip(&was.0).any(|(a, b)| match (a, b) {
            (Some(a), Some(b)) => a.0 != b.0 || a.1.iter().zip(&b.1).any(|(a, b)| a.abs_diff(*b) > 6000),
            (a, b) => a.is_some() && b.is_none(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_that_it_was_us() {
        assert_eq!(Mark::parse("42 1\n"), Some(Mark { pid: 42, drawn: true }));
        assert_eq!(Mark::parse("42 0"), Some(Mark { pid: 42, drawn: false }));
        assert!(Mark::parse("").is_none() && Mark::parse("x 1").is_none());
    }
    #[test]
    fn a_trembling_stick_is_nobody() {
        let pad = |buttons, x| Pads([Some((buttons, [x, 0, 0, 0, 0, 0])), None, None, None]);
        assert!(!pad(0, 900).touched(&pad(0, 0)) && !Pads::default().touched(&pad(0, 0)));
        assert!(pad(1, 0).touched(&pad(0, 0)) && pad(0, 20_000).touched(&pad(0, 0)) && pad(0, 0).touched(&Pads::default()));
    }
    /// Looks only. Say `--ignored --nocapture`.
    #[test]
    #[ignore]
    fn how_it_is() {
        let b = busy();
        std::thread::sleep(Duration::from_secs(2));
        println!("streams {} processes {} busy {} ms in 2 s, pads {:?}", streams(), ours().len(), busy() - b, Pads::now(None));
    }
}
