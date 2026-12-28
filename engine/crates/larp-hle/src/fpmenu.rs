//! First person in the title's own camera menu (held d-pad down, or its key):
//! the title has a prompt for it there that it never shows. It is shown, and
//! pressing its button switches the `first_person` option as F7 does.
//!
//! From NativeFirstPerson 0.7.0 (src/firstperson.rs, src/hooks.rs,
//! GPL-3.0-or-later, 0xAuro, github.com/0xAuro/NativeFirstPerson): the places
//! in the title and how the prompt is asked for. Changed for Potato,
//! 2026-12-29: a part of the engine instead of a plugin, and the view itself
//! is held by `crate::firstperson`.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use larp_loader::callhook::{self, Regs};

/// Where the camera menu asks for its prompts, and the function that takes one.
const REGISTER_CALL: usize = 0x0422_426F;
const REGISTER: usize = 0x0041_7E80;
/// Just after: the view state's own look at the player's choice.
const TOGGLE_CALL: usize = 0x0422_42BA;
const TOGGLE: usize = 0x020B_9640;
/// `mov eax, 198h` becomes `mov eax, 1`: the prompt may be shown.
const ALLOW: usize = 0x036C_A407;
const ALLOW_OLD: [u8; 5] = [0xB8, 0x98, 0x01, 0, 0];
const ALLOW_NEW: [u8; 5] = [0xB8, 0x01, 0, 0, 0];
/// The prompts' manager, the ones pressed this frame in it, and the test for one.
const MANAGER: usize = 0x0A9B_3E18;
const PRESSED_COUNT: usize = 0xE94;
const PRESSED_LIST: usize = 0xE98;
const PRESSED: usize = 0x0014_C9A0;
const PROMPT: u32 = 0x5596_A781;
/// The title's own play camera is the one seen.
const DOMINANT_DIRECTOR: usize = 0x098C_14E8;
const GAMEPLAY_DIRECTOR: usize = 0x099F_ECE8;
/// One press counts once.
const AGAIN_US: u64 = 300_000;

static BASE: AtomicUsize = AtomicUsize::new(0);
static LAST_US: AtomicU64 = AtomicU64::new(0);

fn pointer(p: u64) -> bool {
    p > 0x1_0000 && p < 0x7FFF_FFFF_0000 && p % 4 == 0
}

unsafe extern "C" fn before_register(regs: *mut Regs) {
    let base = BASE.load(Ordering::Acquire);
    // SAFETY: the thunk's saved registers, live for this call.
    let r = unsafe { &*regs };
    if base == 0 || !pointer(r.rcx) || !pointer(r.r8) || r.rdx as u32 == PROMPT {
        return;
    }
    // SAFETY: the title's own function with the manager and context of the call about to be made,
    // on the thread that makes it; `install` checked that it is what the call goes to.
    unsafe { std::mem::transmute::<usize, extern "C" fn(u64, u32, u64) -> u64>(base + REGISTER)(r.rcx, PROMPT, r.r8) };
}

unsafe extern "C" fn before_toggle(_: *mut Regs) {
    let base = BASE.load(Ordering::Acquire);
    if base == 0 {
        return;
    }
    // SAFETY: the title's own data in its checked image, on the thread that keeps it.
    let pressed = unsafe {
        let word = |at: usize| ((base + at) as *const u64).read_unaligned();
        let manager = word(MANAGER);
        if !pointer(manager) || !pointer(word(GAMEPLAY_DIRECTOR)) || word(GAMEPLAY_DIRECTOR) != word(DOMINANT_DIRECTOR) {
            return;
        }
        let count = ((manager as usize + PRESSED_COUNT) as *const u32).read_unaligned();
        let list = ((manager as usize + PRESSED_LIST) as *const u64).read_unaligned();
        count != 0
            && pointer(list)
            && std::mem::transmute::<usize, extern "C" fn(u32, u64, u32) -> u8>(base + PRESSED)(count, list, PROMPT) != 0
    };
    if pressed {
        let now = crate::mousehook::now_us();
        if now.saturating_sub(LAST_US.swap(now, Ordering::Relaxed)) >= AGAIN_US {
            crate::firstperson::ask_switch();
        }
    }
}

/// Places the hooks in the image at `base` when its code is the build the
/// places are from. Says why not otherwise, and changes nothing then.
///
/// # Safety
/// The title's image, mapped at `base`, before any of its code runs.
pub unsafe fn install(base: usize) -> Result<(), String> {
    // SAFETY: a mapped image begins with its headers; SizeOfImage is at 0x50 of the PE header.
    let size = unsafe {
        let pe = base + ((base + 0x3C) as *const u32).read_unaligned() as usize;
        ((pe + 0x50) as *const u32).read_unaligned() as usize
    };
    if size < MANAGER + 8 {
        return Err("another build".into());
    }
    // SAFETY: inside the mapped image of this size.
    let code = |at: usize| unsafe { std::slice::from_raw_parts((base + at) as *const u8, 5) };
    for (call, target) in [(REGISTER_CALL, REGISTER), (TOGGLE_CALL, TOGGLE)] {
        if !callhook::is_call_to(code(call), base + call, base + target) {
            return Err(format!("title+{call:#x} is other code"));
        }
    }
    if code(ALLOW) != ALLOW_OLD {
        return Err(format!("title+{ALLOW:#x} is other code"));
    }
    BASE.store(base, Ordering::Release);
    // SAFETY: the caller's image, each place checked above.
    unsafe {
        callhook::redirect_call(base + TOGGLE_CALL, base + TOGGLE, before_toggle).map_err(|e| e.to_string())?;
        callhook::redirect_call(base + REGISTER_CALL, base + REGISTER, before_register).map_err(|e| e.to_string())?;
        callhook::patch_bytes(base + ALLOW, &ALLOW_OLD, &ALLOW_NEW).map_err(|e| e.to_string())
    }
}
