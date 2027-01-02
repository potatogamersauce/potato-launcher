//! How wide the first-person view is, on foot and driving (`fov_on_foot`,
//! `fov_in_vehicle`; the title has no setting for it).
//!
//! From NativeFirstPerson 0.7.0 (src/fov.rs, GPL-3.0-or-later, 0xAuro,
//! github.com/0xAuro/NativeFirstPerson): the places in the title, the checks
//! and the sum. Changed for Potato, 2026-12-29: a part of the engine instead
//! of a plugin (no plugin host, no files, no log from the camera thread), the
//! view mode and the settings are the engine's own.
//!
//! The title hands its finished camera on in one call, with the lens on the
//! caller's stack. Before that call the lens is widened, only when the title
//! itself plays (one director, one camera, on foot or in a vehicle) and only
//! when the lens is still exactly the director's: while it blends, aims or
//! runs a scene it is left alone.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use larp_loader::callhook::{self, Regs};

const PUBLISH_CALL: usize = 0x00C6_CB20;
const PUBLISH: usize = 0x00F5_1CB0;
const STACK_FRAME: usize = 0x1D0;
const FOV: usize = 0x50;
const VIEW_STATE: usize = 0x0507_3C20;
const VIEW_VTABLE: usize = 0x065B_7D70;
const VIEW_MODE: usize = 0x98;
const GAMEPLAY_VTABLE: usize = 0x065B_6020;
const DOMINANT_DIRECTOR: usize = 0x098C_14E8;
const GAMEPLAY_DIRECTOR: usize = 0x099F_ECE8;
const DIRECTORS: usize = 0x098C_14F4;
const CAMERA: usize = 0x098C_1580;
const CAMERA_CLASS: usize = 0x098C_1590;
const CAMERAS: usize = 0x098C_15B4;
const ON_FOOT: u32 = 0xA2E9_2989;
const IN_VEHICLE: u32 = 0x1F13_C983;
/// What the title's code must be at the places used: another build is left alone.
const CHECKS: &[(usize, &[u8])] = &[
    (PUBLISH_CALL - 8, &[0x48, 0x8D, 0x8C, 0x24, 0xD0, 1, 0, 0]),
    (0x00F5_202A, &[0xE8, 0x81, 0xD8, 0x45, 0x04]),
    (0x053A_FAC5, &[0xC5, 0xFA, 0x11, 0x41, 0x50]),
    (VIEW_STATE, &[0x48, 0x83, 0xEC, 0x28, 0xE8, 0xA7, 0, 0, 0]),
];

/// The width asked for, in degrees across a 16:9 picture.
pub const WIDTH: f32 = 90.0;

static BASE: AtomicUsize = AtomicUsize::new(0);
/// The width of each view, 0: as [`BOTH`].
static FOOT: AtomicU32 = AtomicU32::new(0);
static VEHICLE: AtomicU32 = AtomicU32::new(0);
/// The width of a view that has none of its own (`first_person_fov`).
static BOTH: AtomicU32 = AtomicU32::new(WIDTH.to_bits());

/// The two options' values (`crate::settings`).
pub fn set(in_vehicle: bool, degrees: Option<f32>) {
    (if in_vehicle { &VEHICLE } else { &FOOT }).store(degrees.unwrap_or(0.0).to_bits(), Ordering::Relaxed);
}

/// The view from behind the player (`third_person_fov`), 0: the title's own lens stays.
static BEHIND: AtomicU32 = AtomicU32::new(0);

pub fn set_behind(degrees: Option<f32>) {
    BEHIND.store(degrees.unwrap_or(0.0).to_bits(), Ordering::Relaxed);
}

pub fn set_both(degrees: Option<f32>) {
    BOTH.store(degrees.unwrap_or(WIDTH).to_bits(), Ordering::Relaxed);
}

fn asked(in_vehicle: bool) -> f32 {
    match f32::from_bits((if in_vehicle { &VEHICLE } else { &FOOT }).load(Ordering::Relaxed)) {
        0.0 => f32::from_bits(BOTH.load(Ordering::Relaxed)),
        own => own,
    }
}

/// The title's lens (degrees up and down) for a view `across` degrees wide,
/// in the proportion the title's own lens changes. `None`: leave it.
fn widened(own: f32, across: f32) -> Option<f32> {
    if !(70.0..=120.0).contains(&across) || !(1.0..=130.0).contains(&own) {
        return None;
    }
    let half_tan = |degrees: f32| (f64::from(degrees).to_radians() * 0.5).tan();
    let scale = half_tan(across) * (9.0 / 16.0) / half_tan(54.0);
    let up = (2.0 * (half_tan(own) * scale).atan()).to_degrees() as f32;
    (up.is_finite() && up >= 1.0).then(|| up.min(130.0))
}

fn pointer(p: usize) -> bool {
    p > 0x1_0000 && p < 0x7FFF_FFFF_0000 && p % 8 == 0
}

