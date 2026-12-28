// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato, 2026-12-25 (part of a modified version of AMER, see NOTICE).
//! The heavy scene guard: when the game's own frame rate falls towards the floor asked for, the
//! far and the small things of the scene are thinned step by step, and given back once the scene
//! is light again.
//!
//! In a fight or a crowd the title draws 8,000 to 13,000 things a frame and a small card falls to
//! 10 frames a second, whatever the size of the picture. What is thinned is what is seen least:
//! grass, tiny objects, the distance at which people and cars change to simpler models, and those yet
//! to appear. The picture's size, the textures and the things close by stay as they are. Nothing is
//! ever set above the player's own choice, and nothing is written to the settings file.
//!
//! What a heavy scene costs is its people and its cars: in a played hour (2026-12-25) both took
//! 1.9 ms a frame in the scenes above 17 frames a second and 12.7 ms in those below 14.5, with the
//! lighting the same in both. The title's object distance setting does not reach the distances at
//! which they change to their simpler models, so these have a scale of their own ([`models_at`]).
//!
//! In a cutscene it is the other way round: the camera stands far off and looks through a long
//! lens, so a shortened object distance and a thinned crowd can leave out the people the scene is
//! about. There the title gets its own object distance, crowd and traffic back.
//! `LARP_CUTSCENE_FULL=0`: not.
//!
//! `LARP_FLOOR_FPS=<frames a second>`: the guard steps in below it (counted without generated
//! pictures). Unset or `0`: off.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// The most steps.
pub const MOST: u8 = 6;

/// What the guard makes of an option's value at a step; `None`: not one of its options. `now` is
/// the player's value, or the title's own.
///
/// Not the distances of grass and small things, unless `LARP_GUARD_NEAR=1`: a card that plays below
/// the floor all the time stays at the last step for hours, and they came up right before a driving
/// player's eyes. (2026-12-28: one session stood at step 6 from its second minute on.)
pub fn thinned(key: &str, step: u8, now: f64) -> Option<f64> {
    if matches!(key, "grass_lod" | "small_cull_threshold") && !near() {
        return None;
    }
    thinned_at(key, step, now)
}

/// Whether the guard also draws the distances nearer, as it did before.
fn near() -> bool {
    static NEAR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *NEAR.get_or_init(|| std::env::var("LARP_GUARD_NEAR").as_deref() == Ok("1"))
}

fn thinned_at(key: &str, step: u8, now: f64) -> Option<f64> {
    let i = usize::from(step.min(MOST));
    let least = |factor: [f64; 7], floor: f64| Some((now * factor[i]).max(floor.min(now)));
    match key {
        // (Not "object_detail_distance": trees and buildings turned to their simple models twice as close, right
        // before a driving player's eyes, and changed again with every step. 2026-12-27.)
        "grass_lod" => least([1.0, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5], 0.25),
        "vehicle_hd_count" => Some(if i == 0 { now } else { now.min(1.0) }),
        "small_cull_threshold" => Some(now.max([0.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0][i])),
        // Shadows of smoke and of grass: little to see in a fight, and drawn again for every light.
        // (Not "shadow_alpha_shadow_quality" and "alpha_transmission": without them the leaves of a
        // palm throw the shadow of the whole card they are painted on, a large dark patch on the
        // ground around the player that comes and goes with the frame rate.)
        "shadow_particle_shadows" | "shadow_long_shadows" => Some(if i < 2 { now } else { 0.0 }),
        "shadow_grass_shadows" => Some(if i < 2 { now } else { now.min(0.0) }),
        "decal_quality" | "water_tessellation_quality" => Some(if i < 3 { now } else { now.min(0.0) }),
        // (Not "tree_quality": trees changed shape before the player's eyes each time a step came or went.)
        _ => None,
    }
}

/// The options the player chose by hand: the launcher's list (`LARP_OWN_CHOICES=<key>,<key>`) and
/// what was changed in the menu since. The guard leaves these alone, so that what is set is what
/// is seen: it had taken 40 % of the people and half of the cars back from whoever plays below
/// its frame rate all the time.
static OWN: std::sync::LazyLock<Mutex<std::collections::BTreeSet<String>>> = std::sync::LazyLock::new(|| {
    let given = std::env::var("LARP_OWN_CHOICES").unwrap_or_default();
    Mutex::new(own_list(&given))
});

fn own_list(text: &str) -> std::collections::BTreeSet<String> {
    text.split(',').map(str::trim).filter(|k| !k.is_empty()).map(str::to_owned).collect()
}

