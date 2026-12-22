//! NVIDIA graphics cards: name, load, temperature, power, clock, memory and fan.
//!
//! 1. **NVML**, the management library every GeForce driver installs (`nvml.dll` on
//!    Windows, `libnvidia-ml.so.1` on Linux), loaded at run time;
//! 2. **nvidia-smi**, the driver's command-line tool, every 2 s in the background when
//!    NVML does not start.
//!
//! Without an NVIDIA driver `NvSensor::new()` returns `None`.

use std::ffi::{c_char, c_void, CString};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

/// One reading of a card; anything the driver does not report stays `None`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub name: Option<String>,
    pub load_pct: Option<f32>,
    pub temp_c: Option<i32>,
    pub power_w: Option<i32>,
    pub clock_mhz: Option<i32>,
    pub vram_used_mb: Option<i32>,
    pub vram_total_mb: Option<i32>,
    pub fan_pct: Option<i32>,
    pub fan_rpm: Option<i32>,
}

type Dev = *mut c_void;
type InitFn = unsafe extern "C" fn() -> i32;
type CountFn = unsafe extern "C" fn(*mut u32) -> i32;
type HandleFn = unsafe extern "C" fn(u32, *mut Dev) -> i32;
type NameFn = unsafe extern "C" fn(Dev, *mut c_char, u32) -> i32;
/// (device, sensor / clock / fan number, value)
type Value1Fn = unsafe extern "C" fn(Dev, u32, *mut u32) -> i32;
type Value0Fn = unsafe extern "C" fn(Dev, *mut u32) -> i32;

#[repr(C)]
struct Memory {
    total: u64,
    free: u64,
    used: u64,
}
type MemoryFn = unsafe extern "C" fn(Dev, *mut Memory) -> i32;

#[repr(C)]
struct Utilization {
    gpu: u32,
    memory: u32,
}
type UtilFn = unsafe extern "C" fn(Dev, *mut Utilization) -> i32;

/// `nvmlTemperature_t` and `nvmlFanSpeedInfo_t` have the same shape: version, index, value.
#[repr(C)]
struct Versioned {
    version: u32,
    index: u32,
    value: u32,
}
type VersionedFn = unsafe extern "C" fn(Dev, *mut Versioned) -> i32;
/// NVML_STRUCT_VERSION(x, 1) = sizeof | (1 << 24)
const V1: u32 = 12 | (1 << 24);

#[cfg(windows)]
mod dl {
    use std::ffi::{c_void, CString};
    use windows::core::PCSTR;
    use windows::Win32::Foundation::HMODULE;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

    pub struct Lib(HMODULE);

    pub fn candidates() -> Vec<String> {
        let mut v = vec![
            "C:\\Windows\\System32\\nvml.dll".to_string(),
            "C:\\Program Files\\NVIDIA Corporation\\NVSMI\\nvml.dll".to_string(),
        ];
        if let Ok(rd) = std::fs::read_dir("C:\\Windows\\System32\\DriverStore\\FileRepository") {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().to_ascii_lowercase().starts_with("nv") {
                    let p = e.path().join("nvml.dll");
                    if p.is_file() {
                        v.push(p.to_string_lossy().into_owned());
                    }
                }
            }
        }
        v
    }

    pub fn open(path: &str) -> Option<Lib> {
        let c = CString::new(path).ok()?;
        unsafe { LoadLibraryA(PCSTR(c.as_ptr() as *const u8)) }.ok().map(Lib)
    }

    impl Lib {
        pub fn sym(&self, name: &CString) -> Option<*const c_void> {
            unsafe { GetProcAddress(self.0, PCSTR(name.as_ptr() as *const u8)) }.map(|f| f as *const c_void)
        }
    }
}

#[cfg(not(windows))]
mod dl {
    use std::ffi::{c_char, c_int, c_void, CString};

