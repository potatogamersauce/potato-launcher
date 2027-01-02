// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato, 2026-12-24 (part of a modified version of AMER, see NOTICE).
//! How Potato's small and full performance panels and its loading card look. Measures are of a
//! picture 1080 high, scaled to the output's.

use super::pen::{self, Canvas, Face, Fill, Rgb, ink};
use super::panels::{self, Part};
use super::sensors::Reading;

/// What the small panel shows.
#[derive(Clone, Default)]
pub(super) struct Small {
    /// The title's frame rate, its frame time and the 1 % low's rate (none yet: too few frames).
    pub(super) fps: f64,
    pub(super) frame_ms: f64,
    pub(super) low: Option<f64>,
    /// Frame generation: its name and the frames shown for each of the title's (0 or 1: off).
    pub(super) made_by: &'static str,
    pub(super) each: u32,
    /// The frames a second the screen shows, generated ones included.
    pub(super) screen_fps: f64,
}

/// What the full panel shows.
#[derive(Clone, Default)]
pub(super) struct Full {
    pub(super) small: Small,
    /// The last frames' times, oldest first, in milliseconds.
    pub(super) times: Vec<f32>,
    /// Of the last minute: the slowest hundredth, the slowest thousandth and the longest frame.
    pub(super) lows: Option<[f32; 3]>,
    pub(super) busy: Option<f32>,
    pub(super) memory: u64,
    /// The card's memory: used, the budget Windows gives; and what holds it, largest first.
    pub(super) card: Option<(u64, u64)>,
    pub(super) held: Vec<(String, u64, Rgb)>,
    pub(super) shaders: u64,
    pub(super) shaders_left: u64,
    pub(super) machine: Vec<String>,
    /// The generator and frames shown that the settings ask for and only the next run has.
    pub(super) later: Option<(&'static str, u32)>,
    /// Who upscales (none: nobody but the title), from which size to which.
    pub(super) sizes: Option<(Option<&'static str>, (u32, u32), (u32, u32))>,
    pub(super) sensors: Reading,
}

/// A row's label and value, and whether the value is a warning.
type Row = (String, String, bool);

/// The upscaler with its sizes, or the size alone.
fn picture_row(s: &Full) -> Option<Row> {
    let (by, from, to) = s.sizes?;
    let size = |(w, h): (u32, u32)| format!("{w}×{h}");
    Some(match by {
        Some(by) => (format!("{} {by}", t("perf.upscaler")), format!("{}  →  {}", size(from), size(to)), false),
        None => (t("perf.resolution").to_owned(), size(to), false),
    })
}

/// How busy the card is, how hot and how fast; what it does not tell has no row.
fn card_rows(s: &Full) -> Vec<Row> {
    let r = s.sensors;
    let mut rows = vec![(t("perf.card_work").to_owned(), s.busy.map_or_else(|| "–".to_owned(), |b| format!("{b:.0} %")), false)];
    if let Some(heat) = r.heat {
        let value = if r.hot { format!("{heat} °C  ·  {}", t("perf.card_hot")) } else { format!("{heat} °C") };
        rows.push((t("perf.card_heat").to_owned(), value, r.hot));
    }
    let speed: Vec<String> =
        [r.clock.map(|v| format!("{v} MHz")), r.watts.map(|v| format!("{v:.0} W"))].into_iter().flatten().collect();
    if !speed.is_empty() {
        rows.push((t("perf.card_speed").to_owned(), speed.join("  ·  "), false));
    }
    rows
}

/// The processor's work, the PC's memory and the game's part of it.
fn pc_rows(s: &Full) -> Vec<Row> {
    let r = s.sensors;
    let mut rows: Vec<Row> = Vec::new();
    if let Some(cpu) = r.cpu {
        rows.push((t("perf.processor").to_owned(), format!("{cpu:.0} %"), false));
    }
    if let Some((used, all)) = r.ram {
        rows.push((t("perf.pc_memory").to_owned(), format!("{} / {}", gb(used), gb(all)), used as f64 > 0.95 * all as f64));
    }
    rows.push((t("perf.pc_memory_game").to_owned(), gb(s.memory), false));
    rows
}

type Picture = (u32, u32, Vec<[u8; 4]>);

/// The panels' scale on an output `height` high.
fn scale(height: u32) -> f32 {
    (height as f32 / 1080.0).max(0.6) * panels::scale()
}

/// The panel's ground: the colour chosen in the menu, as see-through as it says.
fn ground(c: &mut Canvas, area: pen::Area, r: f32, k: f32) {
    let colour = panels::background().map(|c| c.map(|v| v as u8));
    let solid = panels::opacity();
    c.halo = solid < 0.45;
    c.block(area, r, Fill::Down(pen::between(colour[0], colour[1], 0.6), colour[2]), solid);
    c.frame(area, r, (1.2 * k).max(1.0), pen::between(colour[1], ink::ACCENT, 0.18), 0.55 * solid);
}

fn number(v: f64) -> String {
    if v > 0.0 { format!("{v:.0}") } else { "–".to_owned() }
}

pub(super) fn small(s: &Small, height: u32) -> Picture {
    let k = scale(height);
    let h = 50.0;
    let mut c = Canvas::new((620.0 * k).ceil() as u32, (h * k).ceil() as u32);
    // The ground is as wide as what is on it, so that is measured first.
    let made = s.each > 1;
    let detail = panels::shows(Part::SmallDetail);
    let mut cells: Vec<(String, &str)> = Vec::new();
    if made {
        cells.push((format!("{}x", s.each), s.made_by));
        cells.push((number(s.fps), "GAME"));
    }
    if detail {
        cells.push((s.low.map_or_else(|| "–".to_owned(), number), "1% LOW"));
        cells.push((if s.frame_ms > 0.0 { format!("{:.0}", s.frame_ms) } else { "–".to_owned() }, "MS"));
    }
    cells.push((crate::host::build_name().to_owned(), "POTATO"));
    cells.push((crate::host::engine_name().to_owned(), "ENGINE"));
    let big = number(if made { s.screen_fps } else { s.fps });
    // (Widths by a "0" for each figure: the panel does not shake as they change.)
    let still = |text: &str, size: f32, face| pen::width(size, face, &text.replace(|c: char| c.is_ascii_digit(), "0"));
    let big_w = still(&big, 34.0 * k, Face::Head).max(pen::width(34.0 * k, Face::Head, "00")) / k;
    let widths: Vec<f32> = cells
        .iter()
        .map(|(v, label)| still(v, 20.0 * k, Face::Head).max(pen::width(10.5 * k, Face::Strong, label)) / k)
        .collect();
    let w = 14.0 + 30.0 + 10.0 + big_w + 6.0 + 24.0 + widths.iter().map(|w| w + 26.0).sum::<f32>() + 14.0;
    ground(&mut c, (0.0, 0.0, w * k, h * k), 14.0 * k, k);
    let mid = h / 2.0;
    c.logo(12.0 * k, (mid - 16.0) * k, 32.0 * k);
    let mut x = 54.0;
    let colour = rate_colour(s.fps);
    c.text(x * k, mid * k, 34.0 * k, Face::Head, colour, 1.0, &big);
    x += big_w + 6.0;
    c.text(x * k, (mid + 6.5) * k, 13.0 * k, Face::Strong, ink::SOFT, 1.0, "FPS");
    x += 24.0;
    for ((value, label), wide) in cells.iter().zip(widths) {
        x += 13.0;
        c.block((x * k, 12.0 * k, x * k + (1.2 * k).max(1.0), (h - 12.0) * k), 0.0, Fill::Flat(ink::SOFT), 0.28);
        x += 13.0;
        c.text(x * k, (mid - 7.0) * k, 20.0 * k, Face::Head, ink::TEXT, 1.0, value);
        c.text(x * k, (mid + 11.5) * k, 10.5 * k, Face::Strong, ink::SOFT, 1.0, label);
        x += wide;
    }
    c.cut((w * k).ceil() as u32, u32::MAX).done()
}

/// The rate's colour: gold as it should be, red when it is too low to play well.
fn rate_colour(fps: f64) -> Rgb {
    if fps > 0.0 && fps < 15.0 { ink::BAD } else { ink::ACCENT }
}

fn gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / f64::from(1 << 30))
}

