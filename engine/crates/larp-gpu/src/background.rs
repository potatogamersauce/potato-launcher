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
//! nothing to do stays in Direct3D's own wait for work ([`rest::sleep`]). Direct3D's own switch for
//! this (`SetBackgroundProcessingMode`) works in Windows' developer mode only.
//!
//! At first they went on in menus, on the map and wherever little was drawn (under 15,000 draws a
//! second, which a room at 25 frames a second can be). A player still met 0xC0000409, and both are
//! ways to it: work begun on the map is not done when the world is back. So from the first world on
//! they rest until the title stops drawing altogether ([`Rest`]); what is left waits for the next
//! start.
//!
//! A thread that ends a job takes the next one without a wait while there are any, so with a long
//! queue (the first start after an update has thousands of shaders in it) none ever came to that
//! wait: seen live, all six compiled on through the world for as long as it was played, a core busy
//! all the time. So they are also held where they come back for the next job, before they take the
//! queue's lock ([`rest::acquire`]): the job is done there, and nothing is held. Only there: the
//! driver takes the same lock in the middle of a job, to queue another, and holds a lock of its own
//! then. A thread held at that place stopped the whole game for four seconds at a time, so where the
//! call comes from is looked at first ([`rest::between_jobs`]). What was begun when they are to rest
//! may use the whole processor, so that it is over in seconds.
//!
//! It still happened once in a world where all six had rested for twenty seconds (Windows' record of
//! it, 2026-12-25; the two records before it end at the same place). The driver keeps the new
//! versions of a pipeline's shaders beside the first ones, and the one that was gone was among
//! them: it had been replaced before the world, while the title drew its menu and loading screens
//! and the threads still worked. So they no longer rest from the first world on, but from before
//! the title is let go: it is held at its start until none of them is in a job
//! ([`before_play`]), and they do not go on until it stops drawing.
//!
//! That was not all of it either (Windows' record of 2026-12-26: all six had rested for two minutes).
//! The versions they had finished before the start still wait beside the first ones, and the driver
//! puts one in when a list next uses that shader: on the title's own recording threads, up to six at
//! once. In each of the four records other recording threads are in the same functions of the driver.
//! So no such version is made at all: they rest from the device on, before the first pipeline.
//!
//! `LARP_BACKGROUND_REST=play` lets them work until the title is let go, as before that.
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

/// Seconds without a single draw after which they go on: the title is closing, or stands still.
#[cfg(any(windows, test))]
const STOPPED: u32 = 6;

/// Draws in a second that only a world makes: the menus before it have one or two thousand.
#[cfg(windows)]
const A_WORLD: u64 = 5_000;

/// Whether the driver's threads rest.
#[cfg(any(windows, test))]
#[derive(Default)]
struct Rest {
    still: u32,
}

#[cfg(any(windows, test))]
impl Rest {
    /// One second in which the title drew `drew` times; `starting` while it waits for its shaders.
    fn second(&mut self, drew: u64, starting: bool) -> bool {
        self.still = if drew == 0 && !starting { self.still + 1 } else { 0 };
        !starting && self.still < STOPPED
    }
}

/// Whether the driver's threads are made to rest on this machine, known from the first second on.
#[cfg(windows)]
static RESTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Whether the title was let go ([`before_play`]).
#[cfg(windows)]
static LET_GO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Called while the title is still held at its start, all its pipelines made: the driver's threads
/// rest from here on, and it returns when none is in a job (or after some seconds, said).
pub(crate) fn before_play() {
    #[cfg(windows)]
    {
        use std::sync::atomic::Ordering;
        use std::time::{Duration, Instant};
        /// A job is over in one or two seconds; the longest seen took five.
        const LONGEST: Duration = Duration::from_secs(20);
        if LET_GO.swap(true, Ordering::AcqRel) || !RESTS.load(Ordering::Acquire) {
            return;
        }
        rest::set(true);
        let all =
            threads().into_iter().filter(|&id| crate::stall::name_of(id).starts_with("D3D Background Thread")).count();
        let from = Instant::now();
        while rest::idle() < all && from.elapsed() < LONGEST {
            std::thread::sleep(Duration::from_millis(20));
        }
        tracing::info!(
            threads = all,
            still_in_a_job = all.saturating_sub(rest::idle()),
            queue_known = rest::knows_queue(),
            ms = from.elapsed().as_millis() as u64,
            "the driver's work on shaders rests, the title may go on"
        );
    }
}

