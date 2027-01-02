// SPDX-License-Identifier: GPL-3.0-or-later
// Original work Copyright (C) larpcity/larp contributors (GNU GPL v3.0).
// Modifications Copyright (C) 2026 Moriz Brasco (AMER — https://github.com/MorizBrasco/amer).
// Changed for Potato, 2026-12-24: Potato's own pages, with resume, restart and quit; left and right
// change a value; the mouse; the drawing is in `super::draw`.
//! Potato's menu (F10): which page and section a row is in, what a press does to it, and what the
//! picture shows of it all. The options, their values and what changing them does are the menu's
//! (`super::menu`), the drawing is `super::draw`'s.

use std::sync::Mutex;

use larp_game::settings::{Page, When};

use crate::modules::gameinput::mouse;

use super::State;
use super::draw::{self, Control, Hit, Icon, Line, Look, Question, View, Words};
use super::menu::{self, BACK, CONFIRM, DOWN, LEFT, NEXT_PAGE, PREV_PAGE, RESET, RESET_ALL, RIGHT, UP};

/// Where the cursor is in the new look.
#[derive(Default)]
pub(super) struct Place {
    tab: usize,
    /// Per tab: the row picked (an index into the tab's rows).
    row: Vec<usize>,
    /// The question asked over the menu.
    ask: Option<Ask>,
    /// Choosing a value of the row from its list (Enter opened it): the
    /// value the cursor is on.
    pub(super) choosing: Option<usize>,
    /// The last input came from a pad: its buttons are shown at the foot.
    pub(super) pad: bool,
}

/// What the menu asks before it does it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ask {
    /// The page's options back to their defaults.
    Reset,
    Restart,
    Quit,
}

/// A row of a tab: an option (an index into the state's) or the menu's style.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Item {
    Opt(usize),
    /// Closes the menu.
    Resume,
    /// Ends the game.
    Quit,
    Style,
    Console,
    See,
    /// The size of the new look's text.
    Text,
    /// NVIDIA's shader heap.
    Heap,
    /// One of `super::extra::STARTS`.
    Start(usize),
    /// Writes every F10 setting to a shareable `.ini` (`super::share`).
    Export,
    /// Reads such a file, chosen in a dialog, and applies it.
    Import,
    /// Starts the game again.
    Restart,
    /// Keyboard driving (takes effect after a restart).
    KeyboardDriving,
}

struct Section {
    title: &'static str,
    items: Vec<Item>,
}

struct Tab {
    name: &'static str,
    icon: Icon,
    sections: Vec<Section>,
}

