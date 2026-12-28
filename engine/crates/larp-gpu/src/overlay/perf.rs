// SPDX-License-Identifier: GPL-3.0-or-later
// Original work Copyright (C) larpcity/larp contributors (GNU GPL v3.0).
// Modifications Copyright (C) 2026 Moriz Brasco (AMER — https://github.com/MorizBrasco/amer).
// Changed for Potato, 2026-12-24: the full panel is painted (`super::panels_paint`), not text.
//! The performance panel, in a corner of the output: the title's frame rate and frame time over
//! the last second (with the rate frame generation presents at, while it runs, in brackets after
//! the title's) and a graph of the last frames' times, the same pair for the slowest hundredth and
//! thousandth of the last minute's frames and for its longest frame, how busy the card is and what
//! a frame copies, the process's and the card's memory (the card's as use / the limit of the kept
//! textures / budget), what of the card's memory each of the layer's pools holds
//! (`crate::hostmem`), and the host pipelines made and being made. F9 (`larp_hle`'s gameinput)
//! goes through its sizes: small (one line: the rate, the frame time and the 1 % low), medium (all
//! of it) and off, both painted by [`super::painted`]. Shown from the start with
//! `LARP_PERF_OVERLAY` (`mini`, or `1` or `medium`). The settings menu, in the middle, shows
//! beside it.
//!
//! Hidden, a present reads one atomic here (and, at most every 50 ms, F9: [`poll_key`]). Shown, each of the title's frames at the host's present
//! notes its time ([`frame`]), and twice a second the panel is made anew from counts kept
//! elsewhere: atomics, the frame line's per-second figures ([`second`]) and the system's memory
//! queries; no lock of the submission path is taken.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// The panel's size: off, small or medium.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    Off = 0,
    Small = 1,
    Medium = 2,
}

impl Size {
    pub fn of(n: u32) -> Size {
        match n % 3 {
            1 => Size::Small,
            2 => Size::Medium,
            _ => Size::Off,
        }
    }
}

/// Presses of F9 so far (the size is this modulo 3, [`Size::of`]), with the environment's start
/// size; [`UNREAD`] until the environment was read.
static TOGGLES: AtomicU32 = AtomicU32::new(UNREAD);
const UNREAD: u32 = u32::MAX;

/// [`TOGGLES`], read from the environment the first time.
fn toggles() -> u32 {
    let t = TOGGLES.load(Ordering::Acquire);
    if t != UNREAD {
        return t;
    }
    let start = match std::env::var("LARP_PERF_OVERLAY").unwrap_or_default().trim().to_ascii_lowercase().as_str() {
        "" | "0" | "off" => Size::Off,
        "mini" | "small" => Size::Small,
        _ => Size::Medium,
    };
    let _ = TOGGLES.compare_exchange(UNREAD, start as u32, Ordering::AcqRel, Ordering::Acquire);
    TOGGLES.load(Ordering::Acquire)
}

/// The panel's size now.
pub fn size() -> Size {
    Size::of(toggles())
}

/// Whether F9 is held, as last seen.
static HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// F9 seen held or not (by the title's input or by [`poll_key`]): a press shows the next size.
pub fn key(held: bool) {
    if HELD.swap(held, Ordering::AcqRel) != held && held {
        toggle();
    }
}