/// The lens of the title's own play camera, whether it drives, and whether
/// the view is through the player's eyes, when that camera alone is seen.
///
/// # Safety
/// `base` is the image [`install`] checked, on the title's camera thread.
unsafe fn playing(base: usize) -> Option<(f32, bool, bool)> {
    // SAFETY: the title's own data in its checked image, read on the thread that writes it;
    // each object is told by its table before anything in it is read.
    unsafe {
        let word = |at: usize| ((base + at) as *const usize).read_unaligned();
        let number = |at: usize| ((base + at) as *const u32).read_unaligned();
        let (director, camera, class) = (word(DOMINANT_DIRECTOR), word(CAMERA), number(CAMERA_CLASS));
        if number(DIRECTORS) != 1
            || number(CAMERAS) != 1
            || director != word(GAMEPLAY_DIRECTOR)
            || !pointer(director)
            || !pointer(camera)
            || !matches!(class, ON_FOOT | IN_VEHICLE)
        {
            return None;
        }
        let view = std::mem::transmute::<usize, extern "C" fn() -> usize>(base + VIEW_STATE)();
        if !pointer(view)
            || (view as *const usize).read_unaligned() != base + VIEW_VTABLE
            || (director as *const usize).read_unaligned() != base + GAMEPLAY_VTABLE
            || ((director + 0x258) as *const u32).read_unaligned() != 1
            || ((director + 0x25E) as *const u8).read() != 0
            || ((director + 0x238) as *const usize).read_unaligned() != camera
            || ((director + 0x910) as *const usize).read_unaligned() != camera
        {
            return None;
        }
        // (The title has two: 0 from behind the player, 2 through their eyes.)
        let eyes = match ((view + VIEW_MODE) as *const u32).read_unaligned() {
            0 => false,
            2 => true,
            _ => return None,
        };
        Some((((director + 0x180 + FOV) as *const f32).read_unaligned(), class == IN_VEHICLE, eyes))
    }
}

unsafe extern "C" fn before_publish(regs: *mut Regs) {
    let behind = f32::from_bits(BEHIND.load(Ordering::Relaxed));
    if behind == 0.0 && !crate::firstperson::on() {
        return;
    }
    let base = BASE.load(Ordering::Acquire);
    // SAFETY: the thunk's saved registers, live for this call.
    let r = unsafe { &*regs };
    let caller = (&raw const r.ret) as usize + size_of::<u64>();
    if base == 0 || r.ret as usize != base + PUBLISH_CALL + 5 || r.rcx as usize != caller + STACK_FRAME {
        return;
    }
    // SAFETY: the checked image, on its camera thread.
    let Some((own, in_vehicle, eyes)) = (unsafe { playing(base) }) else { return };
    if eyes && !crate::firstperson::on() {
        return;
    }
    let across = if eyes { asked(in_vehicle) } else { behind };
    let lens = (r.rcx as usize + FOV) as *mut f32;
    // SAFETY: the lens on the caller's stack, which the check of `rcx` above told.
    unsafe {
        if lens.read_unaligned().to_bits() == own.to_bits()
            && let Some(up) = widened(own, across)
        {
            lens.write_unaligned(up);
        }
    }
}

/// Places the hook in the image at `base` when its code
/// is the build the places are from. Says why not otherwise.
///
/// # Safety
/// The title's image, mapped at `base`, before any of its code runs.
pub unsafe fn install(base: usize) -> Result<(), String> {
    // SAFETY: a mapped image begins with its headers; SizeOfImage is at 0x50 of the PE header.
    let size = unsafe {
        let pe = base + ((base + 0x3C) as *const u32).read_unaligned() as usize;
        ((pe + 0x50) as *const u32).read_unaligned() as usize
    };
    for &(at, want) in CHECKS {
        if at + want.len() > size {
            return Err(format!("title+{at:#x} is outside the image"));
        }
        // SAFETY: inside the mapped image.
        if unsafe { std::slice::from_raw_parts((base + at) as *const u8, want.len()) } != want {
            return Err(format!("title+{at:#x} is other code"));
        }
    }
    BASE.store(base, Ordering::Release);
    // SAFETY: the caller's image; the call is checked before it is changed.
    unsafe { callhook::redirect_call(base + PUBLISH_CALL, base + PUBLISH, before_publish) }.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widens_in_proportion_and_leaves_odd_lenses() {
        // 90 degrees across 16:9 are 58.7 up and down.
        let up = widened(54.0, 90.0).unwrap();
        assert!((up - 58.72).abs() < 0.05, "{up}");
        assert!(widened(54.0, 70.0).unwrap() < widened(54.0, 120.0).unwrap());
        assert!(widened(54.0, 60.0).is_none());
        assert!(widened(0.0, 90.0).is_none());
        assert!(widened(f32::NAN, 90.0).is_none());
    }
}
