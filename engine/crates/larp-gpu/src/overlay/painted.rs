// SPDX-License-Identifier: GPL-3.0-or-later
// Original work Copyright (C) larpcity/larp contributors (GNU GPL v3.0).
// Modifications Copyright (C) 2026 Moriz Brasco (AMER — https://github.com/MorizBrasco/amer).
// Changed for Potato, 2026-12-24: both sizes of the performance panel are painted here, in
// Potato's look (`super::panels_paint`).
//! The performance panels' painting: the frame thread only records frame times ([`frame`], and
//! `super::perf`'s sampler for the full panel); a thread of its own paints twice a second into a
//! picture the overlay blends over the output, so that showing a panel costs a frame nothing.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use super::panels_paint::{self, Full, Small};
use super::perf::Size;

/// How often the panel is painted anew.
const EVERY: Duration = Duration::from_millis(500);
/// What the 1 % low is of.
const MINUTE_MS: f64 = 60_000.0;
/// After the panel opens, frames are not counted for this long (the first frames after a load or
/// a switch are not the game's usual ones).
const WARM_MS: f64 = 2000.0;
/// The shortest while a rate is figured over.
const MIN_RATE_MS: f64 = 100.0;

/// The frames recorded while the small panel shows.
struct Recorder {
    start: Instant,
    /// The last minute's counted frames: when each ended (ms since `start`) and its time.
    minute: VecDeque<(f64, f32)>,
    /// The presents' count and the time at the last paint, and the title's frames since.
    counts: (u64, f64, u32),
    last_paint: f64,
    /// When the last frame was noted.
    last_frame: Option<Instant>,
}

enum Job {
    Small(Small),
    Full(Box<Full>),
}

impl Job {
    fn size(&self) -> Size {
        match self {
            Job::Small(_) => Size::Small,
            Job::Full(_) => Size::Medium,
        }
    }
}

static RECORDER: Mutex<Option<Recorder>> = Mutex::new(None);
/// To the painting thread, while a panel shows. Held while a picture is shown or the panel hidden.
static PAINTER: Mutex<Option<Sender<Job>>> = Mutex::new(None);

fn paint(job: Job) {
    let mut to = PAINTER.lock().unwrap_or_else(|e| e.into_inner());
    if super::perf::size() != job.size() {
        return;
    }
    let to = to.get_or_insert_with(|| {
        let (to, from) = std::sync::mpsc::channel();
        let _ = std::thread::Builder::new().name("larp-perf-panel".into()).spawn(move || paint_loop(from));
        to
    });
    let _ = to.send(job);
}

/// The full panel's figures, to be painted.
pub(super) fn full(figures: Full) {
    paint(Job::Full(Box::new(figures)));
}

fn paint_loop(from: Receiver<Job>) {
    while let Ok(mut job) = from.recv() {
        // Only the newest.
        while let Ok(newer) = from.try_recv() {
            job = newer;
        }
        let size = job.size();
        let painter = super::painted_ahead(move |_, h| {
            Some(match &job {
                Job::Small(s) => panels_paint::small(s, h),
                Job::Full(f) => panels_paint::full(f, h),
            })
        });
        // A picture made as the panel is hidden, or goes to the other size, is not shown after.
        let _held = PAINTER.lock().unwrap_or_else(|e| e.into_inner());
        if super::perf::size() == size {
            super::show_painted_in_corner(painter);
        }
    }
}

/// One of the title's frames, while the small panel shows.
pub(super) fn frame(presents: u64) {
    let mut held = RECORDER.lock().unwrap_or_else(|e| e.into_inner());
    // The size is read again under the lock that hiding the panel takes: a present that read it
    // before F9 turned the panel off must not make a record anew.
    if super::perf::size() != Size::Small {
        return;
    }
    let r = held.get_or_insert_with(|| Recorder {
        start: Instant::now(),
        minute: VecDeque::new(),
        counts: (presents, 0.0, 0),
        last_paint: -1e9,
        last_frame: None,
    });
    let at = Instant::now();
    let now = at.duration_since(r.start).as_secs_f64() * 1000.0;
    // (The time since the last frame: none at the first.)
    let ms = r.last_frame.replace(at).map_or(0.0, |last| at.duration_since(last).as_secs_f32() * 1000.0);
    r.counts.2 += 1;
    if ms > 0.0 && now >= WARM_MS {
        r.minute.push_back((now, ms));
        while r.minute.front().is_some_and(|f| now - f.0 > MINUTE_MS) {
            r.minute.pop_front();
        }
    }
    // (Not at the first frames: a rate over a few milliseconds is not one.)
    if now - r.last_paint < EVERY.as_secs_f64() * 1000.0 || now - r.counts.1 < MIN_RATE_MS {
        return;
    }
    r.last_paint = now;
    paint(Job::Small(r.figures(now, presents)));
}

/// The panel goes to `size`.
pub(super) fn sized(size: Size) {
    if size != Size::Small {
        *RECORDER.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    // Under the painter's lock: what it paints for the size left is not shown after this.
    let mut painter = PAINTER.lock().unwrap_or_else(|e| e.into_inner());
    if size == Size::Off {
        *painter = None;
        super::hide_corner();
    }
}

impl Recorder {
    fn figures(&mut self, now: f64, presents: u64) -> Small {
        // Rates over the last paint's while.
        let (presents0, at0, frames) = self.counts;
        let secs = ((now - at0) / 1000.0).max(0.001);
        let title = f64::from(frames) / secs;
        let screen = (presents - presents0) as f64 / secs;
        self.counts = (presents, now, 0);
        let lows = super::perf::frame_lows(self.minute.iter().map(|f| f.1));
        let (each, made_by, _, streamline) = super::perf::generation();
        Small {
            fps: title,
            frame_ms: if title > 0.0 { 1000.0 / title } else { 0.0 },
            low: lows.map(|[ms, _, _]| 1000.0 / f64::from(ms)),
            made_by,
            each,
            // (Where the library presents the made frames itself, our presents are the title's.)
            screen_fps: match each {
                0 | 1 => title,
                _ if streamline => title * f64::from(each),
                _ => screen,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A recorder with `frames` counted frames in its last minute, as 10 ms ones.
    fn recorder_with(frames: usize) -> Recorder {
        Recorder {
            start: Instant::now(),
            minute: (0..frames).map(|i| (i as f64, 10.0)).collect(),
            counts: (0, 0.0, 0),
            last_paint: -1e9,
            last_frame: None,
        }
    }

    /// The 1 % low is shown from 100 frames and includes the whole slow tail.
    #[test]
    fn low_needs_enough_frames() {
        for few in [0, 1, 99] {
            assert!(recorder_with(few).figures(1000.0, 0).low.is_none());
        }
        assert!(recorder_with(100).figures(1000.0, 0).low.is_some());
        let mut r = recorder_with(200);
        r.minute[0].1 = 90.0;
        assert_eq!(r.figures(2000.0, 0).low, Some(20.0));
    }
}
