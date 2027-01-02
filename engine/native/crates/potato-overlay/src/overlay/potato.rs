// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato, 2027-01-01.
//! Potato's own look here: pictures that bring their painter (the menu, the loading card) and the performance panels, all painted by the files of
//! the other way to run the game (`pen`, `panels`, `panels_paint`). `LARP_POTATO_LOOK=0` brings back the panels from before.

use std::sync::{Arc, Mutex, OnceLock};

use super::panels_paint::{self, Full, Small};
use super::sensors::Reading;
use super::potato_perf::{HudMode, PerfSnapshot};
use super::*;

type Pixels = (u32, u32, Vec<[u8; 4]>);

/// Paints a picture for an output of a width and a height; colours are not multiplied by the alpha.
pub type Painter = Arc<dyn Fn(u32, u32) -> Option<Pixels> + Send + Sync>;

/// From the picture's edges to F9's panels, at 1080p.
const INSET: u32 = 14;

pub fn potato_look() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_POTATO_LOOK").is_ok_and(|v| matches!(v.trim(), "0" | "off")) && !legacy_menu_forced())
}

/// The output's size as last seen, as `width << 32 | height` (0: not yet).
static OUTPUT: AtomicU64 = AtomicU64::new(0);

fn output() -> (u32, u32) {
    match OUTPUT.load(Ordering::Relaxed) {
        0 => (1920, 1080),
        v => ((v >> 32) as u32, v as u32),
    }
}

/// A painter whose picture is made now, on the calling thread, for the output as last seen. It paints again only for another size.
pub fn painted_ahead(paint: impl Fn(u32, u32) -> Option<Pixels> + Send + Sync + 'static) -> Painter {
    let made_for = output();
    let made = paint(made_for.0, made_for.1);
    Arc::new(move |w, h| if (w, h) == made_for { made.clone() } else { paint(w, h) })
}

fn show_at(place: Place, painter: Painter) {
    let number = NUMBER.fetch_add(1, Ordering::Relaxed) + 1;
    *SLOTS[place as usize].painted.lock().unwrap_or_else(|e| e.into_inner()) = Some((number, painter));
    mark_shown(place);
}

/// Shows in the middle what `painter` paints.
pub fn show_painted(painter: Painter) {
    show_at(Place::Middle, painter);
}

/// The card while pipelines are made: `made` of `of` are ready.
pub fn show_loading(made: u64, of: u64) {
    show_at(Place::Top, painted_ahead(move |_, h| Some(panels_paint::loading(made, of, false, h))));
}

pub fn hide_painted_top() {
    hide_top();
}

/// Where a point of the output (0 to 1 from its left and top) is in the picture of `size` shown in the middle; none past its edges.
pub fn in_middle((x, y): (f32, f32), size: (f32, f32)) -> Option<(f32, f32)> {
    let (w, h) = output();
    // (Where `lay` puts it, in whole pixels.)
    let across = |v: f32, whole: u32, size: f32| {
        let at = v * whole as f32 - ((whole as f32 - size) / 2.0).floor();
        (at >= 0.0 && at < size).then_some(at)
    };
    Some((across(x, w, size.0)?, across(y, h, size.1)?))
}

fn image((w, h, px): &Pixels, inset: u32) -> Prepared {
    let ready: Vec<[u8; 4]> = px
        .iter()
        .map(|&[r, g, b, a]| {
            let by = |c: u8| ((u32::from(c) * u32::from(a) + 127) / 255) as u8;
            [by(r), by(g), by(b), a]
        })
        .collect();
    Image::of(*w, *h, &ready, inset)
}

/// What was made of a place's painter last: its number, the size it was for, and the picture.
type Made = Option<(u64, [u32; 2], Option<Prepared>)>;
static MADE: [Mutex<Made>; 4] = [const { Mutex::new(None) }; 4];

/// The picture of a place that has a painter; none: it has a panel.
pub(super) fn laid(place: Place, size: [u32; 2]) -> Option<Option<Prepared>> {
    OUTPUT.store(u64::from(size[0]) << 32 | u64::from(size[1]), Ordering::Relaxed);
    let (number, painter) = SLOTS[place as usize].painted.lock().unwrap_or_else(|e| e.into_inner()).clone()?;
    let mut made = MADE[place as usize].lock().unwrap_or_else(|e| e.into_inner());
    if made.as_ref().is_none_or(|m| (m.0, m.1) != (number, size)) {
        *made = Some((number, size, painter(size[0], size[1]).map(|picture| image(&picture, 0))));
    }
    Some(made.as_ref().and_then(|m| m.2.clone()))
}

