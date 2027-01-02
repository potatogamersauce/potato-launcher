//! The menu of F1 and F10: Darner's own (`crates/darner-hle/src/settings`), page by page and row by row, on this program's settings.
//!
//! `look` and the files beside it are Darner's sources; what they ask of the program around them is in [`base`]. This file has what Darner has in
//! `settings.rs`: the options and where a change of one goes ([`choose`]). They are this program's (`crate::settings`), which keeps them in
//! `settings.ini`; the menu's own choices are in `menu_style.ini` beside it, where Darner has them.
//!
//! Everything here happens on the panels' thread, which gives it keys and pads ([`input_with_state`]) and paints what comes of it
//! ([`overlay::painted`]). A row that nothing here answers yet is dim and says so ([`not_ready`]).
#![allow(clippy::all, reason = "Potato's sources as they are, so that what is changed there can be brought over")]
mod advanced;
pub(crate) mod base;
mod bench_run;
mod extra;
mod file;
mod keybinds;
mod lighting;
mod look;
mod menu;
mod neural;
pub(crate) mod overlay;
mod picture;
mod share;
mod tools;
mod trainer;

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) use base::core::i18n;
use base::game::settings::{SETTINGS, Setting, Target, When, size_of};
use crate::settings;

pub use extra::{by_menu, set_by_menu};
pub(crate) use extra::{alt_enter_switched, set_by_rows};
pub(crate) use menu::{BACK, CONFIRM, DOWN, LEFT, NEXT_PAGE, PREV_PAGE, RESET, RESET_ALL, RIGHT, TOGGLE, UP, from_pad, input_with_state};

/// An option's value: one of its choices, or none, which is what it is by itself.
type Pick = Option<usize>;

struct Opt {
    def: &'static Setting,
    /// What the player chose.
    wanted: Pick,
    /// What counts in this run.
    running: Pick,
    /// What the game itself has, if that is known.
    title: Option<f64>,
    /// An environment variable says it: its text and the number.
    env: Option<(String, f64)>,
    /// This program does something with it.
    ready: bool,
}

impl Opt {
    fn when(&self, _live: bool) -> When {
        crate::settings::held_until_start(self.def.key).map_or(self.def.when, When::Start)
    }

    // (Darner's log says it so; the menu shows `display_text`.)
    #[allow(dead_code)]
    fn text(&self, pick: Pick) -> String {
        match (pick, self.def.target.layer_default(), self.title) {
            (Some(i), ..) => self.def.choices[i].text.to_owned(),
            (None, Some(usual), _) => format!("default ({usual})"),
            (None, None, Some(v)) => format!("title ({})", self.number(v)),
            (None, None, None) => "title".to_owned(),
        }
    }

    /// The same in the menu's language.
    fn display_text(&self, pick: Pick) -> String {
        let with = |word: &str, value: String| format!("{} ({value})", i18n::text(word));
        match (pick, self.def.target.layer_default(), self.title) {
            (Some(i), ..) => display_choice(self.def.target, self.def.choices[i].text),
            // A render scale between the steps, from the launcher's slider.
            (None, _, Some(v)) if self.def.target == Target::UpscalerScale && self.def.choices.iter().all(|c| (c.value - v).abs() >= 1e-4) => format!("{:.0}%", v * 100.0),
            (None, Some(_), _) if matches!(self.def.target, Target::Upscaler | Target::FrameGenerator) => with("menu.value.default", i18n::text("menu.default.dlss_or_fsr").to_owned()),
            (None, Some(usual), _) => with("menu.value.default", display_choice(self.def.target, usual)),
            (None, None, Some(v)) => with("menu.value.title", self.number(v)),
            (None, None, None) => i18n::text("menu.value.title").to_owned(),
        }
    }

