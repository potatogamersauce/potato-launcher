//! Added in this modified version: tells from the title's own table of
//! controls which minigame is on, so mouse and keys fit it by themselves.
//!
//! [`crate::scriptstick`] notices a minigame only when its script asks for an
//! axis through three known commands; many ask in other ways. The title keeps
//! which controls are on under each stick and trigger of the pad: a minigame
//! switches its own on there, or the camera's off. The table is looked at when
//! the title updates its input, on that thread and under the title's own lock,
//! and never changed.
//!
//! The table's places and layout, the drill's marks and the idea are from
//! Vodka Continued (`native_actions.rs`, GPL-3.0; drill marks by Strykus).

use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering::Relaxed};

use larp_loader::callhook::{self, Regs};

use crate::scriptstick::name;

/// The title's update of its input, and its first bytes (`push rsi; push rdi; sub rsp, 48h`).
const UPDATE: usize = 0x0223_2ff0;
const UPDATE_START: [u8; 6] = [0x56, 0x57, 0x48, 0x83, 0xec, 0x48];
/// The controls' lock and what takes and gives it back.
const LOCK: usize = 0x0ab7_7b98;
const TAKE: usize = 0x4b40;
const TAKE_START: [u8; 6] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57];
const GIVE: usize = 0x04d9_dab0;
const GIVE_START: [u8; 6] = [0x48, 0x8b, 0x01, 0xff, 0x49, 0x10];

/// The controls: how many, where, and one's size, name and flags.
const CONTROLS: usize = 0x0ab7_7bd4;
const CONTROL_SIZE: u64 = 0x160;
const CONTROL_NAME: u64 = 0x128;
const CONTROL_FLAGS: u64 = 0x158;
/// What each part of the pad drives: groups of 16 records behind 16 marks.
const SOURCES: usize = 0x0ab7_7e80;
const GROUP_SIZE: u64 = 0x790;
const RECORD_SIZE: u64 = 0x78;

const LEFT_TRIGGER: u32 = 0x3009;
const RIGHT_TRIGGER: u32 = 0x300c;
const LEFT_STICK: [u32; 2] = [0x3010, 0x3011];
const RIGHT_STICK: [u32; 2] = [0x3012, 0x3013];

/// Controls only a minigame has on the right stick. The front end's and the inspecting zoom are on in
/// ordinary play as well, so they say nothing.
const RIGHT: [u32; 12] = [
    name("INPUT_LOCKPICK_RIGHT_LR"),
    name("INPUT_LOCKPICK_RIGHT_UD"),
    name("INPUT_INSPECT_LR"),
    name("INPUT_INSPECT_UD"),
    name("INPUT_SCRIPT_RIGHT_AXIS_X"),
    name("INPUT_SCRIPT_RIGHT_AXIS_Y"),
    name("INPUT_MINIGAME_FISHING_RIGHT_AXIS_X"),
    name("INPUT_MINIGAME_FISHING_RIGHT_AXIS_Y"),
    name("INPUT_MINIGAME_ROTATE_RIGHT_STICK_X"),
    name("INPUT_MINIGAME_ROTATE_RIGHT_STICK_Y"),
    // Breaking into a van; their names are not known.
    0x8ca2_e22a,
    0xbba2_a415,
];
/// The same on the left stick (the scripts' own left axes are always on).
const LEFT: [u32; 8] = [
    name("INPUT_LOCKPICK_LEFT_LR"),
    name("INPUT_LOCKPICK_LEFT_UD"),
    name("INPUT_MINIGAME_FISHING_LEFT_AXIS_X"),
    name("INPUT_MINIGAME_FISHING_LEFT_AXIS_Y"),
    name("INPUT_MINIGAME_MOVE_LR"),
    name("INPUT_MINIGAME_MOVE_UD"),
    name("INPUT_MINIGAME_ROTATE_LEFT_STICK_X"),
    name("INPUT_MINIGAME_ROTATE_LEFT_STICK_Y"),
];
/// The camera's controls on the right stick.
const LOOK: [u32; 10] = [
    name("INPUT_LOOK_LR"),
    name("INPUT_LOOK_UD"),
    name("INPUT_LOOK_UP_ONLY"),
    name("INPUT_LOOK_DOWN_ONLY"),
    name("INPUT_LOOK_LEFT_ONLY"),
    name("INPUT_LOOK_RIGHT_ONLY"),
    name("INPUT_VEH_LOOK_LR"),
    name("INPUT_VEH_LOOK_UD"),
    name("INPUT_VEH_GUN_LR"),
    name("INPUT_VEH_GUN_UD"),
];
const SCRIPT_TRIGGERS: [u32; 2] = [name("INPUT_SCRIPT_LT"), name("INPUT_SCRIPT_RT")];
/// Controls that only the safe's drill switches on.
const DRILL: [u32; 3] = [0x296a_fcea, 0xb291_5fe0, 0x597c_337f];

