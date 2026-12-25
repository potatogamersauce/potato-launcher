// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato, 2026-12-24 (part of a modified version of AMER, see NOTICE).
//! The driver's second look at the shaders, kept out of the game's way.
//!
//! After pipelines were made or loaded the driver compiles their shaders again on Direct3D's own
//! threads ("D3D Background Thread" 0 to 5), for minutes. They have the lowest priority, but on a
//! processor with two threads a core they still take half of the cores the game runs on, and the
//! heat a laptop has room for: with six of them at work the same standing view alternated between
//! 7 and 13 frames a second, with pauses of 170 ms; held to one core it stayed at 11 with pauses
//! of 100 ms (i5-11400H, RTX 3050 Laptop, 2026-12-24).
//!
//! So from the first world on they get one core (a sixth of the processor's threads, the last
//! ones); while the game loads its shaders at the start they may use all of it, as that is when
//! nothing else is waiting. Their work is not stopped: it is done later instead.
//!
//! With NVIDIA's driver they also rest between two jobs while a world is played (2026-12-25). Twice
//! the driver ended the game in `SetPipelineState`, called on a shader of its own that was just
//! being destroyed (0xC0000409, nvwgf2umx.dll 32.0.16.2147), while these threads were compiling:
//! a new version of a shader took the old one's place under a list that used it. On one busy core
//! and at the lowest priority a job of a second took minutes, so there was always one about to do
//! that. Now they finish what they have at once, at the usual priority, and wait: a thread that has
//! nothing to do stays in Direct3D's own wait for work ([`rest::sleep`]) until the title leaves the
//! world for a menu or a loading screen, or stops drawing for whatever reason. Direct3D's own
//! switch for this (`SetBackgroundProcessingMode`) works in Windows' developer mode only.
//!
//! `LARP_BACKGROUND_LIMIT=0` leaves them as they are.

/// The processors in `all` the driver's threads may use while the game plays: the last sixth, but
/// two at least (one core), or one where there are four or fewer.
fn few(all: usize) -> usize {
    let n = all.count_ones() as usize;
    let keep = if n <= 4 { 1 } else { (n / 6).max(2) };
    let (mut mask, mut left) = (0, keep.min(n));
    for bit in (0..usize::BITS).rev().map(|b| 1usize << b) {
        if left == 0 {
            break;
        }
        if all & bit != 0 {
            mask |= bit;
            left -= 1;
        }
    }
    mask
}

/// Called once a second while the title presents. The first call starts the thread that looks
/// after the driver's.
pub(crate) fn second() {
    #[cfg(windows)]
    {
        static STARTED: std::sync::Once = std::sync::Once::new();
        STARTED.call_once(|| {
            if std::env::var_os("LARP_BACKGROUND_LIMIT").is_some_and(|v| v == "0") || crate::host::on_wine() {
                return;
            }
            let _ = std::thread::Builder::new().name("larp-background".into()).spawn(run);
        });
    }
}