/// A page: its name's key, its picture, and its sections, each with its rows' keys.
type Page_ = (&'static str, Icon, &'static [(&'static str, &'static [&'static str])]);

/// The options' places. A key that is not an option is passed over; `*` is one of the menu's own
/// rows and `+` one of `super::extra::STARTS`. An option may be on two pages.
const LAYOUT: &[Page_] = &[
    (
        "look.tab.game",
        Icon::Play,
        &[
            ("look.section.game", &["*resume", "*restart", "*quit"]),
            ("look.section.quick", &["frame_generation", "+panel_shown", "rain_fix", "first_person", "color_filter"]),
        ],
    ),
    (
        "look.tab.display",
        Icon::Screen,
        &[
            ("look.section.output", &["*console", "+display_mode", "+stretch", "resolution", "frame_rate", "sync_interval"]),
        ],
    ),
    (
        "look.tab.picture",
        Icon::Picture,
        &[
            (
                "look.section.image",
                &["gamma", "exposure", "color_temperature", "yellow_filter", "shadow_lift", "dark_edges", "color_filter", "color_filter_strength", "filter_vibrance", "filter_contrast", "filter_sharpen"],
            ),
            (
                "look.section.blur",
                &[
                    "depth_of_field",
                    "distance_blur",
                    "distance_haze",
                    "motion_blur",
                    "motion_blur_limit",
                    "motion_blur_scale",
                    "film_grain",
                    "chromatic_aberration",
                    "vignette",
                    "lens_flares",
                    "light_glow",
                    "heat_haze",
                ],
            ),
        ],
    ),
    (
        "look.tab.speed",
        Icon::Bolt,
        &[
            (
                "look.section.upscaler",
                &["upscaler", "scaling_mode", "upscaler_mode", "upscaler_sharpening", "ray_reconstruction", "rr_preset"],
            ),
            ("look.section.generation", &["frame_generation", "frame_generator", "+fg_backend", "+mfg_unlocker"]),
            ("look.section.latency", &["reflex"]),
            ("look.section.preset", &["+graphics_preset"]),
        ],
    ),
    (
        "look.tab.world",
        Icon::Drop,
        &[
            ("look.section.weather", &["weather", "rain_fix"]),
            ("look.section.detail", &["texture_detail", "crowd_density", "traffic_density", "taa"]),
        ],
    ),
    (
        "look.tab.controls",
        Icon::Pad,
        &[
            ("look.section.mouse", &["+sensitivity", "+invert_y", "+wheel_invert"]),
            ("look.section.camera", &["first_person", "first_person_fov", "fov_on_foot", "fov_in_vehicle", "third_person_fov", "+vehicle_auto_center"]),
            ("look.section.vehicle", &["*keyboard_driving"]),
            ("look.section.pad", &["+controls", "+prompts", "+ds_triggers", "+ds_trigger_strength", "+ds_lightbar", "+ds_haptics", "+haptics_gain", "+ds_speaker"]),
        ],
    ),
    (
        "look.tab.hud",
        Icon::Bars,
        &[
            (
                "look.section.panels",
                &["+panel_shown", "+perf_overlay", "+panel_corner", "+panel_scale", "+panel_opacity", "+panel_color", "+panel_small_detail"],
            ),
            ("look.section.menu", &["*see", "*text", "language"]),
            ("look.section.share", &["*export", "*import"]),
        ],
    ),
    (
        "look.tab.memory",
        Icon::Chip,
        &[("look.section.memory", &["+stream_budget", "+card_budget", "*heap", "nvapi_cvv", "+advisor"])],
    ),
];

/// The sections of the title's own graphics values, and which one a key is in.
const UNTESTED_TABS: [&str; 4] = ["look.tab.quality", "look.tab.shadows", "look.tab.textures", "look.tab.water"];

/// The title keeps these values and never looks at them, so the menu does not offer them (the file still takes them).
const IDLE: [&str; 4] = ["desired_fps", "graphics_quality_preset", "texture_quality", "sharpen_intensity"];

fn untested_tab(key: &str) -> usize {
    if key.contains("shadow") || key.starts_with("rt_") {
        1
    } else if key.starts_with("water") || key.starts_with("volumetrics") {
        3
    } else if key.starts_with("tex_")
        || key.contains("lod")
        || key.contains("texture")
        || key.contains("mip")
        || key.contains("cull")
        || key.contains("decoration")
        || key == "object_detail_distance"
    {
        2
    } else {
        0
    }
}

/// The tabs with the options there are, every option in one of them.
fn tabs(s: &State) -> Vec<Tab> {
    let find = |key: &str| s.opts.iter().position(|o| o.def.key == key);
    let mut placed = vec![false; s.opts.len()];
    let mut tabs: Vec<Tab> = LAYOUT
        .iter()
        .map(|(name, icon, sections)| Tab {
            name,
            icon: *icon,
            sections: sections
                .iter()
                .map(|(title, keys)| Section {
                    title,
                    items: keys
                        .iter()
                        .filter_map(|&k| {
                            if k == "*style" {
                                return Some(Item::Style);
                            }
                            if k == "*see" {
                                return Some(Item::See);
                            }
                            if k == "*text" {
                                return Some(Item::Text);
                            }
                            if k == "*resume" {
                                return Some(Item::Resume);
                            }
                            if k == "*quit" {
                                return Some(Item::Quit);
                            }
                            if k == "*heap" {
                                return Some(Item::Heap);
                            }
                            if k == "*restart" {
                                return Some(Item::Restart);
                            }
                            if k == "*export" {
                                return Some(Item::Export);
                            }
                            if k == "*import" {
                                return Some(Item::Import);
                            }
                            if k == "*keyboard_driving" {
                                return Some(Item::KeyboardDriving);
                            }
                            if let Some(key) = k.strip_prefix('+') {
                                return super::extra::start(key).map(Item::Start);
                            }
                            if k == "*console" {
                                return Some(Item::Console);
                            }
                            let o = find(k).filter(|&o| s.opts[o].def.page == Page::Picture)?;
                            placed[o] = true;
                            Some(Item::Opt(o))
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    // Tested options this layout does not name: under "Other" with the display's.
    let other: Vec<Item> = (0..s.opts.len())
        .filter(|&o| !placed[o] && s.opts[o].def.page == Page::Picture)
        .map(Item::Opt)
        .collect();
    tabs[1].sections.push(Section { title: "look.section.other", items: other });
    let sections: Vec<Section> = UNTESTED_TABS
        .iter()
        .enumerate()
        .map(|(n, title)| Section {
            title,
            items: (0..s.opts.len())
                .filter(|&o| s.opts[o].def.page == Page::Untested && !IDLE.contains(&s.opts[o].def.key) && untested_tab(s.opts[o].def.key) == n)
                .map(Item::Opt)
                .collect(),
        })
        .collect();
    tabs.push(Tab { name: "look.tab.advanced", icon: Icon::Sliders, sections });
    for t in &mut tabs {
        t.sections.retain(|s| !s.items.is_empty());
    }
    tabs.retain(|t| !t.sections.is_empty());
    tabs
}

fn rows(tab: &Tab) -> Vec<Item> {
    tab.sections.iter().flat_map(|s| s.items.iter().copied()).collect()
}

pub(super) fn t(key: &str) -> &str {
    larp_core::i18n::text(key)
}

/// How many values a row has and the index of the one it has, in the order
/// the help lists them; none for a row whose value is not chosen here.
fn values_of(s: &State, item: &Item) -> Option<(usize, usize)> {
    match *item {
        Item::Opt(o) if s.opts[o].env.is_none() => Some((s.opts[o].def.choices.len() + 1, menu::index(s.opts[o].wanted))),
        Item::Style => Some((2, usize::from(menu::classic(s)))),
        Item::Text => Some((TEXTS.len(), TEXTS.iter().position(|t| t.0 == text_size(s).0).unwrap_or(0))),
        Item::Heap => {
            let now = super::extra::asked().or(super::extra::heap().flatten());
            Some((super::extra::HEAPS.len(), super::extra::HEAPS.iter().position(|&mb| Some(mb) == now).unwrap_or(0)))
        }
        Item::Start(i) if !super::extra::fixed(i) => Some((super::extra::STARTS[i].values.len(), super::extra::current(s, i))),
        Item::See => Some((menu::SEES.len(), menu::SEES.iter().position(|&v| v == menu::see(s)).unwrap_or(0))),
        Item::Console if !menu::console_fixed() => Some((2, usize::from(menu::series_s(s)))),
        Item::KeyboardDriving => Some((2, usize::from(mouse::keyboard_driving_wanted()))),
        _ => None,
    }
}

/// The row given its value `to`, an index as [`values_of`] counts.
fn set_to(s: &mut State, item: Item, to: usize) {
    match item {
        Item::Opt(o) => {
            if menu::index(s.opts[o].wanted) != to {
                menu::change(s, o, menu::pick(to));
            }
        }
        Item::Style => {
            if (to == 1) != menu::classic(s) {
                menu::switch_style(s);
            }
        }
        Item::Text => menu::set_value(s, "text", (to != 0).then_some(TEXTS[to].0)),
        Item::Heap => {
            let mb = super::extra::HEAPS[to];
            let now = super::extra::asked().or(super::extra::heap().flatten());
            if Some(mb) != now && !super::extra::set_heap(mb) {
                s.menu.note = Some(t("look.heap.refused").to_owned());
            }
        }
        Item::Start(i) => {
            if super::extra::current(s, i) != to {
                super::extra::set(s, i, to);
            }
        }
        Item::See => menu::set_see(s, menu::SEES[to]),
        Item::Console => {
            if (to == 1) != menu::series_s(s) {
                menu::switch_console(s);
            }
        }
        Item::KeyboardDriving => menu::set_keyboard_driving(s, to != 0),
        Item::Resume | Item::Quit | Item::Restart | Item::Export | Item::Import => {}
    }
}

/// The new look's share of a press: `act`, the actions pressed or repeating.
pub(super) fn act_on(s: &mut State, act: u32) {
    let tabs = tabs(s);
    let n = tabs.len();
    s.menu.look.row.resize(n, 0);
    s.menu.look.tab = s.menu.look.tab.min(n - 1);
    let tab = s.menu.look.tab;
    let list = rows(&tabs[tab]);
    let at = s.menu.look.row[tab].min(list.len().saturating_sub(1));
    s.menu.note = None;
    // A question: yes or no, nothing else.
    if let Some(ask) = s.menu.look.ask {
        if act & CONFIRM != 0 {
            s.menu.look.ask = None;
            match ask {
                Ask::Reset => {
                    for item in &list {
                        if let Item::Opt(o) = *item
                            && s.opts[o].env.is_none()
                        {
                            menu::change(s, o, None);
                        }
                    }
                }
                Ask::Restart => {
                    menu::close(s);
                    super::extra::restart();
                }
                Ask::Quit => {
                    menu::close(s);
                    super::extra::quit();
                }
            }
        } else if act & BACK != 0 {
            s.menu.look.ask = None;
        }
        return;
    }
    // Choosing from the row's list: up and down move, Enter takes, back leaves.
    if let Some(k) = s.menu.look.choosing {
        let Some((n, _)) = list.get(at).and_then(|i| values_of(s, i)) else {
            s.menu.look.choosing = None;
            return;
        };
        if act & UP != 0 {
            s.menu.look.choosing = Some((k + n - 1) % n);
        } else if act & DOWN != 0 {
            s.menu.look.choosing = Some((k + 1) % n);
        } else if act & CONFIRM != 0 {
            s.menu.look.choosing = None;
            set_to(s, list[at], k);
        } else if act & BACK != 0 {
            s.menu.look.choosing = None;
        }
        return;
    }
    if act & UP != 0 {
        s.menu.look.row[tab] = (at + list.len() - 1) % list.len();
    } else if act & DOWN != 0 {
        s.menu.look.row[tab] = (at + 1) % list.len();
    } else if act & PREV_PAGE != 0 {
        s.menu.look.tab = (tab + n - 1) % n;
    } else if act & NEXT_PAGE != 0 {
        s.menu.look.tab = (tab + 1) % n;
    } else if act & RESET_ALL != 0 {
        if list.iter().any(|i| matches!(i, Item::Opt(o) if s.opts[*o].env.is_none())) {
            s.menu.look.ask = Some(Ask::Reset);
        }
    } else if act & (LEFT | RIGHT) != 0 {
        step(s, list.get(at).copied(), act & RIGHT != 0);
    } else if act & CONFIRM != 0
        && let Some((n, now)) = list.get(at).and_then(|i| values_of(s, i))
        && n > 2
    {
        s.menu.look.choosing = Some(now);
    } else if act & (CONFIRM | RESET) != 0 {
        match list.get(at) {
            Some(Item::Resume) => {
                if act & CONFIRM != 0 {
                    menu::close(s);
                }
            }
            Some(Item::Quit) => {
                if act & CONFIRM != 0 {
                    s.menu.look.ask = Some(Ask::Quit);
                }
            }
            Some(Item::Export) => {
                if act & CONFIRM != 0 {
                    s.menu.note = Some(super::share::export(s));
                }
            }
            Some(Item::Import) => {
                if act & CONFIRM != 0 {
                    s.menu.note = Some(super::share::start_import(s));
                }
            }
            Some(Item::Restart) => {
                if act & CONFIRM != 0 {
                    s.menu.look.ask = Some(Ask::Restart);
                }
            }
            Some(Item::Style) => {
                if act & RESET == 0 || menu::classic(s) {
                    menu::switch_style(s);
                }
            }
            Some(Item::Text) => {
                let now = TEXTS.iter().position(|t| t.0 == text_size(s).0).unwrap_or(0);
                let n = TEXTS.len();
                let to = if act & RESET != 0 { 0 } else { (now + 1) % n };
                menu::set_value(s, "text", (to != 0).then_some(TEXTS[to].0));
            }
            Some(Item::Heap) => {
                if act & RESET == 0 {
                    let now = super::extra::asked().or(super::extra::heap().flatten());
                    let to = if matches!(now, Some(1024 | 2048)) { 2048 } else { 1024 };
                    if Some(to) != now && !super::extra::set_heap(to) {
                        s.menu.note = Some(t("look.heap.refused").to_owned());
                    }
                }
            }
            Some(&Item::Start(i)) if super::extra::STARTS[i].key == "graphics_preset" => {
                if act & CONFIRM != 0 {
                    super::extra::toggle_performance_preset(s);
                } else {
                    super::extra::restore_performance_preset(s);
                }
            }
            Some(&Item::Start(i)) if super::extra::fixed(i) => {
                s.menu.note = Some(t("look.start.fixed").to_owned());
            }
            Some(&Item::Start(i)) => {
                let n = super::extra::STARTS[i].values.len();
                let now = super::extra::current(s, i);
                let to = if act & RESET != 0 { super::extra::default_at(i) } else { (now + 1) % n };
                super::extra::set(s, i, to);
            }
            Some(Item::See) => {
                let now = menu::SEES.iter().position(|&v| v == menu::see(s)).unwrap_or(2);
                let count = menu::SEES.len();
                let to = if act & RESET != 0 {
                    menu::SEE_DEFAULT
                } else {
                    menu::SEES[(now + 1) % count]
                };
                menu::set_see(s, to);
            }
            Some(Item::Console) if menu::console_fixed() => {
                s.menu.note = Some(t("look.console.cli").to_owned());
            }
            Some(Item::Console) => {
                if act & RESET == 0 || menu::series_s(s) {
                    menu::switch_console(s);
                }
            }
            Some(Item::KeyboardDriving) => {
                let now = usize::from(mouse::keyboard_driving_wanted());
                let to = if act & RESET != 0 { 0 } else { 1 - now };
                if to != now {
                    menu::set_keyboard_driving(s, to != 0);
                }
            }
            Some(&Item::Opt(o)) => match s.opts[o].def.env.filter(|_| s.opts[o].env.is_some()) {
                Some(var) => s.menu.note = Some(larp_core::i18n::format("menu.note.fixed_by_env", &[&var])),
                None if act & RESET != 0 => menu::change(s, o, None),
                None => {
                    let count = s.opts[o].def.choices.len() + 1;
                    let now = menu::index(s.opts[o].wanted);
                    menu::change(s, o, menu::pick((now + 1) % count));
                }
            },
            None => {}
        }
    } else if act & BACK != 0 {
        menu::close(s);
    }
}

/// The row's value one to the left or the right of the one it has, round at the ends.
fn step(s: &mut State, item: Option<Item>, right: bool) {
    let Some(item) = item else { return };
    match item {
        // (Windows asks for each change of it: Enter only.)
        Item::Heap => return,
        Item::Start(i) if super::extra::STARTS[i].key == "graphics_preset" => {
            if right {
                super::extra::apply_performance_preset(s);
            } else {
                super::extra::restore_performance_preset(s);
            }
            return;
        }
        Item::Start(i) if super::extra::fixed(i) => s.menu.note = Some(t("look.start.fixed").to_owned()),
        Item::Console if menu::console_fixed() => s.menu.note = Some(t("look.console.cli").to_owned()),
        Item::Opt(o) if s.opts[o].env.is_some() => s.menu.note = Some(t("look.start.fixed").to_owned()),
        _ => {}
    }
    if let Some((n, now)) = values_of(s, &item) {
        set_to(s, item, if right { (now + 1) % n } else { (now + n - 1) % n });
    }
}

// ------------------------------------------------------------------ the mouse

/// What the mouse did over the open menu, at a point of the output (0 to 1).
#[derive(Clone, Copy, Debug)]
pub enum Pointer {
    Move(f32, f32),
    Press(f32, f32),
    /// The right button: as Escape.
    Back,
    /// Notches up (above 0) or down.
    Wheel(i32),
}

/// Kept by the window's thread, which must not wait for the menu's lock, and taken at the next poll.
static POINTER: Mutex<Vec<Pointer>> = Mutex::new(Vec::new());

pub fn pointer(what: Pointer) {
    let mut kept = POINTER.lock().unwrap_or_else(|e| e.into_inner());
    if let (Pointer::Move(..), Some(Pointer::Move(..))) = (what, kept.last()) {
        kept.pop();
    }
    if kept.len() < 64 {
        kept.push(what);
    }
}

/// Forgets what the mouse did (the menu opens or closes).
pub(super) fn forget_pointer() {
    POINTER.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Does what the mouse asked since the last poll; whether the menu changed.
pub(super) fn act_on_pointer(s: &mut State) -> bool {
    let done = std::mem::take(&mut *POINTER.lock().unwrap_or_else(|e| e.into_inner()));
    if done.is_empty() {
        return false;
    }
    // (Every tab's row is there from the first click on, not only from the first key: a click on
    // any row was taken for one on the first, which closes the menu.)
    let n = tabs(s).len();
    s.menu.look.row.resize(n, 0);
    let mut changed = false;
    for what in done {
        let tab = s.menu.look.tab;
        let plain = s.menu.look.ask.is_none() && s.menu.look.choosing.is_none();
        match what {
            Pointer::Move(x, y) => {
                let row = match draw::at(x, y) {
                    Some(Hit::Row(n) | Hit::Less(n) | Hit::More(n)) if plain => n,
                    _ => continue,
                };
                if s.menu.look.row.get(tab).is_some_and(|&now| now != row) {
                    s.menu.look.row[tab] = row;
                    s.menu.look.pad = false;
                    changed = true;
                }
            }
            Pointer::Wheel(n) => {
                for _ in 0..n.unsigned_abs().min(5) {
                    if s.menu.look.ask.is_none() {
                        act_on(s, if n > 0 { UP } else { DOWN });
                        changed = true;
                    }
                }
            }
            Pointer::Back => {
                act_on(s, BACK);
                changed = true;
            }
            Pointer::Press(x, y) => {
                let Some(hit) = draw::at(x, y) else { continue };
                s.menu.look.pad = false;
                changed = true;
                match hit {
                    Hit::Yes => act_on(s, CONFIRM),
                    Hit::No => act_on(s, BACK),
                    Hit::Tab(i) => {
                        s.menu.look.choosing = None;
                        s.menu.look.tab = i;
                    }
                    Hit::Value(i) => {
                        s.menu.look.choosing = None;
                        let list = rows(&tabs(s)[tab]);
                        let at = s.menu.look.row.get(tab).copied().unwrap_or(0);
                        if let Some(&item) = list.get(at)
                            && values_of(s, &item).is_some_and(|(n, now)| i < n && i != now)
                        {
                            s.menu.note = None;
                            set_to(s, item, i);
                        }
                    }
                    Hit::Row(n) | Hit::Less(n) | Hit::More(n) => {
                        s.menu.look.choosing = None;
                        if let Some(row) = s.menu.look.row.get_mut(tab) {
                            *row = n;
                        }
                        act_on(
                            s,
                            match hit {
                                Hit::Less(_) => LEFT,
                                Hit::More(_) => RIGHT,
                                _ => CONFIRM,
                            },
                        );
                    }
                }
            }
        }
        if !menu::is_open() {
            break;
        }
    }
    changed
}

/// The sizes of the new look's text: kept value, message key, scale (as Darner's).
const TEXTS: [(&str, &str, f32); 4] =
    [("small", "look.text.small", 1.0), ("medium", "look.text.medium", 1.12), ("large", "look.text.large", 1.25), ("xlarge", "look.text.xlarge", 1.4)];

fn text_size(s: &State) -> (&'static str, &'static str, f32) {
    let kept = menu::value(s, "text");
    TEXTS.iter().copied().find(|t| Some(t.0) == kept.as_deref()).unwrap_or(TEXTS[0])
}

/// The text size kept in the menu's file, by its name (`small` when none).
pub(super) fn text_name(s: &State) -> &'static str {
    text_size(s).0
}

/// The names of the text sizes, the default first.
pub(super) fn text_names() -> Vec<&'static str> {
    TEXTS.iter().map(|t| t.0).collect()
}

fn heap_name(mb: Option<u32>) -> String {
    match mb {
        Some(mb) => format!("{mb} MiB"),
        None => format!("512 MiB ({})", t("look.heap.driver_default")),
    }
}

fn console_name(series_s: bool) -> &'static str {
    if series_s { "Xbox Series S" } else { "Xbox Series X" }
}

/// A value's first letter made a capital, or the name written as its makers do.
fn capital(text: &str) -> String {
    for (plain, name) in [("dlss", "DLSS"), ("fsr", "FSR"), ("mvfg", "MVFG"), ("ditto", "DittoSR"), ("xess", "XeSS"), ("dittosr", "DittoSR")] {
        if text == plain {
            return name.to_owned();
        }
    }
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// One of the menu's own actions as a row.
fn action(label: &str, value: String, icon: Icon, look: Look) -> Line {
    Line::Row { label: t(label).to_owned(), value, values: Vec::new(), control: Control::Action(icon, look), dim: false, pending: false }
}

/// Whether XeSS frame generation is asked for and not running, or the other way round: its swap
/// chain is made at the start.
fn xess_waits(s: &State) -> bool {
    let text = |key: &str| {
        let opt = s.opts.iter().find(|o| o.def.key == key)?;
        opt.wanted.map(|i| opt.def.choices[i].text)
    };
    let asked = text("frame_generator") == Some("xess") && text("frame_generation").is_some_and(|t| t != "off");
    s.live && asked != larp_gpu::xefg::on()
}

/// How many options wait for a restart.
fn waiting(s: &State) -> usize {
    let opts = s.opts.iter().filter(|o| o.env.is_none() && o.wanted != o.running && matches!(o.when(s.live), When::Start(_))).count();
    let console = !menu::console_fixed() && menu::series_s(s) != (crate::console::current() == crate::console::Console::SeriesS);
    let driving = mouse::keyboard_driving_wanted() != crate::vehicle::keyboard_driving();
    opts + usize::from(console) + usize::from(driving) + usize::from(xess_waits(s))
}

fn question(s: &State, ask: Ask) -> Question {
    let saved = super::extra::last_save(&s.path).map_or_else(
        || t("look.save.none").to_owned(),
        |minutes| if minutes == 0 { t("look.save.now").to_owned() } else { larp_core::i18n::format("look.save.ago", &[&minutes]) },
    );
    let (title, text, yes, danger) = match ask {
        Ask::Reset => ("look.reset.title", t("look.reset.text").to_owned(), "look.reset.yes", false),
        Ask::Restart => ("look.restart.title", format!("{} {saved}", t("look.restart.text")), "look.restart.value", false),
        Ask::Quit => ("look.quit.title", format!("{} {saved}", t("look.quit.text")), "look.quit.value", true),
    };
    Question { title: t(title).to_owned(), text, yes: t(yes).to_owned(), no: t("look.reset.no").to_owned(), danger }
}

fn view(s: &State) -> View {
    let tabs = tabs(s);
    let tab = s.menu.look.tab.min(tabs.len() - 1);
    let list = rows(&tabs[tab]);
    let at = s.menu.look.row.get(tab).copied().unwrap_or(0).min(list.len().saturating_sub(1));
    let style_words = [t("look.menu_style.new").to_owned(), t("look.menu_style.classic").to_owned()];
    let console_words = [console_name(false).to_owned(), console_name(true).to_owned()];
    let mut lines = Vec::new();
    let mut picked = 0;
    let mut n = 0;
    for section in &tabs[tab].sections {
        lines.push(Line::Heading(t(section.title).to_owned()));
        for item in &section.items {
            if n == at {
                picked = lines.len();
            }
            n += 1;
            lines.push(match *item {
                Item::Style => Line::Row {
                    label: t("look.menu_style.label").to_owned(),
                    value: style_words[usize::from(menu::classic(s))].clone(),
                    values: style_words.to_vec(),
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Resume => action("look.resume.label", String::new(), Icon::Play, Look::Main),
                Item::Quit => action("look.quit.label", String::new(), Icon::Power, Look::Danger),
                Item::Restart => action(
                    "look.restart.label",
                    match waiting(s) {
                        0 => String::new(),
                        1 => t("look.waiting.one").to_owned(),
                        n => larp_core::i18n::format("look.waiting.many", &[&n]),
                    },
                    Icon::Again,
                    Look::Plain,
                ),
                Item::Export => action("look.share.export.label", t("look.share.export.value").to_owned(), Icon::Out, Look::Plain),
                Item::Import => action("look.share.import.label", t("look.share.import.value").to_owned(), Icon::In, Look::Plain),
                Item::KeyboardDriving => {
                    let on = mouse::keyboard_driving_wanted();
                    let pending = on != crate::vehicle::keyboard_driving();
                    Line::Row {
                        label: t("controls.keyboard_driving.label").to_owned(),
                        value: t(if on { "menu.choice.on" } else { "menu.choice.off" }).to_owned(),
                        values: vec![t("menu.choice.off").to_owned(), t("menu.choice.on").to_owned()],
                        control: Control::Switch(on),
                        dim: false,
                        pending,
                    }
                }
                Item::Text => Line::Row {
                    label: t("look.text.label").to_owned(),
                    value: t(text_size(s).1).to_owned(),
                    values: TEXTS.iter().map(|x| t(x.1).to_owned()).collect(),
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Heap => {
                    let read = super::extra::heap();
                    let pending = super::extra::asked().is_some_and(|a| Some(Some(a)) != read);
                    let shown = super::extra::asked().map(Some).or(read);
                    Line::Row {
                        label: t("look.heap.label").to_owned(),
                        value: shown.map_or_else(|| t("look.heap.unknown").to_owned(), heap_name),
                        values: super::extra::HEAPS.iter().map(|&mb| heap_name(Some(mb))).collect(),
                        control: Control::Choice,
                        dim: read.is_none(),
                        pending,
                    }
                }
                Item::Start(i) => {
                    let o = &super::extra::STARTS[i];
                    let at = super::extra::current(s, i);
                    let fixed = super::extra::fixed(i);
                    let values: Vec<String> = o.values.iter().map(|v| super::extra::name(v.1).to_owned()).collect();
                    let off_on = o.values.len() == 2 && o.values.iter().all(|v| v.1.starts_with("menu.choice.o"));
                    Line::Row {
                        label: t(&format!("look.start.{}.label", o.key)).to_owned(),
                        value: values[at].clone(),
                        control: if off_on { Control::Switch(o.values[at].1 == "menu.choice.on") } else { Control::Choice },
                        values,
                        dim: fixed,
                        pending: false,
                    }
                }
                Item::See => Line::Row {
                    label: t("look.see.label").to_owned(),
                    value: format!("{} %", menu::see(s)),
                    values: menu::SEES.iter().map(|v| format!("{v} %")).collect(),
                    control: Control::Choice,
                    dim: false,
                    pending: false,
                },
                Item::Console => {
                    let chosen = menu::series_s(s);
                    let running = crate::console::current() == crate::console::Console::SeriesS;
                    let pending = !menu::console_fixed() && chosen != running;
                    Line::Row {
                        label: t("look.console.label").to_owned(),
                        value: console_words[usize::from(chosen)].clone(),
                        values: console_words.to_vec(),
                        control: Control::Choice,
                        dim: menu::console_fixed(),
                        pending,
                    }
                }
                Item::Opt(o) => {
                    let opt = &s.opts[o];
                    let label = menu::setting_label(opt.def).to_owned();
                    match &opt.env {
                        Some((text, _)) => Line::Row {
                            label,
                            value: text.clone(),
                            values: vec![text.clone()],
                            control: Control::Choice,
                            dim: true,
                            pending: false,
                        },
                        None => {
                            let values: Vec<String> = std::iter::once(opt.display_text(None))
                                .chain((0..opt.def.choices.len()).map(|i| opt.display_text(Some(i))))
                                .collect();
                            let texts: Vec<&str> = opt.def.choices.iter().map(|c| c.text).collect();
                            // (A switch the file says nothing of stands as Potato has it by default, if it says.)
                            let control = match (opt.wanted, opt.def.target.layer_default()) {
                                (Some(i), _) if texts == ["off", "on"] => Control::Switch(i == 1),
                                (None, Some(word @ ("on" | "off"))) if texts == ["off", "on"] => Control::Switch(word == "on"),
                                _ => Control::Choice,
                            };
                            let pending = opt.wanted != opt.running && matches!(opt.when(s.live), When::Start(_));
                                    let values: Vec<String> = values.into_iter().enumerate().map(|(j, v)| with_size(s, opt, j.checked_sub(1), v)).collect();
                            let value = with_size(s, opt, opt.wanted, opt.display_text(opt.wanted));
                            Line::Row { label, value, values, control, dim: unused(s, opt), pending }
                        }
                    }
                }
            });
        }
    }
    let (help_title, help_text, options, notes) = match list.get(at) {
        Some(Item::Style) => (
            t("look.menu_style.label").to_owned(),
            t("look.menu_style.about").to_owned(),
            vec![(style_words[0].clone(), !menu::classic(s)), (style_words[1].clone(), menu::classic(s))],
            Vec::new(),
        ),
        Some(Item::Resume) => (t("look.resume.label").to_owned(), t("look.resume.about").to_owned(), Vec::new(), Vec::new()),
        Some(Item::Quit) => (t("look.quit.label").to_owned(), t("look.quit.about").to_owned(), Vec::new(), Vec::new()),
        Some(Item::Export) => (
            t("look.share.export.label").to_owned(),
            larp_core::i18n::format("look.share.export.about", &[&super::share::FILE_NAME]),
            Vec::new(),
            vec![t("look.share.effect").to_owned()],
        ),
        Some(Item::Import) => (
            t("look.share.import.label").to_owned(),
            t("look.share.import.about").to_owned(),
            Vec::new(),
            vec![t("look.share.effect").to_owned()],
        ),
        Some(Item::Restart) => (
            t("look.restart.label").to_owned(),
            t("look.restart.about").to_owned(),
            Vec::new(),
            Vec::new(),
        ),
        Some(Item::KeyboardDriving) => (
            t("controls.keyboard_driving.label").to_owned(),
            t("controls.about.keyboard_driving").to_owned(),
            vec![
                (t("menu.choice.off").to_owned(), !mouse::keyboard_driving_wanted()),
                (t("menu.choice.on").to_owned(), mouse::keyboard_driving_wanted()),
            ],
            Vec::new(),
        ),
        Some(Item::Text) => (
            t("look.text.label").to_owned(),
            t("look.text.about").to_owned(),
            TEXTS.iter().map(|x| (t(x.1).to_owned(), x.0 == text_size(s).0)).collect(),
            Vec::new(),
        ),
        Some(Item::Heap) => {
            let read = super::extra::heap();
            let mut notes = vec![t("look.heap.admin").to_owned()];
            if read.is_none() {
                notes.push(t("look.heap.unknown").to_owned());
            }
            if let Some(a) = super::extra::asked() {
                notes.push(format!("\t{}", larp_core::i18n::format("look.heap.asked", &[&heap_name(Some(a))])));
            }
            (
                t("look.heap.label").to_owned(),
                t("look.heap.about").to_owned(),
                super::extra::HEAPS.iter().map(|&mb| (heap_name(Some(mb)), read == Some(Some(mb)))).collect(),
                notes,
            )
        }
        Some(&Item::Start(i)) => {
            let o = &super::extra::STARTS[i];
            let at = super::extra::current(s, i);
            let mut notes = if matches!(
                o.key,
                "display_mode"
                    | "graphics_preset"
                    | "ds_trigger_strength"
                    | "ds_lightbar"
                    | "haptics_gain"
                    | "ds_speaker"
            ) || o.key.starts_with("panel_")
                || (o.key == "ds_haptics" && crate::modules::gameinput::dualsense_haptics_live())
            {
                Vec::new()
            } else {
                vec![t("look.console.next").to_owned()]
            };
            if super::extra::fixed(i) {
                notes.push(larp_core::i18n::format("look.start.fixed_by", &[&o.first.unwrap_or("")]));
            }
            (
                t(&format!("look.start.{}.label", o.key)).to_owned(),
                t(&format!("look.start.{}.about", o.key)).to_owned(),
                o.values.iter().enumerate().map(|(j, v)| (super::extra::name(v.1).to_owned(), j == at)).collect(),
                notes,
            )
        }
        Some(Item::See) => (
            t("look.see.label").to_owned(),
            t("look.see.about").to_owned(),
            menu::SEES.iter().map(|&v| (format!("{v} %"), v == menu::see(s))).collect(),
            Vec::new(),
        ),
        Some(Item::Console) => {
            let chosen = menu::series_s(s);
            let running = crate::console::current() == crate::console::Console::SeriesS;
            let mut notes = vec![t("look.console.next").to_owned()];
            if menu::console_fixed() {
                notes.push(t("look.console.cli").to_owned());
            }
            notes.push(format!("\t{}", larp_core::i18n::format("menu.status.this_run", &[&console_name(running)])));
            (
                t("look.console.label").to_owned(),
                t("look.console.about").to_owned(),
                vec![(console_words[0].clone(), !chosen), (console_words[1].clone(), chosen)],
                notes,
            )
        }
        Some(&Item::Opt(o)) => {
            let opt = &s.opts[o];
            // The default named for whose it is: the game's or the layer's.
            let layer = opt.def.target.layer_default().is_some();
            let short = larp_core::i18n::text(if layer { "menu.value.default" } else { "menu.value.title" });
            let shown = opt.display_text(None);
            let whose = t(if layer { "look.default.layer_name" } else { "look.default.title_name" });
            // "Default (Larp): DLSS ...", the value known after a colon.
            let detail = shown.strip_prefix(short).map(str::trim).and_then(|d| d.strip_prefix('(')).and_then(|d| d.strip_suffix(')'));
            let default_text = match detail {
                Some(d) if !d.is_empty() => format!("{whose}: {d}"),
                _ => whose.to_owned(),
            };
            let mut options = vec![(with_size(s, opt, None, default_text), opt.wanted.is_none())];
            options.extend((0..opt.def.choices.len()).map(|i| (with_size(s, opt, Some(i), opt.display_text(Some(i))), opt.wanted == Some(i))));
            let mut notes = Vec::new();
            if matches!(opt.def.key, "scaling_mode" | "upscaler_mode") {
                let (w, h) = output_size(s);
                notes.push(larp_core::i18n::format("look.res.output", &[&format!("{w} × {h}")]));
                if unused(s, opt) {
                    notes.push(t(if opt.def.key == "scaling_mode" { "look.res.unused_upscaler" } else { "look.res.needs_upscaler" }).to_owned());
                }
            }
            match (&opt.env, opt.def.env) {
                (Some((text, _)), Some(var)) => notes.push(larp_core::i18n::format("menu.effect.env", &[&var, text])),
                _ => {
                    let when = opt.when(s.live);
                    let soon = matches!(when, When::Now | When::Reset);
                    let running = if opt.wanted != opt.running && !soon {
                        larp_core::i18n::format("menu.status.this_run", &[&opt.display_text(opt.running)])
                    } else {
                        super::ours_status(opt.def.target)
                    };
                    // A line after a tab: plain help under the pink note, in white.
                    notes.push(format!("{}\t{running}", super::file::when_localized(when)));
                }
            }
            if opt.env.is_none() {
                // What the first value, the default, is.
                let key = if opt.def.target.layer_default().is_some() { "look.default.layer" } else { "look.default.title" };
                notes.push(format!("	{}", t(key)));
            }
            if s.manager.is_none() && opt.def.target.in_block() {
                notes.push(t("menu.status.no_hooks").to_owned());
            }
            (menu::setting_label(opt.def).to_owned(), menu::setting_about(opt.def).to_owned(), options, notes)
        }
        None => (String::new(), String::new(), Vec::new(), Vec::new()),
    };
    let toast = match (&s.menu.note, waiting(s)) {
        (Some(note), _) => Some(note.clone()),
        (None, 0) => None,
        (None, _) => Some(t("look.pending_restart").to_owned()),
    };
    let about = format!("{}.about", tabs[tab].name);
    View {
        tabs: tabs.iter().map(|tab| (tab.icon, t(tab.name).to_owned())).collect(),
        tab,
        about: t(&about).to_owned(),
        lines: lines
            .into_iter()
            .map(|line| match line {
                Line::Row { label, value, values, control, dim, pending } => {
                    Line::Row { label, value: capital(&value), values, control, dim, pending }
                }
                heading => heading,
            })
            .collect(),
        picked,
        help_title,
        help_text: if xess_waits(s) && matches!(list.get(at), Some(Item::Opt(o)) if s.opts[*o].def.key.starts_with("frame_generat")) {
            format!("{help_text} {}", t("look.fg.restart"))
        } else {
            help_text
        },
        options: options.into_iter().map(|(text, now)| (capital(&text), now)).collect(),
        choosing: s.menu.look.choosing,
        notes,
        toast,
        pad: s.menu.look.pad,
        question: s.menu.look.ask.map(|ask| question(s, ask)),
        see: menu::see(s),
        text: text_size(s).2,
        words: Words {
            on: capital(t("menu.choice.on")),
            off: capital(t("menu.choice.off")),
            options: t("look.options").to_owned(),
            choose: t("look.choose").to_owned(),
            change: t("look.foot.change").to_owned(),
            pick: t("look.foot.select").to_owned(),
            default: t("look.foot.reset_default").to_owned(),
            page: t("look.foot.switch_tab").to_owned(),
            reset: t("look.foot.reset_all").to_owned(),
            close: t("look.foot.back").to_owned(),
        },
    }
}

fn opt_of<'a>(s: &'a State, key: &str) -> Option<&'a super::Opt> {
    s.opts.iter().find(|o| o.def.key == key)
}

/// The value an option has in the file (the environment's first), if any.
fn value_of(opt: &super::Opt) -> Option<f64> {
    match &opt.env {
        Some((_, v)) => Some(*v),
        None => opt.wanted.map(|i| opt.def.choices[i].value),
    }
}

/// The output size chosen (at the next start), else the console's default.
fn output_size(s: &State) -> (u32, u32) {
    match opt_of(s, "resolution").and_then(value_of) {
        Some(v) => larp_game::settings::size_of(v),
        None if crate::console::current() == crate::console::Console::SeriesS => (1920, 1080),
        None => (3840, 2160),
    }
}

/// Whether DLSS or FSR upscales (the default is the layer's DLSS or FSR).
fn upscaler_on(s: &State) -> bool {
    opt_of(s, "upscaler").and_then(value_of).is_none_or(|v| v != 0.0)
}

/// Whether the option does nothing as the others stand.
fn unused(s: &State, opt: &super::Opt) -> bool {
    match opt.def.key {
        "scaling_mode" => upscaler_on(s),
        "upscaler_mode" => !upscaler_on(s),
        _ => false,
    }
}

/// The render size of a value of the render scale or of the upscaler's mode,
/// after its name: "2/3 · 1280 × 720".
fn with_size(s: &State, opt: &super::Opt, pick: Option<usize>, text: String) -> String {
    let (w, h) = output_size(s);
    let size = match opt.def.key {
        "scaling_mode" => {
            let i = match pick {
                Some(i) => Some(i),
                None => opt.title.map(|v| v as usize),
            };
            i.and_then(|i| opt.def.choices.get(i)).and_then(|c| {
                let (a, b) = c.text.split_once('/')?;
                let (a, b): (f64, f64) = (a.parse().ok()?, b.parse().ok()?);
                Some(((w as f64 * a / b).round() as u32, (h as f64 * a / b).round() as u32))
            })
        }
        "upscaler_mode" => {
            let r = match &opt.env {
                Some((_, v)) => *v,
                None => pick.map_or(0.5, |i| opt.def.choices[i].value),
            };
            let side = |x: u32| (((x as f64 * r) / 16.0).round() as u32 * 16).max(16);
            Some((side(w), side(h)))
        }
        _ => None,
    };
    match size {
        Some((a, b)) => format!("{text} · {a} × {b}"),
        None => text,
    }
}

/// Shows the menu as it stands as soon as it is painted. False with no options (the caller shows
/// the plain panel).
pub(super) fn show(s: &State) -> bool {
    if s.opts.is_empty() {
        return false;
    }
    draw::show(view(s));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first thing done in the menu may be a click: it is for the row it is on, not the first.
    #[test]
    fn the_first_click_is_for_the_row_it_is_on() {
        let _one = draw::tests::everywhere(Hit::Row(1));
        let mut s = State {
            path: std::path::PathBuf::new(),
            file: super::super::file::File::parse(&super::super::file::default_text()),
            opts: larp_game::settings::SETTINGS
                .iter()
                .map(|def| super::super::Opt { def, wanted: None, running: None, queued: None, title: None, env: None })
                .collect(),
            menu: Default::default(),
            manager: None,
            live: false,
            applied: false,
        };
        forget_pointer();
        pointer(Pointer::Press(0.5, 0.5));
        assert!(act_on_pointer(&mut s));
        assert!(matches!(s.menu.look.ask, Some(Ask::Restart)), "Restart game asks first");
    }

    #[test]
    fn untested_tabs() {
        assert_eq!(untested_tab("shadow_soft_shadows"), 1);
        assert_eq!(untested_tab("rt_local_shadows"), 1);
        assert_eq!(untested_tab("water_quality"), 3);
        assert_eq!(untested_tab("texture_distance_hd_models"), 2);
        assert_eq!(untested_tab("object_detail_distance"), 2);
        assert_eq!(untested_tab("lighting_quality"), 0);
    }

    #[test]
    fn controls_tab_includes_keyboard_driving_toggle() {
        let controls = LAYOUT
            .iter()
            .find(|(tab, ..)| *tab == "look.tab.controls")
            .expect("controls tab");
        assert!(
            controls
                .2
                .iter()
                .any(|(_, items)| items.contains(&"*keyboard_driving"))
        );
    }

    /// Every page has a name and a word about it, and every row's key is known.
    #[test]
    fn pages_are_named_and_their_rows_exist() {
        for (name, _, sections) in LAYOUT {
            assert_ne!(t(name), *name);
            let about = format!("{name}.about");
            assert_ne!(t(&about), about);
            for (title, keys) in *sections {
                assert_ne!(t(title), *title);
                for key in *keys {
                    let known = match key.strip_prefix('+') {
                        Some(start) => super::super::extra::start(start).is_some(),
                        None => key.starts_with('*') || larp_game::settings::SETTINGS.iter().any(|d| d.key == *key),
                    };
                    assert!(known, "{key} on {name}");
                }
            }
        }
    }

    /// Draws every page into the folder `POTATO_SHOTS` names, to be looked at.
    #[test]
    fn shots() {
        let Some(dir) = std::env::var_os("POTATO_SHOTS") else { return };
        larp_core::i18n::set_language(Some("en"));
        let path = std::path::Path::new(&dir).join("settings.ini");
        let opts = larp_game::settings::SETTINGS
            .iter()
            .map(|def| super::super::Opt { def, wanted: None, running: None, queued: None, title: None, env: None })
            .collect();
        let mut s = State {
            path,
            file: super::super::file::File::parse(""),
            opts,
            menu: menu::Menu::default(),
            manager: None,
            live: true,
            applied: true,
        };
        let pages = tabs(&s).len();
        s.menu.look.row = vec![0; pages];
        let write = |s: &State, name: String| {
            let picture = draw::paint(&view(s), 1920, 1080).expect("painted");
            draw::tests::write(&std::path::Path::new(&dir).join(name + ".ppm"), picture);
        };
        for tab in 0..pages {
            s.menu.look.tab = tab;
            s.menu.look.row[tab] = usize::from(tab != 0);
            write(&s, format!("menu{tab}"));
        }
        s.menu.look.tab = 3;
        s.menu.look.row[3] = 7;
        s.menu.look.choosing = Some(2);
        write(&s, "menu-choose".into());
        s.menu.look.choosing = None;
        s.menu.look.pad = true;
        s.menu.look.ask = Some(Ask::Quit);
        s.menu.look.tab = 0;
        write(&s, "menu-quit".into());
        larp_core::i18n::set_language(None);
    }
}