/// A minigame has the right stick, known by name.
const KNOWN: u8 = 1;
/// The right stick is in use while no camera control is.
const NO_CAMERA: u8 = 2;
/// A minigame has the left stick.
const MOVES: u8 = 4;
/// A script has both triggers.
const TRIGGERS: u8 = 8;
/// They are the drill's.
const DRILLS: u8 = 16;

static BASE: AtomicUsize = AtomicUsize::new(0);
static NOW: AtomicU8 = AtomicU8::new(0);
static NOW_US: AtomicU64 = AtomicU64::new(0);
/// Looked at no more often than this; the answer holds for a slow frame or two.
const EVERY_US: u64 = 15_000;
const HOLD_US: u64 = 400_000;
/// Since when no camera control has been on without a break; 0 while one is.
static NO_CAMERA_SINCE: AtomicU64 = AtomicU64::new(0);
/// Ordinary play has the camera's controls off for a moment too (0.3 and 0.7 s were measured on foot). The mouse
/// left the camera for that long and what it had moved was lost, a hitch in turning. So it has to last.
const NO_CAMERA_LASTS_US: u64 = 1_500_000;

/// The next [`NO_CAMERA_SINCE`].
fn since(before: u64, off: bool, now: u64) -> u64 {
    match (off, before) {
        (false, _) => 0,
        (true, 0) => now.max(1),
        (true, at) => at,
    }
}

fn lasts(since: u64, now: u64) -> bool {
    since != 0 && now.saturating_sub(since) >= NO_CAMERA_LASTS_US
}

fn ptr_ok(at: u64) -> bool {
    at >= 0x1_0000 && (at >> 47) == 0 && (at & 3) == 0
}

/// Whether a minigame has the right stick: one known by name, or, on foot, one for which the camera was
/// switched off (in a car or a scene that says nothing).
pub fn right_stick() -> bool {
    let now = now();
    now & KNOWN != 0
        || (now & NO_CAMERA != 0
            && lasts(NO_CAMERA_SINCE.load(Relaxed), crate::mousehook::now_us())
            && crate::vehicle::seat() == crate::vehicle::Seat::None
            && !crate::vehicle::is_cinematic_camera_active())
}

/// Whether a minigame has the left stick.
pub fn left_stick() -> bool {
    now() & MOVES != 0
}

/// Whether the safe's drill is on, whose triggers are pressed part of the way.
pub fn drill() -> bool {
    now() & DRILLS != 0
}

fn now() -> u8 {
    let at = NOW_US.load(Relaxed);
    if at != 0 && crate::mousehook::now_us().saturating_sub(at) < HOLD_US { NOW.load(Relaxed) } else { 0 }
}