    /// A number as its choice's text if one has it.
    fn number(&self, v: f64) -> String {
        if let Some(c) = self.def.choices.iter().find(|c| (c.value - v).abs() < 1e-4) {
            return c.text.to_owned();
        }
        if let Target::OutputSize { .. } = self.def.target {
            let (w, h) = size_of(v);
            return format!("{w}x{h}");
        }
        format!("{v:.3}").trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

/// Why a change that makes the renderer's pictures anew waits for the next start.
const RESET_CAN_FREEZE: &str = "a change during play can freeze the PC with this driver";

struct State {
    path: PathBuf,
    file: file::File,
    opts: Vec<Opt>,
    menu: menu::Menu,
    /// Options in the game's own settings can be changed while it runs.
    live: bool,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// The menu is open.
static MENU_OPEN: AtomicBool = AtomicBool::new(false);
/// The program's start says which console it is, and not the menu.
static CONSOLE_FROM_COMMAND_LINE: AtomicBool = AtomicBool::new(false);

fn state() -> std::sync::MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) fn menu_open() -> bool {
    MENU_OPEN.load(Ordering::Relaxed)
}

/// F3 shows and hides the figures: this menu is the one that is wanted, and it has that key (`panels::message`).
pub(crate) fn has_f3() -> bool {
    super::potato::others()
}

fn set_menu_open(open: bool) {
    MENU_OPEN.store(open, Ordering::Relaxed);
}

/// The menu for the settings in `path` (`settings.ini`), once those are read.
pub(crate) fn load(path: PathBuf) {
    i18n::initialize(language_of_the_settings().or_else(|| menu_value(&path, "language")).as_deref());
    neural::load(&path);
    crate::trainer::rows::pad_hotkeys(look::has_pad_hotkey);
    base::begin::rows(&path);
    // The console it is counts from the start on.
    let outside = std::env::var_os("LARP_CONSOLE").is_some_and(|which| !which.is_empty()) && !by_menu("LARP_CONSOLE");
    CONSOLE_FROM_COMMAND_LINE.store(outside, Ordering::Relaxed);
    if let (false, Some(console)) = (outside, menu_value(&path, "console")) {
        // SAFETY: Windows has a lock of its own for these.
        unsafe { std::env::set_var("LARP_CONSOLE", console) };
        set_by_menu("LARP_CONSOLE");
    }
    let text = read_text(&path).unwrap_or_default();
    let opts = SETTINGS.iter().map(|def| Opt { def, wanted: None, running: None, title: None, env: None, ready: false }).collect();
    let mut s = State { file: file::File::parse(&text), path, opts, menu: menu::Menu::default(), live: true };
    renew(&mut s);
    for o in &mut s.opts {
        o.running = o.wanted;
    }
    *state() = Some(s);
}

/// The language `settings.ini` has, which the launcher and the other way to run the game read too.
fn language_of_the_settings() -> Option<String> {
    let all = settings::shown();
    let is = all.iter().find(|is| is.def.key == "language")?;
    is.pick.map(|i| is.def.choices[i].text.to_owned())
}

/// The options as they are in `crate::settings` now. (Other keys change some of them too.)
fn renew(s: &mut State) {
    let all = settings::shown();
    let language = language_of_the_settings().or_else(|| menu::value(s, "language"));
    for o in &mut s.opts {
        if o.def.target == Target::Language {
            // (The menu's own, in the menu's file.)
            o.ready = true;
            o.wanted = language.as_deref().and_then(|tag| parse(o.def, tag)).flatten();
            o.running = o.wanted;
            continue;
        }
        let Some(is) = all.iter().find(|is| is.def.key == o.def.key) else {
            o.ready = false;
            continue;
        };
        o.ready = true;
        o.wanted = same_choice(is.def, is.pick, o.def);
        o.running = same_choice(is.def, is.running, o.def);
        o.title = o.def.choices.iter().find(|c| c.text == is.usual).map(|c| c.value).or_else(|| is.usual.parse().ok());
        o.env = is.fixed.as_ref().map(|(value, _)| (value.clone(), parse(o.def, value).flatten().map_or(0.0, |i| o.def.choices[i].value)));
    }
}

/// The choice of `to` that `pick` is of `from`, by its text: the places in the two lists need not be the same.
fn same_choice(from: &larp_game::settings::Setting, pick: Pick, to: &Setting) -> Pick {
    let text = from.choices.get(pick?)?.text;
    to.choices.iter().position(|c| c.text.eq_ignore_ascii_case(text))
}

/// The player chose for an option, for good or (`keep` is not set) until the menu takes it back.
fn choose(s: &mut State, o: usize, to: Pick, keep: bool) {
    let opt = &mut s.opts[o];
    if opt.wanted == to || !opt.ready {
        return;
    }
    let key = opt.def.key;
    if opt.def.target == Target::Language {
        let tag = to.map(|i| opt.def.choices[i].text);
        i18n::set_language(tag);
        potato_overlay::overlay::clear_perf_caches();
        if keep {
            menu::set_value(s, key, tag);
            if let Err(why) = settings::named(key, tag.unwrap_or("default")).and_then(|pick| settings::choose(key, pick)) {
                tracing::warn!("menu: {key}: {why}");
            }
        }
        return renew(s);
    }
    // (By the choice's text, never by its place in this menu's list.)
    let text = to.map_or("default", |i| opt.def.choices[i].text);
    let went = if keep { settings::named(key, text).and_then(|pick| settings::choose(key, pick)) } else { settings::try_out(key, text) };
    if let Err(why) = went {
        tracing::warn!("menu: {key}: {why}");
        s.menu.note = Some(why);
    }
    renew(s);
}

/// The choice of `s` that a text means: by its text or its number; `Some(None)` for `default`.
fn parse(s: &Setting, value: &str) -> Option<Pick> {
    if value.eq_ignore_ascii_case("default") {
        return Some(None);
    }
    let by_number = || value.parse::<f64>().ok().and_then(|n| s.choices.iter().position(|c| (c.value - n).abs() < 1e-4));
    s.choices.iter().position(|c| c.text.eq_ignore_ascii_case(value)).or_else(by_number).map(Some)
}

fn display_choice(target: Target, text: &str) -> String {
    if target == Target::Language {
        return i18n::language_name(text).unwrap_or(text).to_owned();
    }
    let key = match text {
        "off" | "on" | "unlimited" | "low" | "medium" | "high" | "ultra" | "native" | "quality" | "balanced" | "performance" | "boost" | "full" | "auto"
        | "ultra quality" | "ultra performance" | "1 level down" | "2 levels down" => format!("menu.choice.{}", text.replace(' ', "_")),
        _ => return text.to_owned(),
    };
    i18n::lookup(&key).unwrap_or(text).to_owned()
}

/// What stands beside an option of Darner's own: what it does now, where this program can say so.
fn ours_status(target: Target) -> String {
    match target {
        Target::FrameGeneration | Target::FrameGenerator => crate::render::generate::status(),
        Target::UpscalerScale => settings::drawn_status(),
        _ => String::new(),
    }
}

fn menu_path(settings: &Path) -> PathBuf {
    settings.with_file_name("menu_style.ini")
}

/// A row of the menu's own file set from elsewhere (the F10 menu's controller rows), so that the next start
/// begins with it ([`base::begin`]) and this menu shows it too.
pub(crate) fn keep_row(key: &str, value: &str) {
    match STATE.try_lock() {
        Ok(mut s) => match s.as_mut() {
            Some(s) => {
                menu::set_value(s, key, Some(value));
                tracing::info!("settings       menu: {key} = {value} (kept for the next start)");
            }
            None => tracing::info!("settings       menu: {key} not kept, the menu has no file yet"),
        },
        Err(_) => tracing::info!("settings       menu: {key} not kept, the menu is busy"),
    }
}

/// What the menu's own file says of a row.
pub(crate) fn kept_row(key: &str) -> Option<String> {
    STATE.try_lock().ok()?.as_ref().and_then(|s| menu::value(s, key))
}

/// A row of the menu's own file (or beside it) as the F10 menu shows it.
pub(crate) struct Kept {
    pub(crate) label: String,
    pub(crate) about: String,
    pub(crate) values: Vec<String>,
    pub(crate) at: usize,
    /// It cannot be changed here.
    pub(crate) fixed: bool,
    /// It counts at once.
    pub(crate) now: bool,
    /// What there is to say of it beside when it counts.
    pub(crate) note: Option<String>,
}

fn heap_name(mb: u32) -> String {
    if mb < 1024 { format!("{mb} MiB") } else { format!("{} GiB", mb / 1024) }
}

/// `console`, `heap`, or one of [`extra::STARTS`].
pub(crate) fn kept(key: &str) -> Option<Kept> {
    let guard = STATE.try_lock().ok()?;
    let s = guard.as_ref()?;
    let t = |key: &str| i18n::text(key).to_owned();
    match key {
        "console" => Some(Kept {
            label: t("look.console.label"),
            about: t("look.console.about"),
            values: vec!["Series X".into(), "Series S".into()],
            at: usize::from(menu::series_s(s)),
            fixed: menu::console_fixed(),
            now: false,
            note: None,
        }),
        "heap" => {
            let now = extra::asked().or(extra::heap().flatten())?;
            Some(Kept {
                label: t("look.heap.label"),
                about: t("look.heap.about"),
                values: extra::HEAPS.iter().map(|&mb| heap_name(mb)).collect(),
                at: extra::HEAPS.iter().position(|&mb| mb == now).unwrap_or(0),
                fixed: false,
                now: false,
                note: Some(t("look.heap.admin")),
            })
        }
        _ => {
            let i = extra::start(key)?;
            if lighting::locked(key) || extra::not_in_build(key).is_some() || advanced::waiting(i) {
                return None;
            }
            Some(Kept {
                label: t(&format!("look.start.{key}.label")),
                about: t(&format!("look.start.{key}.about")),
                values: extra::values(i).iter().map(|v| extra::name(v.1).to_owned()).collect(),
                at: extra::shown(s, i),
                fixed: extra::fixed(i),
                now: extra::live_row(key),
                note: None,
            })
        }
    }
}

/// The player chose the value `to` of a row of [`kept`]. What there is to say of it.
pub(crate) fn set_kept(key: &str, to: usize) -> Option<String> {
    let mut guard = STATE.try_lock().ok()?;
    let s = guard.as_mut()?;
    match key {
        "console" => {
            if !menu::console_fixed() && usize::from(menu::series_s(s)) != to {
                menu::switch_console(s);
            }
        }
        "heap" => {
            let mb = *extra::HEAPS.get(to)?;
            if extra::asked().or(extra::heap().flatten()) != Some(mb) && !extra::set_heap(mb) {
                return Some(i18n::text("look.heap.refused").to_owned());
            }
        }
        _ => {
            let i = extra::start(key)?;
            if to < extra::values(i).len() && !extra::fixed(i) {
                extra::set(s, i, to);
            }
        }
    }
    None
}

pub(crate) const EXPORTED: &str = share::FILE_NAME;

/// The settings written to a file for another player, or the window to choose such a file. What there is to say of it.
pub(crate) fn shared(export: bool) -> Option<String> {
    let guard = STATE.try_lock().ok()?;
    let s = guard.as_ref()?;
    Some(if export { share::export(s) } else { share::start_import(s) })
}

/// What came of the window of [`shared`], once it has closed.
pub(crate) fn brought() -> Option<String> {
    let mut guard = STATE.try_lock().ok()?;
    let s = guard.as_mut()?;
    share::take_picked().map(|result| share::finish_pick(s, result))
}

/// The game ends and begins again, with what waits for that.
pub(crate) fn restart() -> bool {
    extra::restart()
}

/// A file's text, in whatever way an editor wrote it.
fn read_text(path: &Path) -> std::io::Result<String> {
    let text = base::modules::gameinput::mouse::decode_controls(&std::fs::read(path)?);
    Ok(text.strip_prefix('\u{feff}').map_or(text.clone(), str::to_owned))
}

/// The menu's own file as key and value.
fn menu_values(settings: &Path) -> std::collections::BTreeMap<String, String> {
    let text = read_text(&menu_path(settings)).unwrap_or_default();
    let pairs = text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()));
    pairs.filter(|(k, v)| !k.is_empty() && !v.is_empty()).collect()
}

fn menu_value(settings: &Path, key: &str) -> Option<String> {
    menu_values(settings).remove(key)
}

/// Keys of the settings file that are no option of the menu.
const LAYER_KEYS: &[&str] = &["pipeline_cache_dir", "keep_graphics_pipelines", "pad_menu", "pad_menu_chord"];

/// Writes a file's text, through a new one put in its place.
/// The settings' file as it is now, before the menu puts lines of its own into it: `crate::settings` writes it too. `false`: it could not be read, and
/// must not be written over.
fn file_again(s: &mut State) -> bool {
    match read_text(&s.path) {
        Ok(text) => s.file = file::File::parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            tracing::warn!("menu: {} cannot be read, so nothing is written into it: {e}", s.path.display());
            s.menu.note = Some(i18n::format("look.padbind.not_saved", &[&e]));
            return false;
        }
    }
    true
}

fn save(path: &Path, text: &str) -> std::io::Result<()> {
    let new = path.with_extension("ini.new");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, path)
}

#[cfg(test)]
pub(super) mod tests;
