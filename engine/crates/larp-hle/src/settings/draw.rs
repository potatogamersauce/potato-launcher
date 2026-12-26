// SPDX-License-Identifier: GPL-3.0-or-later
// Written for Potato, 2026-12-24 (part of a modified version of AMER, see NOTICE).
//! How Potato's menu looks: a window over the game with the pages at its left, the page's rows as
//! cards in the middle and what the row picked does at the right. It is painted on a thread of
//! its own when something changes, so that a key pressed in the menu costs the game no frame,
//! and remembers where each control is, so that the mouse works too.

use std::sync::Mutex;
use std::sync::mpsc::{Sender, channel};

use larp_gpu::overlay::pen::{self, Area, Canvas, Face, Fill, Rgb, ink};

/// The small pictures beside the pages and the actions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Icon {
    Play,
    Again,
    Power,
    Out,
    In,
    Screen,
    Picture,
    Bolt,
    Drop,
    Pad,
    Bars,
    Chip,
    Sliders,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Look {
    Plain,
    /// The one thing most want here.
    Main,
    /// Ends the game.
    Danger,
}

/// A row's control.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Control {
    /// Off or on.
    Switch(bool),
    /// One of a list.
    Choice,
    /// Something to do.
    Action(Icon, Look),
}

#[derive(Clone)]
pub(super) enum Line {
    Heading(String),
    Row { label: String, value: String, values: Vec<String>, control: Control, dim: bool, pending: bool },
}

/// A question over the menu.
#[derive(Clone)]
pub(super) struct Question {
    pub(super) title: String,
    pub(super) text: String,
    pub(super) yes: String,
    pub(super) no: String,
    pub(super) danger: bool,
}

/// What the picture shows, read from the state under its lock, so that the painting needs nothing
/// of it.
#[derive(Clone)]
pub(super) struct View {
    pub(super) tabs: Vec<(Icon, String)>,
    pub(super) tab: usize,
    pub(super) about: String,
    pub(super) lines: Vec<Line>,
    pub(super) picked: usize,
    pub(super) help_title: String,
    pub(super) help_text: String,
    pub(super) options: Vec<(String, bool)>,
    /// The option the cursor is on while a value is chosen from the list.
    pub(super) choosing: Option<usize>,
    /// Each a warning, a tab, and plain words.
    pub(super) notes: Vec<String>,
    pub(super) toast: Option<String>,
    pub(super) pad: bool,
    pub(super) question: Option<Question>,
    /// How see-through the ground is, in percent.
    pub(super) see: u8,
    /// The text's own scale.
    pub(super) text: f32,
    pub(super) words: Words,
}

/// The menu's own words in the language shown.
#[derive(Clone, Default)]
pub(super) struct Words {
    pub(super) on: String,
    pub(super) off: String,
    pub(super) options: String,
    pub(super) choose: String,
    pub(super) change: String,
    pub(super) pick: String,
    pub(super) default: String,
    pub(super) page: String,
    pub(super) reset: String,
    pub(super) close: String,
}

/// What a place in the picture does when it is clicked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Hit {
    Tab(usize),
    /// A row, counted without the headings.
    Row(usize),
    Less(usize),
    More(usize),
    /// A value in the list at the right.
    Value(usize),
    Yes,
    No,
}

/// The picture's size and its controls, as last painted.
type Places = ((f32, f32), Vec<(Area, Hit)>);
static PLACES: Mutex<Places> = Mutex::new(((0.0, 0.0), Vec::new()));

/// What is at a point of the output (0 to 1 from its left and top).
pub(super) fn at(x: f32, y: f32) -> Option<Hit> {
    let places = PLACES.lock().unwrap_or_else(|e| e.into_inner());
    let (px, py) = larp_gpu::overlay::in_middle((x, y), places.0)?;
    places.1.iter().rev().find(|((x0, y0, x1, y1), _)| px >= *x0 && px < *x1 && py >= *y0 && py < *y1).map(|p| p.1)
}

/// Whether the menu shows, with the painting thread; held while a picture is shown or hidden.
static PAINTER: Mutex<(bool, Option<Sender<View>>)> = Mutex::new((false, None));

/// Shows `v` as soon as it is painted.
pub(super) fn show(v: View) {
    let mut painter = PAINTER.lock().unwrap_or_else(|e| e.into_inner());
    painter.0 = true;
    let to = painter.1.get_or_insert_with(|| {
        let (to, from) = channel::<View>();
        let _ = std::thread::Builder::new().name("larp-menu-paint".into()).spawn(move || {
            while let Ok(mut v) = from.recv() {
                // Only the newest.
                while let Ok(newer) = from.try_recv() {
                    v = newer;
                }
                let ready = larp_gpu::overlay::painted_ahead(move |w, h| paint(&v, w, h));
                let painter = PAINTER.lock().unwrap_or_else(|e| e.into_inner());
                if painter.0 {
                    larp_gpu::overlay::show_painted(ready);
                }
            }
        });
        to
    });
    let _ = to.send(v);
}

