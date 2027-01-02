// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato, 2027-01-01.
//! Potato's F10 menu here: the pages, their order, the keys and the picture are those of the other way to run the game
//! (`crates/larp-hle/src/settings/look.rs`; the picture is painted by its very `draw.rs`). What a choice does goes through [`Menu::keep`] and
//! [`Control::choose`], as for the menu before. `LARP_POTATO_LOOK=0` brings that one back.

#[path = "../../../../../../crates/larp-hle/src/settings/draw.rs"]
mod draw;

use larp_core::i18n;

use self::draw::{Hit, Icon, Line, Look, Question, View, Words};
use super::*;
use crate::panels::f1::{RESET, RESET_ALL};
use crate::panels::potato::controls::{Control, Strength as Force};

pub(in crate::panels) use overlay::potato_look as on;

/// A page: its name's key, its picture, and its sections (each a title's key, and keys of settings, `*` an action, `@` controls).
type Page = (&'static str, Icon, &'static [(&'static str, &'static [&'static str])]);

const LAYOUT: &[Page] = &[
    (
        "look.tab.game",
        Icon::Play,
        &[
            ("look.section.game", &["*resume", "*restart", "*quit"]),
            ("look.section.quick", &["frame_generation", "overlay_mode", "rain_fix", "first_person", "color_filter"]),
        ],
    ),
    (
        "look.tab.display",
        Icon::Screen,
        &[
            ("look.section.output", &["+console", "display_mode", "stretch", "aspect_ratio", "resolution", "frame_rate", "sync_interval", "pace", "adapter"]),
            (
                "look.section.hdr",
                &["hdr", "dolby_vision", "hdr_peak_brightness", "hdr_peak_nits", "hdr_paper_white", "hdr_ui_nits", "hdr_brightness", "hdr_black_level"],
            ),
        ],
    ),
    (
        "look.tab.picture",
        Icon::Picture,
        &[
            (
                "look.section.image",
                &[
                    "gamma", "exposure", "color_temperature", "yellow_filter", "shadow_lift", "dark_edges", "darkening_strength", "color_filter",
                    "color_filter_strength", "filter_vibrance", "filter_contrast", "filter_sharpen",
                ],
            ),
            (
                "look.section.blur",
                &[
                    "depth_of_field", "distance_blur", "distance_haze", "motion_blur", "motion_blur_limit", "motion_blur_scale", "film_grain",
                    "chromatic_aberration", "vignette", "aim_vignette", "lens_flare", "light_glow", "heat_haze",
                ],
            ),
            ("menu.f10.tab.ray_tracing", &["ray_tracing", "path_tracing", "standalone_rtao", "full_reflections", "distant_rt_shadows", "fog_cap"]),
        ],
    ),
    (
        "look.tab.speed",
        Icon::Bolt,
        &[
            (
                "look.section.upscaler",
                &[
                    "upscaler", "scaling_mode", "upscaler_mode", "upscaler_sharpener", "upscaler_sharpening", "dlss_preset", "fsr4_int8",
                    "ray_reconstruction", "rr_preset",
                ],
            ),
            ("look.section.generation", &["frame_generation", "frame_generator", "+fg_backend", "+mfg_unlocker"]),
            ("look.section.latency", &["reflex", "amd_anti_lag2", "frame_warp", "frame_warp_reach"]),
            ("look.section.neural", &["neural_rendering", "neural_rendering_scale", "nr_preset", "nr_intensity", "nr_passes", "nr_color_tone"]),
        ],
    ),
    (
        "look.tab.world",
        Icon::Drop,
        &[
            ("look.section.weather", &["weather", "rain_fix"]),
            ("look.section.detail", &["texture_detail", "sharper_textures", "mip_bias", "draw_scale", "crowd_density", "traffic_density", "taa"]),
        ],
    ),
    (
        "look.tab.controls",
        Icon::Pad,
        &[
            ("look.section.mouse", &["@mouse"]),
            (
                "look.section.camera",
                &["first_person", "first_person_fov", "fov_on_foot", "fov_in_vehicle", "third_person_fov", "first_person_key", "pad_first_person", "first_person_prompt", "camera_notice"],
            ),
            ("look.section.vehicle", &["@vehicle"]),
            ("look.section.pad", &["@pad"]),
            ("look.section.keys", &["@keys"]),
        ],
    ),
    (
        "look.tab.hud",
        Icon::Bars,
        &[
            ("look.section.panels", &["overlay_mode", "+panel_corner", "panel_scale", "panel_opacity", "+panel_color", "+panel_small_detail", "overlay_key", "perf_alerts"]),
            ("look.section.menu", &["*see", "*text", "language"]),
            ("look.section.share", &["*export", "*import"]),
            ("look.section.hud", &["hud_placement", "hud_scale", "screen_overlay"]),
        ],
    ),
    ("look.tab.memory", Icon::Chip, &[("look.section.memory", &["+stream_budget", "+card_budget", "+heap", "nvapi_cvv", "+advisor"]), ("menu.f10.tab.audio", &[])]),
    ("menu.f10.mods.tab", Icon::In, &[("menu.f10.mods.tab", &["*mods"])]),
    (
        "look.tab.advanced",
        Icon::Sliders,
        &[("look.tab.quality", &[]), ("look.tab.shadows", &[]), ("look.tab.textures", &[]), ("look.tab.water", &[])],
    ),
];
const ADVANCED: usize = LAYOUT.len() - 1;

/// The title keeps these values and never looks at them, so the menu does not offer them (the file still takes them).
const IDLE: [&str; 5] = ["desired_fps", "graphics_quality_preset", "texture_quality", "sharpen_intensity", "f10_style"];

/// Where a setting stands that the table does not name, so that none is lost: a page, and a section there ("other": one of its own).
fn place_of(key: &str) -> (usize, &'static str) {
    const OTHER: &str = "look.section.other";
    let page = page_of_key(key).unwrap_or(DISPLAY_PAGE);
    match page {
        UPSCALING_PAGE if key.starts_with("nr_") => (3, "look.section.neural"),
        UPSCALING_PAGE => (3, OTHER),
        RAY_TRACING_PAGE if !key.starts_with("rt_") => (2, "menu.f10.tab.ray_tracing"),
        HDR_FX_PAGE if key.starts_with("hdr") || key.starts_with("reno4") => (1, "look.section.hdr"),
        HDR_FX_PAGE => (2, OTHER),
        CAMERA_WORLD_PAGE => (4, OTHER),
        AUDIO_PAGE => (7, "menu.f10.tab.audio"),
        INTERFACE_PAGE => (6, OTHER),
        QUALITY_PAGE | TEXTURES_LOD_PAGE | RAY_TRACING_PAGE => (ADVANCED, LAYOUT[ADVANCED].2[untested(key)].0),
        _ => (1, OTHER),
    }
}

fn untested(key: &str) -> usize {
    let has = |words: &[&str]| words.iter().any(|w| key.contains(w));
    if key.contains("shadow") || key.starts_with("rt_") {
        1
    } else if key.starts_with("water") || key.starts_with("volumetrics") {
        3
    } else if key.starts_with("tex_") || has(&["lod", "texture", "mip", "cull", "decoration"]) {
        2
    } else {
        0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Item {
    Resume,
    Restart,
    Quit,
    /// How much of the game shows through the menu, and how large its letters are.
    See,
    Text,
    /// One of [`settings::shown`].
    Set(usize),
    Control(Control),
    /// A row of the menu's own file ([`f1::kept`]).
    Kept(&'static str),
    Export,
    Import,
    HdrReset,
    /// A row of the mods' page: what is shown, reading anew, and the mods.
    Mods(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ask {
    Reset,
    Restart,
    Quit,
}

/// Where the menu is.
#[derive(Default)]
pub(super) struct Face {
    tab: usize,
    row: [usize; LAYOUT.len()],
    /// The value the cursor is on while one is chosen from the list.
    choosing: Option<usize>,
    ask: Option<Ask>,
    pad: bool,
}

/// What the mouse did over the open menu, at a part of the window's width and height.
#[derive(Clone, Copy, Debug)]
pub(in crate::panels) enum Pointer {
    Move([f32; 2]),
    Press([f32; 2]),
    /// The right button: as Escape.
    Back,
    Wheel(i32),
}

const SEES: [u8; 9] = [0, 10, 20, 30, 40, 50, 60, 70, 80];
const TEXTS: [(&str, &str, f32); 4] =
    [("small", "look.text.small", 1.0), ("medium", "look.text.medium", 1.12), ("large", "look.text.large", 1.25), ("xlarge", "look.text.xlarge", 1.4)];

fn t(key: &str) -> &str {
    i18n::text(key)
}

fn see() -> usize {
    let kept = f1::kept_row("see").and_then(|v| v.parse().ok());
    kept.and_then(|v: u8| SEES.iter().position(|&s| s == v)).unwrap_or(1)
}

fn letters() -> usize {
    let kept = f1::kept_row("text");
    TEXTS.iter().position(|t| Some(t.0) == kept.as_deref()).unwrap_or(0)
}

/// The sections of a page that have rows.
fn sections(tab: usize, list: &[Shown], mods: usize) -> Vec<(&'static str, Vec<Item>)> {
    let find = |key: &str| list.iter().position(|o| o.def.key == key).map(Item::Set);
    let named = |key: &str| LAYOUT.iter().any(|page| page.2.iter().any(|section| section.1.contains(&key)));
    let mut all: Vec<(&'static str, Vec<Item>)> = LAYOUT[tab].2.iter().map(|&(title, keys)| (title, keys.iter().flat_map(|&key| items(key, mods, &find)).collect())).collect();
    for (i, o) in list.iter().enumerate().filter(|(_, o)| !named(o.def.key)) {
        let (page, title) = place_of(o.def.key);
        if page != tab {
            continue;
        }
        match all.iter_mut().find(|s| s.0 == title) {
            Some(section) => section.1.push(Item::Set(i)),
            None => all.push((title, vec![Item::Set(i)])),
        }
    }
    if let Some(section) = all.iter_mut().find(|s| s.0 == "look.section.hdr")
        && section.1.iter().any(|i| matches!(i, Item::Set(i) if matches!(list[*i].def.target, Target::Reno4(_))))
    {
        section.1.push(Item::HdrReset);
    }
    all.retain(|s| !s.1.is_empty());
    all
}

fn items(key: &'static str, mods: usize, find: &impl Fn(&str) -> Option<Item>) -> Vec<Item> {
    use Control::*;
    let those = |is: &dyn Fn(Control) -> bool| controls::all().into_iter().filter(|&c| is(c)).map(Item::Control).collect();
    match key {
        "*resume" => vec![Item::Resume],
        "*restart" => vec![Item::Restart],
        "*quit" => vec![Item::Quit],
        "*see" => vec![Item::See],
        "*text" => vec![Item::Text],
        "*export" => vec![Item::Export],
        "*import" => vec![Item::Import],
        "*mods" => (0..mods).map(Item::Mods).collect(),
        "@mouse" => those(&|c| matches!(c, Aim | Stick | InvertY | Sprint | Actions | Wheel | Strength(Force::LeftKeys | Force::RightKeys))),
        "@vehicle" => those(&|c| matches!(c, Driving | Center)),
        "@pad" => those(&|c| matches!(c, Layout | Prompts | PadMenu | PadMenuKey | Strength(Force::Vibration | Force::TriggerVibration) | Pad(_))),
        "@keys" => those(&|c| matches!(c, Bind(_) | Reset)),
        _ => match key.strip_prefix('+') {
            Some(key) => f1::kept(key).map(|_| Item::Kept(key)).into_iter().collect(),
            None => find(key).into_iter().collect(),
        },
    }
}

/// The settings there are, as the menu shows them.
fn listed() -> Vec<Shown> {
    let mut all: Vec<_> = settings::shown().into_iter().filter(|o| !o.def.at_launch() && !IDLE.contains(&o.def.key)).collect();
    if let Some(enabled) = render::antilag::requested() {
        let pick = Some(usize::from(enabled));
        all.push(Shown { def: &larp_game::settings::ANTI_LAG2, pick, running: pick, usual: String::new(), fixed: None });
    }
    if render::hdr::is_renodx() {
        all.retain(|o| !matches!(o.def.key, "hdr_brightness_multiplier" | "hdr_peak_nits"));
    }
    all
}

/// The choices of a setting in the list's order, and which of them it has.
fn picks(o: &Shown) -> (Vec<Pick>, usize) {
    // (These switches have no default of their own to go back to.)
    let bare = default_is_off(o.def) || o.def.target == Target::Ours(Ours::AntiLag2);
    let all: Vec<Pick> = (!bare).then_some(None).into_iter().chain((0..o.def.choices.len()).map(Some)).filter(|&to| !taken(o.def, to)).collect();
    let at = all.iter().position(|&to| to == o.pick).unwrap_or(0);
    (all, at)
}

/// A value's first letter made a capital, or the name written as its makers do.
fn capital(text: &str) -> String {
    for (plain, name) in [("dlss", "DLSS"), ("fsr", "FSR"), ("xess", "XeSS"), ("dlaa", "DLAA")] {
        if let Some(rest) = text.strip_prefix(plain).filter(|rest| !rest.starts_with(char::is_alphanumeric)) {
            return format!("{name}{rest}");
        }
    }
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// A setting's value. What is in brackets after "default" is what the default is.
fn said(o: &Shown, to: Pick) -> String {
    let all = text(o, to);
    // (Both come from the launcher's start options where the file says nothing.)
    if all == "default (launcher)" {
        return capital(t("menu.value.default"));
    }
    for (word, key) in [("default (", "look.default.layer_name"), ("title (", "look.default.title_name")] {
        if let Some(is) = all.strip_prefix(word).and_then(|rest| rest.strip_suffix(')')) {
            return if key == "look.default.layer_name" { format!("{} ({})", capital(t("menu.value.default")), capital(is)) } else { format!("{}: {}", t(key), capital(is)) };
        }
    }
    if all == "title" { t("look.default.title_name").to_owned() } else { capital(&all) }
}

/// Off or on, where a setting is no more than that.
fn switch(o: &Shown) -> Option<bool> {
    if o.fixed.is_some() || o.def.choices.len() != 2 || o.def.choices[0].text != "off" || o.def.choices[1].text != "on" {
        return None;
    }
    match o.pick {
        Some(i) => Some(i == 1),
        None if default_is_off(o.def) => Some(false),
        None => match o.usual.as_str() {
            "on" => Some(true),
            "off" => Some(false),
            _ => None,
        },
    }
}

fn waits(o: &Shown) -> bool {
    o.fixed.is_none() && matches!(when_of(o.def), When::Start(_)) && o.running != o.pick
}

/// When a setting counts and how it stands: each a word of warning, a tab, and plain words.
fn notes(o: &Shown) -> Vec<String> {
    let raw = render::raw::status();
    if let Some((value, by)) = &o.fixed {
        return vec![i18n::format("menu.effect.env", &[by, value])];
    }
    match (o.def.target, when_of(o.def)) {
        (target @ (Target::PathTracing | Target::StandaloneRtao), _) => {
            let held = if target == Target::PathTracing { render::pt::suspended().map(|(_, why)| why) } else { render::pt::rtao_held() };
            vec![if render::pt::switch_pending() { t("menu.f10.pt_waiting").to_owned() } else { held.unwrap_or(t("menu.f10.pt_next_reset")).to_owned() }]
        }
        (Target::RayReconstruction, _) if render::raw::rr_paused() || raw == render::raw::LOW_VRAM => vec![format!("{}\t{}", t("menu.f10.rr_paused"), render::raw::LOW_VRAM)],
        (Target::BeerRr, _) => vec![format!("{}\t{raw}", MaxRt::of(o, raw).effect())],
        (_, when) if waits(o) => vec![format!("{}\t{}", when_said(when), i18n::format("menu.f10.this_run", &[&text(o, o.running)]))],
        (_, when) => vec![format!("{}\t{}", when_said(when), status(o))],
    }
}

fn action(label: &str, value: &str, icon: Icon, look: Look) -> Line {
    Line::Row { label: t(label).to_owned(), value: value.to_owned(), values: Vec::new(), control: draw::Control::Action(icon, look), dim: false, pending: false }
}

/// A row of the mods' page: with values to choose from or only to be looked at.
fn row((label, value, choice, dim, pending): super::super::mods_page::Row) -> Line {
    let control = if choice { draw::Control::Choice } else { draw::Control::Action(Icon::In, Look::Plain) };
    let values = if choice { vec![String::new(); 2] } else { Vec::new() };
    Line::Row { label, value, values, control, dim, pending }
}

fn choice(label: String, values: Vec<String>, at: usize) -> Line {
    Line::Row { label, value: values.get(at).cloned().unwrap_or_default(), values, control: draw::Control::Choice, dim: false, pending: false }
}

impl Menu {
    fn page_rows(&mut self, list: &[Shown]) -> Vec<(&'static str, Vec<Item>)> {
        let mods = if LAYOUT[self.face.tab].0 == "menu.f10.mods.tab" { self.mods.len() } else { 0 };
        sections(self.face.tab, list, mods)
    }

    /// The row the cursor is on. (What waits for a key or a combination goes by the controls' own list.)
    fn item(&mut self, list: &[Shown]) -> (Vec<Item>, usize) {
        let rows: Vec<Item> = self.page_rows(list).into_iter().flat_map(|s| s.1).collect();
        let at = self.face.row[self.face.tab].min(rows.len().saturating_sub(1));
        match rows.get(at) {
            Some(Item::Control(of)) => (self.page, self.cursor[CONTROLS_PAGE]) = (CONTROLS_PAGE, controls::all().iter().position(|c| c == of).unwrap_or(0)),
            _ => self.page = DISPLAY_PAGE,
        }
        (rows, at)
    }

    /// The values of a row and which it has; none: nothing is chosen there.
    fn values(&mut self, list: &[Shown], item: Item) -> Option<(Vec<String>, usize)> {
        let some = match item {
            Item::Set(i) if list[i].fixed.is_some() => return None,
            Item::Set(i) => {
                let (all, at) = picks(&list[i]);
                (all.into_iter().map(|to| said(&list[i], to)).collect(), at)
            }
            Item::Control(of) => of.choices(),
            Item::Kept(key) => f1::kept(key).filter(|k| !k.fixed).map(|k| (k.values, k.at))?,
            Item::See => (SEES.iter().map(|v| format!("{v} %")).collect(), see()),
            Item::Text => (TEXTS.iter().map(|x| t(x.1).to_owned()).collect(), letters()),
            Item::Mods(0) => self.mods.filters(),
            _ => return None,
        };
        (some.0.len() > 1).then_some(some)
    }

    fn set_to(&mut self, list: &[Shown], item: Item, to: usize) {
        match item {
            Item::Set(i) => {
                if let Some(&pick) = picks(&list[i]).0.get(to) {
                    self.keep(&list[i], pick);
                }
            }
            Item::Control(of) => self.note = controls::held_back(of).or_else(|| Some(of.choose(to)).filter(|said| !said.is_empty())),
            Item::Kept(key) => self.note = f1::set_kept(key, to),
            Item::See => f1::keep_row("see", &SEES[to].to_string()),
            Item::Text => f1::keep_row("text", TEXTS[to].0),
            Item::Mods(0) => self.mods.show_filter(to),
            _ => {}
        }
    }

    fn step(&mut self, list: &[Shown], item: Item, by: isize) {
        match item {
            Item::Set(i) if list[i].fixed.is_some() => self.note = Some(t("look.start.fixed").to_owned()),
            Item::Kept(key) if f1::kept(key).is_some_and(|k| k.fixed) => self.note = Some(t("look.start.fixed").to_owned()),
            _ => {
                if let Some((values, now)) = self.values(list, item) {
                    let n = values.len() as isize;
                    self.set_to(list, item, (now as isize + by).rem_euclid(n) as usize);
                }
            }
        }
    }

    /// What a key or a button does.
    pub(super) fn act_look(&mut self, act: u32) {
        let list = listed();
        let (rows, at) = self.item(&list);
        self.note = None;
        if let Some(ask) = self.face.ask {
            if act & (CONFIRM | BACK) != 0 {
                self.face.ask = None;
            }
            if act & CONFIRM != 0 {
                self.answered(ask, &list, &rows);
            }
            return;
        }
        let Some(&item) = rows.get(at) else {
            self.turn_page(act);
            return;
        };
        if let Some(k) = self.face.choosing {
            let Some((values, _)) = self.values(&list, item) else {
                self.face.choosing = None;
                return;
            };
            let n = values.len();
            if act & UP != 0 {
                self.face.choosing = Some((k + n - 1) % n);
            } else if act & DOWN != 0 {
                self.face.choosing = Some((k + 1) % n);
            } else if act & CONFIRM != 0 {
                self.face.choosing = None;
                self.set_to(&list, item, k);
            } else if act & BACK != 0 {
                self.face.choosing = None;
            }
            return;
        }
        let n = rows.len();
        if act & UP != 0 {
            self.face.row[self.face.tab] = (at + n - 1) % n;
        } else if act & DOWN != 0 {
            self.face.row[self.face.tab] = (at + 1) % n;
        } else if act & (PREV_PAGE | NEXT_PAGE) != 0 {
            self.turn_page(act);
        } else if act & RESET_ALL != 0 {
            if rows.iter().any(|i| matches!(i, Item::Set(i) if list[*i].fixed.is_none())) {
                self.face.ask = Some(Ask::Reset);
            }
        } else if act & (LEFT | RIGHT) != 0 {
            self.step(&list, item, if act & RIGHT != 0 { 1 } else { -1 });
        } else if act & RESET != 0 {
            self.reset_row(&list, item);
        } else if act & CONFIRM != 0 {
            self.confirm(&list, item);
        } else if act & BACK != 0 {
            self.close(BACK);
        }
        // (What waits for a key has to know which row it is.)
        if self.open {
            self.item(&list);
        }
    }

    fn turn_page(&mut self, act: u32) {
        let n = LAYOUT.len();
        if act & PREV_PAGE != 0 {
            self.face.tab = (self.face.tab + n - 1) % n;
        } else if act & NEXT_PAGE != 0 {
            self.face.tab = (self.face.tab + 1) % n;
        } else if act & BACK != 0 {
            self.close(BACK);
        }
    }

    fn confirm(&mut self, list: &[Shown], item: Item) {
        match item {
            Item::Resume => self.close(CONFIRM),
            Item::Restart => self.face.ask = Some(Ask::Restart),
            Item::Quit => self.face.ask = Some(Ask::Quit),
            Item::Export | Item::Import => self.note = f1::shared(item == Item::Export),
            Item::HdrReset => {
                self.note = Some(match settings::reset_reno4() {
                    Ok(()) => t("look.hdr_reset.done").to_owned(),
                    Err(why) => {
                        tracing::warn!("menu: the HDR values are not reset: {why}");
                        t("menu.f10.save_failed").to_owned()
                    }
                });
            }
            Item::Set(i) if list[i].fixed.is_some() => {
                self.note = list[i].fixed.as_ref().map(|(_, by)| i18n::format("menu.note.fixed_by_env", &[by]));
            }
            Item::Control(Control::PadMenuKey | Control::Bind(_) | Control::Reset) => self.act_on_controls(CONFIRM),
            Item::Mods(1) => {
                self.mods.snapshot = None;
                self.note = Some(t("menu.f10.mods.refreshed").to_owned());
            }
            _ => match self.values(list, item) {
                // A switch turns; a longer list opens.
                Some((values, _)) if values.len() == 2 || matches!(item, Item::Set(i) if switch(&list[i]).is_some()) => self.turn_over(list, item),
                Some((_, now)) => self.face.choosing = Some(now),
                None => {}
            },
        }
    }

    /// Off becomes on, and on off.
    fn turn_over(&mut self, list: &[Shown], item: Item) {
        match item {
            Item::Set(i) if let Some(is) = switch(&list[i]) => self.keep(&list[i], Some(usize::from(!is))),
            _ => self.step(list, item, 1),
        }
    }

    fn reset_row(&mut self, list: &[Shown], item: Item) {
        match item {
            Item::Set(i) if list[i].fixed.is_none() => self.keep(&list[i], default_pick(&list[i])),
            Item::Control(Control::PadMenuKey) => self.act_on_controls(RESET),
            // (The heap is not ours alone: nothing is asked of Windows by a key for "default".)
            Item::Kept(key) if key != "heap" => self.set_to(list, item, 0),
            Item::See => f1::keep_row("see", &SEES[1].to_string()),
            Item::Text => f1::keep_row("text", TEXTS[0].0),
            Item::Mods(0) => self.mods.show_filter(0),
            _ => {}
        }
    }

    fn answered(&mut self, ask: Ask, list: &[Shown], rows: &[Item]) {
        match ask {
            Ask::Reset => {
                for item in rows {
                    if let Item::Set(i) = *item
                        && list[i].fixed.is_none()
                        && list[i].pick != default_pick(&list[i])
                    {
                        self.keep(&list[i], default_pick(&list[i]));
                    }
                }
            }
            Ask::Restart => {
                self.close(CONFIRM);
                if !f1::restart() {
                    tracing::warn!("menu: the game was not started again");
                }
            }
            Ask::Quit => {
                self.close(CONFIRM);
                crate::system::end("the player chose to quit in F10");
            }
        }
    }

    pub(in crate::panels) fn pointed(&mut self, what: Pointer) {
        if !self.open || self.rebind.is_some() || self.capture.is_some() {
            return;
        }
        let plain = self.face.ask.is_none() && self.face.choosing.is_none();
        let tab = self.face.tab;
        match what {
            Pointer::Move([x, y]) => match draw::at(x, y) {
                Some(Hit::Row(n) | Hit::Less(n) | Hit::More(n)) if plain && self.face.row[tab] != n => (self.face.row[tab], self.face.pad) = (n, false),
                _ => return,
            },
            Pointer::Wheel(n) if self.face.ask.is_none() => (0..n.unsigned_abs().min(5)).for_each(|_| self.act_look(if n > 0 { UP } else { DOWN })),
            Pointer::Wheel(_) => return,
            Pointer::Back => self.act_look(BACK),
            Pointer::Press([x, y]) => {
                let Some(hit) = draw::at(x, y) else { return };
                self.face.pad = false;
                match hit {
                    Hit::Yes => self.act_look(CONFIRM),
                    Hit::No => self.act_look(BACK),
                    Hit::Tab(i) => (self.face.choosing, self.face.tab, self.note) = (None, i.min(LAYOUT.len() - 1), None),
                    Hit::Value(i) => {
                        self.face.choosing = None;
                        let list = listed();
                        let (rows, at) = self.item(&list);
                        if let Some(&item) = rows.get(at)
                            && self.values(&list, item).is_some_and(|(all, now)| i < all.len() && i != now)
                        {
                            self.note = None;
                            self.set_to(&list, item, i);
                        }
                    }
                    Hit::Row(n) | Hit::Less(n) | Hit::More(n) => {
                        (self.face.choosing, self.face.row[tab]) = (None, n);
                        self.act_look(match hit {
                            Hit::Less(_) => LEFT,
                            Hit::More(_) => RIGHT,
                            _ => CONFIRM,
                        });
                    }
                }
            }
        }
        if self.open {
            self.show();
        }
    }

    /// Which device the hints are for: the one that was used last.
    pub(super) fn used(&mut self, pressed: u32, by_keys: u32) {
        if pressed != 0 {
            self.face.pad = pressed & by_keys == 0;
        }
    }

    pub(super) fn leave_look(&mut self) {
        (self.face.choosing, self.face.ask) = (None, None);
        draw::hide();
    }

    fn line(&mut self, list: &[Shown], item: Item, picked: bool) -> Line {
        let values = self.values(list, item);
        match item {
            Item::Resume => action("look.resume.label", "", Icon::Play, Look::Main),
            Item::Quit => action("look.quit.label", "", Icon::Power, Look::Danger),
            Item::HdrReset => action("look.hdr_reset.label", "", Icon::Again, Look::Plain),
            Item::Export => action("look.share.export.label", t("look.share.export.value"), Icon::Out, Look::Plain),
            Item::Import => action("look.share.import.label", t("look.share.import.value"), Icon::In, Look::Plain),
            Item::Restart => {
                let value = match list.iter().filter(|o| waits(o)).count() {
                    0 => String::new(),
                    1 => t("look.waiting.one").to_owned(),
                    n => i18n::format("look.waiting.many", &[&n]),
                };
                action("look.restart.label", &value, Icon::Again, Look::Plain)
            }
            Item::See | Item::Text => {
                let (values, at) = values.unwrap_or_default();
                choice(t(if item == Item::See { "look.see.label" } else { "look.text.label" }).to_owned(), values, at)
            }
            Item::Set(i) => {
                let o = &list[i];
                let (values, at) = values.unwrap_or_default();
                let value = o.fixed.as_ref().map_or_else(|| values.get(at).cloned().unwrap_or_else(|| said(o, o.pick)), |f| capital(&f.0));
                let control = switch(o).map_or(draw::Control::Choice, draw::Control::Switch);
                Line::Row { label: label(o.def).to_owned(), value, values, control, dim: o.fixed.is_some(), pending: waits(o) }
            }
            Item::Control(of) => {
                let (label, value, ..) = of.view();
                let listening = picked && (self.rebind.is_some() || self.capture.is_some());
                let value = if listening { t("look.keys.press").to_owned() } else { capital(&value) };
                let (values, at) = values.unwrap_or_default();
                let control = if values == ["off", "on"] { draw::Control::Switch(at == 1) } else { draw::Control::Choice };
                Line::Row { label: label.to_owned(), value, values, control, dim: controls::held_back(of).is_some(), pending: false }
            }
            Item::Kept(key) => {
                let Some(k) = f1::kept(key) else { return choice(String::new(), Vec::new(), 0) };
                let value = k.values.get(k.at).cloned().unwrap_or_default();
                Line::Row { label: k.label, value, values: values.unwrap_or_default().0, control: draw::Control::Choice, dim: k.fixed, pending: false }
            }
            Item::Mods(n) => row(self.mods.line(n)),
        }
    }

    /// What the row picked does, and what there is to say of it.
    fn help(&mut self, list: &[Shown], item: Item) -> (String, String, Vec<String>) {
        let plain = |name: &str| (t(&format!("look.{name}.label")).to_owned(), t(&format!("look.{name}.about")).to_owned(), Vec::new());
        match item {
            Item::Resume => plain("resume"),
            Item::Restart => plain("restart"),
            Item::Quit => plain("quit"),
            Item::See => plain("see"),
            Item::Text => plain("text"),
            Item::HdrReset => plain("hdr_reset"),
            Item::Export => (t("look.share.export.label").to_owned(), i18n::format("look.share.export.about", &[&f1::EXPORTED]), Vec::new()),
            Item::Import => (t("look.share.import.label").to_owned(), t("look.share.import.about").to_owned(), Vec::new()),
            Item::Kept(key) => f1::kept(key).map_or_else(Default::default, |k| {
                let when = if k.now { t("menu.effect.now") } else { t("look.console.next") };
                let when = if k.fixed { t("look.start.fixed") } else { when };
                (k.label, k.about, std::iter::once(when.to_owned()).chain(k.note).collect())
            }),
            Item::Set(i) => (label(list[i].def).to_owned(), about_text(list[i].def).to_owned(), notes(&list[i])),
            Item::Control(of) => {
                let (label, _, when, about) = of.view();
                let note = if when == "next start" { t("look.console.next") } else { t("menu.effect.now") };
                let note = controls::held_back(of).unwrap_or_else(|| if matches!(of, Control::Bind(_)) { t("look.keys.how").to_owned() } else { note.to_owned() });
                (label.to_owned(), about.to_owned(), vec![note])
            }
            Item::Mods(n) => self.mods.help(n),
        }
    }

    fn question(&self) -> Option<Question> {
        let (name, danger) = match self.face.ask? {
            Ask::Reset => ("reset", false),
            Ask::Restart => ("restart", false),
            Ask::Quit => ("quit", true),
        };
        let yes = if name == "reset" { t("look.reset.yes").to_owned() } else { t(&format!("look.{name}.value")).to_owned() };
        Some(Question {
            title: t(&format!("look.{name}.title")).to_owned(),
            text: t(&format!("look.{name}.text")).to_owned(),
            yes,
            no: t("look.reset.no").to_owned(),
            danger,
        })
    }

    fn view(&mut self) -> View {
        let list = listed();
        let (rows, at) = self.item(&list);
        let (mut lines, mut picked, mut n) = (Vec::new(), 0, 0);
        for (title, items) in self.page_rows(&list) {
            lines.push(Line::Heading(t(title).to_owned()));
            for item in items {
                if n == at {
                    picked = lines.len();
                }
                lines.push(self.line(&list, item, n == at));
                n += 1;
            }
        }
        let item = rows.get(at).copied();
        let (help_title, help_text, notes) = item.map_or_else(Default::default, |item| self.help(&list, item));
        let options = item.and_then(|item| self.values(&list, item)).map_or_else(Vec::new, |(all, now)| all.into_iter().enumerate().map(|(i, v)| (capital(&v), i == now)).collect());
        let toast = self.note.clone().or_else(|| list.iter().any(waits).then(|| t("look.pending_restart").to_owned()));
        let (name, ..) = LAYOUT[self.face.tab];
        let about = if name.starts_with("look.") { format!("{name}.about") } else { "menu.f10.mods.about_page".to_owned() };
        let word = |key: &str| t(key).to_owned();
        View {
            tabs: LAYOUT.iter().map(|page| (page.1, word(page.0))).collect(),
            tab: self.face.tab,
            about: word(&about),
            lines,
            picked,
            help_title,
            help_text,
            options,
            choosing: self.face.choosing,
            notes,
            toast,
            pad: self.face.pad,
            question: self.question(),
            see: SEES[see()],
            text: TEXTS[letters()].2,
            words: Words {
                on: capital(t("menu.choice.on")),
                off: capital(t("menu.choice.off")),
                options: word("look.options"),
                choose: word("look.choose"),
                change: word("look.foot.change"),
                pick: word("look.foot.select"),
                default: word("look.foot.reset_default"),
                page: word("look.foot.switch_tab"),
                reset: word("look.foot.reset_all"),
                close: word("look.foot.back"),
            },
        }
    }

    pub(super) fn show_look(&mut self) {
        draw::playstation_buttons(mnk::prompt_mode() == mnk::PromptMode::PlayStation || potato_input::sony_pad());
        draw::show(self.view());
    }
}

fn default_pick(o: &Shown) -> Pick {
    picks(o).0.first().copied().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_its_name_and_no_row_stands_twice_on_it() {
        for (name, _, sections) in LAYOUT {
            assert_ne!(t(name), *name);
            let mut keys: Vec<&str> = sections.iter().flat_map(|s| s.1.iter().copied()).collect();
            let all = keys.len();
            keys.sort();
            keys.dedup();
            assert_eq!(keys.len(), all, "{name}");
            for (title, _) in *sections {
                assert_ne!(t(title), *title);
            }
        }
    }

    #[test]
    fn every_control_has_a_place() {
        let none = |_: &str| None;
        let placed: Vec<Item> = ["@mouse", "@vehicle", "@pad", "@keys"].iter().flat_map(|key| items(key, 0, &none)).collect();
        assert_eq!(placed.len(), controls::all().len());
    }

    #[test]
    fn a_setting_the_table_does_not_name_is_still_there() {
        for def in larp_game::settings::SETTINGS {
            let (page, title) = place_of(def.key);
            assert!(page < LAYOUT.len() && t(title) != title, "{}", def.key);
        }
    }

    #[test]
    fn what_is_chosen_is_kept_and_goes_back() {
        let _one = crate::settings::alone();
        let folder = std::env::temp_dir().join(format!("potato-look-choose-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("settings.ini");
        crate::settings::load(file.clone());
        f1::load(file.clone());
        let mut menu = Menu { open: true, ..Menu::default() };
        let to = |menu: &mut Menu, key: &str| {
            for tab in 0..LAYOUT.len() {
                menu.face.tab = tab;
                let list = listed();
                let rows: Vec<Item> = menu.page_rows(&list).into_iter().flat_map(|s| s.1).collect();
                if let Some(n) = rows.iter().position(|i| matches!(i, Item::Set(i) if list[*i].def.key == key) || *i == Item::Kept(LAYOUT.iter().flat_map(|p| p.2).flat_map(|s| s.1).find_map(|k| k.strip_prefix('+').filter(|k| *k == key)).unwrap_or(""))) {
                    menu.face.row[tab] = n;
                    return;
                }
            }
            panic!("{key} is on no page");
        };
        let has = |file: &std::path::Path, line: &str| std::fs::read_to_string(file).unwrap_or_default().lines().any(|l| l.trim() == line);
        // A switch turns at once.
        to(&mut menu, "film_grain");
        menu.act_look(CONFIRM);
        assert!(has(&file, "film_grain = off"), "{:?}", std::fs::read_to_string(&file));
        // A list opens; its second value after the default is taken.
        to(&mut menu, "color_filter");
        menu.act_look(CONFIRM);
        assert!(menu.face.choosing.is_some());
        (0..2).for_each(|_| menu.act_look(DOWN));
        menu.act_look(CONFIRM);
        let of = larp_game::settings::SETTINGS.iter().find(|s| s.key == "color_filter").unwrap();
        assert!(has(&file, &format!("color_filter = {}", of.choices[1].text)), "{:?}", std::fs::read_to_string(&file));
        menu.act_look(RESET);
        assert!(has(&file, "color_filter = default"));
        // A row of the menu's own file.
        to(&mut menu, "panel_corner");
        menu.act_look(RIGHT);
        assert!(has(&folder.join("menu_style.ini"), "panel_corner = top-right"));
        menu.act_look(RESET);
        // The language is `settings.ini`'s, for the launcher and both ways to run the game.
        to(&mut menu, "language");
        menu.act_look(RIGHT);
        assert!(has(&file, "language = en"));
        menu.act_look(RESET);
        menu.act_look(BACK);
        assert!(!menu.open);
        _ = std::fs::remove_dir_all(folder);
    }

    /// Every page as a picture in the folder `POTATO_SHOTS` (none without it).
    #[test]
    fn shots() {
        let Some(dir) = std::env::var_os("POTATO_SHOTS") else { return };
        let _one = crate::settings::alone();
        let folder = std::env::temp_dir().join(format!("potato-look-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        crate::settings::load(folder.join("settings.ini"));
        f1::load(folder.join("settings.ini"));
        let mut menu = Menu { open: true, ..Menu::default() };
        for tab in 0..LAYOUT.len() {
            menu.face.tab = tab;
            menu.face.row[tab] = usize::from(tab % 2 == 0) * 3;
            menu.face.pad = tab == 3;
            let picture = draw::paint(&menu.view(), 1920, 1080).expect("painted");
            draw::tests::write(&std::path::Path::new(&dir).join(format!("native-{tab}.ppm")), picture);
        }
        _ = std::fs::remove_dir_all(folder);
    }
}
