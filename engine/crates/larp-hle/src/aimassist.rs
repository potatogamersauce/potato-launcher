//! Added in this modified version: aim assist by what the player has in hand.
//!
//! The title was made for a pad and helps the player aim: the sight is drawn to people. With a
//! mouse that pulls the sight away from where the hand puts it. The title has three aiming modes
//! ([`FREE`] the one without help) and one place that says which holds: a number its scripts may
//! set, and the player's own choice where that is none ([`NONE`]). While the keyboard and mouse
//! are in hand this module keeps [`FREE`] there; with a pad the title gets back what it had.
//!
//! `LARP_AIM_ASSIST`: `auto` (default), `on` (never changed), `off` (no help with a pad either).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

/// The title's question for the mode, in build 1.0.2.1: `mov ecx, [the number]; cmp ecx, -1`.
const ASKS: usize = 0x0095_4900;
/// The number itself.
const MODE: usize = 0x06d3_1898;
/// No mode set by a script: the player's own holds.
const NONE: u32 = u32::MAX;
/// Aiming without help.
const FREE: u32 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Asked {
    Auto,
    On,
    Off,
}

fn asked(value: Option<&str>) -> Asked {
    match value.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("on" | "1") => Asked::On,
        Some("off" | "0") => Asked::Off,
        _ => Asked::Auto,
    }
}

static AT: AtomicUsize = AtomicUsize::new(0);
static ASKED: OnceLock<Asked> = OnceLock::new();
/// What the title had before [`FREE`] was written; [`UNTOUCHED`] while nothing of ours is there.
static OWN: AtomicU32 = AtomicU32::new(UNTOUCHED);
const UNTOUCHED: u32 = u32::MAX - 1;

/// What to write, and what is then kept as the title's own: `now` is the number there, `own` what
/// was kept, `free` whether the player is to aim without help.
fn step(now: u32, own: u32, free: bool) -> Option<(u32, u32)> {
    if free {
        // Not there yet, or a script set another: that is the title's own from now on.
        (now != FREE).then_some((FREE, now))
    } else {
        // Given back once; a script's later value stands.
        (own != UNTOUCHED).then_some((if now == FREE { own } else { now }, UNTOUCHED))
    }
}

/// Finds the place if the image is the known build.
///
/// # Safety
/// `base` is the mapped title image.
pub unsafe fn install(base: usize) {
    let asked = *ASKED.get_or_init(|| asked(std::env::var("LARP_AIM_ASSIST").ok().as_deref()));
    if asked == Asked::On {
        return;
    }
    // SAFETY: inside the title's mapped code (the caller).
    let code = unsafe { std::slice::from_raw_parts((base + ASKS) as *const u8, 9) };
    let to = i32::from_le_bytes([code[2], code[3], code[4], code[5]]);
    let named = (ASKS + 6).wrapping_add_signed(to as isize);
    if code[..2] != [0x8b, 0x0d] || code[6..] != [0x83, 0xf9, 0xff] || named != MODE {
        tracing::warn!("aim assist: not this build of the title; left as it is");
        return;
    }
    AT.store(base + MODE, Relaxed);
    tracing::info!(?asked, "aim assist: off while the keyboard and mouse are used, the title's own with a pad");
}

/// Once a frame of the title. `pad`: what the player has in hand (`None`: nothing was used yet).
pub fn frame(pad: Option<bool>) {
    let at = AT.load(Relaxed);
    if at == 0 {
        return;
    }
    let free = match ASKED.get() {
        Some(Asked::Off) => true,
        _ => match pad {
            Some(pad) => !pad,
            None => return,
        },
    };
    // SAFETY: the title's number in its writable data, four bytes, aligned; read by it whole.
    let mode = unsafe { AtomicU32::from_ptr(at as *mut u32) };
    let now = mode.load(Relaxed);
    if let Some((write, own)) = step(now, OWN.load(Relaxed), free) {
        // A script that sets a mode at this moment wins, and is seen the next frame.
        if mode.compare_exchange(now, write, Relaxed, Relaxed).is_ok() {
            let before = OWN.swap(own, Relaxed);
            if (before == UNTOUCHED) != (own == UNTOUCHED) {
                tracing::info!(free, title = now as i32, "aim assist: switched");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mouse_aims_freely_and_a_pad_gets_the_titles_own_back() {
        assert_eq!(step(NONE, UNTOUCHED, false), None);
        assert_eq!(step(NONE, UNTOUCHED, true), Some((FREE, NONE)));
        assert_eq!(step(FREE, NONE, true), None);
        assert_eq!(step(FREE, NONE, false), Some((NONE, UNTOUCHED)));
        assert_eq!(step(FREE, 1, false), Some((1, UNTOUCHED)));
    }

    #[test]
    fn a_mode_a_script_sets_meanwhile_is_the_one_given_back() {
        assert_eq!(step(0, NONE, true), Some((FREE, 0)));
        assert_eq!(step(0, NONE, false), Some((0, UNTOUCHED)));
    }

    #[test]
    fn the_words() {
        assert_eq!(asked(None), Asked::Auto);
        assert_eq!(asked(Some(" ON ")), Asked::On);
        assert_eq!(asked(Some("0")), Asked::Off);
        assert_eq!(asked(Some("what")), Asked::Auto);
    }
}