    extern "C" {
        fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    pub struct Lib(*mut c_void);

    pub fn candidates() -> Vec<String> {
        vec!["libnvidia-ml.so.1".into(), "libnvidia-ml.so".into()]
    }

    pub fn open(path: &str) -> Option<Lib> {
        let c = CString::new(path).ok()?;
        let h = unsafe { dlopen(c.as_ptr(), 2 /* RTLD_NOW */) };
        (!h.is_null()).then_some(Lib(h))
    }

    impl Lib {
        pub fn sym(&self, name: &CString) -> Option<*const c_void> {
            let p = unsafe { dlsym(self.0, name.as_ptr()) };
            (!p.is_null()).then_some(p as *const c_void)
        }
    }
}

struct Nvml {
    devices: Vec<(Dev, Option<String>)>,
    temp: Option<Value1Fn>,
    temp_v: Option<VersionedFn>,
    power: Option<Value0Fn>,
    clock: Option<Value1Fn>,
    memory: Option<MemoryFn>,
    util: Option<UtilFn>,
    fan: Option<Value1Fn>,
    fan1: Option<Value0Fn>,
    fan_rpm: Option<VersionedFn>,
}

impl Nvml {
    fn new() -> Result<Self, String> {
        let lib = dl::candidates().iter().find_map(|p| dl::open(p)).ok_or("NVML library not found")?;
        // SAFETY: every symbol is part of NVML's stable C interface and is given the
        // signature documented in nvml.h; the library is never unloaded.
        unsafe {
            macro_rules! sym {
                ($name:literal, $t:ty) => {
                    CString::new($name).ok().and_then(|c| lib.sym(&c)).map(|p| std::mem::transmute::<*const c_void, $t>(p))
                };
            }
            let init = sym!("nvmlInit_v2", InitFn).ok_or("nvmlInit_v2 missing")?;
            let handle = sym!("nvmlDeviceGetHandleByIndex_v2", HandleFn).ok_or("nvmlDeviceGetHandleByIndex_v2 missing")?;
            let rc = init();
            if rc != 0 {
                return Err(format!("nvmlInit error {rc}"));
            }
            let mut count = 0u32;
            if sym!("nvmlDeviceGetCount_v2", CountFn).map_or(true, |f| f(&mut count) != 0) {
                count = 1;
            }
            let get_name = sym!("nvmlDeviceGetName", NameFn);
            let mut devices = Vec::new();
            for i in 0..count.min(8) {
                let mut dev: Dev = std::ptr::null_mut();
                if handle(i, &mut dev) != 0 || dev.is_null() {
                    continue;
                }
                let mut buf = [0u8; 96];
                let name = get_name.filter(|f| f(dev, buf.as_mut_ptr().cast(), buf.len() as u32) == 0).map(|_| {
                    let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
                    String::from_utf8_lossy(&buf[..end]).trim().to_string()
                });
                devices.push((dev, name.filter(|n| !n.is_empty())));
            }
            if devices.is_empty() {
                return Err("no NVIDIA card answered".into());
            }
            Ok(Nvml {
                devices,
                temp: sym!("nvmlDeviceGetTemperature", Value1Fn),
                temp_v: sym!("nvmlDeviceGetTemperatureV", VersionedFn),
                power: sym!("nvmlDeviceGetPowerUsage", Value0Fn),
                clock: sym!("nvmlDeviceGetClockInfo", Value1Fn),
                memory: sym!("nvmlDeviceGetMemoryInfo", MemoryFn),
                util: sym!("nvmlDeviceGetUtilizationRates", UtilFn),
                fan: sym!("nvmlDeviceGetFanSpeed_v2", Value1Fn),
                fan1: sym!("nvmlDeviceGetFanSpeed", Value0Fn),
                fan_rpm: sym!("nvmlDeviceGetFanSpeedRPM", VersionedFn),
            })
        }
    }

    fn sample(&self, index: usize) -> Reading {
        let Some((dev, name)) = self.devices.get(index) else { return Reading::default() };
        let dev = *dev;
        unsafe {
            let v1 = |f: Option<Value1Fn>, i: u32| {
                let mut v = 0u32;
                f.filter(|f| f(dev, i, &mut v) == 0).map(|_| v as i32)
            };
            let v0 = |f: Option<Value0Fn>| {
                let mut v = 0u32;
                f.filter(|f| f(dev, &mut v) == 0).map(|_| v as i32)
            };
            let versioned = |f: Option<VersionedFn>| {
                let mut v = Versioned { version: V1, index: 0, value: 0 };
                f.filter(|f| f(dev, &mut v) == 0).map(|_| v.value as i32)
            };
            let mut mem = Memory { total: 0, free: 0, used: 0 };
            let mem_ok = self.memory.is_some_and(|f| f(dev, &mut mem) == 0);
            let mut util = Utilization { gpu: 0, memory: 0 };
            let util_ok = self.util.is_some_and(|f| f(dev, &mut util) == 0);
            let mb = |b: u64| (b / 1_048_576).min(i32::MAX as u64) as i32;
            Reading {
                name: name.clone(),
                load_pct: util_ok.then_some(util.gpu.min(100) as f32),
                // recent drivers (RTX 50) only answer the versioned call
                temp_c: v1(self.temp, 0).or_else(|| versioned(self.temp_v)).filter(|t| (1..=130).contains(t)),
                power_w: v0(self.power).map(|mw| mw / 1000),
                clock_mhz: v1(self.clock, 0),
                vram_used_mb: mem_ok.then_some(mb(mem.used)),
                vram_total_mb: mem_ok.then_some(mb(mem.total)),
                fan_pct: v1(self.fan, 0).or_else(|| v0(self.fan1)),
                fan_rpm: versioned(self.fan_rpm).filter(|r| (0..=20_000).contains(r)),
            }
        }
    }
}

// SAFETY: NVML is documented as thread-safe and the handles are plain references.
unsafe impl Send for Nvml {}

const SMI_FIELDS: &str = "name,utilization.gpu,temperature.gpu,power.draw,clocks.gr,memory.used,memory.total,fan.speed";

fn smi_command() -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let path = ["C:\\Windows\\System32\\nvidia-smi.exe", "C:\\Program Files\\NVIDIA Corporation\\NVSMI\\nvidia-smi.exe"]
            .into_iter()
            .find(|p| std::path::Path::new(p).is_file())
            .unwrap_or("nvidia-smi");
        let mut c = Command::new(path);
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        c
    }
    #[cfg(not(windows))]
    Command::new("nvidia-smi")
}