/// Hides the menu at once; a picture still being painted is not shown after.
pub(super) fn hide() {
    let mut painter = PAINTER.lock().unwrap_or_else(|e| e.into_inner());
    painter.0 = false;
    larp_gpu::overlay::hide();
}

/// The window's size and the shadow around it, in units of its own.
const W: f32 = 1560.0;
const H: f32 = 884.0;
const MARGIN: f32 = 30.0;

/// One of the small pictures, its middle at `(x, y)`, `s` its half height.
fn icon(c: &mut Canvas, which: Icon, x: f32, y: f32, s: f32, ink: Rgb) {
    let t = (s * 0.2).max(1.3);
    let arc = |c: &mut Canvas, r: f32, from: f32, to: f32| {
        const STEPS: usize = 22;
        let point = |i: usize| {
            let a = (from + (to - from) * i as f32 / STEPS as f32).to_radians();
            (x + r * a.cos(), y + r * a.sin())
        };
        for i in 0..STEPS {
            c.line(point(i), point(i + 1), t, ink, 1.0);
        }
    };
    match which {
        Icon::Play => c.poly(&[(x - s * 0.55, y - s * 0.85), (x + s * 0.85, y), (x - s * 0.55, y + s * 0.85)], Fill::Flat(ink), 1.0),
        Icon::Again => {
            arc(c, s * 0.72, -30.0, 270.0);
            c.poly(&[(x - s * 0.1, y - s * 1.12), (x + s * 0.52, y - s * 0.72), (x - s * 0.1, y - s * 0.32)], Fill::Flat(ink), 1.0);
        }
        Icon::Power => {
            arc(c, s * 0.76, -55.0, 235.0);
            c.line((x, y - s * 0.95), (x, y - s * 0.1), t, ink, 1.0);
        }
        Icon::Out | Icon::In => {
            let (tip, tail) = if which == Icon::Out { (y - s * 0.9, y + s * 0.2) } else { (y + s * 0.2, y - s * 0.9) };
            let back = if which == Icon::Out { 0.42 } else { -0.42 } * s;
            c.line((x, tail), (x, tip), t, ink, 1.0);
            c.line((x, tip), (x - s * 0.42, tip + back), t, ink, 1.0);
            c.line((x, tip), (x + s * 0.42, tip + back), t, ink, 1.0);
            c.line((x - s * 0.8, y + s * 0.3), (x - s * 0.8, y + s * 0.85), t, ink, 1.0);
            c.line((x - s * 0.8, y + s * 0.85), (x + s * 0.8, y + s * 0.85), t, ink, 1.0);
            c.line((x + s * 0.8, y + s * 0.85), (x + s * 0.8, y + s * 0.3), t, ink, 1.0);
        }
        Icon::Screen => {
            c.frame((x - s, y - s * 0.8, x + s, y + s * 0.45), s * 0.2, t, ink, 1.0);
            c.line((x, y + s * 0.45), (x, y + s * 0.85), t, ink, 1.0);
            c.line((x - s * 0.5, y + s * 0.88), (x + s * 0.5, y + s * 0.88), t, ink, 1.0);
        }
        Icon::Picture => {
            c.frame((x - s, y - s * 0.8, x + s, y + s * 0.8), s * 0.22, t, ink, 1.0);
            c.disc(x + s * 0.42, y - s * 0.28, s * 0.19, ink, 1.0);
            c.poly(&[(x - s * 0.72, y + s * 0.55), (x - s * 0.18, y - s * 0.25), (x + s * 0.2, y + s * 0.25), (x + s * 0.4, y + s * 0.05), (x + s * 0.72, y + s * 0.55)], Fill::Flat(ink), 1.0);
        }
        Icon::Bolt => c.poly(
            &[(x + s * 0.25, y - s), (x - s * 0.65, y + s * 0.15), (x - s * 0.05, y + s * 0.15), (x - s * 0.25, y + s), (x + s * 0.65, y - s * 0.2), (x + s * 0.05, y - s * 0.2)],
            Fill::Flat(ink),
            1.0,
        ),
        Icon::Drop => {
            c.disc(x, y + s * 0.3, s * 0.62, ink, 1.0);
            c.poly(&[(x, y - s), (x + s * 0.54, y), (x - s * 0.54, y)], Fill::Flat(ink), 1.0);
        }
        Icon::Pad => {
            c.block((x - s, y - s * 0.55, x + s, y + s * 0.62), s * 0.55, Fill::Flat(ink), 1.0);
            let hole = ink::RAIL;
            c.line((x - s * 0.7, y), (x - s * 0.22, y), t, hole, 1.0);
            c.line((x - s * 0.46, y - s * 0.24), (x - s * 0.46, y + s * 0.24), t, hole, 1.0);
            c.disc(x + s * 0.32, y + s * 0.14, s * 0.13, hole, 1.0);
            c.disc(x + s * 0.62, y - s * 0.12, s * 0.13, hole, 1.0);
        }
        Icon::Bars => {
            for (i, tall) in [0.8, 1.5, 1.1].into_iter().enumerate() {
                let left = x - s * 0.85 + i as f32 * s * 0.62;
                c.block((left, y + s * 0.8 - tall * s, left + s * 0.42, y + s * 0.8), s * 0.1, Fill::Flat(ink), 1.0);
            }
        }
        Icon::Chip => {
            c.frame((x - s * 0.62, y - s * 0.62, x + s * 0.62, y + s * 0.62), s * 0.18, t, ink, 1.0);
            c.block((x - s * 0.22, y - s * 0.22, x + s * 0.22, y + s * 0.22), 1.0, Fill::Flat(ink), 1.0);
            for d in [-0.3, 0.3] {
                for e in [-1.0f32, 1.0] {
                    c.line((x + s * d, y + e * s * 0.68), (x + s * d, y + e * s * 0.95), t * 0.9, ink, 1.0);
                    c.line((x + e * s * 0.68, y + s * d), (x + e * s * 0.95, y + s * d), t * 0.9, ink, 1.0);
                }
            }
        }
        Icon::Sliders => {
            for (i, at) in [0.35, -0.4, 0.1].into_iter().enumerate() {
                let yy = y + (i as f32 - 1.0) * s * 0.65;
                c.line((x - s * 0.9, yy), (x + s * 0.9, yy), t * 0.8, ink, 0.75);
                c.disc(x + s * at, yy, s * 0.24, ink, 1.0);
            }
        }
    }
}