/// F9's panels, from the figures the sampler has.
pub(super) fn figures(snap: &PerfSnapshot, out: CornerOutput) -> Option<Prepared> {
    panels::set("panel_scale", &out.panel_percent.unwrap_or(100).to_string());
    panels::set("panel_opacity", &format!("{:.0}", panel_opacity() * 100.0));
    let small = small(snap);
    let picture = if snap.mode == HudMode::Full { panels_paint::full(&full(snap, small), out.height) } else { panels_paint::small(&small, out.height) };
    Some(image(&picture, (INSET * out.height).div_ceil(1080).max(8)))
}

fn small(snap: &PerfSnapshot) -> Small {
    let some = |v: Option<f32>| v.filter(|v| v.is_finite() && *v > 0.0).map(f64::from);
    let fps = some(snap.fps).unwrap_or(0.0);
    let each = crate::dlssfg::generated_each();
    Small {
        fps,
        frame_ms: some(snap.frame_ms).unwrap_or(0.0),
        low: some(snap.low_1pct_ms).map(|ms| 1000.0 / ms),
        made_by: crate::dlssfg::running().map_or("", |by| by.name()),
        each: if each > 0 { each + 1 } else { 0 },
        screen_fps: some(snap.fg_shown_fps).unwrap_or(fps),
    }
}

fn full(snap: &PerfSnapshot, small: Small) -> Full {
    const GB: f32 = (1u64 << 30) as f32;
    let bytes = |gb: f32| (gb * GB) as u64;
    let heat = snap.gpu_temp_c.filter(|c| (1..=125).contains(c));
    let card = snap.vram.as_ref().filter(|v| v.budget_bytes > 0);
    let held = card.map(|v| {
        let mut pools: Vec<_> = v.pools.iter().filter(|p| p.bytes >= 32 << 20).map(|p| (p.name.to_owned(), p.bytes, p.color)).collect();
        pools.sort_by_key(|p| std::cmp::Reverse(p.1));
        pools
    });
    Full {
        times: snap.frame_times_ms.clone(),
        lows: snap.low_1pct_ms.zip(snap.low_01pct_ms).zip(snap.longest_ms).map(|((a, b), c)| [a, b, c]),
        busy: snap.gpu_busy_pct.filter(|b| b.is_finite()),
        memory: crate::host::private_resident(),
        card: card.map(|v| (v.used_bytes, v.budget_bytes)),
        held: held.unwrap_or_default(),
        shaders: snap.pipelines_total,
        shaders_left: snap.pipelines_making + snap.pipelines_queued,
        machine: machine(),
        later: None,
        sizes: snap.output_size.map(|out| (by_name(snap.upscaler.as_deref()), snap.render_size.unwrap_or(out), out)),
        sensors: Reading {
            cpu: snap.cpu_pc_pct.or(snap.cpu_game_pct).filter(|c| c.is_finite()),
            ram: snap.ram_used_gb.zip(snap.ram_free_gb).map(|(used, free)| (bytes(used), bytes(used + free))),
            heat,
            watts: snap.gpu_power_w.map(|w| w as f32),
            clock: snap.gpu_clock_mhz,
            hot: heat.is_some_and(|c| c >= 87),
        },
        small,
    }
}

fn by_name(upscaler: Option<&str>) -> Option<&'static str> {
    let said = upscaler?.to_ascii_lowercase();
    ["DLSS", "FSR", "XeSS"].into_iter().find(|name| said.contains(&name.to_ascii_lowercase()))
}

/// The card with its memory, and the processor with the PC's.
fn machine() -> Vec<String> {
    static CPU: OnceLock<String> = OnceLock::new();
    let (card, memory) = crate::of(|n| (n.card.clone(), n.card_memory));
    let gb = |bytes: u64| (bytes + (512 << 20)) >> 30;
    let card = ["NVIDIA ", "GeForce ", "AMD ", "Radeon ", "Intel(R) ", "(TM)", " Laptop GPU"].iter().fold(card, |name, word| name.replace(word, ""));
    let cpu = CPU.get_or_init(|| {
        let all = crate::host::physical_ram().map_or(String::new(), |bytes| format!("  ·  {} GB RAM", gb(bytes)));
        format!("{}{all}", processor().unwrap_or_else(|| "CPU".into()))
    });
    vec![if card.is_empty() { "GPU".into() } else { format!("{} ({} GB)", card.trim(), gb(memory)) }, cpu.clone()]
}