/// Whether the player chose this option by hand.
pub fn own(key: &str) -> bool {
    OWN.lock().unwrap_or_else(|e| e.into_inner()).contains(key)
}

/// The player changed an option in the menu (`chosen`), or gave it back to the title.
pub fn set_own(key: &str, chosen: bool) {
    let mut own = OWN.lock().unwrap_or_else(|e| e.into_inner());
    if chosen { own.insert(key.to_owned()) } else { own.remove(key) };
    drop(own);
    if matches!(key, "crowd_density" | "traffic_density") {
        thin_streets(step());
    }
}

/// Whether a step takes people and cars from the streets too. Not by default: a card that plays
/// below the floor all the time had 65 % set and saw 39 % of the people and 33 % of the cars.
/// `LARP_GUARD_STREETS=1`: as before.
fn thins() -> bool {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("LARP_GUARD_STREETS").as_deref() == Ok("1"));
    *ON
}

/// The people and the cars of a step, but for what the player chose.
fn thin_streets(step: u8) {
    let people = if own("crowd_density") || !thins() { 1.0 } else { crowd_part(step) };
    let cars = if own("traffic_density") || !thins() { 1.0 } else { traffic_part(step) };
    crate::population::set_guard(people, cars);
}

/// The part of the people that still appear at a step. Never fewer than six in ten: a card that
/// always plays below the floor stays at the last step, and with a fifth its streets were empty.
pub fn crowd_part(step: u8) -> f32 {
    [1.0, 1.0, 0.9, 0.8, 0.7, 0.65, 0.6][usize::from(step.min(MOST))]
}

/// The part of the cars that still appear at a step.
pub fn traffic_part(step: u8) -> f32 {
    [1.0, 1.0, 0.9, 0.75, 0.6, 0.55, 0.5][usize::from(step.min(MOST))]
}

/// The part of the distances at which people and cars change to their simpler models at a step.
/// The nearest few metres keep the full model at every step. Never under seven tenths: at a third,
/// cars and people changed their models in plain sight on every road.
pub fn model_part(step: u8) -> f32 {
    let parts = if near() { [1.0, 0.85, 0.72, 0.6, 0.5, 0.42, 0.35] } else { [1.0, 0.9, 0.8, 0.75, 0.7, 0.7, 0.7] };
    parts[usize::from(step.min(MOST))]
}

/// Where the title keeps the scale of those distances (`larp_game::hooks::LodScale::models`; 0: not
/// known), and its own value of it as bits (0: not read yet). The title writes it once, at its start.
static MODELS_AT: AtomicUsize = AtomicUsize::new(0);
static MODELS_OWN: AtomicU32 = AtomicU32::new(0);

/// Tells the guard where the scale is, in the loaded image. `LARP_GUARD_MODELS=0`: left alone.
pub fn models_at(at: usize) {
    if std::env::var("LARP_GUARD_MODELS").as_deref() != Ok("0") {
        MODELS_AT.store(at, Ordering::Relaxed);
    }
}

/// The scale to write for the title's `own`: `None` for a value that is no scale.
fn models_scaled(own: f32, part: f32) -> Option<f32> {
    (0.05..=10.0).contains(&own).then(|| own * part)
}

fn set_models(part: f32) {
    let at = MODELS_AT.load(Ordering::Relaxed);
    if at == 0 {
        return;
    }
    let mut own = MODELS_OWN.load(Ordering::Relaxed);
    if own == 0 {
        // SAFETY: a global f32 of the title's image, aligned, that the table names for this build.
        own = unsafe { (at as *const u32).read_volatile() };
        if models_scaled(f32::from_bits(own), 1.0).is_none() {
            tracing::warn!("heavy scene guard: the models' distance scale reads {}; left alone", f32::from_bits(own));
            MODELS_AT.store(0, Ordering::Relaxed);
            return;
        }
        MODELS_OWN.store(own, Ordering::Relaxed);
        tracing::info!("heavy scene guard: the title's scale of the models' distances is {}", f32::from_bits(own));
    }
    if let Some(v) = models_scaled(f32::from_bits(own), part) {
        // SAFETY: as above; the title only reads it after its start, a word at a time.
        unsafe { (at as *mut u32).write_volatile(v.to_bits()) };
    }
}

/// Fewer draws a frame than this are a menu, not the world.
const MENU_DRAWS: u64 = 600;

