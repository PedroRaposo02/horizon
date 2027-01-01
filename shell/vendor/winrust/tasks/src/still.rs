//! The window drawn into a picture, with made-up readings and without a window on the screen:
//! `vitral-shell.exe --tasks --still out.png [page=performance] [of=mem] [look=cockpit|eclipse|spring|summer|autumn|winter] [size=1120x740] [scale=1.25] [light] [accent=#f2a65a] [heavy]`.
//! `idle=20` instead reads this PC for that many seconds as an open window does, and says what that took.
use crate::{app::*, data::*, draw::PerfKind, hw, model::Page, ui::*};
use vitral_shapes::color::{Color, rgb};
use std::{collections::VecDeque, ptr::null_mut, time::{Duration, Instant}};
use winapi::um::wingdi::*;
use windows_sys::Win32::Graphics::GdiPlus as gp;

pub const FLAG: &str = "--still";

pub fn val<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    args.iter().find_map(|a| a.strip_prefix(key)?.strip_prefix('='))
}

/// A folder that is not the user's, with the look asked for.
pub fn folder(args: &[String]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("horizon-still-{}", std::process::id()));
    let seed = val(args, "accent").and_then(Color::parse).unwrap_or(rgb(0xf2a65a));
    let _ = write_look(&dir, &crate::ui::Look { dark: !args.iter().any(|a| a == "light"), seed, font: val(args, "font").unwrap_or("").into(), skin: Skin::named(val(args, "look").unwrap_or("")) });
    dir
}

pub fn size(args: &[String]) -> (i32, i32) {
    val(args, "size").and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).unwrap_or((1120, 740))
}

pub struct Canvas {
    pub dc: windef::HDC,
    bmp: windef::HBITMAP,
    pub pixels: &'static [u32],
}
use winapi::shared::windef;

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        unsafe {
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let (dc, mut bits) = (CreateCompatibleDC(null_mut()), null_mut());
            let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            SelectObject(dc, bmp as _);
            Canvas { dc, bmp, pixels: std::slice::from_raw_parts(bits.cast(), (w * h) as usize) } // it lives as long as the program
        }
    }
    fn save(&self, path: &str) -> bool {
        const PNG: windows_sys::core::GUID = windows_sys::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
        let w: Vec<u16> = path.encode_utf16().chain([0]).collect();
        unsafe {
            let (mut token, input) = (0, gp::GdiplusStartupInput { GdiplusVersion: 1, ..std::mem::zeroed() });
            gp::GdiplusStartup(&mut token, &input, null_mut());
            let mut b = null_mut();
            gp::GdipCreateBitmapFromHBITMAP(self.bmp as _, null_mut(), &mut b) == 0 && gp::GdipSaveImageToFile(b as _, w.as_ptr(), &PNG, std::ptr::null()) == 0
        }
    }
}

fn spent() -> Duration {
    unsafe {
        let mut t: [winapi::shared::minwindef::FILETIME; 4] = std::mem::zeroed();
        let [a, b, k, u] = &mut t;
        winapi::um::processthreadsapi::GetProcessTimes(winapi::um::processthreadsapi::GetCurrentProcess(), a, b, k, u);
        let n = |f: &winapi::shared::minwindef::FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
        Duration::from_nanos((n(k) + n(u)) * 100)
    }
}

pub fn private_mb() -> f64 {
    unsafe {
        let mut m: winapi::um::psapi::PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        winapi::um::psapi::GetProcessMemoryInfo(winapi::um::processthreadsapi::GetCurrentProcess(), &mut m as *mut _ as _, size_of_val(&m) as u32);
        m.PrivateUsage as f64 / 1048576.0
    }
}

pub fn run(app: &App, args: &[String]) {
    draw_all(app, args);
    let _ = std::fs::remove_dir_all(crate::store::dir());
}