#[cfg(windows)]
fn run() {
    use std::collections::HashMap;
    use std::time::Duration;
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetProcessAffinityMask, OpenThread, SetThreadAffinityMask, SetThreadPriority,
        THREAD_PRIORITY_NORMAL, THREAD_QUERY_LIMITED_INFORMATION, THREAD_SET_INFORMATION,
    };
    /// Draws in a second that only a world makes.
    const WORLD: u64 = 1000;
    /// Draws in a second from which on the driver's threads rest: a world makes 40,000 and more, a
    /// menu or a loading screen a few thousand. `LARP_BACKGROUND_REST_AT` sets another number.
    const REST_AT: u64 = 15_000;
    let (mut all, mut system) = (0usize, 0usize);
    // SAFETY: the process's own pseudo handle and two places to write to.
    if unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut all, &mut system) } == 0 || all.count_ones() < 2 {
        return;
    }
    let few = few(all);
    let rests = crate::host::host().is_some_and(|h| h.nvidia_driver_version().is_some()) && rest::hook();
    if rests {
        tracing::info!("the driver's work on shaders rests while a world is played (LARP_BACKGROUND_LIMIT)");
    }
    let rest_at = std::env::var("LARP_BACKGROUND_REST_AT").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(REST_AT);
    let (mut quiet, mut busy) = (0, 0);
    // The driver's threads (their handles stay open: the threads live as long as the process), and
    // the mask each was given last.
    let mut known: HashMap<u32, (usize, usize)> = HashMap::new();
    let mut looked: Vec<u32> = Vec::new();
    let (mut limited, mut drawn, mut said, mut resting) = (false, crate::draw::drawn(), false, false);
    for tick in 0u64.. {
        std::thread::sleep(Duration::from_secs(1));
        let now = crate::draw::drawn();
        let drew = now.saturating_sub(drawn);
        let world = drew >= WORLD;
        drawn = now;
        limited = (limited || world) && !crate::pipeline::holding_input();
        if rests {
            // A second without a world may be a cut; two are a menu, a loading screen or a stop.
            (busy, quiet) = if drew >= rest_at { (busy + 1, 0) } else { (0, quiet + 1) };
            resting = quiet < 2 && (resting || busy >= 2) && !crate::pipeline::holding_input();
            limited = resting;
            rest::set(resting);
        }
        if tick % 5 == 0 {
            for id in threads() {
                if looked.contains(&id) {
                    continue;
                }
                looked.push(id);
                if crate::stall::name_of(id).starts_with("D3D Background Thread") {
                    // SAFETY: a thread of this process, by its id.
                    let handle = unsafe { OpenThread(THREAD_SET_INFORMATION | THREAD_QUERY_LIMITED_INFORMATION, 0, id) };
                    if !handle.is_null() {
                        if rests {
                            // SAFETY: the handle just opened. What they begin they are to finish soon.
                            unsafe { SetThreadPriority(handle, THREAD_PRIORITY_NORMAL) };
                        }
                        known.insert(id, (handle as usize, 0));
                    }
                }
            }
        }
        let mask = if limited { few } else { all };
        let mut moved = 0;
        for (handle, had) in known.values_mut() {
            // (A thread nobody limited yet needs no telling.)
            if *had == mask || (*had == 0 && !limited) {
                continue;
            }
            // SAFETY: the handle opened above; the mask is part of the process's.
            if unsafe { SetThreadAffinityMask(*handle as *mut _, mask) } != 0 {
                *had = mask;
                moved += 1;
            }
        }
        if moved > 0 && limited && !std::mem::replace(&mut said, true) {
            tracing::info!(
                threads = moved,
                processors = few.count_ones(),
                of = all.count_ones(),
                "the driver's work on shaders is kept to a part of the processor while the game plays (LARP_BACKGROUND_LIMIT)"
            );
        }
    }
}

/// Direct3D's background threads kept in their wait for work.
#[cfg(windows)]
mod rest {
    use std::cell::Cell;
    use std::ffi::{CStr, c_void};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;

    type Sleep = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> i32;

    static REAL: AtomicUsize = AtomicUsize::new(0);
    static REST: AtomicBool = AtomicBool::new(false);
    /// How often a resting thread looks whether it may go on, in milliseconds.
    const LOOK: u32 = 100;

    pub(super) fn set(on: bool) {
        REST.store(on, Ordering::Release);
    }

    thread_local!(static BACKGROUND: Cell<Option<bool>> = const { Cell::new(None) });

    /// Whether this is one of Direct3D's background threads (named before their first wait).
    fn background() -> bool {
        BACKGROUND.get().unwrap_or_else(|| {
            // SAFETY: takes and changes nothing.
            let is = crate::stall::name_of(unsafe { GetCurrentThreadId() }).starts_with("D3D Background Thread");
            BACKGROUND.set(Some(is));
            is
        })
    }

    /// `SleepConditionVariableSRW` as D3D12Core.dll calls it. A background thread comes here when
    /// there is no work, and while they rest it goes back to sleep when some arrives. It holds none
    /// of the driver's locks here, and the lock it came with is free while it sleeps. A return
    /// without a reason is something every such wait has to expect.
    unsafe extern "system" fn sleep(variable: *mut c_void, lock: *mut c_void, ms: u32, flags: u32) -> i32 {
        // SAFETY: stored before this function was put in place, from the place it was put in.
        let real: Sleep = unsafe { std::mem::transmute(REAL.load(Ordering::Acquire)) };
        // SAFETY: the caller's own arguments.
        let woken = unsafe { real(variable, lock, ms, flags) };
        if !REST.load(Ordering::Acquire) || !background() {
            return woken;
        }
        while REST.load(Ordering::Acquire) {
            // SAFETY: as above; every return holds the lock again.
            unsafe { real(variable, lock, LOOK, flags) };
        }
        1
    }