/// Whether this frame shows the world map or a menu: it says nothing about the scene behind it.
fn no_world() -> bool {
    static BEFORE: AtomicU64 = AtomicU64::new(0);
    let now = larp_gpu::list::draws_recorded();
    let drawn = now.wrapping_sub(BEFORE.swap(now, Ordering::Relaxed));
    drawn < MENU_DRAWS || crate::mapmouse::is_map_active()
}

static STEP: AtomicU8 = AtomicU8::new(0);
static CHANGED: AtomicBool = AtomicBool::new(false);
static CUTSCENE: AtomicBool = AtomicBool::new(false);

/// Whether a cutscene has the title's own distances now.
pub fn cutscene() -> bool {
    CUTSCENE.load(Ordering::Relaxed)
}

/// What a cutscene makes of an option's value: at least the title's own; `None`: not its option.
pub fn whole(key: &str, now: f64, title: f64) -> Option<f64> {
    (key == "object_detail_distance").then(|| now.max(title))
}

/// Keeps the crowd and the distances whole from the first frame of a cutscene until two seconds
/// after its last, so that a cut between two of them changes nothing.
struct Scene {
    on: bool,
    /// When it began, and when it was last seen.
    began: Option<Instant>,
    seen: Option<Instant>,
}

impl Scene {
    /// The new state when it changes, and how long the cutscene was when it ends.
    fn frame(&mut self, plays: bool, now: Instant) -> Option<(bool, Duration)> {
        if plays {
            self.seen = Some(now);
            if !self.on {
                self.on = true;
                self.began = Some(now);
                return Some((true, Duration::ZERO));
            }
        } else if self.on && self.seen.is_none_or(|s| now - s >= Duration::from_secs(2)) {
            self.on = false;
            return Some((false, self.seen.zip(self.began).map_or(Duration::ZERO, |(s, b)| s - b)));
        }
        None
    }
}

static SCENE: Mutex<Scene> = Mutex::new(Scene { on: false, began: None, seen: None });

fn scene() {
    static WHOLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let Ok(mut s) = SCENE.try_lock() else { return };
    let Some((on, long)) = s.frame(crate::rainfix::in_cutscene(), Instant::now()) else { return };
    let give = *WHOLE.get_or_init(|| std::env::var("LARP_CUTSCENE_FULL").as_deref() != Ok("0"));
    if on {
        tracing::info!(whole = give, "cutscene: begins");
    } else {
        tracing::info!("cutscene: over after {:.1} s", long.as_secs_f32());
    }
    if give {
        CUTSCENE.store(on, Ordering::Relaxed);
        crate::population::set_whole(on);
        set_models(if on { 1.0 } else { model_part(step()) });
        CHANGED.store(true, Ordering::Release);
    }
}

/// The step the guard stands at (0: everything as the player set it).
pub fn step() -> u8 {
    STEP.load(Ordering::Relaxed)
}

/// Whether the step changed since the last call.
pub fn take_changed() -> bool {
    CHANGED.swap(false, Ordering::AcqRel)
}

/// Keeps the change for a later frame: the title's settings were busy.
pub fn put_back() {
    CHANGED.store(true, Ordering::Release);
}

/// Between two steps down: what a step does is seen first.
const SETTLE: f32 = 2.0;
/// The scene has to be light for so long before a step is given back, and twice as long each time
/// that turned out too early.
const LIGHT: f32 = 10.0;
const LIGHT_MOST: f32 = 80.0;
/// How far above the floor a scene is light.
const SPARE: f32 = 1.2;
/// A frame longer than this is a pause, not the scene.
const PAUSE: f32 = 0.5;

struct Watch {
    floor: f32,
    /// The usual frame's length of late, in seconds.
    usual: f32,
    step: u8,
    /// Seconds since the last step, and that the scene has been light.
    stood: f32,
    light: f32,
    wait: f32,
    /// Whether the last step gave something back.
    gave_back: bool,
}

impl Watch {
    const fn new(floor: f32) -> Self {
        Self { floor, usual: 0.0, step: 0, stood: 0.0, light: 0.0, wait: LIGHT, gave_back: false }
    }

