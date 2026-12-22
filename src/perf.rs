//! What Aperture itself costs: CPU time of the process and of each of its threads, and
//! memory. Written to the status file so the settings app and bug reports can show it.

use std::collections::HashMap;
use std::time::Instant;

/// (thread id, name, CPU time in 100 ns)
type Threads = Vec<(u32, String, u64)>;

pub struct Perf {
    last: HashMap<u32, u64>,
    at: Instant,
    /// Milliseconds spent per step of the main loop since the last report.
    steps: Vec<(&'static str, f64)>,
}

/// A report covering the time since the previous one.
pub struct Report {
    /// Percent of the whole CPU (all threads of the machine = 100).
    pub cpu_pct: f64,
    pub mem_mb: u64,
    /// "main 6.1|sys-extra 1.2": percent of one CPU thread, the busiest first.
    pub threads: String,
    /// "sensors 21|draw 12|send 8": milliseconds per second of the main loop.
    pub steps: String,
}

impl Default for Perf {
    fn default() -> Self {
        Perf { last: threads().into_iter().map(|t| (t.0, t.2)).collect(), at: Instant::now(), steps: Vec::new() }
    }
}

impl Perf {
    pub fn add(&mut self, step: &'static str, since: Instant) {
        let ms = since.elapsed().as_secs_f64() * 1000.0;
        match self.steps.iter_mut().find(|s| s.0 == step) {
            Some(s) => s.1 += ms,
            None => self.steps.push((step, ms)),
        }
    }

    /// Every 10 seconds; `None` in between.
    pub fn report(&mut self) -> Option<Report> {
        let secs = self.at.elapsed().as_secs_f64();
        if secs < 10.0 {
            return None;
        }
        let now = threads();
        let mut use_: Vec<(String, f64)> = now
            .iter()
            .map(|(id, name, t)| (name.clone(), t.saturating_sub(self.last.get(id).copied().unwrap_or(0)) as f64 / 1e7 / secs * 100.0))
            .collect();
        let total: f64 = use_.iter().map(|u| u.1).sum();
        use_.sort_by(|a, b| b.1.total_cmp(&a.1));
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
        let r = Report {
            cpu_pct: total / cores,
            mem_mb: memory_mb(),
            threads: use_.iter().take(6).filter(|u| u.1 >= 0.05).map(|(n, p)| format!("{n} {p:.1}")).collect::<Vec<_>>().join("|"),
            steps: self.steps.iter().map(|(n, ms)| format!("{n} {:.1}", ms / secs)).collect::<Vec<_>>().join("|"),
        };
        self.last = now.into_iter().map(|t| (t.0, t.2)).collect();
        self.at = Instant::now();
        self.steps.clear();
        Some(r)
    }
}

#[cfg(windows)]
fn threads() -> Threads {
    use std::ffi::c_void;
    #[repr(C)]
    struct Entry {
        size: u32,
        usage: u32,
        tid: u32,
        pid: u32,
        base: i32,
        delta: i32,
        flags: u32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
        fn Thread32First(h: isize, e: *mut Entry) -> i32;
        fn Thread32Next(h: isize, e: *mut Entry) -> i32;
        fn OpenThread(access: u32, inherit: i32, tid: u32) -> isize;
        fn GetThreadTimes(h: isize, c: *mut u64, e: *mut u64, k: *mut u64, u: *mut u64) -> i32;
        fn GetThreadDescription(h: isize, d: *mut *mut u16) -> i32;
        fn LocalFree(p: *mut c_void) -> *mut c_void;
        fn CloseHandle(h: isize) -> i32;
    }
    let mut out = Vec::new();
    let me = std::process::id();
    unsafe {
        let snap = CreateToolhelp32Snapshot(4 /* THREAD */, 0);
        if snap == -1 {
            return out;
        }
        let mut e: Entry = std::mem::zeroed();
        e.size = std::mem::size_of::<Entry>() as u32;
        let mut ok = Thread32First(snap, &mut e);
        while ok != 0 {
            if e.pid == me {
                let h = OpenThread(0x0800 /* QUERY_LIMITED */, 0, e.tid);
                if h != 0 {
                    let (mut c, mut x, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
                    let mut name = String::new();
                    let mut d: *mut u16 = std::ptr::null_mut();
                    if GetThreadDescription(h, &mut d) >= 0 && !d.is_null() {
                        let n = (0..64).take_while(|i| *d.add(*i) != 0).count();
                        name = String::from_utf16_lossy(std::slice::from_raw_parts(d, n));
                        LocalFree(d.cast());
                    }
                    if GetThreadTimes(h, &mut c, &mut x, &mut k, &mut u) != 0 {
                        out.push((e.tid, if name.is_empty() { "system".into() } else { name }, k + u));
                    }
                    CloseHandle(h);
                }
            }
            ok = Thread32Next(snap, &mut e);
        }
        CloseHandle(snap);
    }
    out
}

#[cfg(windows)]
fn memory_mb() -> u64 {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        faults: u32,
        sizes: [usize; 9],
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(h: isize, c: *mut Counters, cb: u32) -> i32;
    }
    let mut c = Counters::default();
    let cb = std::mem::size_of::<Counters>() as u32;
    c.cb = cb;
    // the last field is PrivateUsage
    if unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, cb) } != 0 { (c.sizes[8] / 1_048_576) as u64 } else { 0 }
}

#[cfg(target_os = "linux")]
fn threads() -> Threads {
    let Ok(rd) = std::fs::read_dir("/proc/self/task") else { return Vec::new() };
    rd.flatten()
        .filter_map(|e| {
            let s = std::fs::read_to_string(e.path().join("stat")).ok()?;
            let (a, b) = (s.find('(')?, s.rfind(')')?);
            let f: Vec<&str> = s[b + 2..].split_whitespace().collect();
            // utime + stime in 10 ms ticks
            let t = f.get(11)?.parse::<u64>().ok()? + f.get(12)?.parse::<u64>().ok()?;
            Some((e.file_name().to_string_lossy().parse().ok()?, s[a + 1..b].to_string(), t * 100_000))
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn memory_mb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("RssAnon:")).and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok()))
        .unwrap_or(0)
        / 1024
}

#[cfg(not(any(windows, target_os = "linux")))]
fn threads() -> Threads {
    Vec::new()
}
#[cfg(not(any(windows, target_os = "linux")))]
fn memory_mb() -> u64 {
    0
}
