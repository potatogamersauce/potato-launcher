// SPDX-License-Identifier: GPL-3.0-or-later
//! One thread at a time in the part of NVIDIA's driver that keeps the versions of a shader.
//!
//! The driver compiles a shader for the state it is used with, and keeps the versions it made in a
//! list of its own. `SetPipelineState` looks a version up, makes it and moves it to the front; this
//! happens on up to six recording threads of ours at the same time (watched live on 2026-12-26: every
//! change of the list came from there). A present goes through the same list and throws away what was
//! not used for 16 presents. Nothing of the driver's keeps the two apart for long enough: a thread is
//! left with a version, or the present with a shader, that is already destroyed. Every crash inside
//! the driver on record here ended in one of the two (0xC0000409 on 2026-12-24, 25 and 26 and
//! 0xC0000005 on 2026-12-26 in `SetPipelineState`, 0xC0000005 on 2026-12-26 in a present).
//!
//! So both take turns. The calls are caught in Direct3D's own tables, since the upscalers and the
//! frame generation set pipelines and present by themselves. `LARP_SET_IN_TURN=0` goes without, `=1`
//! has it on other cards as well.

use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Instant;
use windows::Win32::Graphics::Direct3D12::{ID3D12GraphicsCommandList, ID3D12PipelineState};
use windows::core::{HRESULT, Interface};

static TURN: Mutex<()> = Mutex::new(());

thread_local! {
    /// Whether this thread has the turn: a caught call can lead to another.
    static MINE: Cell<bool> = const { Cell::new(false) };
}

struct Turn {
    _lock: MutexGuard<'static, ()>,
}

impl Drop for Turn {
    fn drop(&mut self) {
        MINE.set(false);
    }
}

/// How often a pipeline was set, how often it waited for its turn and for how long in ns, the longest;
/// the same for how long presents took.
static SETS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static PRESENTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

fn note(to: &[AtomicU64; 4], from: Instant) {
    let ns = from.elapsed().as_nanos() as u64;
    to[1].fetch_add(1, Ordering::Relaxed);
    to[2].fetch_add(ns, Ordering::Relaxed);
    to[3].fetch_max(ns, Ordering::Relaxed);
}

/// The turn, if it comes within some microseconds: setting a pipeline takes about one, while being put to
/// sleep and woken took 40 to 60 on average (seen with six threads, 2026-12-26).
fn soon() -> Option<MutexGuard<'static, ()>> {
    for _ in 0..60 {
        for _ in 0..16 {
            std::hint::spin_loop();
        }
        if let Ok(lock) = TURN.try_lock() {
            return Some(lock);
        }
    }
    None
}

/// Waits for the turn; `None` where this thread has it already.
fn take() -> Option<Turn> {
    if MINE.get() {
        return None;
    }
    let lock = match TURN.try_lock() {
        Ok(lock) => lock,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => {
            let from = Instant::now();
            let lock = soon().unwrap_or_else(|| TURN.lock().unwrap_or_else(PoisonError::into_inner));
            note(&SETS, from);
            lock
        }
    };
    MINE.set(true);
    Some(Turn { _lock: lock })
}

/// The figures since the last call, for the log.
pub(crate) fn figures() -> String {
    let [sets, waited, ns, longest] = std::array::from_fn(|i| SETS[i].swap(0, Ordering::Relaxed));
    let [_, presents, held, most] = std::array::from_fn(|i| PRESENTS[i].swap(0, Ordering::Relaxed));
    format!(
        "pipelines set {sets}, waited {waited} times, {:.1} ms in all, the longest {:.2} ms; {presents} presents took {:.2} ms on average, the longest {:.2} ms",
        ns as f64 / 1e6,
        longest as f64 / 1e6,
        held as f64 / 1e6 / presents.max(1) as f64,
        most as f64 / 1e6
    )
}