    /// One frame of the game that took `seconds`: the new step when it changes.
    fn frame(&mut self, seconds: f32) -> Option<u8> {
        if !(0.001..PAUSE).contains(&seconds) {
            return None;
        }
        // About the last second, whatever the frame rate.
        let part = seconds.min(1.0);
        self.usual = if self.usual == 0.0 { seconds } else { self.usual + (seconds - self.usual) * part };
        self.stood += seconds;
        let fps = 1.0 / self.usual;
        // Given back only with a fifth to spare: the step itself takes some of it. (With a third, a
        // card that plays at 21 to 24 frames kept the simple people and cars for good after one
        // heavy scene. A step given back too early doubles the wait, so it does not go to and fro.)
        self.light = if fps > self.floor * SPARE { self.light + seconds } else { 0.0 };
        if fps < self.floor && self.step < MOST && self.stood >= SETTLE {
            if self.gave_back && self.stood < 30.0 {
                self.wait = (self.wait * 2.0).min(LIGHT_MOST);
            }
            // Below by a tenth: two at once; far below: three.
            let steps = if fps < self.floor * 0.72 { 3 } else if fps < self.floor * 0.9 { 2 } else { 1 };
            self.step = (self.step + steps).min(MOST);
            self.gave_back = false;
        } else if self.light >= self.wait && self.step > 0 && self.stood >= SETTLE {
            self.step -= 1;
            self.gave_back = true;
            if self.step == 0 {
                self.wait = LIGHT;
            }
        } else {
            return None;
        }
        self.stood = 0.0;
        self.light = 0.0;
        Some(self.step)
    }
}

struct Run {
    watch: Watch,
    last: Option<Instant>,
    /// The frame rate at the last step, until what it did was said.
    before: Option<(f32, Instant)>,
}

static RUN: Mutex<Option<Run>> = Mutex::new(None);

fn floor() -> Option<f32> {
    let v: f32 = std::env::var("LARP_FLOOR_FPS").ok()?.trim().parse().ok()?;
    (5.0..=120.0).contains(&v).then_some(v)
}