/// The menu for an output `w` x `h`.
pub(super) fn paint(v: &View, w: u32, h: u32) -> Option<(u32, u32, Vec<[u8; 4]>)> {
    if w < 320 || h < 180 {
        return None;
    }
    let k = (w as f32 * 0.82 / W).min(h as f32 * 0.86 / H);
    let (pw, ph) = (((W + 2.0 * MARGIN) * k).round() as u32, ((H + 2.0 * MARGIN) * k).round() as u32);
    let mut c = Canvas::new(pw.min(w), ph.min(h));
    let mut hits: Vec<(Area, Hit)> = Vec::new();
    // A length, a place across or down the window, and a text's size.
    let s = |n: f32| n * k;
    let at = |n: f32| (n + MARGIN) * k;
    let ts = v.text;
    let px = |n: f32| (n * k * ts).max(9.0);
    let area = |x0: f32, y0: f32, x1: f32, y1: f32| (at(x0), at(y0), at(x1), at(y1));

    // The window.
    let solid = 1.0 - f32::from(v.see) / 100.0;
    let window = area(0.0, 0.0, W, H);
    c.shadow(window, s(26.0), s(MARGIN), 0.55);
    c.block(window, s(26.0), Fill::Down([29, 22, 16], ink::GROUND), solid.max(0.05));
    // The pages' rail: its right side is straight, so it is cut from a wider round box.
    const RAIL: f32 = 268.0;
    c.block(area(0.0, 0.0, RAIL, H), s(26.0), Fill::Down(ink::RAIL, [24, 18, 13]), 0.55);
    c.frame(window, s(26.0), s(1.4).max(1.0), ink::EDGE, 0.9);

    // Who it is.
    c.logo(at(24.0), at(22.0), s(58.0));
    c.text(at(92.0), at(42.0), s(33.0), Face::Head, ink::TEXT, 1.0, "POTATO");
    c.text(at(92.0) + pen::width(s(33.0), Face::Head, "POTATO") + s(7.0), at(46.0), s(14.0), Face::Strong, ink::SOFT, 1.0, larp_gpu::build_name());
    c.text(at(93.0), at(67.0), s(14.0), Face::Body, ink::FAINT, 1.0, larp_core::i18n::text("look.subtitle"));

    // The pages.
    let mut y = 112.0;
    for (i, (which, name)) in v.tabs.iter().enumerate() {
        let here = i == v.tab;
        let (y0, y1) = (y, y + 48.0);
        if here {
            c.block(area(14.0, y0, RAIL - 14.0, y1), s(13.0), Fill::Across(ink::ACCENT, ink::ACCENT_DEEP), 1.0);
        }
        let colour = if here { ink::DARK } else { ink::SOFT };
        icon(&mut c, *which, at(42.0), at((y0 + y1) / 2.0), s(10.5), colour);
        let name = pen::fitted(px(18.0), Face::Strong, name, s(RAIL - 14.0 - 66.0 - 12.0));
        c.text(at(66.0), at((y0 + y1) / 2.0), px(18.0), Face::Strong, colour, 1.0, &name);
        hits.push((area(14.0, y0, RAIL - 14.0, y1), Hit::Tab(i)));
        y = y1 + 5.0;
    }
    // How to go from page to page.
    let foot = H - 38.0;
    {
        let (a, b) = if v.pad { ("LB", "RB") } else { ("Q", "E") };
        let mut x = 28.0;
        x += key(&mut c, at(x), at(foot), k, a) / k + 6.0;
        x += key(&mut c, at(x), at(foot), k, b) / k + 10.0;
        c.text(at(x), at(foot), s(14.5), Face::Body, ink::FAINT, 1.0, &v.words.page);
    }

    // The page's name, and a word from the menu at its right.
    let (lx0, lx1) = (RAIL + 34.0, 1046.0);
    let (hx0, hx1) = (1070.0, W - 32.0);
    let name = v.tabs.get(v.tab).map_or("", |t| t.1.as_str());
    c.text(at(lx0), at(47.0), s(35.0), Face::Head, ink::TEXT, 1.0, name);
    let mut room = W - 32.0 - lx0;
    if let Some(toast) = &v.toast {
        let size = px(15.5);
        let toast = pen::fitted(size, Face::Strong, toast, s(620.0));
        let tw = pen::width(size, Face::Strong, &toast) / k + 52.0;
        let tx = W - 32.0 - tw;
        c.block(area(tx, 30.0, W - 32.0, 68.0), s(19.0), Fill::Flat(ink::ACCENT), 0.17);
        c.frame(area(tx, 30.0, W - 32.0, 68.0), s(19.0), s(1.2).max(1.0), ink::ACCENT, 0.7);
        c.disc(at(tx + 21.0), at(49.0), s(4.5), ink::ACCENT, 1.0);
        c.text(at(tx + 34.0), at(49.0), size, Face::Strong, ink::ACCENT, 1.0, &toast);
        room -= tw + 20.0;
    }
    let about = pen::fitted(px(16.0), Face::Body, &v.about, s(room));
    c.text(at(lx0), at(81.0), px(16.0), Face::Body, ink::FAINT, 1.0, &about);

    // The rows: cards of one height, scrolled so that the one picked is in sight.
    let (top, bottom) = (108.0, H - 76.0);
    let (row_h, gap, head_h) = (52.0 * (1.0 + (ts - 1.0) * 0.6), 6.0, 42.0);
    let mut places = Vec::with_capacity(v.lines.len());
    let mut y = top;
    for (i, line) in v.lines.iter().enumerate() {
        let tall = match line {
            Line::Heading(_) => head_h - if i == 0 { 8.0 } else { 0.0 },
            Line::Row { .. } => row_h,
        };
        places.push((y, y + tall));
        y += tall + gap;
    }
    let end = y - gap;
    let mut scroll = 0.0f32;
    if let Some(&(y0, y1)) = places.get(v.picked) {
        // (With the heading above a section's first row.)
        let first = match v.picked.checked_sub(1).map(|i| &v.lines[i]) {
            Some(Line::Heading(_)) => places[v.picked - 1].0,
            _ => y0,
        };
        let peek = if v.picked + 1 < places.len() { row_h * 0.75 } else { 0.0 };
        scroll = (y1 + peek - bottom).max(0.0);
        if first - scroll < top {
            scroll = first - top;
        }
    }
    let scroll = scroll.clamp(0.0, (end - bottom).max(0.0));
    let mut n = 0;
    for (i, (line, &(y0, y1))) in v.lines.iter().zip(&places).enumerate() {
        let row = n;
        if matches!(line, Line::Row { .. }) {
            n += 1;
        }
        let (y0, y1) = (y0 - scroll, y1 - scroll);
        // At the ends a row fades out as it leaves.
        let inside = ((y1.min(bottom) - y0.max(top)) / (y1 - y0)).clamp(0.0, 1.0);
        if inside < 0.35 {
            continue;
        }
        c.fade = if inside >= 0.999 { 1.0 } else { (inside - 0.35) * 0.9 };
        let mid = at((y0 + y1) / 2.0);
        match line {
            Line::Heading(title) => {
                c.text(at(lx0 + 2.0), at(y1 - 13.0), px(15.5), Face::Strong, ink::ACCENT, 1.0, title);
            }
            Line::Row { label, value, values, control, dim, pending } => {
                let picked = i == v.picked;
                let card = area(lx0, y0, lx1, y1);
                let main = matches!(control, Control::Action(_, Look::Main));
                let danger = matches!(control, Control::Action(_, Look::Danger));
                if picked {
                    let (a, b, edge) = if main {
                        (ink::ACCENT, ink::ACCENT_DEEP, ink::ACCENT)
                    } else if danger {
                        ([112, 42, 30], [74, 32, 24], ink::BAD)
                    } else {
                        ([86, 61, 33], [62, 46, 31], ink::ACCENT)
                    };
                    c.block(card, s(13.0), Fill::Across(a, b), 1.0);
                    c.frame(card, s(13.0), s(1.8).max(1.0), edge, 0.95);
                } else {
                    c.block(card, s(13.0), Fill::Flat(ink::CARD), 0.72);
                }
                let strong = if picked && main { ink::DARK } else if *dim { ink::FAINT } else { ink::TEXT };
                let mut x = lx0 + 20.0;
                if let Control::Action(which, _) = control {
                    let colour = if picked && main { ink::DARK } else if danger { ink::BAD } else { ink::ACCENT };
                    icon(&mut c, *which, at(x + 10.0), mid, s(11.0), colour);
                    x += 38.0;
                }
                if *pending {
                    c.disc(at(lx0 + 10.0), mid, s(3.6), ink::WARN, 1.0);
                }
                const FIELD: f32 = 300.0;
                let end = if matches!(control, Control::Choice) { lx1 - FIELD - 30.0 } else { lx1 - 170.0 };
                let label = pen::fitted(px(18.5), Face::Strong, label, s(end - x));
                c.text(at(x), mid, px(18.5), Face::Strong, strong, 1.0, &label);
                hits.push((card, Hit::Row(row)));
                match control {
                    Control::Switch(on) => {
                        let (sx0, sx1, tall) = (lx1 - 74.0, lx1 - 20.0, 28.0);
                        let my = (y0 + y1) / 2.0;
                        let track = if !*on {
                            Fill::Flat([84, 68, 53])
                        } else if *dim {
                            Fill::Flat(ink::FAINT)
                        } else {
                            Fill::Across(ink::ACCENT_DEEP, ink::ACCENT)
                        };
                        c.block(area(sx0, my - tall / 2.0, sx1, my + tall / 2.0), s(tall / 2.0), track, 1.0);
                        let knob = if *on { sx1 - tall / 2.0 } else { sx0 + tall / 2.0 };
                        c.disc(at(knob), mid, s(tall / 2.0 - 4.0), ink::TEXT, 1.0);
                        let word = if *on { &v.words.on } else { &v.words.off };
                        c.text_right(at(sx0 - 14.0), mid, px(17.0), Face::Body, if picked { ink::TEXT } else { ink::SOFT }, 1.0, word);
                    }
                    Control::Choice => {
                        // The value between its two arrows, which stay where they are.
                        let (fx0, fx1) = (lx1 - FIELD - 16.0, lx1 - 16.0);
                        let my = (y0 + y1) / 2.0;
                        c.block(area(fx0, my - 17.0, fx1, my + 17.0), s(10.0), Fill::Flat([0, 0, 0]), if picked { 0.28 } else { 0.16 });
                        let many = values.len() > 1 && !*dim;
                        if many {
                            let colour = if picked { ink::ACCENT } else { ink::FAINT };
                            for (x, way) in [(fx0 + 17.0, -1.0f32), (fx1 - 17.0, 1.0)] {
                                let (a, b) = (s(4.0) * way, s(6.5));
                                c.line((at(x) - a, mid - b), (at(x) + a, mid), s(2.3), colour, 1.0);
                                c.line((at(x) + a, mid), (at(x) - a, mid + b), s(2.3), colour, 1.0);
                            }
                            hits.push((area(fx0 - 4.0, y0, fx0 + 40.0, y1), Hit::Less(row)));
                            hits.push((area(fx1 - 40.0, y0, fx1 + 16.0, y1), Hit::More(row)));
                        }
                        let shown = pen::fitted(px(17.0), Face::Body, value, s(FIELD - 72.0));
                        let colour = if *dim { ink::FAINT } else if picked { ink::TEXT } else { ink::SOFT };
                        c.text_center(at((fx0 + fx1) / 2.0), mid, px(17.0), Face::Body, colour, 1.0, &shown);
                    }
                    Control::Action(..) => {
                        let colour = if picked && main { ink::DARK } else { ink::SOFT };
                        let shown = pen::fitted(px(15.5), Face::Body, value, s(150.0 + end - x) - pen::width(px(18.5), Face::Strong, &label));
                        c.text_right(at(lx1 - 22.0), mid, px(15.5), Face::Body, colour, 0.9, &shown);
                    }
                }
            }
        }
    }
    c.fade = 1.0;
    // More above or below: a thin bar beside the rows, as long as the part shown.
    let total = end - top;
    if total > bottom - top + 0.5 {
        let shown = (bottom - top) / total;
        let y0 = top + (bottom - top) * (scroll / total);
        let bar = area(lx1 + 9.0, y0, lx1 + 13.0, (y0 + (bottom - top) * shown).min(bottom));
        c.block(bar, s(2.0), Fill::Flat(ink::SOFT), 0.4);
    }

    // What the row picked does.
    c.block(area(hx0, top, hx1, bottom), s(18.0), Fill::Down([46, 35, 26], [34, 26, 19]), 0.8);
    let (tx0, tx1) = (hx0 + 26.0, hx1 - 26.0);
    let wide = s(tx1 - tx0);
    let mut y = top + 40.0;
    for line in pen::wrapped(s(25.0), Face::Head, &v.help_title, wide).iter().take(2) {
        c.text(at(tx0), at(y), s(25.0), Face::Head, ink::TEXT, 1.0, line);
        y += 30.0;
    }
    y += 2.0;
    let step = 25.0 * ts;
    let help = v.help_text.replace('\u{2014}', "-");
    for line in pen::wrapped(px(16.5), Face::Body, &help, wide).iter().take(10) {
        c.text(at(tx0), at(y), px(16.5), Face::Body, ink::SOFT, 1.0, line);
        y += step;
    }
    // The notes stand at the foot, and the values take the room between.
    let mut notes: Vec<(String, Rgb)> = Vec::new();
    for note in &v.notes {
        let (warn, plain) = note.split_once('\t').unwrap_or((note.as_str(), ""));
        for (part, colour) in [(warn, ink::ACCENT), (plain, ink::FAINT)] {
            notes.extend(pen::wrapped(px(14.5), Face::Body, part, wide).into_iter().map(|l| (l, colour)));
        }
    }
    let note_step = 21.0 * ts;
    let notes_top = (bottom - 22.0 - note_step * notes.len() as f32).max(y + 6.0);
    if v.options.len() > 1 {
        y += 10.0;
        let title = if v.choosing.is_some() { &v.words.choose } else { &v.words.options };
        c.text(at(tx0), at(y), px(14.5), Face::Strong, if v.choosing.is_some() { ink::ACCENT } else { ink::FAINT }, 1.0, title);
        y += 24.0;
        let tall = 34.0 * ts;
        let fits = (((notes_top - 14.0 - y) / tall).floor() as usize).max(1);
        let current = v.options.iter().position(|o| o.1).unwrap_or(0);
        let focus = v.choosing.unwrap_or(current);
        let first = focus.saturating_sub(fits / 2).min(v.options.len().saturating_sub(fits));
        for (i, (option, now)) in v.options.iter().enumerate().skip(first).take(fits) {
            let mid = y + tall / 2.0 - 6.0;
            let box_ = area(tx0 - 10.0, mid - tall / 2.0 + 1.0, tx1 + 10.0, mid + tall / 2.0 - 1.0);
            if v.choosing == Some(i) {
                c.block(box_, s(9.0), Fill::Across([112, 78, 36], [76, 55, 32]), 1.0);
                c.frame(box_, s(9.0), s(1.3).max(1.0), ink::ACCENT, 0.8);
            }
            let (dx, dy) = (at(tx0 + 8.0), at(mid));
            c.block((dx - s(7.0), dy - s(7.0), dx + s(7.0), dy + s(7.0)), s(7.0), Fill::Flat([0, 0, 0]), 0.3);
            c.frame((dx - s(7.0), dy - s(7.0), dx + s(7.0), dy + s(7.0)), s(7.0), s(1.6).max(1.0), if *now { ink::ACCENT } else { ink::FAINT }, 1.0);
            if *now {
                c.disc(dx, dy, s(3.6), ink::ACCENT, 1.0);
            }
            let colour = if *now || v.choosing == Some(i) { ink::TEXT } else { ink::SOFT };
            let face = if *now { Face::Strong } else { Face::Body };
            let more = if i == first && first > 0 || i + 1 == first + fits && i + 1 < v.options.len() { "  …" } else { "" };
            let option = pen::fitted(px(16.0), face, &(option.replace('\u{2014}', "-") + more), wide - s(28.0));
            c.text(at(tx0 + 26.0), dy, px(16.0), face, colour, 1.0, &option);
            hits.push((box_, Hit::Value(i)));
            y += tall;
        }
    }
    let mut y = notes_top;
    for (line, colour) in notes {
        if y > bottom - 14.0 {
            break;
        }
        c.text(at(tx0), at(y), px(14.5), Face::Body, colour, 1.0, &line);
        y += note_step;
    }

    // The keys, from the right.
    let words = &v.words;
    let keys: [(&str, &str, &str); 6] = [
        ("Esc", "B", &words.close),
        ("F", "Y", &words.reset),
        ("Space", "X", &words.default),
        ("Enter", "A", &words.pick),
        ("← →", "← →", &words.change),
        ("↑ ↓", "↑ ↓", ""),
    ];
    let mut x = W - 32.0;
    for (word, pad, what) in keys {
        if !what.is_empty() {
            x -= pen::width(s(15.0), Face::Body, what) / k;
            if x < lx0 + 40.0 {
                break;
            }
            c.text(at(x), at(foot), s(15.0), Face::Body, ink::SOFT, 1.0, what);
            x -= 9.0;
        }
        let cap = if v.pad { pad } else { word };
        x -= key_width(k, cap) / k;
        key(&mut c, at(x), at(foot), k, cap);
        x -= if what.is_empty() { 0.0 } else if word == "← →" { 6.0 } else { 24.0 };
    }

    // A question: over everything, and only its two answers can be clicked.
    if let Some(q) = &v.question {
        hits.clear();
        c.block(window, s(26.0), Fill::Flat([10, 7, 5]), 0.72);
        let (qw, text) = (640.0, pen::wrapped(px(18.0), Face::Body, &q.text, s(640.0 - 80.0)));
        let qh = 190.0 + 28.0 * ts * text.len() as f32;
        let (x0, y0) = ((W - qw) / 2.0, (H - qh) / 2.0);
        let card = area(x0, y0, x0 + qw, y0 + qh);
        c.shadow(card, s(24.0), s(40.0), 0.6);
        c.block(card, s(24.0), Fill::Down([56, 42, 30], ink::RAIL), 1.0);
        c.frame(card, s(24.0), s(1.5).max(1.0), if q.danger { ink::BAD } else { ink::ACCENT }, 0.75);
        c.text(at(x0 + 40.0), at(y0 + 52.0), s(31.0), Face::Head, ink::TEXT, 1.0, &q.title);
        let mut y = y0 + 94.0;
        for line in &text {
            c.text(at(x0 + 40.0), at(y), px(18.0), Face::Body, ink::SOFT, 1.0, line);
            y += 28.0 * ts;
        }
        let (by0, by1, half) = (y0 + qh - 78.0, y0 + qh - 28.0, (qw - 80.0 - 14.0) / 2.0);
        for (i, (word, cap, hit)) in
            [(&q.yes, if v.pad { "A" } else { "Enter" }, Hit::Yes), (&q.no, if v.pad { "B" } else { "Esc" }, Hit::No)].into_iter().enumerate()
        {
            let bx = x0 + 40.0 + i as f32 * (half + 14.0);
            let button = area(bx, by0, bx + half, by1);
            let (fill, colour) = match (i, q.danger) {
                (0, false) => (Fill::Across(ink::ACCENT, ink::ACCENT_DEEP), ink::DARK),
                (0, true) => (Fill::Across([222, 88, 62], [186, 62, 44]), ink::TEXT),
                _ => (Fill::Flat(ink::CARD_HI), ink::TEXT),
            };
            c.block(button, s(13.0), fill, 1.0);
            let word = pen::fitted(px(18.0), Face::Strong, word, s(half - 90.0));
            let all = pen::width(px(18.0), Face::Strong, &word) + s(12.0) + key_width(k, cap);
            let start = at(bx + half / 2.0) - all / 2.0;
            let mid = at((by0 + by1) / 2.0);
            let wide = c.text(start, mid, px(18.0), Face::Strong, colour, 1.0, &word);
            key(&mut c, start + wide + s(12.0), mid, k, cap);
            hits.push((button, hit));
        }
    }
    *PLACES.lock().unwrap_or_else(|e| e.into_inner()) = ((c.w as f32, c.h as f32), hits);
    Some(c.done())
}

