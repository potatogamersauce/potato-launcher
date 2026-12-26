//! Added in this modified version: how long a frame is on its way, from the game tick that reads
//! the buttons to the card's end of it (with `LARP_CARD_TIMES`; `reflex.rs` says where the stages are).

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Graphics::Direct3D12::ID3D12Fence;

#[derive(Clone, Copy)]
pub(crate) enum Stage {
    Tick,
    Built,
    Posted,
    Submitting,
    Presenting,
    Done,
}
const STAGES: usize = 6;
const FRAMES: usize = 16;

struct Slot {
    frame: AtomicU64,
    at: [AtomicU64; STAGES],
}
static SLOTS: [Slot; FRAMES] =
    [const { Slot { frame: AtomicU64::new(0), at: [const { AtomicU64::new(0) }; STAGES] } }; FRAMES];
/// Since the last line: frames, and the microseconds between each stage and the next.
static SUMS: Mutex<(u32, [u64; STAGES - 1])> = Mutex::new((0, [0; STAGES - 1]));

fn now() -> u64 {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_micros() as u64 + 1
}

pub(crate) fn mark(frame: u64, stage: Stage) {
    if frame == 0 || !crate::cardzones::times() {
        return;
    }
    let slot = &SLOTS[frame as usize % FRAMES];
    if matches!(stage, Stage::Tick) {
        slot.frame.store(frame, Relaxed);
        slot.at.iter().for_each(|a| a.store(0, Relaxed));
    }
    if slot.frame.load(Relaxed) != frame {
        return;
    }
    slot.at[stage as usize].store(now(), Relaxed);
    if matches!(stage, Stage::Done) {
        let at: [u64; STAGES] = std::array::from_fn(|i| slot.at[i].load(Relaxed));
        if at.iter().all(|&a| a != 0) && at.is_sorted() {
            let mut sums = SUMS.lock().unwrap_or_else(|e| e.into_inner());
            sums.0 += 1;
            at.windows(2).zip(&mut sums.1).for_each(|(a, s)| *s += a[1] - a[0]);
        }
    }
}

/// The card has finished `frame` once `fence` reaches `value`.
pub(crate) fn done_at(frame: u64, fence: &ID3D12Fence, value: u64) {
    struct Wait(u64, ID3D12Fence, u64);
    // SAFETY: fences are free-threaded.
    unsafe impl Send for Wait {}
    if frame == 0 || !crate::cardzones::times() {
        return;
    }
    static SEND: OnceLock<Mutex<Sender<Wait>>> = OnceLock::new();
    let send = SEND.get_or_init(|| {
        let (send, take) = channel::<Wait>();
        let _ = std::thread::Builder::new().name("larp-lag".into()).spawn(move || {
            for w in take {
                // SAFETY: a live fence; without an event the call returns at the value.
                unsafe {
                    let _ = w.1.SetEventOnCompletion(w.2, windows::Win32::Foundation::HANDLE::default());
                }
                mark(w.0, Stage::Done);
            }
        });
        Mutex::new(send)
    });
    let _ = send.lock().unwrap_or_else(|e| e.into_inner()).send(Wait(frame, fence.clone(), value));
}

pub(crate) fn line() {
    let (n, sums) = std::mem::take(&mut *SUMS.lock().unwrap_or_else(|e| e.into_inner()));
    if n == 0 {
        return;
    }
    let ms: Vec<f64> = sums.iter().map(|&s| s as f64 / 1e3 / f64::from(n)).collect();
    tracing::info!(
        "  a frame's way (LARP_CARD_TIMES), ms over {n} frames: from the tick that reads the buttons to the built frame {:.1}, to the render thread's post {:.1}, to the submit thread {:.1}, to its present {:.1}, to the card's end {:.1}; {:.1} in all",
        ms[0], ms[1], ms[2], ms[3], ms[4], ms.iter().sum::<f64>()
    );
}