fn draw_all(app: &App, args: &[String]) {
    let (w, h) = size(args);
    let (w, h) = ((w as f64 * app.scale) as i32, (h as f64 * app.scale) as i32);
    let c = Canvas::new(w, h);
    let all = R::new(0, 0, w, h);
    let page = match val(args, "page").unwrap_or("processes") {
        "performance" => Page::Performance,
        "insights" => Page::Insights,
        "settings" => Page::Settings,
        "services" => Page::Services,
        "details" => Page::Details,
        "users" => Page::Users,
        "startup" => Page::Startup,
        "rules" => Page::Rules,
        "history" => Page::History,
        _ => Page::Processes,
    };
    app.ui.borrow_mut().page = page;
    if let Some(n) = val(args, "idle").and_then(|n| n.parse::<u32>().ok()) {
        return idle(app, &c, all, n);
    }
    made_up(&mut app.data.borrow_mut(), args.iter().any(|a| a == "heavy"));
    {
        let mut d = app.data.borrow_mut();
        let mut ui = app.ui.borrow_mut();
        ui.perf_sel = match val(args, "of").unwrap_or("cpu") {
            "mem" => PerfKind::Mem,
            "disk" => PerfKind::Disk(0),
            "net" => PerfKind::Nic(0),
            "gpu" => PerfKind::Gpu(0),
            "cores" => {
                d.cfg.cpu_graph = 1;
                PerfKind::Cpu
            }
            _ => PerfKind::Cpu,
        };
        ui.run = args.iter().any(|a| a == "run");
    }
    app.rebuild();
    if let Some(i) = val(args, "row").and_then(|n| n.parse::<usize>().ok()) {
        let mut ui = app.ui.borrow_mut();
        ui.sel = ui.rows.get(i).map(|r| r.key.clone());
        ui.hit = Hit::Row(i + 2);
    }
    app.paint_on(c.dc, w, h, vec![all], &app.data.borrow(), &mut app.ui.borrow_mut());
    if !args.first().is_some_and(|out| c.save(out)) {
        eprintln!("no picture written");
    }
    let t = Instant::now();
    for _ in 0..50 {
        app.paint_on(c.dc, w, h, vec![all], &app.data.borrow(), &mut app.ui.borrow_mut());
    }
    println!("whole window {:.2} ms, {:.1} MB", t.elapsed().as_secs_f64() * 20.0, private_mb());
}

/// As the window does it: a reading every second, then what looks different is painted.
fn idle(app: &App, c: &Canvas, all: R, secs: u32) {
    ask::time_it();
    let paint = || {
        let parts = ask::taken().into_iter().map(|r| r.unwrap_or(all)).collect::<Vec<_>>();
        if !parts.is_empty() {
            app.paint_on(c.dc, all.r, all.b, parts, &app.data.borrow(), &mut app.ui.borrow_mut());
        }
    };
    let (mut from, mut drawn) = (Duration::ZERO, Duration::ZERO);
    for i in 0..secs + 5 {
        if i == 5 { // the first ones read everything there is
            (from, drawn) = (spent(), Duration::ZERO);
        }
        let src = app.data.borrow_mut().sources(); // also takes the counters once they are ready
        let g = gather(&src);
        let t = Instant::now();
        app.data.borrow_mut().apply(g);
        app.rebuild();
        app.refresh();
        paint();
        drawn += t.elapsed();
        std::thread::sleep(Duration::from_millis(1000));
    }
    let cpu = spent() - from;
    println!("{secs} s: {:.1} ms of processor time each, {:.2} ms of it after the reading, {:.1} MB", cpu.as_secs_f64() * 1000.0 / secs as f64, drawn.as_secs_f64() * 1000.0 / secs as f64, private_mb());
}

