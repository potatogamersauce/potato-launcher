//! Added in this modified version: idle memory goes back to the PC before it runs short.
//!
//! Once the world is loaded the process holds some 14 GB of the PC's memory and touches 2 GB of
//! it: the rest is what loading left behind, 4 GB of it the NVIDIA driver's file of compiled
//! shaders. On a PC with 16 or 24 GB that leaves 1 to 2 GB free, and Windows then makes room in the
//! middle of play: in one session it took 4 GB at once, and textures needed 1 to 4 seconds from
//! then on instead of a tenth. Here a quiet thread takes idle pages out of the process's working
//! set beforehand, a slice at a time: first those of files, which are on the disk already, and the
//! process's own only while that is not enough. Nothing is freed or lost: a page that is needed
//! again comes back when it is touched. (`drivercache.rs` does the first part only while next to
//! nothing is drawn, so never in play.)
//!
//! `LARP_MEMORY_SETTLE`: `auto` (default, only while the PC is short of memory), `off`.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;

const GB: u64 = 1 << 30;
/// One step: short enough that a page fault elsewhere never waits long for it.
const SLICE: usize = 2 << 20;
/// Between two steps.
const REST: Duration = Duration::from_millis(2);
/// The PC's free memory is looked at this often.
const LOOK: Duration = Duration::from_secs(5);
/// And a pass is not repeated sooner than this many looks after the last.
const APART: u32 = 24;

/// What a pass goes over.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum What {
    /// Views of files.
    Files,
    /// The process's own memory.
    Own,
}

/// What to go over now, if anything: files under 6 GB free (or three tenths of a small PC), the
/// process's own under 3 GB (or 15 of 100). `since`: looks since the last pass over each.
fn due(free: u64, all: u64, since: [Option<u32>; 2]) -> Option<What> {
    let ready = |s: Option<u32>| s.is_none_or(|s| s >= APART);
    if free < (6 * GB).min(all * 3 / 10) && ready(since[0]) {
        Some(What::Files)
    } else if free < (3 * GB).min(all * 15 / 100) && ready(since[1]) {
        Some(What::Own)
    } else {
        None
    }
}

fn memory() -> Option<(u64, u64)> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: plain data the call fills in.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: a sized structure.
    (unsafe { GlobalMemoryStatusEx(&mut m) } != 0).then_some((m.ullAvailPhys, m.ullTotalPhys))
}

/// One pass over the process's plain memory; returns the bytes gone over.
fn pass(what: What) -> u64 {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_MAPPED, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_READONLY, PAGE_READWRITE, VirtualQuery, VirtualUnlock,
    };
    let (mut at, mut gone) = (0usize, 0u64);
    loop {
        // SAFETY: plain data the call fills in.
        let mut m: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: a sized structure; the address is only asked about.
        if unsafe { VirtualQuery(at as _, &mut m, std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 {
            return gone;
        }
        let (from, len) = (m.BaseAddress as usize, m.RegionSize);
        // Memory the card writes or reads (write-combined, uncached) and code stay.
        let kind = if what == What::Files { MEM_MAPPED } else { MEM_PRIVATE };
        if m.State == MEM_COMMIT && m.Type == kind && (m.Protect == PAGE_READWRITE || m.Protect == PAGE_READONLY) {
            for o in (0..len).step_by(SLICE) {
                let n = SLICE.min(len - o);
                // SAFETY: for pages that are not locked this only takes them out of the working
                // set (and says so with an error); contents and protection stay. A range released
                // meanwhile makes the call fail.
                unsafe { VirtualUnlock((from + o) as _, n) };
                gone += n as u64;
                if n >= SLICE / 8 {
                    std::thread::sleep(REST);
                }
            }
        }
        at = from + len;
    }
}

/// The world is loaded: watch from now on. Called again it does nothing.
pub(crate) fn begin() {
    static BEGUN: AtomicBool = AtomicBool::new(false);
    let off = std::env::var("LARP_MEMORY_SETTLE").is_ok_and(|v| matches!(v.trim(), "off" | "0"));
    if off || BEGUN.swap(true, Relaxed) {
        return;
    }
    let spawned = std::thread::Builder::new().name("larp-memory-settle".into()).spawn(|| {
        let mut since: [Option<u32>; 2] = [None; 2];
        loop {
            std::thread::sleep(LOOK);
            since = since.map(|s| s.map(|s| s.saturating_add(1)));
            let Some((free, all)) = memory() else { return };
            if let Some(what) = due(free, all, since) {
                let began = std::time::Instant::now();
                let gone = pass(what);
                since[what as usize] = Some(0);
                tracing::info!(
                    ?what,
                    free_mb_before = free >> 20,
                    free_mb_after = memory().map_or(0, |m| m.0 >> 20),
                    gone_over_mb = gone >> 20,
                    ms = began.elapsed().as_millis() as u64,
                    "memory: idle memory handed back to the PC (LARP_MEMORY_SETTLE)"
                );
            }
        }
    });
    if let Err(e) = spawned {
        tracing::warn!(error = %e, "memory: no thread to hand idle memory back");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settle_only_while_memory_is_short_and_not_twice_in_a_row() {
        let never = [None; 2];
        assert_eq!(due(8 * GB, 24 * GB, never), None, "enough is free");
        assert_eq!(due(5 * GB, 24 * GB, never), Some(What::Files));
        assert_eq!(due(5 * GB, 16 * GB, never), None, "a smaller PC has less to spare");
        assert_eq!(due(5 * GB, 24 * GB, [Some(3), None]), None, "files were just gone over, and it is enough");
        assert_eq!(due(2 * GB, 24 * GB, [Some(1), None]), Some(What::Own));
        assert_eq!(due(2 * GB, 24 * GB, [Some(1), Some(APART - 1)]), None);
        assert_eq!(due(2 * GB, 24 * GB, [Some(1), Some(APART)]), Some(What::Own));
    }

    #[test]
    fn settle_keeps_what_memory_holds() {
        let held: Vec<u32> = (0..8 << 20).collect();
        assert!(pass(What::Own) >= 32 << 20);
        assert!(held.iter().enumerate().all(|(i, &v)| i as u32 == v));
    }
}
