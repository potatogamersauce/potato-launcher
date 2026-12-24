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
        GetCurrentProcess, GetProcessAffinityMask, OpenThread, SetThreadAffinityMask, THREAD_QUERY_LIMITED_INFORMATION,
        THREAD_SET_INFORMATION,
    };
    /// Draws in a second that only a world makes.
    const WORLD: u64 = 1000;
    let (mut all, mut system) = (0usize, 0usize);
    // SAFETY: the process's own pseudo handle and two places to write to.
    if unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut all, &mut system) } == 0 || all.count_ones() < 2 {
        return;
    }
    let few = few(all);
    // The driver's threads (their handles stay open: the threads live as long as the process), and
    // the mask each was given last.
    let mut known: HashMap<u32, (usize, usize)> = HashMap::new();
    let mut looked: Vec<u32> = Vec::new();
    let (mut limited, mut drawn, mut said) = (false, crate::draw::drawn(), false);
    for tick in 0u64.. {
        std::thread::sleep(Duration::from_secs(1));
        let now = crate::draw::drawn();
        let world = now.saturating_sub(drawn) >= WORLD;
        drawn = now;
        limited = (limited || world) && !crate::pipeline::holding_input();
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
    fn this_threads_id_is_found() {
        // SAFETY: takes and changes nothing.
        let own = unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() };
        assert!(super::threads().contains(&own));
    }
}
