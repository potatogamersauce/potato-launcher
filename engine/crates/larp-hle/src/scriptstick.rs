//! Added in this modified version: tells when one of the title's scripts asks
//! for the right stick (breaking into a car, locks and other minigames), so
//! the mouse can be that stick without a key held.
//!
//! In ordinary play the scripts ask only for the look and move controls; a
//! minigame asks for axes of its own: some are known by name ([`RIGHT`],
//! [`LEFT`]), the others by their place in the title's own list of controls,
//! where the minigames' stand together ([`MINIGAMES`]). The three script
//! commands that read an axis are hooked at their entry, their arguments only
//! looked at. Every control asked for is named once in the log: a minigame that
//! is not recognized shows there.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

use larp_loader::callhook::{self, Regs};

/// The commands' entries in build 1.0.2.1: a control's value, the same before
/// the title's dead zone, and the value as a whole number from 0 to 255.
const READERS: [usize; 3] = [0x04bc_a980, 0x04bc_a9e0, 0x04bc_aa40];
/// `push rsi; push rdi; sub rsp, 28h`.
const PROLOGUE: [u8; 6] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x28];

/// The title's name hash (Jenkins, one at a time, of the lower-case name).
pub(crate) const fn name(text: &str) -> u32 {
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

/// The right stick as a minigame asks for it: names whose hash is in the title's own list of controls.
const RIGHT: [u32; 13] = [
    name("INPUT_LOCKPICK_RIGHT_LR"),
    name("INPUT_LOCKPICK_RIGHT_UD"),
    name("INPUT_INSPECT_LR"),
    name("INPUT_INSPECT_UD"),
    name("INPUT_SCRIPT_RIGHT_AXIS_X"),
    name("INPUT_SCRIPT_RIGHT_AXIS_Y"),
    name("INPUT_FRONTEND_RIGHT_AXIS_X"),
    name("INPUT_FRONTEND_RIGHT_AXIS_Y"),
    name("INPUT_MINIGAME_FISHING_RIGHT_AXIS_X"),
    name("INPUT_MINIGAME_FISHING_RIGHT_AXIS_Y"),
    name("INPUT_MINIGAME_ROTATE_RIGHT_STICK_X"),
    name("INPUT_MINIGAME_ROTATE_RIGHT_STICK_Y"),
    name("INPUT_MINIGAME_POOL_SHOOT_UD"),
];
/// The left stick as a minigame asks for it.
const LEFT: [u32; 10] = [
    name("INPUT_LOCKPICK_LEFT_LR"),
    name("INPUT_LOCKPICK_LEFT_UD"),
    name("INPUT_SCRIPT_LEFT_AXIS_X"),
    name("INPUT_SCRIPT_LEFT_AXIS_Y"),
    name("INPUT_MINIGAME_FISHING_LEFT_AXIS_X"),
    name("INPUT_MINIGAME_FISHING_LEFT_AXIS_Y"),
    name("INPUT_MINIGAME_MOVE_LR"),
    name("INPUT_MINIGAME_MOVE_UD"),
    name("INPUT_MINIGAME_ROTATE_LEFT_STICK_X"),
    name("INPUT_MINIGAME_ROTATE_LEFT_STICK_Y"),
];
/// Among the minigames' controls, but no stick for the mouse.
const NEITHER: [u32; 9] = [
    name("INPUT_MINIGAME_POOL_RESET_SPIN"),
    name("INPUT_MINIGAME_FISHING_LEAN_LEFT"),
    name("INPUT_MINIGAME_FISHING_LEAN_RIGHT"),
    name("INPUT_SCRIPT_PAD_UP"),
    name("INPUT_SCRIPT_PAD_DOWN"),
    name("INPUT_SCRIPT_PAD_LEFT"),
    name("INPUT_SCRIPT_PAD_RIGHT"),
    name("INPUT_SCRIPTED_FLY_LR"),
    name("INPUT_SCRIPTED_FLY_UD"),
];

/// The title's list of controls (build 1.0.2.1), how many it has, and the ones for minigames: from
/// `INPUT_MINIGAME_QUIT` on.
const CONTROLS: usize = 0x0619_123c;
const COUNT: usize = 858;
const MINIGAMES: std::ops::Range<usize> = 651..COUNT;
/// The minigames' part of the list, if the image has it there.
static LIST: OnceLock<Vec<u32>> = OnceLock::new();

/// Which stick a question is about.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Asked {
    Left,
    Right,
    Neither,
}

