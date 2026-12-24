// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 the Potato build's author. Added 2026-12-24 to a modified version of AMER v6.0.3
// (https://github.com/MorizBrasco/amer); see NOTICE and POTATO-CHANGES.md.
//! How evenly the pictures of the layer's own frame generation reach the
//! screen (with `LARP_CARD_TIMES`): the times between the moments the card
//! has put them into the swap chain's buffer, generated pictures and the
//! title's own alike. Not the times of the `Present` calls: a frame's first
//! picture is presented before the card has made it, and waits there. The
//! frame line's "times between presents" are the title's calls.
//!
//! A thread of this module's waits for each picture's fence value. One line
//! every [`EVERY`]; nothing with frame generation off, nor with Streamline's,
//! whose pictures its own swap chain shows. Intel's are timed by
//! `crate::xefgshown`.
//!
//! With or without the line it gives the pacer (`crate::dlssfg`) the [`lag`]:
//! how long a picture sent at its time still needs until the card has it in
//! the buffer. A card that is always busy gets to the present queue's copy
//! only after a while (4 ms on an RTX 3050 laptop, 2026-12-24), while a
//! frame's first picture is sent ahead and has no such delay: without the lag
//! taken off, the title's own pictures come late every time, and the steps
//! alternate (18 ms, 26 ms). `LARP_FG_EVEN=0` leaves it on.

use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::ID3D12Fence;

const EVERY: Duration = Duration::from_secs(5);
/// A longer time between two pictures is a pause (a load, frame generation
/// off), not a step.
const PAUSE: Duration = Duration::from_millis(500);

/// [`lag`] in microseconds, a running average over some eight pictures.
static LAG_US: AtomicU32 = AtomicU32::new(0);
/// A longer lag is a stall, not what the next picture will need.
const LAG_MOST: Duration = Duration::from_millis(12);

fn averaged(lag_us: u32, last: Duration) -> u32 {
    let last = last.min(LAG_MOST).as_micros() as u32;
    if lag_us == 0 { last } else { (lag_us * 7 + last) / 8 }
}

fn even() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_FG_EVEN").is_ok_and(|v| matches!(v.trim(), "0" | "off")))
}

/// How much earlier than its time a picture is to be sent, at most a third
/// of the `step` between two pictures.
pub(crate) fn lag(step: Duration) -> Duration {
    if even() { Duration::from_micros(u64::from(LAG_US.load(Relaxed))).min(step / 3) } else { Duration::ZERO }
}

/// A picture sent to the card.
struct Picture {
    fence: ID3D12Fence,
    value: u64,
    generated: bool,
    /// When it was sent, if what it is copied from was made by then.
    ready_since: Option<Instant>,
}

#[derive(Default)]
struct Meter {
    since: Option<Instant>,
    last: Option<Instant>,
    /// Microseconds, and whether the picture at its end was generated.
    steps: Vec<(u32, bool)>,
}

/// The figures of a line, in milliseconds.
#[derive(Debug, PartialEq)]
struct Figures {
    median: f64,
    p95: f64,
    longest: f64,
    /// The change from one step to the next: what is seen as uneven motion.
    change_median: f64,
    change_p95: f64,
}

fn figures(steps: &[u32]) -> Option<Figures> {
    if steps.len() < 2 {
        return None;
    }
    let mut changes: Vec<u32> = steps.windows(2).map(|w| w[0].abs_diff(w[1])).collect();
    let mut steps = steps.to_vec();
    steps.sort_unstable();
    changes.sort_unstable();
    let at = |sorted: &[u32], share: f64| f64::from(sorted[((sorted.len() - 1) as f64 * share).round() as usize]) / 1e3;
    Some(Figures {
        median: at(&steps, 0.5),
        p95: at(&steps, 0.95),
        longest: at(&steps, 1.0),
        change_median: at(&changes, 0.5),
        change_p95: at(&changes, 0.95),
    })
}

/// The median in milliseconds of the steps that end at a generated picture,
/// or at the title's own.
fn median_to(steps: &[(u32, bool)], generated: bool) -> f64 {
    let mut of: Vec<u32> = steps.iter().filter(|s| s.1 == generated).map(|s| s.0).collect();
    of.sort_unstable();
    of.get(of.len() / 2).map_or(0.0, |us| f64::from(*us) / 1e3)
}

