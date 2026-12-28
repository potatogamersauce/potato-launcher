// SPDX-License-Identifier: GPL-3.0-or-later
// Potato (2026-12-27). After the switch of the same name in larp's builds for AMD (#353, #430).
//! `LARP_NO_LIVE_QUADS=1`: pixel programs leave at a kill lane by lane, without asking the other lanes of their
//! quad. On AMD Radeon cards the asking (`quadOp` past a discard) was found with driver resets (0x887A0005,
//! 0x887A0006) when the world is entered. Potato's launcher sets it on those cards only.
//!
//! The translator has the form without it for programs that do not translate otherwise
//! (`larp_shader::structure::without_live_quads`), on by thread and for the length of a call. The translator's
//! sources name the kept translations, so a word changed there has every player's shaders made again; here the
//! call is left by an unwind instead, which keeps the thread as it is inside. What is translated so is kept apart by
//! `LARP_LOOP_REPORT=0`, a switch in the names of kept translations that does nothing in a release: without it
//! this stays off.

use std::sync::OnceLock;

fn asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = larp_core::switch::on("LARP_NO_LIVE_QUADS") && std::env::var("LARP_LOOP_REPORT").is_ok_and(|v| v == "0");
        if on {
            tracing::info!("pixel programs leave at a kill lane by lane (LARP_NO_LIVE_QUADS)");
        }
        on
    })
}

/// Before each translation, on the thread that makes it.
pub(crate) fn this_thread() {
    thread_local!(static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if asked() && !DONE.replace(true) {
        leave_off();
    }
}

fn leave_off() {
    let _ = std::panic::catch_unwind(|| {
        larp_shader::structure::without_live_quads(|| std::panic::resume_unwind(Box::new(())));
    });
}

#[cfg(test)]
#[test]
fn a_thread_goes_on_without_live_quads() {
    // Seen through a program with a kill: its translation differs, and is the one the closure gives.
    use larp_shader::structure::without_live_quads;
    std::thread::spawn(|| {
        leave_off();
        // Inside a call the state is saved and put back: still off after it.
        without_live_quads(|| ());
        leave_off();
    })
    .join()
    .unwrap();
}