/// Whether the turns are taken, by `LARP_SET_IN_TURN` and whether the card is NVIDIA's.
fn in_turn(asked: Option<&str>, nvidia: bool) -> bool {
    match asked.map(str::trim) {
        Some("0") => false,
        Some("1") => true,
        _ => nvidia,
    }
}

/// [`in_turn`] here; not known before there is a device to ask.
fn on() -> Option<bool> {
    static ON: OnceLock<bool> = OnceLock::new();
    if let Some(&on) = ON.get() {
        return Some(on);
    }
    let host = crate::host::host()?;
    Some(*ON.get_or_init(|| {
        in_turn(std::env::var("LARP_SET_IN_TURN").ok().as_deref(), host.nvidia_driver_version().is_some())
    }))
}

/// `SetPipelineState` and `Present` turn guard, plus optional PSO creation turn
/// guard (`LARP_PSO_CREATE_IN_TURN`: default `off`, `1`/`on`/`true`/`yes` force
/// on). Off by default because holding `TURN` across cold `Create*PipelineState`
/// calls halved pipeline compilation throughput in live 621.47 testing;
/// `FirstBind` (64-stripe lock) and `LARP_SET_IN_TURN` remain active.
fn pso_create_in_turn(asked: Option<&str>, _driver_version: Option<u32>) -> bool {
    matches!(
        asked.map(str::trim).map(str::to_ascii_lowercase).as_deref(),
        Some("1" | "on" | "true" | "yes")
    )
}

fn create_in_turn_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    if let Some(&on) = ON.get() {
        return on;
    }
    let Some(host) = crate::host::host() else {
        return false;
    };
    *ON.get_or_init(|| {
        let ver = host.nvidia_driver_version();
        let on = pso_create_in_turn(std::env::var("LARP_PSO_CREATE_IN_TURN").ok().as_deref(), ver);
        tracing::info!(on, driver_version = ?ver, "pipeline creation serialized with driver turn (LARP_PSO_CREATE_IN_TURN)");
        on
    })
}

/// Runs `f` holding the driver turn when `LARP_PSO_CREATE_IN_TURN` is active.
pub(crate) fn with_turn<R>(f: impl FnOnce() -> R) -> R {
    let _turn = create_in_turn_on().then(take).flatten();
    f()
}

/// `SetPipelineState`.
///
/// # Safety
/// `list` is open, and recorded by this thread alone.
pub(crate) unsafe fn set(list: &ID3D12GraphicsCommandList, pipeline: &ID3D12PipelineState) {
    let on = on();
    if on == Some(true) {
        catch_lists(list);
        SETS[0].fetch_add(1, Ordering::Relaxed);
    }
    let _turn = on.unwrap_or(true).then(take).flatten();
    // SAFETY: the caller's.
    unsafe { list.SetPipelineState(pipeline) };
}

type SetPipeline = unsafe extern "system" fn(*mut c_void, *mut c_void);
type Present = unsafe extern "system" fn(*mut c_void, u32, u32) -> HRESULT;
type Present1 = unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void) -> HRESULT;

static REAL_SET: AtomicUsize = AtomicUsize::new(0);
static REAL_PRESENT: AtomicUsize = AtomicUsize::new(0);
static REAL_PRESENT1: AtomicUsize = AtomicUsize::new(0);

/// Catches `SetPipelineState` of all lists, whoever records them, once.
fn catch_lists(list: &ID3D12GraphicsCommandList) {
    static DONE: OnceLock<()> = OnceLock::new();
    DONE.get_or_init(|| {
        let entry = &list.vtable().SetPipelineState;
        REAL_SET.store(*entry as usize, Ordering::Release);
        let done = crate::xefgshown::swap_entry(std::ptr::from_ref(entry).cast(), caught_set as *const () as usize);
        tracing::info!(caught = done.is_some(), "pipelines are set one at a time, and not during a present (LARP_SET_IN_TURN)");
        catch_presents();
    });
}

