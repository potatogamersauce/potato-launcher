//! Added in this modified version: tells when one of the title's scripts asks
//! for the right stick (breaking into a car, locks and other minigames), so
//! the mouse can be that stick without a key held.
//!
//! In ordinary play the scripts ask only for the look and move controls; a
//! minigame asks for axes of its own ([`STICK`]). The two script commands that
//! read a control are hooked at their entry, their arguments only looked at.
//! Every control asked for is named once in the log: a minigame that is not
//! recognized shows there.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use larp_loader::callhook::{self, Regs};

/// The commands' entries in build 1.0.2.1: a control's value, and the same
/// before the title's dead zone.
const READERS: [usize; 2] = [0x04bc_a980, 0x04bc_a9e0];
/// `push rsi; push rdi; sub rsp, 28h`.
const PROLOGUE: [u8; 6] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x28];

/// The title's name hash (Jenkins, one at a time, of the lower-case name).
const fn name(text: &str) -> u32 {
    let (bytes, mut h, mut i) = (text.as_bytes(), 0u32, 0);
    while i < bytes.len() {
        h = h.wrapping_add(bytes[i].to_ascii_lowercase() as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// The right stick as a minigame asks for it: names whose hash is in the title's own table of controls
/// (build 1.0.2.1, `0x6190000` in the file).
const STICK: [u32; 8] = [
    name("INPUT_LOCKPICK_RIGHT_LR"),
    name("INPUT_LOCKPICK_RIGHT_UD"),
    name("INPUT_INSPECT_LR"),
    name("INPUT_INSPECT_UD"),
    name("INPUT_SCRIPT_RIGHT_AXIS_X"),
    name("INPUT_SCRIPT_RIGHT_AXIS_Y"),
    name("INPUT_FRONTEND_RIGHT_AXIS_X"),
    name("INPUT_FRONTEND_RIGHT_AXIS_Y"),
];

/// How long after the last question the stick is still the script's.
const HOLD_US: u64 = 150_000;

static ASKED_US: AtomicU64 = AtomicU64::new(0);
/// The controls named in the log already.
static SEEN: [AtomicU32; 64] = [const { AtomicU32::new(0) }; 64];

/// Notes `control`; whether it is new.
fn first_time(seen: &[AtomicU32], control: u32) -> bool {
    for slot in seen {
        match slot.compare_exchange(0, control, Relaxed, Relaxed) {
            Ok(_) => return true,
            Err(there) if there == control => return false,
            Err(_) => {}
        }
    }
    false
}

unsafe extern "C" fn asked(regs: *mut Regs) {
    // SAFETY: the entry hook's saved registers; `rcx` is the script command's
    // call block, its first field the arguments (the pad, then the control).
    let control = unsafe {
        let args = *((*regs).rcx as *const *const u32);
        if args.is_null() {
            return;
        }
        args.add(2).read_unaligned()
    };
    if STICK.contains(&control) {
        ASKED_US.store(crate::mousehook::now_us(), Relaxed);
    }
    if control != 0 && first_time(&SEEN, control) {
        tracing::info!(control = format_args!("{control:#010x}"), "controls: a script asks for this control (said once)");
    }
}

/// Whether a script is asking for the right stick now.
pub fn stick_asked() -> bool {
    let at = ASKED_US.load(Relaxed);
    at != 0 && crate::mousehook::now_us().saturating_sub(at) < HOLD_US
}

/// Places the hooks if the image is the known build; `LARP_MOUSE_STICK=0`
/// leaves the mouse on the camera until its key is held.
///
/// # Safety
/// `base` is the mapped title image and no title thread runs yet.
pub unsafe fn install(base: usize) {
    if std::env::var("LARP_MOUSE_STICK").is_ok_and(|v| matches!(v.trim(), "0" | "off")) {
        return;
    }
    for at in READERS {
        // SAFETY: the caller's promise; `hook_entry` checks the bytes.
        if let Err(e) = unsafe { callhook::hook_entry(base + at, &PROLOGUE, asked) } {
            tracing::warn!(error = %e, "controls: minigames do not take the mouse by themselves");
            return;
        }
    }
    tracing::info!("controls: the mouse is the right stick while a minigame asks for it");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_hash_as_the_titles() {
        assert_eq!(name("INPUT_LOOK_LR"), 0xa987_235f);
        assert_eq!(name("INPUT_MOVE_UD"), 0xfda8_3190);
        assert_eq!(name("INPUT_LOCKPICK_RIGHT_LR"), 0xbd20_44f6);
        assert_eq!(name("INPUT_LOCKPICK_RIGHT_UD"), 0x1aaa_e62a);
    }

    #[test]
    fn a_control_is_new_once() {
        let seen = [const { AtomicU32::new(0) }; 2];
        assert!(first_time(&seen, 5) && first_time(&seen, 6));
        assert!(!first_time(&seen, 5) && !first_time(&seen, 6));
        assert!(!first_time(&seen, 7), "no room: not said, not wrong");
    }
}
