// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato, 2026-12-24 (part of a modified version of AMER, see NOTICE). What the title's
// weather table holds, and that wet weather without a rain preset can borrow another's, was learnt
// from the Vodka launcher 0.9.2 (GPL-3.0); see POTATO-CHANGES.md.
//! The rain that some wet weather goes without.
//!
//! The title keeps a table of weather types; each names a rain preset (how hard it rains) and the
//! strength of its rain. Several of the wet types name no preset in this build: the sky darkens
//! and the ground is wet, but nothing falls. After the title's own update of its weather
//! ([`updated`]) such a type is lent the preset of one that has it, and the level of the rain is
//! held at what the weather asks for. All of it is given back as it was once the weather is dry, a
//! mission or a cutscene sets its own, or the option is off. A value the title has changed
//! meanwhile is left alone.
//!
//! The hook: `apps/larp` `hooks.rs` `rain_fix`; the table: `larp_game::hooks::RainFix`.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use larp_game::hooks::RainFix;

static ON: AtomicBool = AtomicBool::new(true);
static AT: OnceLock<(usize, &'static RainFix)> = OnceLock::new();

/// The option's value (`crate::settings`).
pub fn set(on: bool) {
    ON.store(on, Ordering::Release);
}

/// The player wants weather with rain that falls (`weather`), whatever [`set`] says.
static ASKED: AtomicBool = AtomicBool::new(false);

pub fn ask(rain: bool) {
    ASKED.store(rain, Ordering::Release);
}

/// The hook is about to be placed in the image at `base`. Call before it.
pub fn hooked(base: usize, table: &'static RainFix) {
    let _ = AT.set((base, table));
}

/// Whether the title plays a cutscene; false where its table is not known.
///
/// The byte alone is set from a mission's first scene to its end (Potato, 2026-12-27: until 5.0.6 the heavy scene guard
/// stood aside for whole missions, 6,200 draws at 13 frames a second). In a scene another camera than the player's draws.
pub(crate) fn in_cutscene() -> bool {
    // SAFETY: a byte and two aligned pointers of the title's image, whose table this is; it only ever reads or
    // writes them whole, and what they point to is not looked at.
    AT.get().is_some_and(|&(base, table)| unsafe {
        let [drawing, own] = table.cameras.map(|at| ((base + at) as *const u64).read_volatile());
        scene(((base + table.cutscene) as *const u8).read_volatile(), drawing, own)
    })
}

/// [`in_cutscene`] of the byte, the camera director that draws and the player's own.
const fn scene(byte: u8, drawing: u64, own: u64) -> bool {
    byte != 0 && drawing != own
}

/// A weather type's size, and where in it what is.
const TYPE: usize = 0x38;
const NAME: usize = 0;
const KIND: usize = 4;
const STRENGTH: [usize; 2] = [8, 0xC];
const PRESET: usize = 0x28;
const NAME_POINTER: usize = 0x30;
/// The rain's intensity in a preset.
const INTENSITY: usize = 0x18;
/// The types whose presets are lent.
const DONORS: [usize; 5] = [7, 8, 10, 11, 12];

/// Whether `len` bytes at `at` can be read and written. For the table only, and only when it moves:
/// the system answers by walking the whole region the address is in, which takes milliseconds in a
/// process with as much memory as this one (asked at every update it took half the frame rate).
#[cfg(windows)]
fn usable(at: u64, len: usize) -> bool {
    use windows_sys::Win32::System::Memory as mem;
    if at < 0x1_0000 || at >= 0x7FFF_0000_0000 {
        return false;
    }
    let mut info = mem::MEMORY_BASIC_INFORMATION::default();
    // SAFETY: asks about an address, reads nothing there.
    let got = unsafe { mem::VirtualQuery(at as *const _, &mut info, size_of::<mem::MEMORY_BASIC_INFORMATION>()) };
    got != 0
        && info.State == mem::MEM_COMMIT
        && info.Protect & (mem::PAGE_READWRITE | mem::PAGE_WRITECOPY | mem::PAGE_EXECUTE_READWRITE | mem::PAGE_EXECUTE_WRITECOPY) != 0
        && info.Protect & mem::PAGE_GUARD == 0
        && at as usize + len <= info.BaseAddress as usize + info.RegionSize
}
#[cfg(not(windows))]
fn usable(at: u64, _len: usize) -> bool {
    at != 0
}

/// The word at `at`, or none where nothing can be read. Costs a system call that copies four
/// bytes, whatever the region is.
#[cfg(windows)]
fn peek(at: u64) -> Option<u32> {
    use windows_sys::Win32::System::{Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess};
    if at % 4 != 0 || at < 0x1_0000 || at >= 0x7FFF_0000_0000 {
        return None;
    }
    let mut word = 0u32;
    // SAFETY: reads into a word of ours; an address nothing is at makes the call fail.
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), at as *const _, (&raw mut word).cast(), 4, std::ptr::null_mut()) };
    (ok != 0).then_some(word)
}
#[cfg(not(windows))]
fn peek(_at: u64) -> Option<u32> {
    None
}