fn side(control: u32, minigames: &[u32]) -> Asked {
    if LEFT.contains(&control) {
        Asked::Left
    } else if RIGHT.contains(&control) || (!NEITHER.contains(&control) && minigames.contains(&control)) {
        // A minigame's axis with an unknown name: its left stick has known ones.
        Asked::Right
    } else {
        Asked::Neither
    }
}

/// How long after the last question the stick is still the script's.
const HOLD_US: u64 = 150_000;

static ASKED_US: AtomicU64 = AtomicU64::new(0);
static LEFT_US: AtomicU64 = AtomicU64::new(0);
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
    match side(control, LIST.get().map_or(&[], Vec::as_slice)) {
        Asked::Right => ASKED_US.store(crate::mousehook::now_us(), Relaxed),
        Asked::Left => LEFT_US.store(crate::mousehook::now_us(), Relaxed),
        Asked::Neither => {}
    }
    if control != 0 && first_time(&SEEN, control) {
        tracing::info!(control = format_args!("{control:#010x}"), "controls: a script asks for this control (said once)");
    }
}

fn lately(at: &AtomicU64) -> bool {
    let at = at.load(Relaxed);
    at != 0 && crate::mousehook::now_us().saturating_sub(at) < HOLD_US
}

/// Whether a script is asking for the right stick now.
pub fn stick_asked() -> bool {
    lately(&ASKED_US)
}

/// Whether a minigame is asking for the left stick now.
pub fn left_asked() -> bool {
    lately(&LEFT_US)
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
    // SAFETY: inside the mapped image of this size (the readers' bytes below are checked, too); only read.
    let list = unsafe { std::slice::from_raw_parts((base + CONTROLS) as *const u32, COUNT) };
    if list[7] == name("INPUT_LOOK_LR") && list[MINIGAMES.start] == name("INPUT_MINIGAME_QUIT") {
        let _ = LIST.set(list[MINIGAMES].to_vec());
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
    fn each_question_is_about_the_right_stick() {
        let unknown = 0x1234_5678;
        let list = [unknown, name("INPUT_MINIGAME_MOVE_LR"), name("INPUT_MINIGAME_FISHING_LEAN_LEFT")];
        assert_eq!(side(name("INPUT_MINIGAME_ROTATE_RIGHT_STICK_X"), &[]), Asked::Right);
        assert_eq!(side(name("INPUT_MINIGAME_ROTATE_LEFT_STICK_X"), &list), Asked::Left);
        assert_eq!(side(unknown, &list), Asked::Right, "a minigame's own axis without a known name");
        assert_eq!(side(unknown, &[]), Asked::Neither);
        assert_eq!(side(list[2], &list), Asked::Neither);
        for play in ["INPUT_LOOK_LR", "INPUT_LOOK_UD", "INPUT_MOVE_LR", "INPUT_MOVE_UD"] {
            assert_eq!(side(name(play), &list), Asked::Neither, "ordinary play keeps the camera");
        }
        // As the title's list has them.
        assert_eq!(name("INPUT_MINIGAME_QUIT"), 0xe909_4ba0);
        assert_eq!(name("INPUT_MINIGAME_ROTATE_RIGHT_STICK_X"), 0x39ce_21f8);
        assert_eq!(name("INPUT_MINIGAME_FISHING_RIGHT_AXIS_Y"), 0x95f2_f193);
    }

    #[test]
    fn a_control_is_new_once() {
        let seen = [const { AtomicU32::new(0) }; 2];
        assert!(first_time(&seen, 5) && first_time(&seen, 6));
        assert!(!first_time(&seen, 5) && !first_time(&seen, 6));
        assert!(!first_time(&seen, 7), "no room: not said, not wrong");
    }
}