/// Called once the device is made, before any pipeline is: the place where Direct3D's threads wait
/// for work is known from then on ([`rest`]). Nothing rests yet.
pub(crate) fn device_made() {
    #[cfg(windows)]
    if std::env::var_os("LARP_BACKGROUND_LIMIT").is_none_or(|v| v != "0") && !crate::host::on_wine() {
        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
        // SAFETY: a name ending in zero; only whether NVIDIA's part of Direct3D is loaded is asked.
        let nvidia = !unsafe { GetModuleHandleW(windows_sys::w!("nvwgf2umx.dll")) }.is_null();
        if rest::hook() && nvidia && from_the_start(std::env::var("LARP_BACKGROUND_REST").ok().as_deref()) {
            FROM_START.store(true, std::sync::atomic::Ordering::Release);
            rest::set(true);
            tracing::info!("the driver compiles no shader a second time (LARP_BACKGROUND_REST)");
        }
    }
}

/// [`rest::put`] for [`crate::driverheap`].
///
/// # Safety
/// As there.
#[cfg(windows)]
pub(crate) unsafe fn import_put(base: usize, wanted: &std::ffi::CStr, real: &std::sync::atomic::AtomicUsize, new: usize) -> bool {
    // SAFETY: the caller's.
    unsafe { rest::put(base, wanted, real, new) }
}

/// Whether the driver's threads rest before the first pipeline is made, by `LARP_BACKGROUND_REST`.
#[cfg(any(windows, test))]
fn from_the_start(asked: Option<&str>) -> bool {
    asked.is_none_or(|v| v.trim() != "play")
}

/// They have rested since the device was made.
#[cfg(windows)]
static FROM_START: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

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