/// A word of the title's that its own threads may read at the same time.
///
/// # Safety
/// `at` is aligned and usable.
unsafe fn word(at: usize) -> &'static AtomicU32 {
    // SAFETY: the caller's.
    unsafe { AtomicU32::from_ptr(at as *mut u32) }
}
/// # Safety
/// As [`word`].
unsafe fn long(at: usize) -> &'static AtomicU64 {
    // SAFETY: the caller's.
    unsafe { AtomicU64::from_ptr(at as *mut u64) }
}

/// The strengths of rain the types name: what kind, and how hard.
fn strength(hash: u32) -> Option<(u8, f32)> {
    Some(match hash {
        0x03AB_85B6 => (0, 0.0),
        0xCCF4_59BC => (1, 0.2),
        0x342D_C4B6 => (1, 0.4),
        0x2C20_7B4E => (1, 0.6),
        0xCE5F_F86F => (1, 0.8),
        0x2ADD_2736 => (1, 1.0),
        0x2F81_3006 => (2, 0.2),
        0xDAB7_C79C => (2, 0.4),
        0x7534_96AE => (2, 0.6),
        0x341E_67D4 => (2, 0.8),
        0x2045_4440 => (2, 1.0),
        0xF959_E7D1 => (3, 0.2),
        0xE45B_8E26 => (3, 0.4),
        0xF10E_1333 => (3, 0.6),
        0x2574_1297 => (3, 0.8),
        0x60CE_51BB => (3, 1.0),
        _ => return None,
    })
}

/// Which type lends its preset to the wet type named `name`, whose rain is of `kind` at `level`;
/// none for a dry one.
fn donor(name: u32, kind: u8, level: f32) -> Option<usize> {
    Some(match name {
        0xE726_79D5 | 0x031E_5073 => match kind {
            3 if level >= 0.6 => 10,
            3 => 8,
            2 if level >= 0.6 => 8,
            2 if level < 0.4 => 7,
            _ => 12,
        },
        0x7D71_0BF6 | 0x7C1C_4A13 | 0x606D_FA69 | 0xE7CB_5783 => 10,
        0x320D_0951 | 0x6515_D1FA => 11,
        0x54A6_9840 | 0xB677_829F => 8,
        0x995C_7F44 => 7,
        _ => return None,
    })
}

/// What a type lent to had, and has.
#[derive(Clone, Copy)]
struct Lent {
    at: usize,
    preset: (u64, u64),
    kind: (u32, u32),
}

#[derive(Default)]
struct State {
    types: u64,
    count: usize,
    /// Whether the table at `types` is `count` types that can be read and written.
    there: bool,
    lent: Vec<Lent>,
    /// The rain level's bits as the title had them, and as we set them.
    level: Option<(u32, u32)>,
    /// Said in the log once each.
    said_none: bool,
}

static STATE: Mutex<State> = Mutex::new(State { types: 0, count: 0, there: false, lent: Vec::new(), level: None, said_none: false });

impl State {
    /// Gives back all but what is lent to the types in `keep`.
    fn give_back(&mut self, keep: &[usize]) {
        self.lent.retain(|l| {
            if keep.contains(&l.at) {
                return true;
            }
            {
                // SAFETY: a type of the table as it is now, seen usable when it came (`update`
                // forgets what was lent when the table moves); a value not ours is left.
                unsafe {
                    let _ = long(l.at + PRESET).compare_exchange(l.preset.1, l.preset.0, Ordering::AcqRel, Ordering::Relaxed);
                    let _ = word(l.at + KIND).compare_exchange(l.kind.1, l.kind.0, Ordering::AcqRel, Ordering::Relaxed);
                }
            }
            false
        });
    }