impl Meter {
    /// The card had a picture ready at `now`.
    fn picture(&mut self, generated: bool, now: Instant) {
        let since = *self.since.get_or_insert(now);
        if let Some(step) = self.last.replace(now).map(|last| now - last)
            && step < PAUSE
        {
            self.steps.push((step.as_micros() as u32, generated));
        }
        if now - since < EVERY {
            return;
        }
        self.since = Some(now);
        let steps = std::mem::take(&mut self.steps);
        let all: Vec<u32> = steps.iter().map(|s| s.0).collect();
        if let Some(f) = figures(&all) {
            tracing::info!(
                "pictures shown: {:.1} a second, {} of {} generated; times between them: median {:.1} ms ({:.1} to a \
                 generated one, {:.1} to the title's), 95th percentile {:.1}, longest {:.1}; change from one to the \
                 next: median {:.1} ms, 95th percentile {:.1}; sent {:.1} ms ahead of their time",
                steps.len() as f64 / (now - since).as_secs_f64(),
                steps.iter().filter(|s| s.1).count(),
                steps.len(),
                f.median,
                median_to(&steps, true),
                median_to(&steps, false),
                f.p95,
                f.longest,
                f.change_median,
                f.change_p95,
                if even() { f64::from(LAG_US.load(Relaxed)) / 1e3 } else { 0.0 },
            );
        }
    }
}

/// A game tick started at `now` (with `LARP_CARD_TIMES`, by `crate::ticks`):
/// how even they are, one line every [`EVERY`].
pub(crate) fn tick(now: Instant) {
    static TICKS: Mutex<(Option<Instant>, Option<Instant>, Vec<u32>)> = Mutex::new((None, None, Vec::new()));
    let mut ticks = TICKS.lock().unwrap_or_else(|e| e.into_inner());
    let since = *ticks.0.get_or_insert(now);
    if let Some(step) = ticks.1.replace(now).map(|last| now - last)
        && step < PAUSE
    {
        ticks.2.push(step.as_micros() as u32);
    }
    if now - since < EVERY {
        return;
    }
    ticks.0 = Some(now);
    let steps = std::mem::take(&mut ticks.2);
    if let Some(f) = figures(&steps) {
        tracing::info!(
            "game ticks: {} in {:.1} s; times between them: median {:.1} ms, 95th percentile {:.1}, longest {:.1}; \
             change from one to the next: median {:.1} ms, 95th percentile {:.1}",
            steps.len(),
            (now - since).as_secs_f64(),
            f.median,
            f.p95,
            f.longest,
            f.change_median,
            f.change_p95,
        );
    }
}

/// A picture was sent to the card: `fence` reaches `value` when it is in the
/// swap chain's buffer. `made`: what it is copied from was made before, so the
/// time it needs is the [`lag`].
pub(crate) fn sent(fence: &ID3D12Fence, value: u64, generated: bool, made: bool) {
    static THREAD: OnceLock<Option<Sender<Picture>>> = OnceLock::new();
    let line = crate::cardzones::times();
    if !line && !(made && even()) {
        return;
    }
    let thread = THREAD.get_or_init(|| {
        let (send, pictures) = std::sync::mpsc::channel::<Picture>();
        std::thread::Builder::new()
            .name("larp-shown".into())
            .spawn(move || {
                let mut meter = Meter::default();
                for p in pictures {
                    // SAFETY: our fence; no event: returns once it has the value.
                    if unsafe { p.fence.SetEventOnCompletion(p.value, HANDLE::default()) }.is_err() {
                        continue;
                    }
                    let now = Instant::now();
                    if let Some(since) = p.ready_since {
                        LAG_US.store(averaged(LAG_US.load(Relaxed), now - since), Relaxed);
                    }
                    if line {
                        meter.picture(p.generated, now);
                    }
                }
            })
            .ok()
            .map(|_| send)
    });
    if let Some(thread) = thread {
        let _ = thread.send(Picture { fence: fence.clone(), value, generated, ready_since: made.then(Instant::now) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_steps_have_no_change() {
        let f = figures(&[20_000; 50]).unwrap();
        assert_eq!((f.median, f.p95, f.longest, f.change_median, f.change_p95), (20.0, 20.0, 20.0, 0.0, 0.0));
    }

    #[test]
    fn the_lag_follows_slowly_and_a_stall_counts_little() {
        let mut lag = averaged(0, Duration::from_millis(4));
        assert_eq!(lag, 4_000);
        lag = averaged(lag, Duration::from_millis(400));
        assert_eq!(lag, 5_000);
        for _ in 0..40 {
            lag = averaged(lag, Duration::from_millis(3));
        }
        assert!((2_990..=3_020).contains(&lag), "{lag}");
    }

    #[test]
    fn a_pair_shown_together_is_seen_in_the_change_not_the_median() {
        // 40 ms a frame of the title, its picture 5 ms behind the generated one.
        let steps: Vec<u32> = (0..50).map(|i| if i % 2 == 0 { 35_000 } else { 5_000 }).collect();
        let f = figures(&steps).unwrap();
        assert_eq!((f.change_median, f.change_p95, f.longest), (30.0, 30.0, 35.0));
        assert_eq!(figures(&[1]), None);
        let marked: Vec<(u32, bool)> = steps.iter().enumerate().map(|(i, s)| (*s, i % 2 == 0)).collect();
        assert_eq!((median_to(&marked, true), median_to(&marked, false)), (35.0, 5.0));
        assert_eq!(median_to(&[], true), 0.0);
    }
}