unsafe extern "system" fn caught_set(list: *mut c_void, pipeline: *mut c_void) {
    let _turn = take();
    // SAFETY: the system's function, stored before the entry was changed; the caller's arguments.
    unsafe { std::mem::transmute::<usize, SetPipeline>(REAL_SET.load(Ordering::Acquire))(list, pipeline) }
}

/// Catches the presents of every swap chain of the system's, once: they share one table. A swap chain
/// that needs no window is made for its table and let go.
fn catch_presents() {
    use windows::Win32::Graphics::Direct3D12::{D3D12_COMMAND_QUEUE_DESC, ID3D12CommandQueue};
    use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC};
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
        DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIFactory2,
    };
    static DONE: OnceLock<()> = OnceLock::new();
    let (Some(true), Some(host)) = (on(), crate::host::host()) else { return };
    DONE.get_or_init(|| {
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: 8,
            Height: 8,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            ..Default::default()
        };
        // SAFETY: plain calls on objects made here.
        let made = unsafe {
            CreateDXGIFactory2::<IDXGIFactory2>(DXGI_CREATE_FACTORY_FLAGS(0)).and_then(|factory| {
                let queue: ID3D12CommandQueue = host.device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default())?;
                factory.CreateSwapChainForComposition(&queue, &desc, None)
            })
        };
        match made {
            Ok(chain) => {
                let table = chain.vtable();
                REAL_PRESENT.store(table.base__.Present as usize, Ordering::Release);
                REAL_PRESENT1.store(table.Present1 as usize, Ordering::Release);
                let swap = crate::xefgshown::swap_entry;
                let done = swap(std::ptr::from_ref(&table.base__.Present).cast(), caught_present as *const () as usize)
                    .and(swap(std::ptr::from_ref(&table.Present1).cast(), caught_present1 as *const () as usize));
                tracing::info!(caught = done.is_some(), "no pipeline is set during a present (LARP_SET_IN_TURN)");
            }
            Err(e) => tracing::warn!(error = %e, "presents are not caught (LARP_SET_IN_TURN)"),
        }
    });
}

unsafe extern "system" fn caught_present(chain: *mut c_void, interval: u32, flags: u32) -> HRESULT {
    let _turn = take();
    let from = Instant::now();
    // SAFETY: as in [`caught_set`].
    let done = unsafe {
        std::mem::transmute::<usize, Present>(REAL_PRESENT.load(Ordering::Acquire))(chain, interval, flags)
    };
    note(&PRESENTS, from);
    done
}

unsafe extern "system" fn caught_present1(chain: *mut c_void, interval: u32, flags: u32, with: *const c_void) -> HRESULT {
    let _turn = take();
    let from = Instant::now();
    // SAFETY: as in [`caught_set`].
    let done = unsafe {
        std::mem::transmute::<usize, Present1>(REAL_PRESENT1.load(Ordering::Acquire))(chain, interval, flags, with)
    };
    note(&PRESENTS, from);
    done
}

#[cfg(test)]
mod tests {
    #[test]
    fn with_nvidia_unless_told_otherwise() {
        assert!(super::in_turn(None, true));
        assert!(!super::in_turn(None, false));
        assert!(!super::in_turn(Some("0"), true));
        assert!(super::in_turn(Some(" 1 "), false));
    }

    #[test]
    fn pso_create_in_turn_is_opt_in() {
        assert!(!super::pso_create_in_turn(None, Some(62147)));
        assert!(!super::pso_create_in_turn(Some("auto"), Some(62100)));
        assert!(!super::pso_create_in_turn(None, Some(61742)));
        assert!(!super::pso_create_in_turn(None, None));
        assert!(!super::pso_create_in_turn(Some("0"), Some(62147)));
        assert!(super::pso_create_in_turn(Some("1"), None));
        assert!(super::pso_create_in_turn(Some("on"), Some(62147)));
    }

    #[test]
    fn a_thread_that_has_the_turn_does_not_wait_for_itself() {
        let turn = super::take();
        assert!(turn.is_some());
        assert!(super::take().is_none());
        drop(turn);
        assert!(super::take().is_some());
    }
}