/// What is on, from the title's tables; `before` what was. Nothing when they are not there yet.
///
/// # Safety
/// `base` is the 1.0.2.1 image (or a test arena with its slots), its controls' lock held.
unsafe fn look(base: usize, before: u8) -> u8 {
    // SAFETY: the title's own tables, unchanging under its lock, each pointer and count checked.
    unsafe {
        let count = ((base + CONTROLS) as *const u32).read_unaligned();
        let controls = ((base + CONTROLS + 4) as *const u64).read_unaligned();
        let groups = ((base + SOURCES) as *const u32).read_unaligned() & 0x0fff_ffff;
        let sources = ((base + SOURCES + 8) as *const u64).read_unaligned();
        if !ptr_ok(controls) || !ptr_ok(sources) || !(1..=4096).contains(&count) || groups > 1024 {
            return 0;
        }
        let (mut found, mut right, mut camera, mut pair) = (0, false, false, [false; 2]);
        for record in 0..u64::from(groups) * 16 {
            let group = sources + record / 16 * GROUP_SIZE;
            if *((group + record % 16) as *const u8) >= 0x80 {
                continue;
            }
            let at = group + 0x10 + record % 16 * RECORD_SIZE;
            let source = (at as *const u32).read_unaligned();
            if source != LEFT_TRIGGER
                && source != RIGHT_TRIGGER
                && !LEFT_STICK.contains(&source)
                && !RIGHT_STICK.contains(&source)
            {
                continue;
            }
            for list in [at + 0x0c, at + 0x1c] {
                let long = (list as *const u32).read_unaligned();
                let entries = ((list + 4) as *const u64).read_unaligned();
                if long > 256 || !ptr_ok(entries) {
                    continue;
                }
                for i in 0..u64::from(long) {
                    let mapping = ((entries + i * 8) as *const u64).read_unaligned();
                    if !ptr_ok(mapping) || *((mapping + 0x41) as *const u8) != 1 {
                        continue;
                    }
                    let index = u32::from(((mapping + 0x18) as *const u16).read_unaligned());
                    if index >= count {
                        continue;
                    }
                    let control = controls + u64::from(index) * CONTROL_SIZE;
                    if *((control + CONTROL_FLAGS) as *const u8) & 2 == 0 {
                        continue;
                    }
                    let hash = ((control + CONTROL_NAME) as *const u32).read_unaligned();
                    if DRILL.contains(&hash) {
                        found |= DRILLS;
                    }
                    if RIGHT_STICK.contains(&source) {
                        right = true;
                        camera |= LOOK.contains(&hash);
                        if RIGHT.contains(&hash) {
                            found |= KNOWN;
                        }
                    } else if LEFT_STICK.contains(&source) {
                        if LEFT.contains(&hash) {
                            found |= MOVES;
                        }
                    } else {
                        pair[0] |= hash == SCRIPT_TRIGGERS[0];
                        pair[1] |= hash == SCRIPT_TRIGGERS[1];
                    }
                }
            }
        }
        if right && !camera {
            found |= NO_CAMERA;
        }
        if pair == [true; 2] {
            // The marks can go while a trigger is squeezed: it is the drill until the pair goes.
            found |= TRIGGERS | (before & DRILLS);
        } else {
            found &= !DRILLS;
        }
        found
    }
}

unsafe extern "C" fn update(_: *mut Regs) {
    let (base, now) = (BASE.load(Relaxed), crate::mousehook::now_us());
    if base == 0 || now.saturating_sub(NOW_US.load(Relaxed)) < EVERY_US {
        return;
    }
    let before = NOW.load(Relaxed);
    // SAFETY: the title's own lock and its two functions, whose first bytes `install` checked; `look`
    // only reads and does not panic, so the lock is always given back.
    let found = unsafe {
        let take: extern "win64" fn(usize) = std::mem::transmute(base + TAKE);
        let give: extern "win64" fn(usize) = std::mem::transmute(base + GIVE);
        take(base + LOCK);
        let found = look(base, before);
        give(base + LOCK);
        found
    };
    NO_CAMERA_SINCE.store(since(NO_CAMERA_SINCE.load(Relaxed), found & NO_CAMERA != 0, now), Relaxed);
    NOW.store(found, Relaxed);
    NOW_US.store(now.max(1), Relaxed);
    if found != before {
        tracing::info!(
            right_stick = found & KNOWN != 0,
            no_camera = found & NO_CAMERA != 0,
            left_stick = found & MOVES != 0,
            triggers = found & TRIGGERS != 0,
            drill = found & DRILLS != 0,
            "controls: what a minigame has now"
        );
    }
}

