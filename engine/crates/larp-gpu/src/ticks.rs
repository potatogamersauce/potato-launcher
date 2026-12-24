//! Even game ticks under the layer's own frame generation.
//!
//! The title moves its world by the time between its ticks, so ticks that
//! start unevenly are seen as judder however evenly the pictures are shown.
//! Reflex holds a tick back until the card is ready for it, but not with
//! pictures presented out of its sight (its sleeps are 0 ms with FSR's),
//! and the wait that stands in for it (`crate::dlssfg::wait_previous_frame`)
//! waits for the last frame *presented*: two ticks that begin between two
//! presents wait for the same one and start together, and the next waits
//! for both. On an RTX 3050 laptop the title's presents were then 5 to
//! 110 ms apart at 47 ms on average (2026-12-24); without frame generation,
//! with Reflex's sleep, 36 to 48.
//!
//! So a tick starts no sooner after the last than [`SHARE`] of the usual time
//! between ticks. That is less than the time itself, so the ticks keep what
//! room they had to run ahead of the card and a title that gets faster is
//! followed within a second or two.
//!
//! Intel's frame generation (`crate::xefg`) gets the same: Reflex is off with
//! it, and its own latency library waits for nothing on a card that is always
//! busy (0.1 ms a present, 2026-12-24).
//!
//! `LARP_FG_EVEN_TICKS`: the share in percent (0: off).

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const SHARE: u32 = 85;
/// A longer time between ticks is a load or a pause: forgotten.
const PAUSE: Duration = Duration::from_millis(250);
/// The most a tick is held back.
const MOST: Duration = Duration::from_millis(60);

#[derive(Default)]
struct Ticks {
    last: Option<Instant>,
    /// The usual time between ticks, a running average over some eight.
    usual: Option<Duration>,
}

impl Ticks {
    /// When a tick that could start at `now` is to start.
    fn start(&self, now: Instant, share: u32) -> Instant {
        let (Some(last), Some(usual)) = (self.last, self.usual) else { return now };
        let earliest = last + (usual * share / 100).min(MOST);
        earliest.clamp(now, now + MOST)
    }

    /// A tick started at `now`.
    fn started(&mut self, now: Instant) {
        let step = self.last.replace(now).map(|last| now - last);
        self.usual = match (step, self.usual) {
            (Some(step), _) if step > PAUSE => None,
            (Some(step), Some(usual)) => Some((usual * 7 + step) / 8),
            (step, None) => step,
            (None, usual) => usual,
        };
    }
}

fn share() -> u32 {
    static SHARE_ASKED: OnceLock<u32> = OnceLock::new();
    *SHARE_ASKED.get_or_init(|| {
        let share = std::env::var("LARP_FG_EVEN_TICKS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(SHARE).min(100);
        tracing::info!("frame generation: a game tick starts at least {share}% of the usual time after the last (LARP_FG_EVEN_TICKS)");
        share
    })
}

/// Holds the title's next tick back until it is due; called by its update
/// thread before each tick while the layer's own frame generation runs.
pub(crate) fn wait() {
    static TICKS: Mutex<Ticks> = Mutex::new(Ticks { last: None, usual: None });
    let share = share();
    if share == 0 {
        return;
    }
    let now = Instant::now();
    let until = TICKS.lock().unwrap_or_else(|e| e.into_inner()).start(now, share);
    if until > now {
        std::thread::sleep(until - now);
    }
    let started = Instant::now();
    TICKS.lock().unwrap_or_else(|e| e.into_inner()).started(started);
    if crate::cardzones::times() {
        crate::shown::tick(started);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: fn(u64) -> Duration = Duration::from_millis;

    /// Runs ticks that could start `after` the last one did, by turns.
    fn run(ticks: &mut Ticks, mut now: Instant, after: &[u64], n: usize) -> (Instant, Vec<u64>) {
        let mut steps = Vec::new();
        for i in 0..n {
            let start = ticks.start(now + MS(after[i % after.len()]), SHARE);
            ticks.started(start);
            steps.push((start - now).as_millis() as u64);
            now = start;
        }
        (now, steps)
    }

    #[test]
    fn pairs_are_parted() {
        let mut ticks = Ticks::default();
        let begin = Instant::now();
        ticks.started(begin);
        let (_, steps) = run(&mut ticks, begin, &[5, 90], 40);
        assert!(steps[30..].iter().all(|s| (35..=90).contains(s)), "{steps:?}");
    }

    #[test]
    fn even_ticks_are_not_held() {
        let mut ticks = Ticks::default();
        let begin = Instant::now();
        ticks.started(begin);
        let (_, steps) = run(&mut ticks, begin, &[45, 48, 42], 60);
        assert_eq!(steps[..3], [45, 48, 42]);
        assert_eq!(steps.iter().sum::<u64>(), 45 * 60);
    }

    #[test]
    fn a_faster_title_is_followed_and_a_load_forgotten() {
        let mut ticks = Ticks::default();
        let begin = Instant::now();
        ticks.started(begin);
        let (now, _) = run(&mut ticks, begin, &[50], 20);
        let (now, steps) = run(&mut ticks, now, &[25], 60);
        assert_eq!(steps[59], 25);
        let taken: u64 = steps.iter().sum();
        assert!(taken < 2_100, "{taken}");
        let (now, steps) = run(&mut ticks, now, &[3_000], 1);
        assert_eq!(steps, [3_000]);
        let (_, steps) = run(&mut ticks, now, &[1], 1);
        assert_eq!(steps, [1]);
    }
}