fn t(key: &str) -> &str {
    larp_core::i18n::text(key)
}

/// From one row of the full panel to the next.
const ROW: f32 = 24.0;
/// What the name of a section takes.
const HEAD: f32 = 32.0;

pub(super) fn full(s: &Full, height: u32) -> Picture {
    let k = scale(height);
    let w = 348.0;
    let (left, right) = (20.0, w - 20.0);
    let held: Vec<_> = s.held.iter().collect();
    let (mut picture, card_rows, pc_rows) = (Vec::from_iter(picture_row(s)), card_rows(s), pc_rows(s));
    if let Some((by, each)) = s.later {
        picture.push((t("perf.after_restart").to_owned(), format!("{by} {each}x"), true));
    }
    let named = |i: usize, other: &str| s.machine.get(i).cloned().unwrap_or_else(|| t(other).to_owned());
    let h = 20.0
        + 34.0
        + 58.0
        + 74.0
        + 62.0
        + ROW * picture.len() as f32
        + HEAD * 2.0
        + ROW * (card_rows.len() + pc_rows.len()) as f32
        + if s.card.is_some() { 38.0 + 20.0 * held.len() as f32 } else { 0.0 }
        + ROW
        + 8.0;
    let mut c = Canvas::new((w * k).ceil() as u32, (h * k).ceil() as u32);
    ground(&mut c, (0.0, 0.0, w * k, h * k), 18.0 * k, k);
    let made = s.small.each > 1;

    // Who it is, and what makes the frames between.
    let mut y = 34.0;
    c.logo(left * k, (y - 15.0) * k, 30.0 * k);
    c.text((left + 38.0) * k, y * k, 21.0 * k, Face::Head, ink::TEXT, 1.0, "POTATO");
    let version_at = left + 38.0 + pen::width(21.0 * k, Face::Head, "POTATO") / k + 6.0;
    c.text(version_at * k, (y + 2.0) * k, 11.5 * k, Face::Body, ink::SOFT, 1.0, &format!("{}  {}", crate::host::build_name(), crate::host::engine_name()));
    let chip = if made { format!("{} {}x", s.small.made_by, s.small.each) } else { t("perf.no_generation").to_owned() };
    let chip_w = pen::width(12.5 * k, Face::Strong, &chip) / k + 20.0;
    c.block(((right - chip_w) * k, (y - 11.0) * k, right * k, (y + 11.0) * k), 11.0 * k, Fill::Flat(if made { ink::ACCENT } else { ink::CARD_HI }), 1.0);
    let halo = std::mem::replace(&mut c.halo, false);
    c.text((right - chip_w + 10.0) * k, y * k, 12.5 * k, Face::Strong, if made { ink::DARK } else { ink::SOFT }, 1.0, &chip);
    c.halo = halo;

    // The rate.
    y += 48.0;
    let big = number(if made { s.small.screen_fps } else { s.small.fps });
    let bw = c.text(left * k, y * k, 54.0 * k, Face::Head, rate_colour(s.small.fps), 1.0, &big) / k;
    c.text((left + bw + 8.0) * k, (y + 11.0) * k, 17.0 * k, Face::Strong, ink::SOFT, 1.0, "FPS");
    let ms = if s.small.frame_ms > 0.0 { format!("{:.1} ms", s.small.frame_ms) } else { "–".to_owned() };
    if made {
        c.text_right(right * k, (y - 9.0) * k, 21.0 * k, Face::Head, ink::TEXT, 1.0, &format!("{} FPS", number(s.small.fps)));
        c.text_right(right * k, (y + 13.0) * k, 13.0 * k, Face::Body, ink::SOFT, 1.0, &format!("{}  ·  {ms}", t("perf.game")));
    } else {
        c.text_right(right * k, (y + 9.0) * k, 21.0 * k, Face::Head, ink::TEXT, 1.0, &ms);
    }

    // The last frames' times; one much longer than the others stands out.
    y += 38.0;
    let (gy0, gy1) = (y, y + 56.0);
    c.block((left * k, gy0 * k, right * k, gy1 * k), 8.0 * k, Fill::Flat([0, 0, 0]), 0.24);
    let mut sorted = s.times.clone();
    sorted.sort_by(f32::total_cmp);
    let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
    let top = sorted.last().copied().unwrap_or(0.0).max(1000.0 / 30.0).max(median * 1.6);
    let room = ((right - left - 12.0) / 3.0) as usize;
    let shown = &s.times[s.times.len().saturating_sub(room)..];
    let mut x = right - 6.0 - shown.len() as f32 * 3.0;
    for &ms in shown {
        let tall = (ms / top).clamp(0.02, 1.0) * (gy1 - gy0 - 10.0);
        let bad = ms > 1.5 * median;
        let fill = if bad { Fill::Flat(ink::BAD) } else { Fill::Down(ink::ACCENT, ink::ACCENT_DEEP) };
        c.block((x * k, (gy1 - 5.0 - tall) * k, (x + 2.0) * k, (gy1 - 5.0) * k), 0.8 * k, fill, if bad { 1.0 } else { 0.85 });
        x += 3.0;
    }
    y = gy1 + 18.0;

    // The slow frames of the last minute.
    let third = (right - left) / 3.0;
    let rate = |ms: Option<f32>| ms.map_or_else(|| "–".to_owned(), |ms| number(1000.0 / f64::from(ms.max(0.1))));
    let longest = s.lows.map_or_else(|| "–".to_owned(), |l| format!("{:.0} ms", l[2]));
    for (i, (value, label)) in [
        (rate(s.lows.map(|l| l[0])), t("perf.1pct_low")),
        (rate(s.lows.map(|l| l[1])), t("perf.01pct_low")),
        (longest, t("perf.longest")),
    ]
    .into_iter()
    .enumerate()
    {
        let x = left + third * i as f32;
        c.text(x * k, (y + 4.0) * k, 24.0 * k, Face::Head, ink::TEXT, 1.0, &value);
        let label = pen::fitted(12.5 * k, Face::Body, label, (third - 6.0) * k);
        c.text(x * k, (y + 25.0) * k, 12.5 * k, Face::Body, ink::SOFT, 1.0, &label);
    }
    y += 52.0;

    // The card's work, the PC's memory, the card's memory and what holds it.
    let bar = |c: &mut Canvas, y: f32, parts: &[(f32, Rgb)]| {
        c.block((left * k, y * k, right * k, (y + 5.0) * k), 2.5 * k, Fill::Flat([0, 0, 0]), 0.35);
        let mut at = left;
        for &(share, colour) in parts {
            let to = (at + share.clamp(0.0, 1.0) * (right - left)).min(right);
            if to > at {
                c.block((at * k, y * k, to * k, (y + 5.0) * k), 2.5 * k, Fill::Flat(colour), 1.0);
            }
            at = to;
        }
    };
    let row = |c: &mut Canvas, y: f32, label: &str, value: &str, colour: Rgb| {
        let vw = c.text_right(right * k, y * k, 15.0 * k, Face::Strong, colour, 1.0, value) / k;
        let label = pen::fitted(14.0 * k, Face::Body, label, (right - left - vw - 10.0) * k);
        c.text(left * k, y * k, 14.0 * k, Face::Body, ink::SOFT, 1.0, &label);
    };
    let list = |c: &mut Canvas, y: &mut f32, rows: &[Row]| {
        for (label, value, warns) in rows {
            row(c, *y, label, value, if *warns { ink::WARN } else { ink::TEXT });
            *y += ROW;
        }
    };
    // A section's name, a line above it.
    let head = |c: &mut Canvas, y: &mut f32, name: &str| {
        let line = (*y - 5.0) * k;
        c.block((left * k, line, right * k, line + k.max(1.0)), 0.0, Fill::Flat(ink::SOFT), 0.2);
        let name = pen::fitted(13.0 * k, Face::Strong, name, (right - left) * k);
        c.text(left * k, (*y + 11.0) * k, 13.0 * k, Face::Strong, ink::ACCENT, 1.0, &name);
        *y += HEAD;
    };
    list(&mut c, &mut y, &picture);
    head(&mut c, &mut y, &named(0, "perf.card_head"));
    list(&mut c, &mut y, &card_rows);
    if let Some((used, budget)) = s.card {
        let over = used > budget;
        row(&mut c, y, t("perf.card_memory"), &format!("{} / {}", gb(used), gb(budget)), if over { ink::WARN } else { ink::TEXT });
        let whole = budget.max(used).max(1) as f32;
        let parts: Vec<(f32, Rgb)> = s.held.iter().map(|(_, bytes, c)| (*bytes as f32 / whole, *c)).collect();
        bar(&mut c, y + 13.0, &parts);
        y += 32.0;
        for (name, bytes, colour) in held {
            c.disc((left + 15.0) * k, y * k, 3.6 * k, *colour, 1.0);
            let size = if *bytes >= 1 << 30 { gb(*bytes) } else { format!("{} MB", bytes >> 20) };
            let vw = c.text_right(right * k, y * k, 13.0 * k, Face::Body, ink::TEXT, 1.0, &size) / k;
            let name = pen::fitted(13.0 * k, Face::Body, name, (right - left - vw - 38.0) * k);
            c.text((left + 27.0) * k, y * k, 13.0 * k, Face::Body, ink::SOFT, 1.0, &name);
            y += 20.0;
        }
        y += 6.0;
    }
    head(&mut c, &mut y, &named(1, "perf.pc_head"));
    list(&mut c, &mut y, &pc_rows);
    if s.shaders_left > 0 {
        row(&mut c, y, t("perf.shaders_waiting"), &group(s.shaders_left), ink::WARN);
    } else {
        row(&mut c, y, t("perf.shaders"), &group(s.shaders), ink::TEXT);
    }
    c.done()
}

