// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato, 2026-12-27 (part of a modified version of AMER, see NOTICE).
//! What the full performance panel says of the machine beside what the layer counts itself: the
//! processor's work, the PC's memory, and the card's temperature, power and clock from NVIDIA's
//! management library, which its driver brings. Read once a second on a thread of its own, and
//! only while the panel is open: a reading may take milliseconds, and none is a frame's.
//! What a machine does not tell stays unsaid (the card's three on AMD's and Intel's).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

/// One reading; `None`: not known on this machine.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Reading {
    /// The processor's work in percent of all its threads.
    pub(super) cpu: Option<f32>,
    /// The PC's memory in use and what it has, in bytes.
    pub(super) ram: Option<(u64, u64)>,
    /// The card's temperature in degrees Celsius, its power in watts and its clock in MHz.
    pub(super) heat: Option<u32>,
    pub(super) watts: Option<f32>,
    pub(super) clock: Option<u32>,
    /// The card holds its clock back because it is too hot.
    pub(super) hot: bool,
}

static LATEST: Mutex<Reading> = Mutex::new(Reading { cpu: None, ram: None, heat: None, watts: None, clock: None, hot: false });
static RUNS: AtomicBool = AtomicBool::new(false);
/// When the panel last asked ([`crate::host::now_ms`]).
static ASKED: AtomicU64 = AtomicU64::new(0);

/// The latest reading; starts the thread that takes them, which ends when nothing asked for 5 s.
pub(super) fn latest() -> Reading {
    ASKED.store(crate::host::now_ms(), Ordering::Relaxed);
    if !RUNS.swap(true, Ordering::AcqRel)
        && std::thread::Builder::new().name("panel sensors".to_owned()).spawn(run).is_err()
    {
        RUNS.store(false, Ordering::Release);
    }
    *LATEST.lock().unwrap_or_else(|e| e.into_inner())
}

fn run() {
    let card = Card::open();
    let mut before = cpu_times();
    while crate::host::now_ms().saturating_sub(ASKED.load(Ordering::Relaxed)) < 5_000 {
        std::thread::sleep(Duration::from_secs(1));
        let now = cpu_times();
        let cpu = before.zip(now).and_then(|(a, b)| busy(a, b));
        before = now;
        let [heat, clock] = card.as_ref().map_or([None; 2], |c| [c.heat(), c.clock()]);
        let watts = card.as_ref().and_then(Card::watts);
        let hot = card.as_ref().is_some_and(Card::hot);
        *LATEST.lock().unwrap_or_else(|e| e.into_inner()) = Reading { cpu, ram: ram(), heat, watts, clock, hot };
    }
    // A closed panel's figures are not shown when it opens again.
    *LATEST.lock().unwrap_or_else(|e| e.into_inner()) = Reading::default();
    RUNS.store(false, Ordering::Release);
}

/// The percent of the time between two readings of (idle, all) that was not idle.
fn busy(a: [u64; 2], b: [u64; 2]) -> Option<f32> {
    let [idle, all] = [0, 1].map(|i| b[i].saturating_sub(a[i]));
    (all > 0).then(|| (100.0 * (1.0 - idle as f64 / all as f64)).clamp(0.0, 100.0) as f32)
}

/// All the processor's threads' time so far: idle, and in all.
fn cpu_times() -> Option<[u64; 2]> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::GetSystemTimes;
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut idle, mut kernel, mut user) = (zero, zero, zero);
    // SAFETY: three out structures of ours.
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return None;
    }
    let of = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    // (The kernel's time has the idle time in it.)
    Some([of(idle), of(kernel) + of(user)])
}

fn ram() -> Option<(u64, u64)> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: a plain structure, its size set as the call asks.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: as above.
    (unsafe { GlobalMemoryStatusEx(&mut m) } != 0).then(|| (m.ullTotalPhys.saturating_sub(m.ullAvailPhys), m.ullTotalPhys))
}

type Handle = *mut std::ffi::c_void;
type Ask = unsafe extern "C" fn(Handle, u32, *mut u32) -> i32;
type AskPower = unsafe extern "C" fn(Handle, *mut u32) -> i32;
type AskReasons = unsafe extern "C" fn(Handle, *mut u64) -> i32;

/// The NVIDIA card the game runs on, by its driver's management library.
struct Card {
    device: Handle,
    heat: Ask,
    clock: Ask,
    power: AskPower,
    reasons: AskReasons,
}

