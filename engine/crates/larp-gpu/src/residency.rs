//! WDDM video-memory residency priorities (`ID3D12Device1::SetResidencyPriority`).
//!
//! By default every D3D12 heap and committed resource receives
//! `D3D12_RESIDENCY_PRIORITY_NORMAL`. On 6–12 GiB GPUs under memory pressure,
//! WDDM's video memory manager (`VidMm`) treats render targets, depth-stencil
//! buffers, frame-generation surfaces, and GPU work heaps the same as cold
//! streamed textures or system-memory staging buffers, causing eviction stalls
//! when hot frame resources are paged out across PCIe.
//!
//! This module assigns a three-tier priority hierarchy strictly within D3D12's
//! guaranteed non-privileged range (`LOW`..=`HIGH`; `MAXIMUM` is avoided per
//! Microsoft's D3D12 guidance because it is not guaranteed on all systems):
//!
//! - [`Priority::Critical`] (`D3D12_RESIDENCY_PRIORITY_HIGH`, `0xA001_0000`):
//!   whatever the card or the CPU writes in the card's memory: render targets,
//!   depth-stencil textures and their twins in use, unordered-access textures
//!   and buffers, frame generation and sharpening surfaces, ray-tracing
//!   buffers, card-local buffer heaps (`heaps::Kind::Card`) and CPU-visible
//!   VRAM (`GPU_UPLOAD` / NVAPI CVV). Up to 5.0.4 the unordered-access ones
//!   ranked between these and `NORMAL`: on a card of 4 GB past its budget a
//!   few that every frame writes ended up in the PC's memory, and one step
//!   over the bus (`c519f7a7946e3702`, light probes) took 57 ms of each frame
//!   of a mission.
//! - *(Untouched WDDM default `NORMAL`, `0x7800_0000`)*: read-only streamed and
//!   sampled textures, so WDDM trims cold streamed textures before hot targets.
//! - [`Priority::Low`] (`D3D12_RESIDENCY_PRIORITY_LOW`, `0x5000_0000`):
//!   system-memory upload, read-back, and shared staging heaps/buffers.
//!
//! Note: D3D12 requires `SetResidencyPriority` to be called on committed
//! resources or on the owning `ID3D12Heap` (never on placed resources).
//!
//! Enabled by default; set `LARP_RESIDENCY_PRIORITY=0` (or `off`/`false`/`no`)
//! to disable for A/B testing.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use windows::Win32::Foundation::{E_NOINTERFACE, E_NOTIMPL};
use windows::Win32::Graphics::Direct3D12::{
    D3D12_RESIDENCY_PRIORITY, D3D12_RESIDENCY_PRIORITY_HIGH, D3D12_RESIDENCY_PRIORITY_LOW,
    ID3D12Device, ID3D12Device1, ID3D12Heap, ID3D12Pageable, ID3D12Resource,
};
use windows::core::Interface;

/// Residency tier for a committed resource or `ID3D12Heap`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Priority {
    /// Whatever the card or the CPU writes in the card's memory (`D3D12_RESIDENCY_PRIORITY_HIGH`).
    Critical,
    /// System-memory upload, read-back, and shared staging allocations
    /// (`D3D12_RESIDENCY_PRIORITY_LOW`).
    Low,
}

impl Priority {
    #[inline]
    pub(crate) const fn raw(self) -> D3D12_RESIDENCY_PRIORITY {
        match self {
            Self::Critical => D3D12_RESIDENCY_PRIORITY_HIGH,
            Self::Low => D3D12_RESIDENCY_PRIORITY_LOW,
        }
    }

    #[inline]
    const fn bucket(self) -> usize {
        match self {
            Self::Critical => 0,
            Self::Low => 1,
        }
    }
}

/// Applied residency priority calls by tier (`[Critical, Low]`) plus failures.
static COUNTS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// Cleared once if the runtime reports `ID3D12Device1` / `SetResidencyPriority` unsupported.
static SUPPORTED: AtomicBool = AtomicBool::new(true);