/// Keeps Windows' record of a crash (its Application event log, which names the file at fault) on: a
/// file loaded into the game can switch it off for the whole process, and then the game is gone
/// without a word (0xC0000409 seen so, 2026-12-25).
#[cfg(windows)]
fn crashes_recorded() {
    use windows_sys::Win32::System::Diagnostics::Debug::{GetErrorMode, SEM_NOGPFAULTERRORBOX, SetErrorMode};
    // SAFETY: plain calls without preconditions.
    unsafe {
        let mode = GetErrorMode();
        if mode & SEM_NOGPFAULTERRORBOX != 0 {
            SetErrorMode(mode & !SEM_NOGPFAULTERRORBOX);
            tracing::info!(mode, "Windows' crash records had been switched off for the game; on again");
        }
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
    let (mut all, mut system) = (0usize, 0usize);
    // SAFETY: the process's own pseudo handle and two places to write to.
    if unsafe { GetProcessAffinityMask(GetCurrentProcess(), &mut all, &mut system) } == 0 || all.count_ones() < 2 {
        return;
    }
    let few = few(all);
    let rests = crate::host::host().is_some_and(|h| h.nvidia_driver_version().is_some()) && rest::hook();
    if rests {
        tracing::info!("the driver's work on shaders rests while the title plays (LARP_BACKGROUND_LIMIT)");
    }
    RESTS.store(rests, std::sync::atomic::Ordering::Release);
    let mut rest = Rest::default();
    // The driver's threads (their handles stay open: the threads live as long as the process), and
    // the mask each was given last.
    let mut known: HashMap<u32, (usize, usize)> = HashMap::new();
    let mut looked: Vec<u32> = Vec::new();
    let mut told = false;
    let (mut limited, mut drawn, mut said) = (false, crate::draw::drawn(), false);
    for tick in 0u64.. {
        std::thread::sleep(Duration::from_secs(1));
        let now = crate::draw::drawn();
        let drew = now.saturating_sub(drawn);
        let world = drew >= WORLD;
        drawn = now;
        limited = (limited || world) && !crate::pipeline::holding_input();
        if rests {
            // (Not `holding_input`: that ends early where the title may show its menu meanwhile, and with
            // it the time the driver has for the shaders of a first start. A world drawn without
            // `before_play` ends the start as well.)
            if drew >= A_WORLD {
                LET_GO.store(true, std::sync::atomic::Ordering::Release);
            }
            let starting = !LET_GO.load(std::sync::atomic::Ordering::Acquire);
            limited = rest.second(drew, starting) || starting && FROM_START.load(std::sync::atomic::Ordering::Acquire);
            rest::set(limited);
            if limited && !std::mem::replace(&mut told, true) {
                tracing::info!(queue_known = rest::knows_queue(), "the driver's work on shaders rests from here on");
            }
        }
        if tick % 5 == 0 {
            crashes_recorded();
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
        // (Where they rest for sure, what is under way is to be over soon.)
        let mask = if limited && !(rests && rest::knows_queue()) { few } else { all };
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
        if moved > 0 && mask != all && !std::mem::replace(&mut said, true) {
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

    type Acquire = unsafe extern "system" fn(*mut c_void);
    type Sleep = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32) -> i32;

    static REAL: AtomicUsize = AtomicUsize::new(0);
    static REAL_ACQUIRE: AtomicUsize = AtomicUsize::new(0);
    static REST: AtomicBool = AtomicBool::new(false);
    /// The lock of Direct3D's queue of background jobs (0: not seen yet), known from the wait for
    /// work: the queue has its condition variable [`BESIDE`] bytes after its lock (D3D12Core.dll as
    /// Potato brings it, `engines/fast/D3D12`).
    static QUEUE: AtomicUsize = AtomicUsize::new(0);
    const BESIDE: usize = 0x48;
    /// How often a resting thread looks whether it may go on, in milliseconds.
    const LOOK: u32 = 100;

    pub(super) fn set(on: bool) {
        REST.store(on, Ordering::Release);
    }

    /// Direct3D's background threads that are between two jobs, waiting or held.
    static IDLE: AtomicUsize = AtomicUsize::new(0);

    pub(super) fn idle() -> usize {
        IDLE.load(Ordering::Acquire)
    }

    /// Counted in [`IDLE`] for as long as it lives.
    struct Idle;

    impl Idle {
        fn new() -> Self {
            IDLE.fetch_add(1, Ordering::AcqRel);
            Self
        }
    }

    impl Drop for Idle {
        fn drop(&mut self) {
            IDLE.fetch_sub(1, Ordering::AcqRel);
        }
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
        if QUEUE.load(Ordering::Relaxed) == 0
            && (variable as usize).wrapping_sub(lock as usize) == BESIDE
            && background()
        {
            QUEUE.store(lock as usize, Ordering::Release);
        }
        // (Of the waits of these threads only the one between two jobs counts as rest.)
        let between = background() && between_jobs();
        let _idle = between.then(Idle::new);
        // SAFETY: the caller's own arguments.
        let woken = unsafe { real(variable, lock, ms, flags) };
        if !REST.load(Ordering::Acquire) || !between {
            return woken;
        }
        while REST.load(Ordering::Acquire) {
            // SAFETY: as above; every return holds the lock again.
            unsafe { real(variable, lock, LOOK, flags) };
        }
        1
    }

    /// `AcquireSRWLockExclusive` as D3D12Core.dll calls it. A background thread that asks for the
    /// queue's lock has ended its job and holds nothing: while they rest it stays there.
    unsafe extern "system" fn acquire(lock: *mut c_void) {
        if REST.load(Ordering::Acquire) && lock as usize == QUEUE.load(Ordering::Acquire) && background() && between_jobs()
        {
            let _idle = Idle::new();
            while REST.load(Ordering::Acquire) {
                std::thread::sleep(std::time::Duration::from_millis(u64::from(LOOK)));
            }
        }
        // SAFETY: stored before this function was put in place; the caller's own argument.
        unsafe { std::mem::transmute::<usize, Acquire>(REAL_ACQUIRE.load(Ordering::Acquire))(lock) }
    }

    /// Whether the queue's lock is known, so that a thread with more to do can be held.
    pub(super) fn knows_queue() -> bool {
        QUEUE.load(Ordering::Relaxed) != 0
    }

    /// Where D3D12Core.dll and kernel32.dll lie, first and last address.
    static MODULES: std::sync::OnceLock<[(usize, usize); 2]> = std::sync::OnceLock::new();

    /// Whether the calls that led here are the loop of a background thread alone, with no job of the
    /// driver's under way: Windows' start of the thread, Direct3D's own functions, and this one.
    fn between_jobs() -> bool {
        use windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace;
        let Some(&[core, start]) = MODULES.get() else { return false };
        let mut calls = [std::ptr::null_mut::<c_void>(); 16];
        // SAFETY: room for as many addresses as it is told.
        let n = unsafe { RtlCaptureStackBackTrace(0, calls.len() as u32, calls.as_mut_ptr(), std::ptr::null_mut()) };
        alone(&calls[..usize::from(n)].iter().map(|&c| c as usize).collect::<Vec<_>>(), core, start)
    }

    /// [`between_jobs`] for the addresses `calls`, the innermost first.
    pub(super) fn alone(calls: &[usize], core: (usize, usize), start: (usize, usize)) -> bool {
        let within = |(first, last): (usize, usize), at: usize| at >= first && at < last;
        let mut calls = calls.iter().skip_while(|&&c| !within(core, c)).skip_while(|&&c| within(core, c));
        calls.next().is_some_and(|&c| within(start, c))
    }

    /// The first address of a loaded module and the one after its last.
    ///
    /// # Safety
    /// `base` is a loaded 64-bit module.
    unsafe fn extent(base: usize) -> (usize, usize) {
        // SAFETY: SizeOfImage in the module's own headers.
        unsafe {
            let headers = base + ((base + 0x3C) as *const u32).read_unaligned() as usize;
            (base, base + ((headers + 24 + 56) as *const u32).read_unaligned() as usize)
        }
    }

    /// Puts [`sleep`] and [`acquire`] in D3D12Core.dll's table of imports, once. False where that is
    /// not possible.
    pub(super) fn hook() -> bool {
        static DONE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *DONE.get_or_init(|| {
            let name: Vec<u16> = "D3D12Core.dll".encode_utf16().chain(Some(0)).collect();
            // SAFETY: a terminated name; no reference is taken. Direct3D stays loaded with the device.
            let base = unsafe { GetModuleHandleW(name.as_ptr()) } as usize;
            // SAFETY: a terminated name of a module that is always loaded.
            let start = unsafe { GetModuleHandleW(windows_sys::w!("kernel32.dll")) } as usize;
            if base == 0 || start == 0 {
                return false;
            }
            // SAFETY: loaded modules, and functions of the imports' own signatures.
            unsafe {
                let _ = MODULES.set([extent(base), extent(start)]);
                put(base, c"SleepConditionVariableSRW", &REAL, sleep as *const () as usize)
                    && put(base, c"AcquireSRWLockExclusive", &REAL_ACQUIRE, acquire as *const () as usize)
            }
        })
    }

    /// Puts `new` in the place of the imported `wanted`, whose address goes to `real` first.
    ///
    /// # Safety
    /// `base` is 0 or a loaded 64-bit module, and `new` a function of `wanted`'s signature.
    pub(super) unsafe fn put(base: usize, wanted: &CStr, real: &AtomicUsize, new: usize) -> bool {
        // SAFETY: a loaded module, whose headers and imports the loader has checked.
        let Some(place) = (unsafe { import(base, wanted) }) else { return false };
        let mut old = 0;
        // SAFETY: one entry of the table, written whole while other threads may read it.
        unsafe {
            if VirtualProtect(place.cast(), size_of::<usize>(), PAGE_READWRITE, &mut old) == 0 {
                return false;
            }
            let entry = AtomicUsize::from_ptr(place);
            real.store(entry.load(Ordering::Acquire), Ordering::Release);
            entry.store(new, Ordering::Release);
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
    use super::{Rest, STOPPED, few};

    #[test]
    fn the_driver_makes_no_second_version_unless_asked() {
        assert!(super::from_the_start(None) && super::from_the_start(Some("start")));
        assert!(!super::from_the_start(Some("play")));
    }

    #[test]
    fn the_driver_rests_from_the_titles_start_until_nothing_is_drawn() {
        let mut rest = Rest::default();
        for _ in 0..STOPPED + 2 {
            assert!(!rest.second(0, true)); // still waiting for its shaders
        }
        for drew in [0, 1_200, 40_000, 9_000, 60, 0, 0, 60] {
            assert!(rest.second(drew, false)); // its menu, the world, a room, a loading screen, a pause
        }
        for _ in 1..STOPPED {
            assert!(rest.second(0, false));
        }
        assert!(!rest.second(0, false)); // closing
        assert!(rest.second(60, false));
    }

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
    fn a_thread_is_held_only_between_two_jobs() {
        let (core, start) = ((0x1000, 0x2000), (0x8000, 0x9000));
        let alone = |calls: &[usize]| super::rest::alone(calls, core, start);
        assert!(alone(&[0x50, 0x1100, 0x1200, 0x1300, 0x8100, 0x9900]));
        // The driver (0x5000) in the middle of a job queues another.
        assert!(!alone(&[0x50, 0x1100, 0x1200, 0x5100, 0x5200, 0x1200, 0x1300, 0x8100, 0x9900]));
        assert!(!alone(&[0x50, 0x1100, 0x1200]));
        assert!(!alone(&[0x50, 0x5100, 0x8100]));
        assert!(!alone(&[]));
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