/// A PC that nobody has.
pub fn made_up(d: &mut Data, heavy: bool) {
    let wave = |a: f32, b: f32, s: f32| -> VecDeque<f32> {
        (0..CAP).map(|i| {
            let x = i as f32;
            let v = (x * 0.21 + s).sin() * 0.5 + (x * 0.47 + s * 2.3).sin() * 0.3 + (x * 1.31 + s * 5.1).sin() * 0.2;
            let peak = (-((x - 38.0 - s) / 3.0).powi(2)).exp();
            (a + b * (v * 0.5 + peak)).max(0.0)
        }).collect()
    };
    let up = if heavy { 58.0 } else { 0.0 };
    let last = |q: &VecDeque<f32>| *q.back().unwrap();
    let rows: [(&str, &str, f32, u64, f64, f32, Option<&str>); 26] = [
        ("game.exe", "", 21.4, 3890, 4.2, 71.0, Some("Deep Field")),
        ("brave.exe", "", 6.1, 1240, 0.3, 4.0, Some("New Tab - Brave")),
        ("Code.exe", "", 3.8, 910, 0.1, 1.2, Some("Horizon - Code")),
        ("vmmemWSL", "", 2.9, 2210, 0.6, 0.0, None),
        ("explorer.exe", r"C:\Windows\explorer.exe", 0.9, 182, 0.0, 0.4, Some("Horizon")),
        ("dwm.exe", r"C:\Windows\System32\dwm.exe", 1.7, 143, 0.0, 6.2, None),
        ("vitral-shell.exe", "", 0.4, 121, 0.0, 0.8, None),
        ("notepad.exe", r"C:\Windows\notepad.exe", 0.0, 24, 0.0, 0.0, Some("notes.txt - Notepad")),
        ("node.exe", "", 1.2, 318, 0.2, 0.0, None),
        ("postgres.exe", "", 0.3, 96, 0.4, 0.0, None),
        ("python.exe", "", 0.2, 74, 0.0, 0.0, None),
        ("MsMpEng.exe", "", 0.8, 236, 1.1, 0.0, None),
        ("svchost.exe", r"C:\Windows\System32\svchost.exe", 0.6, 512, 0.1, 0.0, None),
        ("SearchHost.exe", "", 0.0, 164, 0.0, 0.0, None),
        ("audiodg.exe", "", 0.2, 22, 0.0, 0.0, None),
        ("csrss.exe", "", 0.1, 6, 0.0, 0.1, None),
        ("winlogon.exe", "", 0.0, 8, 0.0, 0.0, None),
        ("services.exe", "", 0.1, 11, 0.0, 0.0, None),
        ("lsass.exe", "", 0.0, 21, 0.0, 0.0, None),
        ("spoolsv.exe", "", 0.0, 9, 0.0, 0.0, None),
        ("docker.exe", "", 0.3, 88, 0.0, 0.0, None),
        ("wallpaper64.exe", "", 0.7, 204, 0.0, 3.1, None),
        ("Flow.Launcher.exe", "", 0.0, 132, 0.0, 0.0, None),
        ("glazewm.exe", "", 0.1, 34, 0.0, 0.0, None),
        ("RuntimeBroker.exe", "", 0.0, 41, 0.0, 0.0, None),
        ("fontdrvhost.exe", "", 0.0, 3, 0.0, 0.0, None),
    ];
    d.procs = rows.iter().enumerate().map(|(i, &(name, exe, cpu, mb, disk, gpu, title))| Proc {
        pid: 1000 + i as u32 * 36, ppid: 0, name: name.into(), exe: (!exe.is_empty()).then(|| exe.into()), cmd: String::new(), start_time: 0, cpu: cpu * if heavy { 2.4 } else { 1.0 }, avg: cpu, mem: mb << 20, commit: mb << 20,
        disk: disk * 1048576.0, net: 0.0, gpu, reasons: vec![], title: title.map(Into::into), user: "You".into(),
    }).collect();
    for name in ["Spooler", "Audiosrv", "Dnscache", "EventLog", "BITS", "Themes", "WSearch", "W32Time"] {
        d.svcs.push(crate::sys::Svc { name: name.into(), display: name.into(), pid: 1200, running: name != "BITS" });
    }
    d.startup = Some(vec![]);
    (d.ticks, d.cpu_count, d.cpu_brand) = (60, 8, "Processor 8-Core @ 3.20 GHz".into());
    let s = &mut d.series;
    (s.cpu, s.mem, s.gpu) = (wave(28.0 + up * 0.9, 34.0, 0.3), wave(61.0 + up * 0.5, 3.0, 1.0), wave(46.0 + up * 0.7, 40.0, 2.0));
    (s.kernel, s.disk) = (wave(8.0, 9.0, 0.3), wave(9.0 + up, 30.0, 3.0));
    (s.rx, s.tx) = (wave(5200.0, 9000.0, 4.0), wave(900.0, 1100.0, 2.2));
    s.cores = (0..8).map(|i| wave(24.0 + up * 0.9, 50.0, i as f32 * 1.7)).collect();
    s.core_kernel = (0..8).map(|i| wave(6.0, 9.0, i as f32)).collect();
    d.cpu_total = last(&d.series.cpu).min(100.0);
    d.mem_pct = last(&d.series.mem).min(100.0);
    (d.mem_total, d.mem_used) = (16 << 30, ((16u64 << 30) as f32 * d.mem_pct / 100.0) as u64);
    let p = &mut d.sample;
    (p.cpu_perf, p.disk_active, p.gpu_total, p.net_util) = (118.0, last(&d.series.disk).min(100.0), last(&d.series.gpu).min(100.0), 0.7);
    (p.mem_standby, p.mem_modified, p.mem_free) = (3 << 30, 200 << 20, 1 << 30);
    p.net = Some(crate::perf::NetIf { name: "Ethernet".into(), rx: 650e3, tx: 112e3, bw: 1e9 });
    let m = &mut d.meminfo;
    (m.processes, m.threads, m.handles) = (214, 3120, 98400);
    d.disks = vec![disk(0, "C:", "NVMe 1 TB", d.series.disk.clone(), wave(3.0, 60.0, 3.0), wave(1.0, 20.0, 1.0)), disk(1, "D:", "SATA 2 TB", wave(1.0, 4.0, 1.5), wave(0.0, 6.0, 1.0), wave(0.0, 2.0, 1.0))];
    d.nics = vec![NicState { name: "Ethernet Controller".into(), rx: 650e3, tx: 112e3, bw: 1e9, s_rx: d.series.rx.clone(), s_tx: d.series.tx.clone() }];
    let adapter = |name: &str, luid| crate::gpu::Adapter { name: name.into(), vendor: 0, luid: (luid, 0), dedicated: 4 << 30, shared: 8 << 30, dx: "DirectX 12 (FL 12.1)".into(), location: "PCI bus 1, device 0, function 0".into(), npu: false, software: false };
    let g = d.series.gpu.clone();
    d.gpus = vec![GpuState {
        adapter: adapter("Graphics 4 GB", 1), reg: hw::GpuReg::default(), util: last(&g).min(100.0), ded_used: 2900 << 20, shr_used: 210 << 20, temp: Some(if heavy { 86.0 } else { 64.0 }),
        series: GpuSeries { total: g.clone(), g3d: g, gcopy: wave(3.0, 9.0, 1.0), genc: wave(0.0, 0.5, 1.0), gdec: wave(4.0, 12.0, 2.0), ded: wave(2700.0, 300.0, 1.0), shr: wave(200.0, 30.0, 1.0) },
    }];
}

fn disk(number: u32, letters: &str, model: &str, s_active: VecDeque<f32>, s_rd: VecDeque<f32>, s_wr: VecDeque<f32>) -> DiskState {
    let info = hw::DiskInfo { number, model: model.into(), kind: "SSD".into(), bus: "NVMe".into(), capacity: 1000 << 30, formatted: 998 << 30 };
    DiskState { number, letters: letters.into(), info, formatted: 998 << 30, active: s_active.back().copied().unwrap_or(0.0), rd: 3.4e6, wr: 0.9e6, ms: 0.6, s_active, s_rd, s_wr }
}