impl Card {
    /// `None` without the library (no NVIDIA driver) or when it does not know the game's card.
    fn open() -> Option<Card> {
        use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
        let (name, _) = crate::host::host_if_initialized()?.adapter_description_and_memory()?;
        let file: Vec<u16> = "nvml.dll\0".encode_utf16().collect();
        // SAFETY: a NUL-terminated name, looked for in the system's folder alone; kept loaded.
        let library = unsafe { LoadLibraryExW(file.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if library.is_null() {
            return None;
        }
        // SAFETY: the library is loaded; the names are NUL-terminated.
        let find = |name: &std::ffi::CStr| unsafe { GetProcAddress(library, name.as_ptr().cast()) };
        // SAFETY: the types are the library's own of these functions (nvml.h).
        unsafe {
            let init: unsafe extern "C" fn() -> i32 = std::mem::transmute(find(c"nvmlInit_v2")?);
            let by_index: unsafe extern "C" fn(u32, *mut Handle) -> i32 =
                std::mem::transmute(find(c"nvmlDeviceGetHandleByIndex_v2")?);
            let name_of: unsafe extern "C" fn(Handle, *mut u8, u32) -> i32 = std::mem::transmute(find(c"nvmlDeviceGetName")?);
            let heat: Ask = std::mem::transmute(find(c"nvmlDeviceGetTemperature")?);
            let clock: Ask = std::mem::transmute(find(c"nvmlDeviceGetClockInfo")?);
            let power: AskPower = std::mem::transmute(find(c"nvmlDeviceGetPowerUsage")?);
            let reasons: AskReasons = std::mem::transmute(find(c"nvmlDeviceGetCurrentClocksThrottleReasons")?);
            if init() != 0 {
                return None;
            }
            for i in 0..8 {
                let mut device = std::ptr::null_mut();
                if by_index(i, &mut device) != 0 {
                    break;
                }
                let mut said = [0u8; 96];
                if name_of(device, said.as_mut_ptr(), said.len() as u32) == 0 && same_card(&said, &name) {
                    return Some(Card { device, heat, clock, power, reasons });
                }
            }
        }
        None
    }

    fn heat(&self) -> Option<u32> {
        self.ask(self.heat)
    }

    fn clock(&self) -> Option<u32> {
        self.ask(self.clock)
    }

    /// The card's own sensor, or its graphics clock: 0 in both calls.
    fn ask(&self, what: Ask) -> Option<u32> {
        let mut v = 0;
        // SAFETY: a device of the library's; the out pointer is ours.
        (unsafe { what(self.device, 0, &mut v) } == 0).then_some(v)
    }

    /// Its clock is held back for its heat, by the driver (0x20) or the card itself (0x40).
    fn hot(&self) -> bool {
        let mut v = 0;
        // SAFETY: as above.
        unsafe { (self.reasons)(self.device, &mut v) == 0 && v & 0x60 != 0 }
    }

    fn watts(&self) -> Option<f32> {
        let mut v = 0;
        // SAFETY: as above.
        (unsafe { (self.power)(self.device, &mut v) } == 0).then_some(v as f32 / 1000.0)
    }
}

/// Whether the library's name of a card (with or without "NVIDIA" before it) is the adapter's.
fn same_card(said: &[u8], adapter: &str) -> bool {
    let end = said.iter().position(|&b| b == 0).unwrap_or(said.len());
    let bare = |s: &str| s.trim().trim_start_matches("NVIDIA ").to_ascii_lowercase();
    let said = bare(&String::from_utf8_lossy(&said[..end]));
    !said.is_empty() && said == bare(adapter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_processors_work_is_what_was_not_idle() {
        assert_eq!(busy([0, 0], [250, 1000]), Some(75.0));
        assert_eq!(busy([5, 10], [5, 10]), None);
    }

    #[test]
    fn a_card_is_known_by_its_name() {
        assert!(same_card(b"NVIDIA GeForce RTX 3050 Laptop GPU\0\0", "NVIDIA GeForce RTX 3050 Laptop GPU"));
        assert!(same_card(b"GeForce GTX 1650\0", "NVIDIA GeForce GTX 1650"));
        assert!(!same_card(b"NVIDIA GeForce GTX 1650\0", "NVIDIA GeForce GTX 1650 Ti"));
        assert!(!same_card(b"\0", "AMD Radeon RX 6600"));
    }

    #[test]
    fn this_pc_answers() {
        assert!(cpu_times().is_some_and(|[idle, all]| idle <= all));
        assert!(ram().is_some_and(|(used, all)| used > 0 && used <= all));
    }
}
