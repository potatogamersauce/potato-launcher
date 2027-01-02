// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato, 2027-01-02.
//! What Native PC could do to the title's picture and this way to run the game could not: less of the yellow tint, no dark edges, no
//! shimmering air, every weather in turn. The places in the title are the same (build 1.0.2.1), so the files of Native PC are
//! used as they are where they stand for themselves (`color_filter`, `weathers`); the two effects are from its `effects.rs`.
//!
//! `LARP_TITLE_LOOK=0`: none of it is put in.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::*};

#[allow(dead_code)]
#[path = "../../../native/crates/potato-pc/src/engine/image.rs"]
mod image;

#[path = "../../../native/crates/potato-pc/src/engine/color_filter.rs"]
pub mod color_filter;

#[path = "../../../native/crates/potato-pc/src/engine/weathers.rs"]
mod weathers;

static NO_EDGES: AtomicBool = AtomicBool::new(false);
static NO_HAZE: AtomicBool = AtomicBool::new(false);
static TITLES_EDGES: AtomicUsize = AtomicUsize::new(0);
static TITLES_HAZE: AtomicUsize = AtomicUsize::new(0);

/// Whether the picture's edges are darkened, as the title does it.
pub fn keep_edges(kept: bool) {
    NO_EDGES.store(!kept, Relaxed);
}

/// Whether the air over hot ground shimmers.
pub fn keep_haze(kept: bool) {
    NO_HAZE.store(!kept, Relaxed);
}

/// What the picture is multiplied with: a colour each for the top, the middle and the bottom, and for the left, the middle and the right,
/// and how much of what follows the picture goes on top of each.
type Edges = [f32; 40];
const COLOURS: [usize; 6] = [0, 4, 8, 17, 21, 25];
const MORE: [usize; 6] = [14, 15, 16, 31, 32, 33];

fn clear(out: &mut Edges) {
    COLOURS.iter().for_each(|&c| out[c..c + 3].fill(1.0));
    MORE.iter().for_each(|&m| out[m] = 0.0);
}

extern "system" fn edges(settings: usize, out: *mut Edges) {
    // SAFETY: the title's function, with its own arguments; it gives room for all of it.
    unsafe {
        let titles: extern "system" fn(usize, *mut Edges) = std::mem::transmute(TITLES_EDGES.load(Acquire));
        titles(settings, out);
        if NO_EDGES.load(Relaxed) {
            clear(&mut *out);
        }
    }
}

extern "system" fn haze(settings: usize) -> u8 {
    if NO_HAZE.load(Relaxed) {
        return 0;
    }
    // SAFETY: the title's function, with its own argument.
    unsafe {
        let titles: extern "system" fn(usize) -> u8 = std::mem::transmute(TITLES_HAZE.load(Acquire));
        titles(settings)
    }
}

/// Changes some bytes of the title's code (for `weathers`).
///
/// # Safety
/// `rva` is in the program mapped at `base`, and nobody runs that code now.
unsafe fn change(base: usize, rva: usize, old: &[u8], new: &[u8], what: &str) -> Result<(), String> {
    // SAFETY: by contract; the bytes are compared.
    unsafe { larp_loader::patch(base + rva, old, new) }.map_err(|e| format!("{what} at title+{rva:#x}: {e}"))
}

/// Puts it in. Another build, or other bytes at a place: that one stays as the title has it.
///
/// # Safety
/// The program whose hash is `hash` is mapped at `base`, nothing of it runs yet, and the settings are read.
pub unsafe fn install(hash: &str, base: usize) {
    if std::env::var("LARP_TITLE_LOOK").is_ok_and(|v| matches!(v.trim(), "0" | "off")) {
        return;
    }
    if !hash.eq_ignore_ascii_case(image::BUILD) {
        tracing::warn!("the title's look: not for this build, the yellow filter, dark edges, heat haze and weather options do nothing");
        return;
    }
    // SAFETY: by contract; each place's bytes are compared before anything is written.
    unsafe {
        color_filter::install(image::BUILD, base);
        let hooks: [(usize, &[u8], usize, &'static AtomicUsize, &str); 2] = [
            (0x25F_2A60, &[0x48, 0x81, 0xEC, 0xD8, 0, 0, 0], edges as *const () as usize, &TITLES_EDGES, "the darker edges"),
            (0xAA_1290, &[0x56, 0x48, 0x83, 0xEC, 0x20], haze as *const () as usize, &TITLES_HAZE, "the shimmering air"),
        ];
        for (rva, entry, ours, titles, what) in hooks {
            match larp_loader::detour(base + rva, entry, &[], ours, titles) {
                Ok(()) => tracing::info!("hook: {what} at title+{rva:#x}"),
                Err(e) => tracing::warn!("hook: {what} at title+{rva:#x} not placed: {e}; the option does nothing"),
            }
        }
        if let Err(e) = weathers::install(base) {
            tracing::warn!("hook: {e}; the weather stays the title's");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_edges_the_picture_is_multiplied_with_one() {
        let mut out: Edges = std::array::from_fn(|i| i as f32 + 2.0);
        clear(&mut out);
        for c in COLOURS {
            assert_eq!(out[c..c + 3], [1.0; 3]);
        }
        assert!(MORE.iter().all(|&m| out[m] == 0.0));
        // (How they run into each other stays.)
        assert_eq!((out[12], out[34]), (14.0, 36.0));
    }
}