fn flag_on(value: Option<&std::ffi::OsStr>) -> bool {
    value
        .and_then(|v| v.to_str())
        .map(str::trim)
        .is_none_or(|v| {
            v != "0"
                && !v.eq_ignore_ascii_case("off")
                && !v.eq_ignore_ascii_case("false")
                && !v.eq_ignore_ascii_case("no")
        })
}

/// Whether WDDM residency priority tagging is active (`LARP_RESIDENCY_PRIORITY`, default on).
#[inline]
pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = flag_on(std::env::var_os("LARP_RESIDENCY_PRIORITY").as_deref());
        tracing::info!(on, "residency: WDDM tiered residency priorities (LARP_RESIDENCY_PRIORITY)");
        on
    })
}

/// Classifies a committed texture's `D3D12_RESOURCE_FLAGS` bitmask into a
/// residency tier, or `None` to leave read-only/streamed textures at WDDM's
/// default `NORMAL` priority.
///
/// Bit definitions match `D3D12_RESOURCE_FLAGS`:
/// `0x1` = `ALLOW_RENDER_TARGET`, `0x2` = `ALLOW_DEPTH_STENCIL`,
/// `0x4` = `ALLOW_UNORDERED_ACCESS`.
#[inline]
pub(crate) const fn for_texture_flags(flags: u32) -> Option<Priority> {
    const ALLOW_RENDER_TARGET: u32 = 1;
    const ALLOW_DEPTH_STENCIL: u32 = 2;
    const ALLOW_UNORDERED_ACCESS: u32 = 4;
    if flags & (ALLOW_RENDER_TARGET | ALLOW_DEPTH_STENCIL | ALLOW_UNORDERED_ACCESS) != 0 {
        Some(Priority::Critical)
    } else {
        None
    }
}

// The colour twins of depth textures (`crate::resource::Twin`).
//
// The title keeps some 310 cached shadow maps, each with a twin as big as
// itself (160 MB together), and a frame uses about twenty of the twins. On a
// card of 4 GB that is past its budget they are what should leave first, but
// only the resting ones: from 2026-12-24 to 5.0.4 all of them were
// [`Priority::Low`], and once the system had moved the few the title writes
// every frame to the PC's memory (as it did when the map was opened or a
// mission began), compute program `ec982aaadc623a49` took 43 ms of every
// frame over the bus: 19 frames a second became 11 for the rest of the run
// (2026-12-26, RTX 3050 laptop).
//
// So a twin is [`Priority::Critical`] from its use on, and [`Priority::Low`]
// once no barrier has named it for [`TWIN_REST`] frames. One used again after
// a rest is evicted and made resident at once, which is what brings it back
// to the card: raising the priority alone need not.

/// Frames without a use after which a twin rests.
const TWIN_REST: u64 = 600;

/// The title's frame, as [`frame_tick`] last had it.
static FRAME: AtomicU64 = AtomicU64::new(0);

/// Twins that went to rest, and that came back from it, since the start.
static RESTS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// Whether twins rest (`LARP_TWINS_REST=0`: never, for measuring).
fn twins_rest() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| enabled() && std::env::var("LARP_TWINS_REST").map_or(true, |v| v.trim() != "0"))
}

/// When a twin was last used, and whether it rests.
#[derive(Debug)]
pub(crate) struct Rest(std::sync::Mutex<(u64, bool)>);

impl Default for Rest {
    /// In use as of now: a twin is made for a barrier that names it.
    fn default() -> Self {
        Self(std::sync::Mutex::new((FRAME.load(Ordering::Relaxed), false)))
    }
}