/// A count with its thousands apart: 10 220.
fn group(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// The loading card: `made` of `of` shaders are ready, taken from the saved ones (`saved`) or
/// made for the first time.
pub(super) fn loading(made: u64, of: u64, saved: bool, height: u32) -> Picture {
    let k = (height as f32 / 1080.0).max(0.6);
    let (w, h) = (560.0, 104.0);
    let margin = 16.0;
    let mut c = Canvas::new(((w + 2.0 * margin) * k).ceil() as u32, ((h + 2.0 * margin) * k).ceil() as u32);
    let area = (margin * k, margin * k, (margin + w) * k, (margin + h) * k);
    c.shadow(area, 20.0 * k, margin * k, 0.5);
    c.block(area, 20.0 * k, Fill::Down(ink::RAIL, ink::GROUND), 0.96);
    c.frame(area, 20.0 * k, (1.3 * k).max(1.0), ink::EDGE, 0.9);
    let at = |x: f32| (margin + x) * k;
    c.logo(at(20.0), at(18.0), 68.0 * k);
    let done = if of == 0 { 1.0 } else { (made as f32 / of as f32).clamp(0.0, 1.0) };
    let (left, right) = (106.0, w - 26.0);
    let percent = format!("{:.0}%", (done * 100.0).floor());
    let pw = c.text_right(at(right), at(33.0), 27.0 * k, Face::Head, ink::ACCENT, 1.0, &percent) / k;
    let title = pen::fitted(23.0 * k, Face::Head, t(if saved { "overlay.loading_pipelines" } else { "overlay.compiling_pipelines" }), (right - left - pw - 14.0) * k);
    c.text(at(left), at(33.0), 23.0 * k, Face::Head, ink::TEXT, 1.0, &title);
    let (y0, y1) = (52.0, 62.0);
    c.block((at(left), at(y0), at(right), at(y1)), 5.0 * k, Fill::Flat([0, 0, 0]), 0.45);
    let to = left + ((right - left) * done).max(10.0);
    c.block((at(left), at(y0), at(to), at(y1)), 5.0 * k, Fill::Across(ink::ACCENT_DEEP, ink::ACCENT), 1.0);
    let count = format!("{} / {}", group(made), group(of));
    let cw = c.text_right(at(right), at(81.0), 14.0 * k, Face::Strong, ink::SOFT, 1.0, &count) / k;
    let hint = t(if saved { "overlay.loading_pipelines.about" } else { "overlay.compiling_pipelines.about" });
    let hint = pen::fitted(14.0 * k, Face::Body, hint, (right - left - cw - 14.0) * k);
    c.text(at(left), at(81.0), 14.0 * k, Face::Body, ink::FAINT, 1.0, &hint);
    c.done()
}

/// The start screen while the game waits for its shaders: Potato's picture, how far it is and,
/// under it, one of the things good to know (`tip` counts up).
pub(super) fn welcome(made: u64, of: u64, saved: bool, tip: usize, height: u32) -> Picture {
    let k = (height as f32 / 1080.0).max(0.6);
    let (w, art, h) = (1040.0_f32, 448.0_f32, 640.0_f32);
    let margin = 28.0_f32;
    // Shown at the top (`Place::Top`): empty rows above put the card in the middle of the screen.
    let above = ((1080.0 - h) / 2.0 - 14.0 * 1080.0 / 941.0).max(margin);
    let at = |x: f32| (margin + x) * k;
    let down = |y: f32| (above + y) * k;
    // What stays the same is painted once for each size of screen.
    static STILL: std::sync::Mutex<Option<(u32, Canvas)>> = std::sync::Mutex::new(None);
    let mut c = {
        let mut still = STILL.lock().unwrap_or_else(|e| e.into_inner());
        if still.as_ref().is_none_or(|s| s.0 != height) {
            let mut c = Canvas::new(((w + 2.0 * margin) * k).ceil() as u32, ((above + h + margin) * k).ceil() as u32);
            let area = (at(0.0), down(0.0), at(w), down(h));
            c.shadow(area, 26.0 * k, margin * k, 0.6);
            c.block(area, 26.0 * k, Fill::Flat(ink::GROUND), 1.0);
            c.dusk((at(0.0), down(0.0), at(w), down(art)), 26.0 * k, ink::GROUND);
            c.frame(area, 26.0 * k, (1.5 * k).max(1.0), ink::EDGE, 0.9);
            c.logo(at(44.0), down(36.0), 92.0 * k);
            c.text(at(152.0), down(72.0), 52.0 * k, Face::Head, ink::TEXT, 1.0, "POTATO");
            c.text(at(154.0), down(110.0), 19.0 * k, Face::Body, ink::TEXT, 0.85, &format!("Version {}", crate::host::build_name()));
            c.text_right(at(w - 48.0), down(72.0), 19.0 * k, Face::Body, ink::TEXT, 0.85, "Made by Alyong");
            *still = Some((height, c));
        }
        still.as_ref().map(|s| s.1.clone()).unwrap_or_else(|| Canvas::new(1, 1))
    };
    let done = if of == 0 { 0.0 } else { (made as f32 / of as f32).clamp(0.0, 1.0) };
    let (left, right) = (48.0, w - 48.0);
    let percent = format!("{:.0}%", (done * 100.0).floor());
    let pw = c.text_right(at(right), down(486.0), 46.0 * k, Face::Head, ink::ACCENT, 1.0, &percent) / k;
    let title = pen::fitted(34.0 * k, Face::Head, t(if saved { "overlay.loading_pipelines" } else { "overlay.compiling_pipelines" }), (right - left - pw - 20.0) * k);
    c.text(at(left), down(486.0), 34.0 * k, Face::Head, ink::TEXT, 1.0, &title);
    let (y0, y1) = (522.0, 534.0);
    c.block((at(left), down(y0), at(right), down(y1)), 6.0 * k, Fill::Flat(ink::CARD_HI), 1.0);
    let to = left + ((right - left) * done).max(12.0);
    c.block((at(left), down(y0), at(to), down(y1)), 6.0 * k, Fill::Across(ink::ACCENT_DEEP, ink::ACCENT), 1.0);
    let count = if of == 0 { String::new() } else { format!("{} / {}", group(made), group(of)) };
    c.text_right(at(right), down(562.0), 17.0 * k, Face::Strong, ink::SOFT, 1.0, &count);
    c.text(at(left), down(562.0), 17.0 * k, Face::Body, ink::SOFT, 1.0, t(if saved { "overlay.loading_pipelines.about" } else { "overlay.compiling_pipelines.about" }));
    let tips = ["overlay.tip.menu", "overlay.tip.rate", "overlay.tip.saves", "overlay.tip.pad"];
    let tip = pen::fitted(17.0 * k, Face::Body, t(tips[tip % tips.len()]), (right - left) * k);
    c.text(at(left), down(606.0), 17.0 * k, Face::Body, ink::ACCENT, 0.95, &tip);
    c.done()
}

/// A card with a line and a word about it.
pub(super) fn note(title: &str, hint: &str, height: u32) -> Picture {
    let k = (height as f32 / 1080.0).max(0.6);
    let margin = 16.0;
    let wide = pen::width(23.0 * k, Face::Head, title).max(pen::width(15.0 * k, Face::Body, hint)) / k;
    let (w, h) = (wide.min(900.0) + 136.0, 92.0);
    let mut c = Canvas::new(((w + 2.0 * margin) * k).ceil() as u32, ((h + 2.0 * margin) * k).ceil() as u32);
    let area = (margin * k, margin * k, (margin + w) * k, (margin + h) * k);
    c.shadow(area, 20.0 * k, margin * k, 0.5);
    c.block(area, 20.0 * k, Fill::Down(ink::RAIL, ink::GROUND), 0.96);
    c.frame(area, 20.0 * k, (1.3 * k).max(1.0), ink::EDGE, 0.9);
    let at = |x: f32| (margin + x) * k;
    c.logo(at(20.0), at(15.0), 62.0 * k);
    c.text(at(102.0), at(35.0), 23.0 * k, Face::Head, ink::TEXT, 1.0, title);
    c.text(at(102.0), at(61.0), 15.0 * k, Face::Body, ink::SOFT, 1.0, hint);
    c.done()
}

/// An unlocked trophy popup card with the embedded 3D cup icon (standard or gold) and points pill.
#[allow(clippy::too_many_arguments)]
pub(super) fn trophy(heading: &str, name: &str, about: &str, worth: &str, unit: &str, rich: bool, icon: Option<&super::png::Square>, height: u32) -> Picture {
    let k = (height as f32 / 1080.0).max(0.6);
    let margin = 16.0;
    let badge = if unit.is_empty() { worth.to_owned() } else { format!("{worth}{unit}") };
    let chip_w = pen::width(13.5 * k, Face::Strong, &badge) / k + 22.0;
    let text_w = pen::width(12.0 * k, Face::Strong, heading)
        .max(pen::width(22.0 * k, Face::Head, name))
        .max(pen::width(13.5 * k, Face::Body, about)) / k;
    let (w, h) = ((text_w.clamp(220.0, 520.0) + 126.0 + chip_w + 18.0).min(780.0), 98.0);
    let mut c = Canvas::new(((w + 2.0 * margin) * k).ceil() as u32, ((h + 2.0 * margin) * k).ceil() as u32);
    let area = (margin * k, margin * k, (margin + w) * k, (margin + h) * k);
    let rim = if rich { ink::ACCENT } else { pen::between(ink::EDGE, ink::ACCENT, 0.45) };
    c.shadow(area, 20.0 * k, margin * k, 0.55);
    c.block(area, 20.0 * k, Fill::Down(ink::CARD, ink::GROUND), 0.96);
    c.frame(area, 20.0 * k, (1.5 * k).max(1.0), rim, 0.95);
    let at = |x: f32| (margin + x) * k;
    let cup_sz = if rich { 74.0 } else { 66.0 };
    let (cup_x, cup_y) = (at(16.0 + (74.0 - cup_sz) * 0.5), at((h - cup_sz) * 0.5));
    match icon {
        Some(icon) => c.square(cup_x, cup_y, cup_sz * k, icon.side, &icon.pixels),
        None => c.trophy_cup(cup_x, cup_y, cup_sz * k, rich),
    }
    let room = (w - 118.0 - chip_w - 16.0) * k;
    let head = pen::fitted(12.0 * k, Face::Strong, &heading.to_uppercase(), room);
    let title = pen::fitted(22.0 * k, Face::Head, name, room);
    let sub = pen::fitted(13.5 * k, Face::Body, about, room);
    c.text(at(104.0), at(25.0), 12.0 * k, Face::Strong, ink::ACCENT, 1.0, &head);
    c.text(at(104.0), at(50.0), 22.0 * k, Face::Head, ink::TEXT, 1.0, &title);
    if !about.is_empty() {
        c.text(at(104.0), at(74.0), 13.5 * k, Face::Body, ink::SOFT, 1.0, &sub);
    }
    let cx1 = w - 18.0;
    let cx0 = cx1 - chip_w;
    c.block((at(cx0), at(h * 0.5 - 15.0), at(cx1), at(h * 0.5 + 15.0)), 15.0 * k, Fill::Flat(if rich { ink::ACCENT } else { ink::CARD_HI }), 1.0);
    c.frame((at(cx0), at(h * 0.5 - 15.0), at(cx1), at(h * 0.5 + 15.0)), 15.0 * k, (1.0 * k).max(1.0), rim, 0.85);
    c.text_center(at((cx0 + cx1) * 0.5), at(h * 0.5), 13.5 * k, Face::Strong, if rich { ink::DARK } else { ink::ACCENT }, 1.0, &badge);
    c.done()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn sample() -> Full {
        let mut times: Vec<f32> = (0..110).map(|i| 50.0 + (i % 7) as f32).collect();
        times[80] = 128.0;
        Full {
            small: Small { fps: 19.0, frame_ms: 52.4, low: Some(16.0), made_by: "XeSS", each: 2, screen_fps: 38.0 },
            times,
            lows: Some([61.0, 88.0, 128.0]),
            busy: Some(97.0),
            memory: 13 << 30,
            card: Some((3_340 << 20, 3_367 << 20)),
            held: vec![
                ("Geometry".into(), 908 << 20, [184, 124, 255]),
                ("Streamed textures".into(), 852 << 20, [86, 156, 255]),
                ("Textures and render targets".into(), 643 << 20, [255, 146, 72]),
                ("Driver, shaders and upscaler".into(), 489 << 20, [84, 92, 110]),
                ("Shared by passes".into(), 368 << 20, [226, 232, 120]),
                ("Buffers".into(), 293 << 20, [96, 206, 124]),
                ("Graphics heap".into(), 174 << 20, [236, 206, 76]),
                ("Ray tracing".into(), 107 << 20, [255, 98, 124]),
                ("Reserved, free".into(), 79 << 20, [112, 132, 162]),
                ("Frame generation".into(), 41 << 20, [244, 124, 206]),
                ("Other".into(), 60 << 20, [136, 140, 150]),
            ],
            shaders: 10_220,
            shaders_left: 0,
            sizes: Some((Some("XeSS"), (1114, 627), (1920, 1080))),
            sensors: Reading { cpu: Some(43.0), ram: Some((17 << 30, 24 << 30)), heat: Some(71), watts: Some(41.0), clock: Some(1495), hot: true },
            later: Some(("FSR", 2)),
            machine: vec!["RTX 3050 (4 GB)".into(), "i5-11400H  ·  24 GB RAM".into()],
        }
    }

    #[test]
    fn thousands_stand_apart() {
        assert_eq!([group(7), group(999), group(10_220), group(1_234_567)], ["7", "999", "10,220", "1,234,567"].map(String::from));
    }

    #[test]
    fn panels_fit_every_screen() {
        for h in [720, 1080, 1440, 2160] {
            let (w, th, px) = full(&sample(), h);
            assert_eq!(px.len(), (w * th) as usize);
            assert!(th < h, "{th} on {h}");
            let (w, th, px) = small(&sample().small, h);
            assert_eq!(px.len(), (w * th) as usize);
            assert!(w < h, "{w} on {h}");
            for made in [0, 5_000, 10_220] {
                let (w, th, px) = loading(made, 10_220, true, h);
                assert_eq!(px.len(), (w * th) as usize);
                let (w, th, px) = welcome(made, 10_220, true, 3, h);
                assert_eq!(px.len(), (w * th) as usize);
                assert!(th <= h && w <= h * 4 / 3, "{w} x {th} on {h}");
            }
        }
        // Nothing known yet: dashes, no crash.
        full(&Full::default(), 1080);
        small(&Small::default(), 1080);
        loading(0, 0, false, 1080);
        welcome(0, 0, false, 0, 1080);
    }

    /// Pictures of all three over a grey ground, in the folder `POTATO_SHOTS` (none without it).
    #[test]
    fn shots() {
        let Some(dir) = std::env::var_os("POTATO_SHOTS") else { return };
        for (name, (w, h, px)) in [
            ("small", small(&sample().small, 1080)),
            ("full", full(&sample(), 1080)),
            ("loading", loading(3_412, 10_220, true, 1080)),
            ("compiling", loading(412, 10_220, false, 1080)),
            ("welcome", welcome(66_302, 89_941, true, 0, 1080)),
            ("note", note("Closing the game", "Finishing the last save first", 1080)),
        ] {
            let mut out = format!("P6 {w} {h} 255\n").into_bytes();
            for [r, g, b, a] in px {
                for (c, under) in [(r, 92u32), (g, 110), (b, 126)] {
                    out.push(((u32::from(c) * u32::from(a) + under * (255 - u32::from(a))) / 255) as u8);
                }
            }
            std::fs::write(std::path::Path::new(&dir).join(format!("{name}.ppm")), out).expect("written");
        }
    }
}