/// The processor's name without its maker's trimmings.
fn processor() -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (key, value) = (wide("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"), wide("ProcessorNameString"));
    let mut said = [0u16; 128];
    let mut bytes = size_of_val(&said) as u32;
    // SAFETY: two strings that end with a nought, and room of the size given.
    let failed = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), said.as_mut_ptr().cast(), &mut bytes)
    };
    if failed != 0 {
        return None;
    }
    let name = String::from_utf16_lossy(&said[..said.iter().position(|&c| c == 0).unwrap_or(said.len())]);
    Some(short_processor(&name)).filter(|n| !n.is_empty())
}

fn short_processor(name: &str) -> String {
    let name = name.replace("(R)", "").replace("(TM)", "");
    let name = name.split(" @").next().unwrap_or_default();
    let name = name.split_once("Intel Core ").map_or(name, |(_, rest)| rest);
    let words = name.split_whitespace().filter(|w| !matches!(*w, "AMD" | "Processor" | "CPU") && !w.ends_with("-Core"));
    words.collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(mode: HudMode) -> PerfSnapshot {
        PerfSnapshot {
            mode,
            fps: Some(41.0),
            frame_ms: Some(24.4),
            low_1pct_ms: Some(31.0),
            low_01pct_ms: Some(44.0),
            longest_ms: Some(52.0),
            frame_times_ms: (0..240).map(|i| 24.0 + (i as f32 * 0.7).sin() * 4.0).collect(),
            output_size: Some((1920, 1080)),
            render_size: Some((960, 540)),
            upscaler: Some("DLSS performance".into()),
            gpu_busy_pct: Some(97.0),
            gpu_temp_c: Some(71),
            cpu_pc_pct: Some(48.0),
            ram_used_gb: Some(17.5),
            ram_free_gb: Some(6.3),
            pipelines_total: 1234,
            ..PerfSnapshot::default()
        }
    }

    /// F9's two sizes and the loading card are painted; into the folder `POTATO_SHOTS` too, if it is set.
    #[test]
    fn the_panels_are_painted() {
        let (mini, whole) = (snapshot(HudMode::Mini), snapshot(HudMode::Full));
        let small = panels_paint::small(&small(&mini), 1080);
        let full = panels_paint::full(&full(&whole, super::small(&whole)), 1080);
        assert!(small.1 < full.1 && small.0 > small.1);
        for (name, (w, h, px)) in [("f9-small", small), ("f9-full", full), ("loading", panels_paint::loading(300, 1200, false, 1080))] {
            assert_eq!(px.len(), (w * h) as usize, "{name}");
            assert!(px.iter().any(|p| p[3] > 200), "{name}");
            let Some(dir) = std::env::var_os("POTATO_SHOTS") else { continue };
            let mut out = format!("P6 {w} {h} 255\n").into_bytes();
            out.extend(px.iter().flat_map(|&[r, g, b, a]| [(r, 92u32), (g, 110), (b, 126)].map(|(c, under)| ((u32::from(c) * u32::from(a) + under * (255 - u32::from(a))) / 255) as u8)));
            std::fs::write(std::path::Path::new(&dir).join(format!("{name}.ppm")), out).unwrap();
        }
    }

    #[test]
    fn a_processor_has_its_short_name() {
        assert_eq!(short_processor("11th Gen Intel(R) Core(TM) i5-11400H @ 2.70GHz"), "i5-11400H");
        assert_eq!(short_processor("AMD Ryzen 7 7800X3D 8-Core Processor"), "Ryzen 7 7800X3D");
    }

    #[test]
    fn the_middle_is_where_the_picture_is_laid() {
        let (w, h) = output();
        assert_eq!(in_middle((0.5, 0.5), (w as f32 / 2.0, h as f32 / 2.0)), Some((w as f32 / 4.0, h as f32 / 4.0)));
        assert_eq!(in_middle((0.0, 0.5), (w as f32 / 2.0, h as f32 / 2.0)), None);
    }
}
