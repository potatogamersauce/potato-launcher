//! The title's first-person view, which no control of its reaches
//! (`larp_game::hooks::FirstPerson`): the settings' `first_person`, its
//! row of the menu, or F7.
//!
//! The title's own test for that view is true when its view mode is 2; its
//! camera selector then picks the first-person camera. While the option is
//! on, the mode is kept at 2 from the selector's entry ([`selecting`]),
//! which runs on the title's camera thread; switched off, the value found
//! there is put back. A short black cut, as when the title changes view.
//! The hook: `apps/larp` `hooks.rs` `first_person`.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

const FIRST_PERSON: u32 = 2;

static ON: AtomicBool = AtomicBool::new(false);
/// The mode is ours, and what the title's was.
static HELD: AtomicBool = AtomicBool::new(false);
static SAVED: AtomicU32 = AtomicU32::new(0);

/// When the view was last switched, in ms of [`clock`]; 0: never.
static SWITCHED: AtomicU64 = AtomicU64::new(0);

fn clock() -> u64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + 1
}

/// The option's value (`crate::settings`).
pub fn set(on: bool) {
    if ON.swap(on, Ordering::AcqRel) != on {
        SWITCHED.store(clock(), Ordering::Release);
    }
}

/// The ms since first person was left while playing, if it is off after
/// having been on: the title plays a splash of water with that
/// (`crate::modules::gameinput::haptics`).
pub fn since_left_ms() -> Option<u64> {
    let at = SWITCHED.load(Ordering::Acquire);
    (at != 0 && !on()).then(|| clock().saturating_sub(at))
}

/// The prompt in the title's camera menu was pressed (`crate::fpmenu`), not yet taken.
static ASKED: AtomicBool = AtomicBool::new(false);
/// The title answers that press as well and changes the mode itself.
static BY_PROMPT: AtomicBool = AtomicBool::new(false);

pub fn ask_switch() {
    BY_PROMPT.store(!on(), Ordering::Release);
    ASKED.store(true, Ordering::Release);
}

/// Once for each press: the input poll takes it for F7.
pub fn take_switch() -> bool {
    ASKED.swap(false, Ordering::AcqRel)
}

pub fn on() -> bool {
    ON.load(Ordering::Acquire)
}

/// At the entry of the title's camera selector: the view mode at `mode`
/// is made first person while the option is on, and the title's own again
/// once it is off.
///
/// # Safety
/// `mode` is the title's view mode, readable and writable, on the thread
/// that selects the camera.
pub unsafe fn selecting(mode: *mut u32) {
    // SAFETY: the caller's view mode.
    let now = unsafe { mode.read_unaligned() };
    if on() {
        if now != FIRST_PERSON {
            if !HELD.swap(true, Ordering::Relaxed) {
                SAVED.store(now, Ordering::Relaxed);
            }
            // SAFETY: as above.
            unsafe { mode.write_unaligned(FIRST_PERSON) };
            BY_PROMPT.store(false, Ordering::Relaxed);
        } else if BY_PROMPT.swap(false, Ordering::AcqRel) && !HELD.swap(true, Ordering::Relaxed) {
            // The title was there first, so what to go back to is the third person it left.
            SAVED.store(0, Ordering::Relaxed);
        }
    } else if HELD.swap(false, Ordering::Relaxed) {
        // SAFETY: as above.
        unsafe { mode.write_unaligned(SAVED.load(Ordering::Relaxed)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_first_person_and_gives_the_titles_mode_back() {
        let mut mode = 1u32;
        // SAFETY: a u32 of the test's own.
        let mut select = || unsafe {
            selecting(&mut mode);
            mode
        };
        assert_eq!(select(), 1);
        set(true);
        assert_eq!(select(), FIRST_PERSON);
        // Held: a second look does not take 2 for the title's mode.
        assert_eq!(select(), FIRST_PERSON);
        set(false);
        assert_eq!(select(), 1);
        assert_eq!(select(), 1);
    }
}