/// Places the hook if the image is the known build; `LARP_MOUSE_STICK=0` leaves it out.
///
/// # Safety
/// `base` is the mapped title image and no title thread runs yet.
pub unsafe fn install(base: usize) {
    if std::env::var("LARP_MOUSE_STICK").is_ok_and(|v| matches!(v.trim(), "0" | "off")) {
        return;
    }
    for (at, start) in [(TAKE, TAKE_START), (GIVE, GIVE_START)] {
        // SAFETY: inside the mapped image; only read.
        if unsafe { ((base + at) as *const [u8; 6]).read_unaligned() } != start {
            tracing::warn!("controls: not the known build; minigames are told only by what scripts ask");
            return;
        }
    }
    // SAFETY: the caller's promise; `hook_entry` checks the bytes.
    match unsafe { callhook::hook_entry(base + UPDATE, &UPDATE_START, update) } {
        Ok(()) => {
            BASE.store(base, Relaxed);
            tracing::info!("controls: minigames are told by the title's own table");
        }
        Err(e) => tracing::warn!(error = %e, "controls: minigames are told only by what scripts ask"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_without_the_camera_is_no_minigame() {
        let mut at = 0;
        for (ms, off, minigame) in [(0, true, false), (700, true, false), (715, false, false), (730, true, false), (2100, true, false), (2300, true, true), (2315, false, false)] {
            let now = 5_000_000 + ms * 1000;
            at = since(at, off, now);
            assert_eq!(lasts(at, now), minigame, "{ms} ms");
        }
    }

    /// The title's tables with these controls on: pad part, name, enabled.
    fn on(controls: &[(u32, u32, bool)], before: u8) -> u8 {
        let mut arena = vec![0u8; SOURCES + 16];
        let mut table = vec![0u32; controls.len() * CONTROL_SIZE as usize / 4];
        let mut maps = vec![[0u64; 9]; controls.len()];
        let mut group = vec![0u8; GROUP_SIZE as usize];
        group[..16].fill(0x80);
        let parts = [LEFT_TRIGGER, RIGHT_TRIGGER, 0x3010, 0x3011, 0x3012, 0x3013];
        let mut lists = vec![Vec::new(); parts.len()];
        for (i, &(part, hash, enabled)) in controls.iter().enumerate() {
            let at = i * CONTROL_SIZE as usize / 4;
            table[at + CONTROL_NAME as usize / 4] = hash;
            table[at + CONTROL_FLAGS as usize / 4] = if enabled { 2 } else { 0 };
            maps[i][3] = i as u64;
            maps[i][8] = 1 << 8;
            lists[parts.iter().position(|&p| p == part).unwrap()].push(maps[i].as_ptr() as u64);
        }
        for (i, list) in lists.iter().enumerate() {
            group[i] = 0;
            let at = 0x10 + i * RECORD_SIZE as usize;
            group[at..at + 4].copy_from_slice(&parts[i].to_le_bytes());
            // One half of the parts in the first list, the other in the second.
            let at = at + if i % 2 == 0 { 0x0c } else { 0x1c };
            group[at..at + 4].copy_from_slice(&(list.len() as u32).to_le_bytes());
            group[at + 4..at + 12].copy_from_slice(&(list.as_ptr() as u64).to_le_bytes());
        }
        arena[CONTROLS..CONTROLS + 4].copy_from_slice(&(controls.len() as u32).to_le_bytes());
        arena[CONTROLS + 4..CONTROLS + 12].copy_from_slice(&(table.as_ptr() as u64).to_le_bytes());
        arena[SOURCES..SOURCES + 4].copy_from_slice(&0x3000_0001u32.to_le_bytes());
        arena[SOURCES + 8..SOURCES + 16].copy_from_slice(&(group.as_ptr() as u64).to_le_bytes());
        // SAFETY: the arena has every slot `look` reads, the tables live until the end.
        unsafe { look(arena.as_ptr() as usize, before) }
    }

    const PLAY: [(u32, u32, bool); 5] = [
        (0x3012, name("INPUT_LOOK_LR"), true),
        (0x3013, name("INPUT_LOOK_UD"), true),
        (0x3012, name("INPUT_FRONTEND_RIGHT_AXIS_X"), true),
        (0x3010, name("INPUT_SCRIPT_LEFT_AXIS_X"), true),
        (0x300c, name("INPUT_INSPECT_ZOOM"), true),
    ];

    #[test]
    fn ordinary_play_is_no_minigame() {
        assert_eq!(on(&PLAY, 0), 0);
        assert_eq!(on(&PLAY, KNOWN | DRILLS | TRIGGERS), 0, "and ends one");
    }

    #[test]
    fn a_minigames_own_controls_tell_it() {
        let with = |part, hash, enabled| {
            let mut all = PLAY.to_vec();
            all.push((part, hash, enabled));
            on(&all, 0)
        };
        assert_eq!(with(0x3012, name("INPUT_LOCKPICK_RIGHT_LR"), true), KNOWN);
        assert_eq!(with(0x3013, 0xbba2_a415, true), KNOWN);
        assert_eq!(with(0x3012, name("INPUT_LOCKPICK_RIGHT_LR"), false), 0, "listed, not switched on");
        assert_eq!(with(0x3010, name("INPUT_MINIGAME_MOVE_LR"), true), MOVES);
        assert_eq!(on(&PLAY.map(|(p, h, _)| (p, h, !LOOK.contains(&h))), 0), NO_CAMERA);
        assert_eq!(on(&[], 0), 0);
    }

    #[test]
    fn the_drill_stays_while_a_script_has_both_triggers() {
        let pair = [(LEFT_TRIGGER, SCRIPT_TRIGGERS[0], true), (RIGHT_TRIGGER, SCRIPT_TRIGGERS[1], true)];
        assert_eq!(on(&pair, 0), TRIGGERS, "a workout");
        let marked = [pair[0], pair[1], (0x3011, DRILL[0], true)];
        assert_eq!(on(&marked, 0), TRIGGERS | DRILLS);
        assert_eq!(on(&pair, TRIGGERS | DRILLS), TRIGGERS | DRILLS);
        assert_eq!(on(&pair[..1], TRIGGERS | DRILLS), 0);
    }
}