impl Rest {
    /// A use is about to be recorded: `wake` brings the textures back if the
    /// twin rested. Whoever records another use in the meantime waits for it,
    /// so no list with the twin is submitted while it is not resident.
    pub(crate) fn used(&self, wake: impl FnOnce()) {
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        g.0 = FRAME.load(Ordering::Relaxed);
        if g.1 {
            wake();
            g.1 = false;
            RESTS[1].fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Puts the twin to rest with `lower` if it has gone unused long enough.
    pub(crate) fn rest(&self, lower: impl FnOnce()) {
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if !g.1 && FRAME.load(Ordering::Relaxed).saturating_sub(g.0) >= TWIN_REST {
            lower();
            g.1 = true;
            RESTS[0].fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// The title's frame `frame` begins: every so often, twins long unused rest.
pub(crate) fn frame_tick(frame: u64) {
    FRAME.store(frame, Ordering::Relaxed);
    if frame % 120 == 0 && twins_rest() {
        crate::resource::rest_twins();
    }
}

/// Twins that went to rest and that came back, since the start.
pub(crate) fn rests() -> [u64; 2] {
    [0, 1].map(|i| RESTS[i].load(Ordering::Relaxed))
}

/// Brings textures that rested (unused by the card for [`TWIN_REST`] frames)
/// back to the card, whole when this returns.
pub(crate) fn wake(device: &ID3D12Device, resources: &[&ID3D12Resource]) {
    let objects: Vec<Option<ID3D12Pageable>> = resources.iter().map(|r| r.cast::<ID3D12Pageable>().ok()).collect();
    for r in resources {
        set_resource(device, r, Priority::Critical);
    }
    // Taking them off the card and putting them back at once moves them there now, but a shader can still reach one
    // through a descriptor no barrier tells of, and then the card hangs (0x887A0006; AMER 6.1.4 left the same step out
    // for that). The raised priority alone lets Windows bring them back. `LARP_TWIN_WAKE_EVICT=1`: as before.
    static CYCLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*CYCLE.get_or_init(|| std::env::var("LARP_TWIN_WAKE_EVICT").is_ok_and(|v| v.trim() == "1"))
        || objects.iter().any(Option::is_none)
    {
        return;
    }
    // SAFETY: live pageables of the device, resident since they were made and
    // named by no list the card has yet to finish; made resident again before
    // any list that names them can be submitted (`Rest::used`).
    unsafe {
        if device.Evict(&objects).is_err() {
            return;
        }
        // On a full card this can fail for a moment, and a texture used while it is not there ends the run
        // (0x887A0005): asked again until it is, for up to a second.
        for again in 0..500u32 {
            match device.MakeResident(&objects) {
                Ok(()) if again == 0 => return,
                Ok(()) => return tracing::warn!(again, "residency: a depth twin came back late, the memory was full"),
                Err(e) if again == 499 => {
                    tracing::error!(error = %e, "residency: a depth twin could not be made resident again");
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(2)),
            }
        }
    }
}

/// Sets the WDDM residency priority of a **committed** `ID3D12Resource`.
///
/// Must not be called on placed resources (call [`set_heap`] on their owning
/// `ID3D12Heap` instead).
pub(crate) fn set_resource(device: &ID3D12Device, resource: &ID3D12Resource, priority: Priority) {
    if !enabled() || !SUPPORTED.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(pageable) = resource.cast::<ID3D12Pageable>() {
        set_pageable(device, &pageable, priority);
    }
}

/// Sets the WDDM residency priority of an `ID3D12Heap` (covering all resources
/// placed inside it).
pub(crate) fn set_heap(device: &ID3D12Device, heap: &ID3D12Heap, priority: Priority) {
    if !enabled() || !SUPPORTED.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(pageable) = heap.cast::<ID3D12Pageable>() {
        set_pageable(device, &pageable, priority);
    }
}

fn set_pageable(device: &ID3D12Device, pageable: &ID3D12Pageable, priority: Priority) {
    let Ok(device1) = device.cast::<ID3D12Device1>() else {
        if SUPPORTED.swap(false, Ordering::Relaxed) {
            tracing::info!("residency: ID3D12Device1 unavailable; leaving default residency priorities");
        }
        return;
    };
    let objects = [Some(pageable.clone())];
    let priorities = [priority.raw()];
    // SAFETY: `objects` and `priorities` are valid 1-element arrays backed by a live pageable.
    let result = unsafe { device1.SetResidencyPriority(1, objects.as_ptr(), priorities.as_ptr()) };
    match result {
        Ok(()) => {
            COUNTS[priority.bucket()].fetch_add(1, Ordering::Relaxed);
        }
        Err(e) if e.code() == E_NOTIMPL || e.code() == E_NOINTERFACE => {
            if SUPPORTED.swap(false, Ordering::Relaxed) {
                tracing::info!(error = %e, "residency: SetResidencyPriority unsupported; leaving default priorities");
            }
        }
        Err(e) => {
            COUNTS[2].fetch_add(1, Ordering::Relaxed);
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Ordering::Relaxed) {
                tracing::debug!(error = %e, ?priority, "residency: SetResidencyPriority failed (said once)");
            }
        }
    }
}

#[cfg(test)]
pub(crate) fn counts() -> [u64; 3] {
    [
        COUNTS[0].load(Ordering::Relaxed),
        COUNTS[1].load(Ordering::Relaxed),
        COUNTS[2].load(Ordering::Relaxed),
    ]
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
    use windows::Win32::Graphics::Direct3D12::{
        D3D12_HEAP_DESC, D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS, D3D12_HEAP_FLAG_NONE, D3D12_HEAP_PROPERTIES,
        D3D12_HEAP_TYPE_DEFAULT, D3D12_HEAP_TYPE_UPLOAD, D3D12_RESIDENCY_PRIORITY_HIGH,
        D3D12_RESIDENCY_PRIORITY_LOW, D3D12_RESIDENCY_PRIORITY_MAXIMUM, D3D12_RESIDENCY_PRIORITY_MINIMUM,
        D3D12_RESIDENCY_PRIORITY_NORMAL, D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_BUFFER,
        D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COMMON,
        D3D12_RESOURCE_STATE_GENERIC_READ, D3D12_TEXTURE_LAYOUT_ROW_MAJOR, D3D12CreateDevice, ID3D12Device,
        ID3D12Heap, ID3D12Resource,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;

    use super::{Priority, counts, flag_on, for_texture_flags, set_heap, set_resource};

    #[test]
    fn env_flag_defaults_on_and_respects_disable_values() {
        assert!(flag_on(None));
        assert!(flag_on(Some(OsStr::new(""))));
        assert!(flag_on(Some(OsStr::new("1"))));
        assert!(flag_on(Some(OsStr::new("on"))));
        assert!(flag_on(Some(OsStr::new("true"))));
        for off in ["0", "off", "OFF", "false", "FALSE", "no", "NO", " 0 ", "off\r\n", "\tfalse "] {
            assert!(!flag_on(Some(OsStr::new(off))), "{off:?} should disable residency priorities");
        }
    }

    #[test]
    fn priority_ordering_stays_within_d3d12_guaranteed_range() {
        let min = D3D12_RESIDENCY_PRIORITY_MINIMUM.0 as u32;
        let low = Priority::Low.raw().0 as u32;
        let normal = D3D12_RESIDENCY_PRIORITY_NORMAL.0 as u32;
        let critical = Priority::Critical.raw().0 as u32;
        let max = D3D12_RESIDENCY_PRIORITY_MAXIMUM.0 as u32;

        assert_eq!(low, D3D12_RESIDENCY_PRIORITY_LOW.0 as u32);
        assert_eq!(critical, D3D12_RESIDENCY_PRIORITY_HIGH.0 as u32);
        assert!(min < low);
        assert!(low < normal);
        assert!(normal < critical);
        assert!(critical < max);
    }

    #[test]
    fn a_twin_rests_once_unused_and_wakes_at_its_next_use() {
        use std::cell::Cell;
        use std::sync::atomic::Ordering::Relaxed;
        super::FRAME.store(1000, Relaxed);
        let rest = super::Rest::default();
        let [lowered, woken] = [Cell::new(0), Cell::new(0)];
        let lower = || rest.rest(|| lowered.set(lowered.get() + 1));
        let using = || rest.used(|| woken.set(woken.get() + 1));
        lower();
        using();
        assert_eq!([lowered.get(), woken.get()], [0, 0], "just made: in use");
        super::FRAME.store(1000 + super::TWIN_REST, Relaxed);
        lower();
        lower();
        assert_eq!([lowered.get(), woken.get()], [1, 0], "put to rest once");
        using();
        using();
        lower();
        assert_eq!([lowered.get(), woken.get()], [1, 1], "woken once, then in use");
    }

    #[test]
    fn texture_flags_classify_targets_uavs_and_read_only_textures() {
        // Plain read-only / streamed texture -> untouched WDDM NORMAL.
        assert_eq!(for_texture_flags(0), None);
        // Deny-shader-resource (0x8) without RT/DS/UAV -> untouched NORMAL.
        assert_eq!(for_texture_flags(0x8), None);
        // Render target, depth-stencil, or combined with UAV -> Critical.
        assert_eq!(for_texture_flags(0x1), Some(Priority::Critical));
        assert_eq!(for_texture_flags(0x2), Some(Priority::Critical));
        assert_eq!(for_texture_flags(0x1 | 0x4), Some(Priority::Critical));
        assert_eq!(for_texture_flags(0x2 | 0x4), Some(Priority::Critical));
        // Compute UAV-only texture -> Critical.
        assert_eq!(for_texture_flags(0x4), Some(Priority::Critical));
    }

    #[test]
    #[ignore = "requires a D3D12 device"]
    fn set_residency_priority_succeeds_for_all_tiers_on_hardware() {
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: plain device creation on the default adapter.
        unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device) }
            .expect("D3D12CreateDevice failed");
        let device = device.expect("D3D12 device missing");

        let before = counts();

        // 1. Committed DEFAULT UAV buffer -> Critical.
        let default_heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let uav_desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: 65536,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut uav_buf: Option<ID3D12Resource> = None;
        // SAFETY: plain committed buffer creation.
        unsafe {
            device.CreateCommittedResource(
                &default_heap,
                D3D12_HEAP_FLAG_NONE,
                &uav_desc,
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut uav_buf,
            )
        }
        .expect("CreateCommittedResource (default) failed");
        set_resource(&device, uav_buf.as_ref().unwrap(), Priority::Critical);

        // 2. Committed UPLOAD buffer -> Low.
        let upload_heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_UPLOAD, ..Default::default() };
        let upload_desc = D3D12_RESOURCE_DESC { Flags: Default::default(), ..uav_desc };
        let mut upload_buf: Option<ID3D12Resource> = None;
        // SAFETY: plain committed upload buffer creation.
        unsafe {
            device.CreateCommittedResource(
                &upload_heap,
                D3D12_HEAP_FLAG_NONE,
                &upload_desc,
                D3D12_RESOURCE_STATE_GENERIC_READ,
                None,
                &mut upload_buf,
            )
        }
        .expect("CreateCommittedResource (upload) failed");
        set_resource(&device, upload_buf.as_ref().unwrap(), Priority::Low);

        // 3. Card ID3D12Heap -> Critical.
        let heap_desc = D3D12_HEAP_DESC {
            SizeInBytes: 65536,
            Properties: default_heap,
            Alignment: 0,
            Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
        };
        let mut card_heap: Option<ID3D12Heap> = None;
        // SAFETY: plain heap creation.
        unsafe { device.CreateHeap(&heap_desc, &mut card_heap) }.expect("CreateHeap failed");
        set_heap(&device, card_heap.as_ref().unwrap(), Priority::Critical);

        let after = counts();
        assert_eq!(after[0] - before[0], 2, "Critical resource and heap priority should succeed");
        assert_eq!(after[1] - before[1], 1, "Low resource priority should succeed");
        assert_eq!(after[2] - before[2], 0, "no SetResidencyPriority errors expected");
    }
}