/// F9 read while the game's window has the focus, at most every [`POLL_EVERY_MS`]: the title does not
/// poll its input at every moment (at the start, while it loads), and a press then was lost. (A
/// press is held for longer than that, and the queries are system calls: not made at each present.)
fn poll_key() {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + 1;
    let last = LAST.load(Ordering::Relaxed);
    if last != 0 && now - last < POLL_EVERY_MS {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut pid = 0u32;
    // SAFETY: plain queries of the foreground window and the key's state.
    let ours = unsafe {
        let window = GetForegroundWindow();
        !window.is_invalid() && GetWindowThreadProcessId(window, Some(&mut pid)) != 0 && pid == std::process::id()
    };
    if ours {
        // SAFETY: as above.
        key(unsafe { GetAsyncKeyState(0x78) } as u16 & 0x8000 != 0);
    }
}

/// The time between two readings of F9 by [`poll_key`].
const POLL_EVERY_MS: u64 = 50;

/// The next size: small, medium, off, and small again.
pub fn toggle() {
    toggles();
    // Under the sampler's lock, so that a panel being made as it is hidden
    // is not shown after.
    let _sampler = sampler::lock();
    let now = Size::of(TOGGLES.fetch_add(1, Ordering::AcqRel).wrapping_add(1));
    if now == Size::Off {
        super::hide_corner();
    }
    super::painted::sized(now);
}

/// Shows the panel at `size` from now on (the settings menu): as F9 would after enough presses.
pub fn set_size(size: Size) {
    let t = toggles();
    let _sampler = sampler::lock();
    let ahead = (size as u32 + 3 - t % 3) % 3;
    if ahead == 0 {
        return;
    }
    TOGGLES.store(t + ahead, Ordering::Release);
    if size == Size::Off {
        super::hide_corner();
    }
    super::painted::sized(size);
}

/// Sessions of the panel so far: one more each time it shows after being off, so that its history
/// starts anew then but not from size to size.
fn session(t: u32) -> u32 {
    // Each round of three presses is one session; the start size counts as the first round's.
    t / 3
}

/// Frame generation now: frames shown for each of the title's (0: off), its name, whether it is
/// AMD's (one added to each), and whether Streamline presents the generated frames (our presents
/// then count only the title's).
pub(super) fn generation() -> (u32, &'static str, bool, bool) {
    if crate::xefg::presents() {
        let n = crate::xefg::status().map_or(0, |(_, shown)| shown);
        return if n > 1 { (n, "XeSS", false, true) } else { (0, "", false, true) };
    }
    if crate::slfg::live() {
        let n = crate::slfg::shown_per_frame();
        return if n > 1 { (n, "DLSS", false, true) } else { (0, "", false, true) };
    }
    match crate::dlssfg::running() {
        Some(g) => (
            crate::dlssfg::generated_each() + 1,
            // ANR answers in DLSS's place (Potato's launcher says so).
            if matches!(g, crate::dlssfg::Generator::Dlss) && anr() { "ANR" } else { g.name() },
            matches!(g, crate::dlssfg::Generator::Fsr | crate::dlssfg::Generator::Ditto),
            false,
        ),
        None => (0, "", false, false),
    }
}

/// `LARP_ANR_ANSWERS=1`: what the title's DLSS frame generation is answered by in this run.
fn anr() -> bool {
    static ANR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ANR.get_or_init(|| std::env::var("LARP_ANR_ANSWERS").is_ok_and(|v| v.trim() == "1"))
}

/// Swap chain presents so far, on either path (the title's frames, and
/// frame generation's own with them).
static PRESENTS: AtomicU64 = AtomicU64::new(0);

/// A swap chain present was made.
pub(crate) fn presented() {
    PRESENTS.fetch_add(1, Ordering::Relaxed);
}

/// The frame line's figures of its last second, as f32 bits (NaN before
/// the first): the card's busy share in percent (NaN too while it is not
/// known), and the megabytes of title memory a frame copied.
static BUSY: AtomicU32 = AtomicU32::new(u32::MAX);
static COPIED: AtomicU32 = AtomicU32::new(u32::MAX);

/// The frame line's figures of the second just counted (`host`'s meter).
pub(crate) fn second(busy_percent: Option<f64>, copied_mb: f64) {
    BUSY.store(
        (busy_percent.unwrap_or(f64::NAN) as f32).to_bits(),
        Ordering::Relaxed,
    );
    COPIED.store((copied_mb as f32).to_bits(), Ordering::Relaxed);
}

pub(crate) use sampler::frame;

/// Frame times (ms) for the 1% low, 0.1% low, and longest frame. Both F9
/// panels use the mean duration of the slowest fraction of title frames.
pub(super) fn frame_lows(times: impl ExactSizeIterator<Item = f32>) -> Option<[f32; 3]> {
    let count = times.len();
    if count < 100 {
        return None;
    }
    let mut samples: Vec<_> = times.collect();
    let one = count.div_ceil(100);
    let tenth = count.div_ceil(1000);
    let descending = |a: &f32, b: &f32| b.total_cmp(a);
    samples.select_nth_unstable_by(one - 1, descending);
    let tail = &mut samples[..one];
    tail.sort_unstable_by(descending);
    Some([tail.iter().sum::<f32>() / one as f32, tail[..tenth].iter().sum::<f32>() / tenth as f32, tail[0]])
}

#[cfg(test)]
#[test]
fn frame_lows_match_the_sorted_tail_across_cutoffs_and_ties() {
    for n in [0usize, 99, 100, 101, 200, 999, 1000, 1001, 3600] {
        let mut times: Vec<_> = (0..n).map(|i| (i * 37 % 53 + 5) as f32).collect();
        let got = frame_lows(times.iter().copied());
        if n < 100 {
            assert_eq!(got, None);
            continue;
        }
        times.sort_by(|a, b| b.total_cmp(a));
        let mean = |k: usize| times[..k].iter().sum::<f32>() / k as f32;
        assert_eq!(got, Some([mean(n.div_ceil(100)), mean(n.div_ceil(1000)), times[0]]));
    }
}

mod sampler {
    use std::collections::VecDeque;
    use std::sync::{Mutex, MutexGuard};
    use std::time::{Duration, Instant};

    use super::super::panels_paint::{Full, Small};
    use crate::hostmem::{Place, Pool};
    use super::{BUSY, Ordering, PRESENTS, Size, TOGGLES, session, toggles};

    /// The frames the graph shows at most.
    const GRAPH: usize = 120;
    /// How often the panel is made anew.
    const REFRESH: Duration = Duration::from_millis(500);
    /// The frames the rate and the time are of: the last second's.
    const RATE_OVER_MS: f32 = 1000.0;
    /// The frames the lows and the longest frame are of: the last minute's.
    const LOWS_OVER_MS: f32 = 60_000.0;
    /// The samples of the presents' count the presented rate is over (the
    /// last second's, at [`REFRESH`]).
    const PRESENT_SAMPLES: usize = 3;

    /// What the panel is made from, kept while it shows.
    pub(super) struct Sampler {
        /// The [`session`] it was started in: shown again, it starts anew.
        session: u32,
        last: Instant,
        /// The last frames' times, milliseconds, oldest first.
        times: VecDeque<f32>,
        /// The times of the last [`LOWS_OVER_MS`] of frames, oldest first,
        /// and their sum.
        minute: VecDeque<f32>,
        minute_ms: f32,
        refreshed: Option<Instant>,
        /// The presents' count at the last refreshes, oldest first.
        presents: VecDeque<(Instant, u64)>,
    }

    static SAMPLER: Mutex<Option<Sampler>> = Mutex::new(None);

    pub(super) fn lock() -> MutexGuard<'static, Option<Sampler>> {
        SAMPLER.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// One of the title's frames reached the host's present (on either
    /// path).
    pub(crate) fn frame() {
        super::poll_key();
        let size = Size::of(toggles());
        if size == Size::Off {
            return;
        }
        if size == Size::Small {
            // (The small panel is painted: its record is `painted`'s.)
            super::super::painted::frame(PRESENTS.load(Ordering::Relaxed));
            return;
        }
        let mut held = lock();
        let t = TOGGLES.load(Ordering::Acquire);
        if Size::of(t) != Size::Medium {
            return;
        }
        let now = Instant::now();
        if held.as_ref().is_none_or(|s| s.session != session(t)) {
            *held = Some(Sampler {
                session: session(t),
                last: now,
                times: VecDeque::with_capacity(GRAPH + 1),
                minute: VecDeque::new(),
                minute_ms: 0.0,
                refreshed: None,
                presents: VecDeque::with_capacity(PRESENT_SAMPLES + 1),
            });
        }
        let s = held.as_mut().expect("made above");
        if s.refreshed.is_some() {
            let ms = now.duration_since(s.last).as_secs_f32() * 1000.0;
            s.times.push_back(ms);
            while s.times.len() > GRAPH {
                s.times.pop_front();
            }
            s.minute.push_back(ms);
            s.minute_ms += ms;
            while s.minute.len() > 1 && s.minute_ms - s.minute[0] >= LOWS_OVER_MS {
                s.minute_ms -= s.minute.pop_front().unwrap_or(0.0);
            }
        }
        s.last = now;
        if s.refreshed.is_some_and(|at| now.duration_since(at) < REFRESH) {
            return;
        }
        s.refreshed = Some(now);
        s.presents.push_back((now, PRESENTS.load(Ordering::Relaxed)));
        if s.presents.len() > PRESENT_SAMPLES {
            s.presents.pop_front();
        }
        let figures = s.figures();
        super::super::painted::full(figures);
    }

    /// A pool's colour, distinct from the others' on the panel's dark
    /// ground.
    fn colour(pool: Pool) -> [u8; 3] {
        match pool {
            Pool::Streamed => [86, 156, 255],
            Pool::Textures => [255, 146, 72],
            Pool::Copies => [96, 206, 124],
            Pool::FedHeap => [236, 206, 76],
            Pool::Geometry => [184, 124, 255],
            Pool::RayTracing => [255, 98, 124],
            Pool::Bind => [80, 214, 214],
            Pool::FrameGen => [244, 124, 206],
            Pool::Sharpen => [140, 232, 176],
            Pool::Upload => [168, 196, 92],
            Pool::ReadBack => [204, 164, 126],
            Pool::Diagnostics => [164, 164, 196],
            Pool::AliasPool => [226, 232, 120],
        }
    }

    /// The free space of the layer's heaps, what is under [`ROW_LEAST`]
    /// together, and the card's memory no pool names.
    const FREE: [u8; 3] = [112, 132, 162];
    const OTHER: [u8; 3] = [136, 140, 150];
    const UNNAMED: [u8; 3] = [84, 92, 110];

    /// A pool with less than this on the card is counted with the other small ones.
    const ROW_LEAST: u64 = 64 << 20;

    /// What holds the card's memory, largest first: the layer's pools, the free space of its
    /// heaps, and the part of `used` no pool names; the small ones together at the end. Ray
    /// tracing and frame generation always have a row of their own, however little they hold.
    fn held(used: u64) -> Vec<(String, u64, [u8; 3])> {
        let a = crate::hostmem::now();
        let mut parts: Vec<(&str, u64, [u8; 3])> =
            a.largest(Place::Card).into_iter().map(|(p, bytes)| (p.name(), bytes, colour(p))).collect();
        let always = [Pool::RayTracing, Pool::FrameGen].map(|p| (p.name(), 0, colour(p)));
        for pool in always {
            if !parts.iter().any(|p| p.0 == pool.0) {
                parts.push(pool);
            }
        }
        let shown = |p: &(&str, u64, [u8; 3])| p.1 >= ROW_LEAST || always.iter().any(|a| a.0 == p.0);
        parts.push((larp_core::i18n::text("perf.heaps_free"), a.free[Place::Card as usize], FREE));
        parts.push((larp_core::i18n::text("perf.unnamed_vram"), used.saturating_sub(a.total(Place::Card)), UNNAMED));
        let small: u64 = parts.iter().filter(|p| !shown(p)).map(|p| p.1).sum();
        parts.retain(shown);
        parts.sort_by_key(|&(_, bytes, _)| std::cmp::Reverse(bytes));
        if small > 0 {
            parts.push((larp_core::i18n::text("perf.smaller_pools"), small, OTHER));
        }
        parts.into_iter().map(|(name, bytes, c)| (name.to_owned(), bytes, c)).collect()
    }

    /// The machine's processor, card and memory, asked once.
    fn compact_cpu_name(raw: &str) -> String {
        let mut s = raw.split('@').next().unwrap_or(raw).trim().to_owned();
        for pat in [
            "Intel(R) ",
            "Core(TM) ",
            "AMD ",
            "CPU ",
            " Processor",
            " with Radeon Graphics",
            " w/ Radeon Graphics",
        ] {
            s = s.replace(pat, "");
        }
        // Strip leading ordinal generation prefix like "13th Gen " or "12th Gen ".
        let trimmed = s.trim();
        let after_gen = trimmed
            .find(" Gen ")
            .filter(|&idx| idx <= 6 && trimmed[..idx].chars().next().is_some_and(|c| c.is_ascii_digit()))
            .map_or(trimmed, |idx| trimmed[idx + 5..].trim());
        // Strip trailing core count like "8-Core" / "12-Core" / "16-Core".
        let mut parts: Vec<&str> = after_gen.split_whitespace().collect();
        if parts.last().is_some_and(|w| w.ends_with("-Core") || w.eq_ignore_ascii_case("CPU")) {
            parts.pop();
        }
        let joined = parts.join(" ");
        truncate_chars(&joined, 18)
    }

    fn compact_gpu_name(raw: &str, vram_bytes: u64) -> String {
        let mut s = raw.trim().to_owned();
        for pat in [
            "NVIDIA ",
            "GeForce ",
            "AMD ",
            "Radeon(TM) ",
            "Radeon ",
            "Intel(R) ",
            "Arc(TM) ",
            " Laptop GPU",
            " Graphics",
        ] {
            s = s.replace(pat, "");
        }
        let short = truncate_chars(&s.split_whitespace().collect::<Vec<_>>().join(" "), 14);
        let vram_gb = (vram_bytes + (512 << 20)) >> 30;
        if vram_gb > 0 {
            format!("{short} ({vram_gb} GB)")
        } else {
            short
        }
    }

    fn truncate_chars(s: &str, max_chars: usize) -> String {
        if s.chars().count() <= max_chars {
            s.to_owned()
        } else {
            s.chars().take(max_chars).collect::<String>().trim_end().to_owned()
        }
    }

    fn query_cpu_name() -> String {
        use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
        let subkey: Vec<u16> = "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0\0"
            .encode_utf16()
            .collect();
        let value: Vec<u16> = "ProcessorNameString\0".encode_utf16().collect();
        let mut buf = [0u16; 256];
        let mut bytes = (buf.len() * std::mem::size_of::<u16>()) as u32;
        // SAFETY: valid NUL-terminated UTF-16 strings and sized output buffer.
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                subkey.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        if status == 0 && bytes >= 2 {
            let n = (bytes as usize / 2).min(buf.len());
            let end = buf[..n].iter().position(|&c| c == 0).unwrap_or(n);
            let raw = String::from_utf16_lossy(&buf[..end]);
            let clean = compact_cpu_name(&raw);
            if !clean.is_empty() {
                return clean;
            }
        }
        "CPU".to_owned()
    }

    fn query_ram_label() -> String {
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        // SAFETY: plain POD struct filled by GlobalMemoryStatusEx.
        let mut mem: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        // SAFETY: `dwLength` initialized to struct size.
        if unsafe { GlobalMemoryStatusEx(&mut mem) } != 0 && mem.ullTotalPhys > 0 {
            let gb = (mem.ullTotalPhys + (512 << 20)) >> 30;
            return format!("{gb} GB RAM");
        }
        "RAM".to_owned()
    }

    fn machine() -> &'static [String] {
        static MACHINE: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
        MACHINE.get_or_init(|| {
            let card = crate::host::host_if_initialized()
                .and_then(|h| h.adapter_description_and_memory())
                .map(|(name, mem)| compact_gpu_name(&name, mem))
                .unwrap_or_else(|| "GPU".to_owned());
            vec![card, format!("{}  ·  {}", query_cpu_name(), query_ram_label())]
        })
    }

    #[cfg(test)]
    #[test]
    fn compact_hardware_names_format_cleanly_for_all_vendors() {
        assert_eq!(compact_cpu_name("13th Gen Intel(R) Core(TM) i7-13620H"), "i7-13620H");
        assert_eq!(compact_cpu_name("AMD Ryzen 7 7800X3D 8-Core Processor"), "Ryzen 7 7800X3D");
        assert_eq!(compact_cpu_name("Intel(R) Core(TM) i5-12400F @ 2.50GHz"), "i5-12400F");
        assert_eq!(compact_gpu_name("NVIDIA GeForce RTX 4050 Laptop GPU", 5920 << 20), "RTX 4050 (6 GB)");
        assert_eq!(compact_gpu_name("AMD Radeon RX 7800 XT", 16300 << 20), "RX 7800 XT (16 GB)");
        assert_eq!(compact_gpu_name("NVIDIA GeForce RTX 4090", 24564 << 20), "RTX 4090 (24 GB)");
    }

    impl Sampler {
        fn figures(&self) -> Full {
            // The title's frames: the last second's rate and frame time, and what the swap chain
            // was given while frame generation runs.
            let (mut n, mut sum) = (0u32, 0.0f32);
            for &ms in self.times.iter().rev() {
                if sum >= RATE_OVER_MS {
                    break;
                }
                (n, sum) = (n + 1, sum + ms);
            }
            let fps = if n > 0 { f64::from(n) * 1000.0 / f64::from(sum) } else { 0.0 };
            let (each, made_by, _, streamline) = super::generation();
            let screen_fps = match (each, self.presents.front(), self.presents.back()) {
                (0 | 1, ..) => fps,
                (_, Some(&(t0, c0)), Some(&(t1, c1))) if !streamline && t1 > t0 => {
                    (c1 - c0) as f64 / t1.duration_since(t0).as_secs_f64()
                }
                _ => fps * f64::from(each),
            };
            let lows = super::frame_lows(self.minute.iter().copied());
            let busy = f32::from_bits(BUSY.load(Ordering::Relaxed));
            let groups = crate::host::host().and_then(|h| h.video_memory_groups());
            // Host pipelines made and loaded so far, and those still queued.
            let [made, loaded, _, waiting] = crate::pipeline::host_counts();
            Full {
                small: Small {
                    fps,
                    frame_ms: if n > 0 { f64::from(sum) / f64::from(n) } else { 0.0 },
                    low: lows.map(|l| 1000.0 / f64::from(l[0])),
                    made_by,
                    each,
                    screen_fps,
                },
                times: self.times.iter().copied().collect(),
                lows,
                busy: (!busy.is_nan()).then_some(busy),
                // (The process's committed private memory: one counter, no walk of its pages.)
                memory: crate::host::private_bytes(),
                card: groups.map(|g| (g[0][1], g[0][0])),
                held: groups.map(|g| held(g[0][1])).unwrap_or_default(),
                shaders: made + loaded,
                shaders_left: waiting,
                machine: machine().to_vec(),
                later: if super::anr() { None } else { crate::dlssfg::after_restart() },
                sizes: {
                    let out = super::super::output();
                    let by = crate::dlss::upscaler_name();
                    let (w, h) = by.map_or((out.0 as i32, out.1 as i32), |_| crate::dlss::render_size(out.0 as i32, out.1 as i32));
                    Some((by, (w as u32, h as u32), out))
                },
                sensors: super::super::sensors::latest(),
            }
        }
    }
}