    fn give_level_back(&mut self, level: &AtomicU32) {
        if let Some((theirs, ours)) = self.level.take() {
            let _ = level.compare_exchange(ours, theirs, Ordering::AcqRel, Ordering::Relaxed);
            tracing::debug!("rain fix: the weather is the title's again");
        }
    }
}

/// The title has just updated its weather.
///
/// # Safety
/// The image [`hooked`] named is the build its table is for, and the caller is the thread that
/// updates its weather.
pub unsafe fn updated() {
    if let Some(&(base, table)) = AT.get()
        && let Ok(mut s) = STATE.try_lock()
    {
        // SAFETY: the caller's.
        unsafe { update(&mut s, base, table, ON.load(Ordering::Acquire) || ASKED.load(Ordering::Acquire)) };
    }
}

/// # Safety
/// As [`updated`].
unsafe fn update(s: &mut State, base: usize, table: &RainFix, on: bool) {
    // SAFETY: aligned fields of the image's data, for all in here that is `base` and a field of
    // the table; the types and presets are asked for with `usable` first.
    unsafe {
        let level = word(base + table.level);
        let types = long(base + table.types).load(Ordering::Acquire);
        let count = word(base + table.type_count).load(Ordering::Acquire) as usize;
        if types != s.types || count != s.count {
            // (Another table: nothing of the old one can be given back to.)
            if types != s.types {
                s.lent.clear();
            }
            (s.types, s.count) = (types, count);
            s.there = (18..=0x200).contains(&count) && types % 8 == 0 && usable(types, count * TYPE);
        }
        let there = s.there;
        let cutscene = (word((base + table.cutscene) & !3).load(Ordering::Relaxed) >> (((base + table.cutscene) & 3) * 8)) & 0xFF != 0;
        let mission = long(base + table.mission).load(Ordering::Acquire);
        let mission = mission != 0 && peek(mission + 4).is_some_and(|m| m != 0);
        if !on || !there || cutscene || mission {
            s.give_back(&[]);
            s.give_level_back(level);
            return;
        }
        let at = |i: usize| types as usize + i * TYPE;
        let preset_rain = |preset: u64| {
            let rain = if preset == 0 { None } else { peek(preset.wrapping_add(INTENSITY as u64)) }.map_or(0.0, f32::from_bits);
            if rain.is_finite() { rain.max(0.0) } else { 0.0 }
        };
        // Every lender has to have what it lends, or this is not the table we know.
        if !DONORS.iter().all(|&d| preset_rain(long(at(d) + PRESET).load(Ordering::Relaxed)) > 0.0) {
            if !std::mem::replace(&mut s.said_none, true) {
                tracing::warn!("rain fix: the title's rain presets are not where they are known to be: nothing is changed");
            }
            s.give_back(&[]);
            s.give_level_back(level);
            return;
        }

        // The weather now: one the title forces, or the last and the next with how far between.
        let index = |rva: usize| word(base + rva).load(Ordering::Relaxed) as i32;
        let forced = table.forced.iter().map(|&rva| index(rva)).find(|&i| i >= 0);
        let blend = f32::from_bits(word(base + table.blend).load(Ordering::Relaxed));
        let blend = if blend.is_finite() { blend.clamp(0.0, 1.0) } else { 1.0 };
        let now = match forced {
            Some(i) => [(i, 1.0), (-1, 0.0)],
            None => [(index(table.previous), 1.0 - blend), (index(table.next), blend)],
        };
        let mut rain = 0.0f32;
        let mut lend = [None; 2];
        for (slot, (i, share)) in now.into_iter().enumerate() {
            let Some(i) = usize::try_from(i).ok().filter(|&i| i < count) else { continue };
            let one = at(i);
            let pointer = long(one + NAME_POINTER).load(Ordering::Relaxed);
            let name = if pointer != 0 {
                let Some(name) = peek(pointer) else { continue };
                name
            } else if i < 0x11 {
                word(one + NAME).load(Ordering::Relaxed)
            } else {
                continue;
            };
            let (kind, asked) = STRENGTH
                .iter()
                .filter_map(|&f| strength(word(one + f).load(Ordering::Relaxed)))
                .fold((0, 0.0), |best, next| if next.1 > best.1 { next } else { best });
            // (What it had before anything was lent to it.)
            let own = s.lent.iter().find(|l| l.at == one).map_or_else(|| long(one + PRESET).load(Ordering::Relaxed), |l| l.preset.0);
            let mut has = preset_rain(own);
            if has <= 0.0
                && let Some(d) = donor(name, kind, asked)
            {
                let preset = long(at(d) + PRESET).load(Ordering::Relaxed);
                has = preset_rain(preset);
                lend[slot] = Some((one, preset, word(at(d) + KIND).load(Ordering::Relaxed)));
            }
            rain += has.max(asked) * share;
        }
        if rain <= 0.0 {
            s.give_back(&[]);
            s.give_level_back(level);
            return;
        }

        let keep = lend.map(|l| l.map_or(0, |l| l.0));
        s.give_back(&keep);
        for (one, preset, kind) in lend.into_iter().flatten() {
            if s.lent.iter().any(|l| l.at == one) {
                continue;
            }
            let (had, had_kind) = (long(one + PRESET).load(Ordering::Relaxed), word(one + KIND).load(Ordering::Relaxed));
            if long(one + PRESET).compare_exchange(had, preset, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                let _ = word(one + KIND).compare_exchange(had_kind, kind, Ordering::AcqRel, Ordering::Relaxed);
                s.lent.push(Lent { at: one, preset: (had, preset), kind: (had_kind, kind) });
                tracing::info!("rain fix: weather {} was without rain, lent it one", (one - types as usize) / TYPE);
            }
        }
        let bits = rain.min(1.0).to_bits();
        let holds = level.load(Ordering::Acquire);
        let ours = s.level.is_some_and(|(_, ours)| ours == holds);
        // (Below 0 the title sets no level of its own.)
        if ours || f32::from_bits(holds) < 0.0 {
            if level.compare_exchange(holds, bits, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                let theirs = s.level.filter(|_| ours).map_or(holds, |l| l.0);
                if !ours {
                    tracing::debug!("rain fix: rain at {rain:.2}");
                }
                s.level = Some((theirs, bits));
            }
        } else {
            s.level = None;
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    const TABLE: RainFix = RainFix {
        update: larp_game::hooks::Function { rva: 0, entry: &[], rip_relative: &[] },
        types: 0x00,
        type_count: 0x08,
        previous: 0x0C,
        next: 0x10,
        blend: 0x14,
        forced: [0x18, 0x1C],
        level: 0x20,
        cutscene: 0x25,
        cameras: [0, 0],
        mission: 0x28,
    };

    /// An image's data, 18 weather types and the lenders' presets, all in memory of the test's.
    struct Fake {
        data: Box<[u64; 8]>,
        types: Box<[[u32; TYPE / 4]; 18]>,
        presets: Box<[[u32; 8]; 18]>,
        s: State,
    }

    impl Fake {
        fn new() -> Self {
            let mut f = Self { data: Box::new([0; 8]), types: Box::new([[0; TYPE / 4]; 18]), presets: Box::new([[0; 8]; 18]), s: State::default() };
            for d in DONORS {
                f.presets[d][INTENSITY / 4] = (d as f32 / 20.0).to_bits();
                let at = f.presets[d].as_ptr() as u64;
                f.set_preset(d, at);
                f.types[d][KIND / 4] = d as u32 * 100;
            }
            let types = f.types.as_ptr() as u64;
            f.put(TABLE.types, types as u32);
            f.put(TABLE.types + 4, (types >> 32) as u32);
            f.put(TABLE.type_count, 18);
            f.put(TABLE.forced[0], u32::MAX);
            f.put(TABLE.forced[1], u32::MAX);
            f.put(TABLE.level, (-1.0f32).to_bits());
            f
        }
        fn put(&mut self, at: usize, value: u32) {
            // SAFETY: inside the test's data.
            unsafe { word(self.data.as_ptr() as usize + at).store(value, Ordering::Relaxed) };
        }
        fn get(&self, at: usize) -> u32 {
            // SAFETY: as above.
            unsafe { word(self.data.as_ptr() as usize + at).load(Ordering::Relaxed) }
        }
        fn set_preset(&mut self, i: usize, at: u64) {
            self.types[i][PRESET / 4] = at as u32;
            self.types[i][PRESET / 4 + 1] = (at >> 32) as u32;
        }
        fn preset(&self, i: usize) -> u64 {
            // SAFETY: a type of the test's.
            unsafe { long(self.types[i].as_ptr() as usize + PRESET).load(Ordering::Relaxed) }
        }
        fn weather(&mut self, previous: u32, next: u32, blend: f32) {
            self.put(TABLE.previous, previous);
            self.put(TABLE.next, next);
            self.put(TABLE.blend, blend.to_bits());
        }
        fn tick(&mut self, on: bool) -> f32 {
            let base = self.data.as_ptr() as usize;
            // SAFETY: a table of the test's own.
            unsafe { update(&mut self.s, base, &TABLE, on) };
            f32::from_bits(self.get(TABLE.level))
        }
    }

    #[test]
    fn lends_rain_to_wet_weather_and_takes_it_back() {
        let mut f = Fake::new();
        // Type 3 is RAIN without a preset; type 0 is dry.
        f.types[3][NAME / 4] = 0x54A6_9840;
        f.types[3][KIND / 4] = 7;
        f.weather(0, 0, 0.0);
        assert_eq!(f.tick(true), -1.0);
        assert_eq!(f.preset(3), 0);
        // Half way to the rain, then all of it.
        f.weather(0, 3, 0.5);
        assert!((f.tick(true) - 0.2).abs() < 1e-6);
        assert_eq!(f.preset(3), f.preset(8));
        assert_eq!(f.types[3][KIND / 4], 800);
        f.weather(0, 3, 1.0);
        assert!((f.tick(true) - 0.4).abs() < 1e-6);
        // Dry again: all as it was.
        f.weather(0, 0, 0.0);
        assert_eq!(f.tick(true), -1.0);
        assert_eq!((f.preset(3), f.types[3][KIND / 4]), (0, 7));
    }

    #[test]
    fn the_strength_asked_for_is_a_floor_and_picks_the_lender() {
        let mut f = Fake::new();
        f.types[4][NAME / 4] = 0xE726_79D5;
        f.types[4][STRENGTH[1] / 4] = 0x2574_1297;
        f.put(TABLE.forced[1], 4);
        assert!((f.tick(true) - 0.8).abs() < 1e-6);
        assert_eq!(f.preset(4), f.preset(10));
    }

    #[test]
    fn a_mission_played_with_the_own_camera_is_no_cutscene() {
        assert!(scene(1, 0x1000, 0x2000));
        assert!(!scene(1, 0x2000, 0x2000), "the mission goes on in the player's hands");
        assert!(!scene(0, 0x1000, 0x2000), "a camera of its own outside missions");
    }

    #[test]
    fn missions_cutscenes_and_the_switch_give_it_back() {
        let mut f = Fake::new();
        f.types[3][NAME / 4] = 0xB677_829F;
        f.weather(3, 3, 1.0);
        let mission = Box::new([0u32, 1]);
        for stop in 0..3 {
            assert!(f.tick(true) > 0.0);
            assert_ne!(f.preset(3), 0);
            match stop {
                0 => f.put(TABLE.cutscene & !3, 0x100),
                1 => {
                    f.put(TABLE.mission, mission.as_ptr() as u64 as u32);
                    f.put(TABLE.mission + 4, (mission.as_ptr() as u64 >> 32) as u32);
                }
                _ => {}
            }
            assert_eq!(f.tick(stop != 2), -1.0);
            assert_eq!(f.preset(3), 0);
            f.put(TABLE.cutscene & !3, 0);
            f.put(TABLE.mission, 0);
            f.put(TABLE.mission + 4, 0);
        }
    }

    #[test]
    fn a_level_the_title_sets_itself_stays() {
        let mut f = Fake::new();
        f.types[3][NAME / 4] = 0x54A6_9840;
        f.weather(3, 3, 1.0);
        f.put(TABLE.level, 0.9f32.to_bits());
        assert_eq!(f.tick(true), 0.9);
        f.weather(0, 0, 0.0);
        assert_eq!(f.tick(true), 0.9);
    }

    #[test]
    fn a_table_that_is_not_known_is_left_alone() {
        let mut f = Fake::new();
        f.types[3][NAME / 4] = 0x54A6_9840;
        f.weather(3, 3, 1.0);
        f.set_preset(11, 0);
        assert_eq!(f.tick(true), -1.0);
        assert_eq!(f.preset(3), 0);
        f.put(TABLE.type_count, 5);
        assert_eq!(f.tick(true), -1.0);
    }
}