    /// Puts [`sleep`] in D3D12Core.dll's table of imports. False where that is not possible.
    pub(super) fn hook() -> bool {
        let name: Vec<u16> = "D3D12Core.dll".encode_utf16().chain(Some(0)).collect();
        // SAFETY: a terminated name; no reference is taken. Direct3D stays loaded with the device.
        let base = unsafe { GetModuleHandleW(name.as_ptr()) } as usize;
        // SAFETY: a loaded module, whose headers and imports the loader has checked.
        let Some(place) = (unsafe { import(base, c"SleepConditionVariableSRW") }) else { return false };
        let mut old = 0;
        // SAFETY: one entry of the table, written whole while other threads may read it.
        unsafe {
            if VirtualProtect(place.cast(), size_of::<usize>(), PAGE_READWRITE, &mut old) == 0 {
                return false;
            }
            let entry = AtomicUsize::from_ptr(place);
            REAL.store(entry.load(Ordering::Acquire), Ordering::Release);
            entry.store(sleep as *const () as usize, Ordering::Release);
            VirtualProtect(place.cast(), size_of::<usize>(), old, &mut old);
        }
        true
    }

    /// Where the loaded module at `base` keeps the address of the function `wanted` it imports.
    ///
    /// # Safety
    /// `base` is 0 or a loaded 64-bit module.
    pub(super) unsafe fn import(base: usize, wanted: &CStr) -> Option<*mut usize> {
        if base == 0 {
            return None;
        }
        // SAFETY: offsets the module's own headers give, all inside its image.
        unsafe {
            let u32_at = |at: usize| ((base + at) as *const u32).read_unaligned() as usize;
            let optional = u32_at(0x3C) + 24;
            // The second of the data directories: the imports.
            let mut library = u32_at(optional + 112 + 8);
            if library == 0 {
                return None;
            }
            while u32_at(library + 12) != 0 {
                let (names, places) = (u32_at(library), u32_at(library + 16));
                for i in (0..).map(|i| i * size_of::<usize>()) {
                    let entry = ((base + names + i) as *const usize).read_unaligned();
                    if names == 0 || entry == 0 {
                        break;
                    }
                    // (Not one by number; the name follows two bytes of hint.)
                    if entry >> 63 == 0 && CStr::from_ptr((base + entry + 2) as *const _) == wanted {
                        return Some((base + places + i) as *mut usize);
                    }
                }
                library += 20;
            }
        }
        None
    }
}

/// This process's threads.
#[cfg(windows)]
fn threads() -> Vec<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    let own = std::process::id();
    let mut found = Vec::new();
    // SAFETY: a snapshot opened and closed here, read into an entry of the size it is told.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return found;
        }
        let mut entry = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
        let mut more = Thread32First(snapshot, &mut entry) != 0;
        while more {
            if entry.th32OwnerProcessID == own {
                found.push(entry.th32ThreadID);
            }
            more = Thread32Next(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::few;

    #[test]
    fn the_last_core_is_enough_for_the_driver() {
        assert_eq!(few(0xFFF), 0xC00); // 6 cores, 12 threads
        assert_eq!(few(0xFF), 0xC0);
        assert_eq!(few(0xF), 0x8);
        assert_eq!(few(0xFF_FFFF), 0xF0_0000); // 24 threads
        assert_eq!(few(0b1010_1010), 0b1000_0000); // four processors of a process kept to some
        assert_eq!(few(0b11), 0b10);
    }

    #[cfg(windows)]
    #[test]
    fn a_modules_import_is_found_where_it_points() {
        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
        // This program itself imports from kernel32, whatever else it does.
        // SAFETY: the program's own module.
        unsafe {
            let own = GetModuleHandleW(std::ptr::null()) as usize;
            let place = super::rest::import(own, c"GetModuleHandleW").expect("imported");
            assert_eq!(*place, GetModuleHandleW as *const () as usize);
            assert!(super::rest::import(own, c"NoSuchFunctionAnywhere").is_none());
            assert!(super::rest::import(0, c"GetModuleHandleW").is_none());
        }
    }

    #[cfg(windows)]
    #[test]
    fn this_threads_id_is_found() {
        // SAFETY: takes and changes nothing.
        let own = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
        assert!(super::threads().contains(&own));
    }
}