/// One line of `nvidia-smi --query-gpu=SMI_FIELDS --format=csv,noheader,nounits`.
fn parse_smi(line: &str) -> Option<Reading> {
    let f: Vec<&str> = line.split(',').map(str::trim).collect();
    if f.len() < 8 {
        return None;
    }
    let num = |i: usize| f[i].parse::<f32>().ok().filter(|v| v.is_finite() && *v >= 0.0);
    let int = |i: usize| num(i).map(|v| v.round() as i32);
    Some(Reading {
        name: (!f[0].is_empty()).then(|| f[0].to_string()),
        load_pct: num(1),
        temp_c: int(2),
        power_w: int(3),
        clock_mhz: int(4),
        vram_used_mb: int(5),
        vram_total_mb: int(6),
        fan_pct: int(7),
        fan_rpm: None,
    })
}

fn run_smi() -> Option<Vec<Reading>> {
    let out = smi_command()
        .args([&format!("--query-gpu={SMI_FIELDS}"), "--format=csv,noheader,nounits"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let v: Vec<Reading> = String::from_utf8_lossy(&out.stdout).lines().filter_map(parse_smi).collect();
    (out.status.success() && !v.is_empty()).then_some(v)
}

enum Source {
    Nvml(Nvml),
    Smi(Arc<Mutex<Vec<Reading>>>),
}

pub struct NvSensor {
    src: Source,
    info: String,
    names: Vec<String>,
}

impl NvSensor {
    pub fn new() -> Option<Self> {
        let label = |n: Option<String>| n.unwrap_or_else(|| "NVIDIA GPU".into());
        match Nvml::new() {
            Ok(n) => {
                let names = n.devices.iter().map(|d| label(d.1.clone())).collect();
                Some(NvSensor { src: Source::Nvml(n), info: "NVML".into(), names })
            }
            Err(why) => {
                let first = run_smi()?;
                let names = first.iter().map(|r| label(r.name.clone())).collect();
                let shared = Arc::new(Mutex::new(first));
                let out = shared.clone();
                let _ = std::thread::Builder::new().name("nvidia-smi".into()).spawn(move || loop {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    if let (Some(v), Ok(mut g)) = (run_smi(), out.lock()) {
                        *g = v;
                    }
                });
                Some(NvSensor { src: Source::Smi(shared), info: format!("nvidia-smi (NVML: {why})"), names })
            }
        }
    }

    pub fn describe(&self) -> &str {
        &self.info
    }

    /// The cards, in the driver's order.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn sample(&self, index: usize) -> Reading {
        match &self.src {
            Source::Nvml(n) => n.sample(index),
            Source::Smi(s) => s.lock().ok().and_then(|g| g.get(index).cloned()).unwrap_or_default(),
        }
    }
}

/// Text report for `--diag`.
pub fn diag() -> String {
    match NvSensor::new() {
        None => "NVIDIA: no card / driver found\n".into(),
        Some(n) => {
            let mut out = format!("NVIDIA via {}\n", n.describe());
            for i in 0..n.names().len() {
                out.push_str(&format!("  [{i}] {:?}\n", n.sample(i)));
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nvidia_smi_lines() {
        let r = parse_smi("NVIDIA GeForce RTX 5070 Ti, 34, 51, 87.40, 2310, 3120, 16303, 0").unwrap();
        assert_eq!(r.name.as_deref(), Some("NVIDIA GeForce RTX 5070 Ti"));
        assert_eq!((r.load_pct, r.temp_c, r.power_w), (Some(34.0), Some(51), Some(87)));
        assert_eq!((r.vram_used_mb, r.vram_total_mb, r.fan_pct), (Some(3120), Some(16303), Some(0)));
        // laptops report no fan and no power limit
        let r = parse_smi("NVIDIA GeForce RTX 4060 Laptop GPU, 3, 44, [N/A], 210, 10, 8188, [N/A]").unwrap();
        assert_eq!((r.power_w, r.fan_pct, r.temp_c), (None, None, Some(44)));
        assert!(parse_smi("No devices were found").is_none());
    }
}