/// Whether a pad's buttons go by their PlayStation names here, as in the game's own prompts.
static PLAYSTATION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn playstation_buttons(on: bool) {
    PLAYSTATION.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// The PlayStation name of a pad's button. The four with a mark are painted ([`mark`]).
fn pad_name(cap: &str) -> &str {
    match cap {
        "LB" => "L1",
        "RB" => "R1",
        other => other,
    }
}

/// The mark a PlayStation pad has where an Xbox pad has the letter `cap`, around `(x, y)`.
fn mark(c: &mut Canvas, (x, y): (f32, f32), k: f32, cap: &str) -> bool {
    let (r, t) = (5.6 * k, (1.9 * k).max(1.2));
    match cap {
        "A" => {
            let (r, colour) = (r * 0.86, [143, 176, 232]);
            c.line((x - r, y - r), (x + r, y + r), t, colour, 1.0);
            c.line((x - r, y + r), (x + r, y - r), t, colour, 1.0);
        }
        "B" => c.frame((x - r, y - r, x + r, y + r), r, t, [236, 116, 108], 1.0),
        "X" => {
            let r = r * 0.9;
            c.frame((x - r, y - r, x + r, y + r), 0.8 * k, t, [226, 150, 204], 1.0);
        }
        "Y" => {
            let (top, left, right) = ((x, y - r * 1.1), (x - r * 1.08, y + r * 0.75), (x + r * 1.08, y + r * 0.75));
            for (a, b) in [(top, left), (left, right), (right, top)] {
                c.line(a, b, t, [98, 206, 172], 1.0);
            }
        }
        _ => return false,
    }
    true
}

fn key_width(k: f32, cap: &str) -> f32 {
    (pen::width(13.5 * k, Face::Strong, cap) + 16.0 * k).max(27.0 * k)
}

/// A key's cap from `x` with its middle at `mid`; how wide it is.
fn key(c: &mut Canvas, x: f32, mid: f32, k: f32, cap: &str) -> f32 {
    let w = key_width(k, cap);
    let playstation = PLAYSTATION.load(std::sync::atomic::Ordering::Relaxed);
    let cap = if playstation { pad_name(cap) } else { cap };
    let r = if cap.len() == 1 && cap.chars().all(|c| matches!(c, 'A' | 'B' | 'X' | 'Y')) { 13.5 } else { 7.0 };
    c.block((x, mid - 13.5 * k, x + w, mid + 13.5 * k), r * k, Fill::Flat(ink::CARD_HI), 1.0);
    c.frame((x, mid - 13.5 * k, x + w, mid + 13.5 * k), r * k, (1.2 * k).max(1.0), ink::FAINT, 0.65);
    if !(playstation && mark(c, (x + w / 2.0, mid), k, cap)) {
        c.text_center(x + w / 2.0, mid, 13.5 * k, Face::Strong, ink::TEXT, 1.0, cap);
    }
    w
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// The tests that read [`PLACES`] take turns.
    static ONE: Mutex<()> = Mutex::new(());

    /// `hit` is everywhere in the picture, until the guard goes.
    pub(crate) fn everywhere(hit: Hit) -> std::sync::MutexGuard<'static, ()> {
        let one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        *PLACES.lock().unwrap() = ((100.0, 100.0), vec![((-1e6, -1e6, 1e6, 1e6), hit)]);
        one
    }

    /// A picture written as a .ppm over a grey ground.
    pub(crate) fn write(path: &std::path::Path, (w, h, px): (u32, u32, Vec<[u8; 4]>)) {
        let mut out = format!("P6 {w} {h} 255\n").into_bytes();
        for [r, g, b, a] in px {
            for (c, under) in [(r, 92u32), (g, 110), (b, 126)] {
                out.push(((u32::from(c) * u32::from(a) + under * (255 - u32::from(a))) / 255) as u8);
            }
        }
        std::fs::write(path, out).expect("written");
    }

    pub(crate) fn sample() -> View {
        let row = |label: &str, value: &str, control| Line::Row {
            label: label.into(),
            value: value.into(),
            values: vec!["a".into(), "b".into(), "c".into()],
            control,
            dim: false,
            pending: false,
        };
        let mut lines = vec![
            Line::Heading("Game".into()),
            row("Resume", "", Control::Action(Icon::Play, Look::Main)),
            row("Restart game", "", Control::Action(Icon::Again, Look::Plain)),
            row("Quit game", "", Control::Action(Icon::Power, Look::Danger)),
            Line::Heading("Quick settings".into()),
        ];
        for i in 0..14 {
            lines.push(if i % 2 == 0 { row("Rain fix", "", Control::Switch(i % 4 == 0)) } else { row("Frame generation", "2x", Control::Choice) });
        }
        View {
            tabs: [Icon::Play, Icon::Screen, Icon::Picture, Icon::Bolt, Icon::Drop, Icon::Pad, Icon::Bars, Icon::Chip, Icon::Sliders]
                .into_iter()
                .enumerate()
                .map(|(i, icon)| (icon, format!("Page {i}")))
                .collect(),
            tab: 0,
            about: "Pause, restart or leave.".into(),
            lines,
            picked: 1,
            help_title: "Resume".into(),
            help_text: "Some help that is long enough to go over more than one line of the panel.".into(),
            options: vec![("off".into(), false), ("2x".into(), true), ("3x".into(), false)],
            choosing: None,
            notes: vec!["Applies at once.\tplain".into()],
            toast: Some("Restart the game to use 2 changes".into()),
            pad: false,
            question: None,
            see: 6,
            text: 1.0,
            words: Words {
                on: "On".into(),
                off: "Off".into(),
                options: "Values".into(),
                choose: "Choose a value".into(),
                change: "Change".into(),
                pick: "Choose".into(),
                default: "Default".into(),
                page: "Change page".into(),
                reset: "Reset page".into(),
                close: "Close".into(),
            },
        }
    }

    #[test]
    fn paints_at_every_size_and_knows_its_controls() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = sample();
        for (w, h) in [(1280, 720), (1920, 1080), (2560, 1080), (3840, 2160)] {
            for picked in [1, 9, 18] {
                v.picked = picked;
                let (pw, ph, px) = paint(&v, w, h).expect("painted");
                assert_eq!(px.len(), (pw * ph) as usize);
                assert!(pw <= w && ph <= h);
                let places = PLACES.lock().unwrap().clone();
                let rows = places.1.iter().filter(|(_, h)| matches!(h, Hit::Row(_))).count();
                assert!(rows >= 8, "{rows} rows in sight");
                // The row picked can be clicked. (Two headings stand before the later ones.)
                let n = if picked < 5 { picked - 1 } else { picked - 2 };
                assert!(places.1.iter().any(|(_, h)| *h == Hit::Row(n)), "row {n} is not in sight");
            }
        }
        assert!(paint(&v, 100, 60).is_none());
    }

    #[test]
    fn a_question_takes_every_click() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let mut v = sample();
        v.question = Some(Question { title: "Quit?".into(), text: "Sure?".into(), yes: "Quit".into(), no: "Stay".into(), danger: true });
        paint(&v, 1920, 1080).expect("painted");
        let hits: Vec<Hit> = PLACES.lock().unwrap().1.iter().map(|p| p.1).collect();
        assert_eq!(hits, [Hit::Yes, Hit::No]);
    }
}