/// Once a frame of the game, on the thread that asks for its settings.
pub fn frame() {
    scene();
    static FLOOR: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    let Some(floor) = *FLOOR.get_or_init(floor) else { return };
    let Ok(mut guard) = RUN.try_lock() else { return };
    let run = guard.get_or_insert_with(|| {
        tracing::info!(floor, "heavy scene guard: thins far and small things below this frame rate (LARP_FLOOR_FPS)");
        Run { watch: Watch::new(floor), last: None, before: None }
    });
    let now = Instant::now();
    let Some(last) = run.last.replace(now) else { return };
    if no_world() || cutscene() {
        return;
    }
    let changed = run.watch.frame((now - last).as_secs_f32());
    let fps = 1.0 / run.watch.usual.max(0.001);
    if let Some((was, at)) = run.before
        && (changed.is_some() || now - at >= Duration::from_secs(4))
    {
        tracing::info!(step = STEP.load(Ordering::Relaxed), "heavy scene guard: {was:.1} fps before the step, {fps:.1} after");
        run.before = None;
    }
    if let Some(step) = changed {
        tracing::info!("heavy scene guard: step {step} of {MOST} at {fps:.1} fps");
        run.before = Some((fps, now));
        STEP.store(step, Ordering::Relaxed);
        thin_streets(step);
        set_models(model_part(step));
        CHANGED.store(true, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_player_chose_is_his() {
        assert_eq!(own_list(" crowd_density, grass_lod,,").into_iter().collect::<Vec<_>>(), ["crowd_density", "grass_lod"]);
        set_own("decal_quality", true);
        assert!(own("decal_quality") && !own("water_tessellation_quality"));
        set_own("decal_quality", false);
        assert!(!own("decal_quality"));
    }

    fn run(w: &mut Watch, fps: f32, seconds: f32) -> Vec<u8> {
        (0..(fps * seconds) as usize).filter_map(|_| w.frame(1.0 / fps)).collect()
    }

    #[test]
    fn a_light_scene_is_left_alone() {
        let mut w = Watch::new(18.0);
        assert!(run(&mut w, 25.0, 120.0).is_empty());
        assert!(run(&mut w, 19.0, 120.0).is_empty());
    }

    #[test]
    fn a_heavy_scene_is_thinned_step_by_step_and_given_back() {
        let mut w = Watch::new(18.0);
        run(&mut w, 25.0, 5.0);
        assert_eq!(run(&mut w, 17.0, 5.0), [1, 2]);
        assert_eq!(run(&mut w, 17.0, 30.0), [3, 4, 5, 6]);
        // Above the floor but with nothing to spare: it stays.
        assert!(run(&mut w, 20.0, 60.0).is_empty());
        assert_eq!(run(&mut w, 22.0, 80.0), [5, 4, 3, 2, 1, 0]);
    }

    #[test]
    fn far_below_the_floor_it_takes_more_steps_at_once() {
        let mut w = Watch::new(18.0);
        assert_eq!(run(&mut w, 11.0, 5.0), [3, 6]);
        let mut w = Watch::new(18.0);
        assert_eq!(run(&mut w, 15.0, 7.0), [2, 4, 6]);
    }

    #[test]
    fn the_models_scale_is_only_ever_made_smaller() {
        for step in 0..=MOST {
            assert!(model_part(step) <= 1.0 && model_part(step) >= 0.7);
            assert!(step == 0 || (model_part(step) <= model_part(step - 1) && crowd_part(step) <= crowd_part(step - 1)));
        }
        assert_eq!(models_scaled(0.8, 0.5), Some(0.4));
        assert_eq!(models_scaled(0.0, 0.5), None);
        assert_eq!(models_scaled(f32::NAN, 0.5), None);
    }

    #[test]
    fn a_step_given_back_too_early_makes_the_next_wait_longer() {
        let mut w = Watch::new(18.0);
        run(&mut w, 17.0, 3.0);
        assert_eq!(w.step, 1);
        run(&mut w, 30.0, 14.0);
        assert_eq!(w.step, 0);
        let mut w = Watch { step: 2, ..Watch::new(18.0) };
        run(&mut w, 30.0, 13.0);
        assert_eq!(w.step, 1);
        run(&mut w, 17.0, 3.0);
        assert_eq!((w.step, w.wait), (2, LIGHT * 2.0));
    }

    #[test]
    fn a_pause_is_not_a_heavy_scene() {
        let mut w = Watch::new(18.0);
        run(&mut w, 25.0, 5.0);
        for _ in 0..20 {
            assert_eq!(w.frame(2.0), None);
        }
        assert_eq!(w.frame(f32::NAN), None);
        assert_eq!(w.step, 0);
    }

    #[test]
    fn a_cutscene_is_whole_until_it_is_well_over() {
        let mut s = Scene { on: false, began: None, seen: None };
        let t = Instant::now();
        let at = |x: f32| t + Duration::from_secs_f32(x);
        assert_eq!(s.frame(false, at(0.0)), None);
        assert_eq!(s.frame(true, at(1.0)), Some((true, Duration::ZERO)));
        assert_eq!(s.frame(true, at(5.0)), None);
        assert_eq!(s.frame(false, at(6.0)), None);
        assert_eq!(s.frame(true, at(6.5)), None);
        assert_eq!(s.frame(false, at(8.0)), None);
        assert!(matches!(s.frame(false, at(8.6)), Some((false, d)) if d.as_secs_f32() > 5.4));
        assert_eq!(s.frame(false, at(9.0)), None);
        assert_eq!(whole("object_detail_distance", 0.5, 1.0), Some(1.0));
        assert_eq!(whole("object_detail_distance", 2.0, 1.0), Some(2.0));
        assert_eq!(whole("grass_lod", 0.5, 0.8), None);
    }

    #[test]
    fn it_changes_only_what_needs_no_new_targets() {
        for s in larp_game::settings::SETTINGS {
            assert!(
                thinned(s.key, MOST, 1.0).is_none() || matches!(s.when, larp_game::settings::When::Now),
                "{} makes the renderer's targets again",
                s.key
            );
        }
    }

    #[test]
    fn nothing_goes_above_the_players_choice() {
        for step in 0..=MOST {
            for v in [0.0, 0.25, 0.5, 1.0, 4.0] {
                assert!(thinned_at("grass_lod", step, v).unwrap() <= v);
                for key in ["vehicle_hd_count", "shadow_long_shadows", "shadow_grass_shadows", "decal_quality"] {
                    assert!(thinned(key, step, v).unwrap() <= v);
                    assert_eq!(thinned(key, 0, v), Some(v));
                }
                // A size below which things are not drawn: never below the player's.
                assert!(thinned_at("small_cull_threshold", step, v).unwrap() >= v);
            }
            assert_eq!(thinned("resolution", step, 1.0), None);
            assert_eq!(thinned("shadow_alpha_shadow_quality", step, 1.0), None);
            assert_eq!(thinned("alpha_transmission", step, 1.0), None);
            assert!((0.6..=1.0).contains(&crowd_part(step)) && (0.5..=1.0).contains(&traffic_part(step)));
        }
        for key in ["object_detail_distance", "grass_lod", "small_cull_threshold"] {
            assert_eq!(thinned(key, MOST, 0.5), None, "{key} comes nearer while driving");
        }
    }
}
