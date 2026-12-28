//! One icon movie with every device's pictures in it, and the switch between
//! them while it is on screen.
//!
//! The title's movies load the icon movie once and keep it, so a movie with
//! one device's pictures shows them until it is loaded again. [`combine`]
//! puts the title's own pictures, the key caps and the PlayStation symbols
//! into one movie instead: each icon's sprite holds three sprites, one for
//! each device, whose classes (ours, [`CLASSES`]) show them only while the
//! digit at the end of a text in the movie ([`TEXT`]) is theirs: when one is
//! made, and in every frame after. (A text, since the title's script engine
//! reads a number only the first time.) The classes the icons have already cannot do it: the
//! movies that load this one bring their own of the same names, which win. [`Switch`] finds that text in the title's memory and writes
//! the digit of the device in use there.
//! That happens only when the player changes to another device.

use std::collections::HashSet;

/// The text whose next character is the digit of the set shown.
const TEXT: &[u8] = b"potato pictures: ";
/// Pictures of one set are this far from the title's own in shape and sprite
/// numbers; the title's own content of a sprite is at [`SETS`] times this.
const APART: u16 = 1000;
/// The classes of the three sets, by their number.
const CLASSES: [&str; SETS] = ["PotatoPictures0", "PotatoPictures1", "PotatoPictures2", "PotatoPictures3"];
/// The title's own pictures, the key caps, the PlayStation symbols, the key caps at the wheel.
pub(super) const SETS: usize = 4;
/// The icon movie's own class on the title's sprite class: ours are made like it.
const MODEL: &str = "SpriteAsset";

const DEFINE_SHAPE_3: u16 = 32;
const DEFINE_SPRITE: u16 = 39;
const PLACE_OBJECT_2: u16 = 26;
const SYMBOL_CLASS: u16 = 76;
const DO_ABC: u16 = 82;

/// The title's movie and its redrawn copies, in the order of [`SETS`].
/// Gives the movie with all of them, showing the set `shown` to begin with.
/// `None` when a movie is not built the way the icon movie is.
pub(super) fn combine(movies: [&[u8]; SETS], shown: u8) -> Option<Vec<u8>> {
    let (first, stock) = tags(movies[0])?;
    let sets = [tags(movies[1])?.1, tags(movies[2])?.1, tags(movies[3])?.1];
    if sets.iter().any(|set| set.len() != stock.len()) {
        return None;
    }
    let ids: HashSet<u16> = stock
        .iter()
        .filter(|tag| tag.code == DEFINE_SHAPE_3 || tag.code == DEFINE_SPRITE)
        .map(|tag| u16_at(tag.body, 0))
        .collect::<Option<_>>()?;
    if ids.iter().any(|&id| id >= APART) {
        return None;
    }
    let mut out = movies[0].get(..first)?.to_vec();
    let sprites = stock.iter().filter(|tag| tag.code == DEFINE_SPRITE);
    let sprites: Vec<u16> = sprites.map(|tag| u16_at(tag.body, 0)).collect::<Option<_>>()?;
    let (mut switched, mut named) = (false, false);
    for (at, tag) in stock.iter().enumerate() {
        match tag.code {
            DEFINE_SHAPE_3 => {
                put(&mut out, tag.code, tag.body)?;
                for (set, by) in sets.iter().zip(1..) {
                    let theirs = set.get(at).filter(|t| t.code == tag.code)?;
                    put(&mut out, tag.code, &renumbered(theirs.body, 0, by)?)?;
                }
            }
            DEFINE_SPRITE => {
                let id = u16_at(tag.body, 0)?;
                for (by, pictures) in [(SETS as u16, 0), (1, 1), (2, 2), (3, 3)] {
                    put(&mut out, tag.code, &sprite_of(tag.body, id + by * APART, pictures)?)?;
                }
                let mut all = tag.body.get(..4)?.to_vec();
                for (depth, from) in [(1u16, SETS as u16), (2, 1), (3, 2), (4, 3)] {
                    let mut place = vec![0x06];
                    place.extend(depth.to_le_bytes());
                    place.extend((id + from * APART).to_le_bytes());
                    place.push(0); // As it is: neither scaled, turned nor moved.
                    put(&mut all, PLACE_OBJECT_2, &place)?;
                }
                all.extend([0, 0]);
                put(&mut out, tag.code, &all)?;
            }
            DO_ABC => {
                // Flags and a name before the code.
                let code = 4 + tag.body.get(4..)?.iter().position(|&b| b == 0)? + 1;
                let mut body = tag.body.get(..code)?.to_vec();
                body.extend(with_classes(tag.body.get(code..)?, shown)?);
                put(&mut out, tag.code, &body)?;
                switched = true;
            }
            SYMBOL_CLASS => {
                // A count, then a sprite and its class's name for each.
                let count = u16_at(tag.body, 0)?.checked_add(u16::try_from(sprites.len() * SETS).ok()?)?;
                let mut body = [&count.to_le_bytes(), tag.body.get(2..)?].concat();
                for sprite in &sprites {
                    for (from, class) in [SETS as u16, 1, 2, 3].into_iter().zip(CLASSES) {
                        body.extend((sprite + from * APART).to_le_bytes());
                        body.extend(class.as_bytes());
                        body.push(0);
                    }
                }
                put(&mut out, tag.code, &body)?;
                named = true;
            }
            _ => out.extend(tag.whole),
        }
    }
    let len = u32::try_from(out.len()).ok()?.to_le_bytes();
    out.get_mut(4..8)?.copy_from_slice(&len);
    (switched && named).then_some(out)
}

struct Tag<'a> {
    code: u16,
    body: &'a [u8],
    whole: &'a [u8],
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(*bytes.get(at..)?.first_chunk()?))
}

/// The length of a movie's header, and its tags.
fn tags(movie: &[u8]) -> Option<(usize, Vec<Tag<'_>>)> {
    let first = 8 + (5 + 4 * usize::from(movie.get(8)? >> 3)).div_ceil(8) + 4;
    Some((first, tags_from(movie, first)?))
}

fn tags_from(bytes: &[u8], first: usize) -> Option<Vec<Tag<'_>>> {
    let (mut at, mut found) = (first, Vec::new());
    while at < bytes.len() {
        let header = u16_at(bytes, at)?;
        let (mut body, mut len) = (at + 2, usize::from(header & 0x3F));
        if len == 0x3F {
            len = usize::try_from(u32::from_le_bytes(*bytes.get(body..)?.first_chunk()?)).ok()?;
            body += 4;
        }
        let end = body.checked_add(len)?;
        found.push(Tag { code: header >> 6, body: bytes.get(body..end)?, whole: bytes.get(at..end)? });
        at = end;
    }
    Some(found)
}

fn put(out: &mut Vec<u8>, code: u16, body: &[u8]) -> Option<()> {
    out.extend(((code << 6) | 0x3F).to_le_bytes());
    out.extend(u32::try_from(body.len()).ok()?.to_le_bytes());
    out.extend(body);
    Some(())
}

fn renumbered(body: &[u8], at: usize, by: u16) -> Option<Vec<u8>> {
    let id = u16_at(body, at)?.checked_add(by * APART)?;
    let mut body = body.to_vec();
    body.get_mut(at..at + 2)?.copy_from_slice(&id.to_le_bytes());
    Some(body)
}

/// A sprite's body as sprite `id`, with the pictures of set `by` in place of
/// the title's. It plays two frames that look the same: the class's
/// frame script runs in both, and the title's icons have no frames.
fn sprite_of(body: &[u8], id: u16, by: u16) -> Option<Vec<u8>> {
    const SHOW_FRAME: [u8; 2] = (1u16 << 6).to_le_bytes();
    let mut out = [id.to_le_bytes(), 2u16.to_le_bytes()].concat();
    for tag in tags_from(body, 4)? {
        match tag.code {
            // Flags, a depth, then the picture when the flags say so.
            PLACE_OBJECT_2 if tag.body.first()? & 2 != 0 => put(&mut out, tag.code, &renumbered(tag.body, 3, by)?)?,
            PLACE_OBJECT_2 => out.extend(tag.whole),
            0 | 1 => {}
            _ => return None,
        }
    }
    out.extend([SHOW_FRAME, SHOW_FRAME, [0, 0]].concat());
    Some(out)
}

/// Reads the movie's code; every number in it is a `u30` unless said.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Option<u8> {
        let byte = *self.bytes.get(self.at)?;
        self.at += 1;
        Some(byte)
    }

    fn number(&mut self) -> Option<u32> {
        let mut value = 0;
        for shift in (0..35).step_by(7) {
            let byte = self.byte()?;
            value |= u32::from(byte & 0x7F) << shift;
            if byte & 0x80 == 0 {
                break;
            }
        }
        Some(value)
    }

    fn skip(&mut self, bytes: usize) -> Option<()> {
        self.at = self.at.checked_add(bytes).filter(|&at| at <= self.bytes.len())?;
        Some(())
    }

    fn numbers(&mut self, count: u32) -> Option<()> {
        (0..count).try_for_each(|_| self.number().map(|_| ()))
    }

    /// A constant table's entries: its count is one more than it holds.
    fn entries(&mut self) -> Option<u32> {
        Some(self.number()?.saturating_sub(1))
    }

    fn traits(&mut self) -> Option<()> {
        for _ in 0..self.number()? {
            self.number()?;
            let kind = self.byte()?;
            self.numbers(2)?;
            if matches!(kind & 15, 0 | 6) && self.number()? != 0 {
                self.byte()?;
            }
            if kind & 0x40 != 0 {
                let count = self.number()?;
                self.numbers(count)?;
            }
        }
        Some(())
    }
}

fn number(mut value: u32) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let byte = (value & 0x7F) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return out;
        }
        out.push(byte | 0x80);
    }
}

/// The movie's code with [`CLASSES`] in it.
fn with_classes(code: &[u8], shown: u8) -> Option<Vec<u8>> {
    let mut r = Reader { bytes: code, at: 4 }; // After the version.
    // What replaces the bytes from one place to another, in order.
    let mut edits: Vec<(usize, usize, Vec<u8>)> = Vec::new();
    let count_to = |edits: &mut Vec<(usize, usize, Vec<u8>)>, from: usize, old: u32, new: u32| {
        edits.push((from, from + number(old).len(), number(new)));
    };

    // Integers of both kinds, then numbers of eight bytes.
    for _ in 0..2 {
        let count = r.entries()?;
        r.numbers(count)?;
    }
    let count = r.entries()?;
    r.skip(count as usize * 8)?;

    // Strings.
    let from = r.at;
    let strings = r.number()?;
    let mut texts = vec![String::new()];
    for _ in 1..strings {
        let len = r.number()? as usize;
        let start = r.at;
        r.skip(len)?;
        texts.push(String::from_utf8_lossy(code.get(start..r.at)?).into_owned());
    }
    let text = format!("{}{shown}", str::from_utf8(TEXT).ok()?);
    let added = ["visible", "addFrameScript", "potatoRefresh", CLASSES[0], CLASSES[1], CLASSES[2], CLASSES[3], "MovieClip", "charCodeAt", &text];
    count_to(&mut edits, from, strings, strings + 10);
    let bytes = added.iter().flat_map(|t| [number(t.len() as u32), t.as_bytes().to_vec()].concat()).collect();
    edits.push((r.at, r.at, bytes));

    // Namespaces: the public one, and the one of the language's own methods.
    let (mut public, mut language) = (None, None);
    let count = r.entries()?;
    for at in 1..=count {
        let kind = r.byte()?;
        let name = r.number()? as usize;
        if kind == 0x16 && texts.get(name)?.is_empty() {
            public = public.or(Some(at));
        }
        if texts.get(name)? == "http://adobe.com/AS3/2006/builtin" {
            language = language.or(Some(at));
        }
    }
    let (public, language) = (public?, language?);
    let count = r.entries()?;
    for _ in 0..count {
        let count = r.number()?;
        r.numbers(count)?;
    }

    // Names: ours are public ones of the first seven strings added; the last is
    // a class beside the one the model extends.
    let from = r.at;
    let names = r.number()?;
    let (mut name_texts, mut name_spaces) = (vec![0usize], vec![0]);
    for _ in 1..names {
        let (mut text, mut space) = (0, 0);
        match r.byte()? {
            0x07 | 0x0D => {
                space = r.number()?;
                text = r.number()? as usize;
            }
            0x09 | 0x0E => {
                text = r.number()? as usize;
                r.number()?;
            }
            0x0F | 0x10 | 0x1B | 0x1C => {
                r.number()?;
            }
            0x11 | 0x12 => {}
            _ => return None,
        }
        name_texts.push(text);
        name_spaces.push(space);
    }
    count_to(&mut edits, from, names, names + 9);
    let mut bytes: Vec<u8> = (0..7).flat_map(|at| [vec![0x07], number(public), number(strings + at)].concat()).collect();
    let names_end = r.at;
    let (clip, code_at) = (number(names + 7), number(names + 8));
    let [visible, in_frames, refresh] = [0, 1, 2].map(|at| number(names + at));
    let is_model = |name: usize| Some(texts.get(*name_texts.get(name)?)? == MODEL);

    // Methods: four for each class: the instance's maker, the refresh, the class's maker and the script's.
    let from = r.at;
    let methods = r.number()?;
    for _ in 0..methods {
        let count = r.number()?;
        r.numbers(count + 2)?;
        let flags = r.byte()?;
        if flags & 0x08 != 0 {
            for _ in 0..r.number()? {
                r.number()?;
                r.byte()?;
            }
        }
        if flags & 0x80 != 0 {
            r.numbers(count)?;
        }
    }
    count_to(&mut edits, from, methods, methods + 4 * SETS as u32);
    edits.push((r.at, r.at, vec![0; 4 * 4 * SETS]));
    if r.number()? != 0 {
        return None; // Metadata; the icon movie has none.
    }

    // Classes: ours extend the title's class of sprites with frames.
    let from = r.at;
    let classes = r.number()?;
    let mut model = None;
    for at in 0..classes {
        let name = r.number()? as usize;
        let extends = r.number()?;
        if r.byte()? & 8 != 0 {
            r.number()?;
        }
        let count = r.number()?;
        r.numbers(count)?;
        let maker = r.number()?;
        r.traits()?;
        if is_model(name)? && model.replace((at, extends, maker)).is_some() {
            return None;
        }
    }
    let (model, extends, model_maker) = model?;
    bytes.extend([vec![0x07], number(*name_spaces.get(extends as usize).filter(|&&space| space != 0)?), number(strings + 7)].concat());
    bytes.extend([vec![0x07], number(language), number(strings + 8)].concat());
    edits.push((names_end, names_end, bytes));
    count_to(&mut edits, from, classes, classes + SETS as u32);
    let instances = (0..SETS as u32).flat_map(|set| {
        let method = methods + set * 4;
        // Sealed, no interfaces; one trait: the refresh, a method.
        [number(names + 3 + set), clip.clone(), vec![1, 0], number(method), vec![1], refresh.clone(), vec![1, 0], number(method + 1)].concat()
    });
    edits.push((r.at, r.at, instances.collect()));
    let mut model_class_maker = 0;
    for at in 0..classes {
        let maker = r.number()?;
        r.traits()?;
        if at == model {
            model_class_maker = maker;
        }
    }
    edits.push((r.at, r.at, (0..SETS as u32).flat_map(|set| [number(methods + set * 4 + 2), vec![0]].concat()).collect()));

    // Scripts: one for each class, like the model's.
    let from = r.at;
    let scripts = r.number()?;
    let mut model_script = None;
    for _ in 0..scripts {
        let maker = r.number()?;
        let traits = r.at;
        if r.number()? == 1 && is_model(r.number()? as usize)? && r.byte()? == 4 {
            model_script = Some((maker, r.number()?));
        }
        r.at = traits;
        r.traits()?;
    }
    let (model_script, slot) = model_script?;
    count_to(&mut edits, from, scripts, scripts + SETS as u32);
    let ours = (0..SETS as u32).flat_map(|set| {
        [number(methods + set * 4 + 3), vec![1], number(names + 3 + set), vec![4], number(slot), number(classes + set)].concat()
    });
    edits.push((r.at, r.at, ours.collect()));

    // Bodies.
    let from = r.at;
    let bodies = r.number()?;
    let (mut maker, mut class_maker, mut script) = (None, None, None);
    for _ in 0..bodies {
        let method = r.number()?;
        let limits = [r.number()?, r.number()?, r.number()?, r.number()?];
        let len = r.number()?;
        let start = r.at;
        r.skip(len as usize)?;
        let body = (limits, code.get(start..r.at)?);
        let catches = r.number()?;
        r.numbers(catches * 5)?;
        r.traits()?;
        for (of, kept) in [(model_maker, &mut maker), (model_class_maker, &mut class_maker), (model_script, &mut script)] {
            if method == of {
                *kept = Some(body);
            }
        }
    }
    let ((maker, maker_code), class_maker, (script, script_code)) = (maker?, class_maker?, script?);
    // Makes the class and keeps it under its name, at the very end:
    // newclass, popscope for each scope, initproperty, returnvoid.
    let made = [&[0x58][..], &number(model)].concat();
    let made_at = script_code.windows(made.len()).rposition(|part| part == made)?;
    let scopes = script_code.get(made_at + made.len()..)?;
    // It starts by finding where the name goes: findpropstrict.
    if !script_code.starts_with(&[0xD0, 0x30, 0x5D]) {
        return None;
    }
    let mut found = Reader { bytes: script_code, at: 3 };
    is_model(found.number()? as usize)?.then_some(())?;
    // Then the classes above ours, outermost first, each found and pushed as
    // a scope, and the last once more to extend it. Ours has one more.
    let before = script_code.get(found.at..made_at)?;
    let above = before.get(..=before.iter().rposition(|&op| op == 0x30)?)?;
    if before.get(above.len())? != &0x60 {
        return None;
    }
    let pops = scopes.iter().take_while(|&&op| op == 0x1D).count();
    if scopes.get(pops)? != &0x68 || script_code.last()? != &0x47 || maker_code != [0xD0, 0x30, 0xD0, 0x49, 0, 0x47] {
        return None;
    }
    let put_body = |out: &mut Vec<u8>, method: u32, limits: [u32; 4], code: &[u8]| {
        out.extend(number(method));
        out.extend(limits.into_iter().flat_map(number));
        out.extend(number(code.len() as u32));
        out.extend(code);
        out.extend([0, 0]);
    };
    let mut ours = Vec::new();
    for set in 0..SETS as u32 {
        let method = methods + set * 4;
        let [_, _, scope, deepest] = maker;
        let (scope, deepest) = (scope + 1, deepest + 1);
        // super(); this.potatoRefresh();
        // this.addFrameScript(0, this.potatoRefresh, 1, this.potatoRefresh)
        let make = [
            &[0xD0, 0x30, 0xD0, 0x49, 0, 0xD0, 0x4F], &refresh[..], &[0, 0xD0, 0x24, 0, 0xD0, 0x66], &refresh,
            &[0x24, 1, 0xD0, 0x66], &refresh, &[0x4F], &in_frames, &[4, 0x47],
        ]
        .concat();
        put_body(&mut ours, method, [5, 1, scope, deepest], &make);
        // this.visible = "potato pictures: 0".charCodeAt(17) == the set's digit
        let refresh = [
            &[0xD0, 0x30, 0xD0, 0x2C], &number(strings + 9)[..], &[0x24, TEXT.len() as u8, 0x46], &code_at,
            &[1, 0x24, b'0' + set as u8, 0xAB, 0x61], &visible, &[0x47],
        ]
        .concat();
        put_body(&mut ours, method + 1, [4, 1, scope, deepest], &refresh);
        let [stack, locals, scope, deepest] = class_maker.0;
        put_body(&mut ours, method + 2, [stack, locals, scope + 1, deepest + 1], class_maker.1);
        let start = [&[0xD0, 0x30, 0x5D][..], &number(names + 3 + set), above, &[0x60], &clip, &[0x30, 0x60], &clip, &[0x58], &number(classes + set), &[0x1D], scopes.get(..pops)?, &[0x68], &number(names + 3 + set), &[0x47]].concat();
        let [stack, locals, scope, deepest] = script;
        put_body(&mut ours, method + 3, [stack, locals, scope, deepest + 1], &start);
    }
    count_to(&mut edits, from, bodies, bodies + 4 * SETS as u32);
    edits.push((r.at, r.at, ours));
    if r.at != code.len() {
        return None;
    }

    edits.sort_by_key(|&(from, to, _)| (from, to));
    let (mut out, mut at) = (Vec::with_capacity(code.len() + 1000), 0);
    for (from, to, bytes) in edits {
        out.extend(code.get(at..from)?);
        out.extend(bytes);
        at = to;
    }
    out.extend(code.get(at..)?);
    Some(out)
}

#[cfg(windows)]
pub(super) use memory::Switch;

#[cfg(windows)]
mod memory {
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
    use std::time::Duration;

    use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_PRIVATE, MEMORY_BASIC_INFORMATION, PAGE_READWRITE, VirtualQuery,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
    };

    use super::TEXT;

    /// Where the title's own heaps are; ours and the driver's are far above.
    const TITLE: std::ops::Range<usize> = 0x1_0000_0000..0x10_0000_0000;
    const PIECE_BYTES: usize = 1 << 20;

    /// Writes the digit of the pictures to show into every icon movie the
    /// title has loaded, on a thread of its own.
    pub(in super::super) struct Switch {
        wanted: AtomicU8,
        working: AtomicBool,
    }

    impl Switch {
        pub(in super::super) const fn new() -> Self {
            Self { wanted: AtomicU8::new(0), working: AtomicBool::new(false) }
        }

        /// Shows the pictures `shown` in the movies already loaded.
        pub(in super::super) fn to(&'static self, shown: u8) {
            self.wanted.store(shown, Ordering::SeqCst);
            if self.working.swap(true, Ordering::SeqCst) {
                return;
            }
            let work = move || {
                // SAFETY: this thread's own handle.
                unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
                self.work();
            };
            if std::thread::Builder::new().name("button pictures".into()).spawn(work).is_err() {
                self.working.store(false, Ordering::SeqCst);
            }
        }

        fn work(&self) {
            // The places known are written at once. The title makes a copy of
            // the text when an icon is first made, so each change also looks
            // for new ones: a second or so of one core, at low priority.
            let (mut places, mut written): (Vec<usize>, _) = (Vec::new(), None);
            loop {
                let shown = self.wanted.load(Ordering::SeqCst);
                if written != Some(shown) {
                    written = Some(shown);
                    places.retain(|&place| write(place, shown));
                    let started = std::time::Instant::now();
                    // With places known the picture is right already: the look for
                    // new ones takes its time, so that no frame waits for it.
                    let calm = !places.is_empty();
                    match search(calm, || self.wanted.load(Ordering::SeqCst) == shown) {
                        Some(found) => places = found,
                        None => continue, // another device meanwhile
                    }
                    places.retain(|&place| write(place, shown));
                    tracing::info!(
                        shown,
                        places = places.len(),
                        ms = started.elapsed().as_millis() as u64,
                        "prompts: the pictures on screen are switched"
                    );
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }

    /// Changes the digit after the text at `place`, when it is still there.
    fn write(place: usize, shown: u8) -> bool {
        let mut now = [0u8; TEXT.len() + 1];
        if !read(place, &mut now) || !now.starts_with(TEXT) || !matches!(now[TEXT.len()], b'0'..=b'3') {
            return false;
        }
        let digit = b'0' + shown;
        // SAFETY: the system checks the place and refuses one that is gone;
        // the text before it says that the byte is our movie's digit.
        unsafe {
            WriteProcessMemory(
                GetCurrentProcess(),
                (place + TEXT.len()) as *const c_void,
                (&raw const digit).cast(),
                1,
                std::ptr::null_mut(),
            ) != 0
        }
    }

    fn read(from: usize, into: &mut [u8]) -> bool {
        // SAFETY: the system checks the place; `into` is ours and that long.
        unsafe {
            ReadProcessMemory(
                GetCurrentProcess(),
                from as *const c_void,
                into.as_mut_ptr().cast(),
                into.len(),
                std::ptr::null_mut(),
            ) != 0
        }
    }

    /// Every place in the title's heaps with the text.
    /// None when `still` says no meanwhile. `calm`: with a pause after every few pieces.
    fn search(calm: bool, still: impl Fn() -> bool) -> Option<Vec<usize>> {
        let mut pieces = 0u32;
        let text = memchr::memmem::Finder::new(TEXT);
        let mut piece = vec![0u8; PIECE_BYTES];
        let mut found = Vec::new();
        let mut at = TITLE.start;
        while at < TITLE.end {
            let mut region = MEMORY_BASIC_INFORMATION::default();
            // SAFETY: the system fills the record, which is that long.
            if unsafe { VirtualQuery(at as *const c_void, &mut region, size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 {
                break;
            }
            let end = region.BaseAddress as usize + region.RegionSize;
            // Plain memory only: memory shared with the card is slow to read.
            if region.State == MEM_COMMIT && region.Type == MEM_PRIVATE && region.Protect == PAGE_READWRITE {
                let mut from = at;
                while from + TEXT.len() < end {
                    let bytes = (end - from).min(PIECE_BYTES);
                    pieces += 1;
                    if pieces.is_multiple_of(16) {
                        if !still() {
                            return None;
                        }
                        if calm {
                            std::thread::sleep(Duration::from_millis(3));
                        }
                    }
                    let Some(part) = piece.get_mut(..bytes) else { break };
                    if read(from, part) {
                        found.extend(text.find_iter(part).map(|place| from + place));
                    }
                    if bytes < PIECE_BYTES {
                        break;
                    }
                    // The end again, for a text across two pieces.
                    from += bytes - TEXT.len();
                }
            }
            at = end.max(at + 0x1000);
        }
        Some(found)
    }
}

#[cfg(test)]
mod tests {
    use super::{Reader, combine, number, tags};

    #[test]
    fn numbers_come_back_as_they_were_written() {
        for value in [0, 1, 127, 128, 300, 0x506F_7461, u32::MAX] {
            let bytes = number(value);
            let mut r = Reader { bytes: &bytes, at: 0 };
            assert_eq!(r.number(), Some(value));
            assert_eq!(r.at, bytes.len());
        }
    }

    #[test]
    fn a_movie_cut_short_or_without_code_is_refused() {
        let movie = super::super::fixtures::icon_movie(&super::super::fixtures::known_icons());
        assert!(tags(&movie).is_some());
        assert!(combine([&movie; 4], 1).is_none());
        assert!(combine([&movie[..movie.len() - 3]; 4], 1).is_none());
        assert!(combine([b""; 4], 1).is_none());
    }

    /// `LARP_TEST_ICON_MOVIE` names the title's own icon movie.
    #[test]
    #[ignore = "needs the title's icon movie"]
    fn the_titles_movie_takes_all_sets() {
        let path = std::env::var_os("LARP_TEST_ICON_MOVIE").unwrap();
        let movie = std::fs::read(&path).unwrap();
        let all = combine([&movie; 4], 2).unwrap();
        std::fs::write(std::path::Path::new(&path).with_extension("all.gfx"), &all).unwrap();
        assert_eq!(tags(&all).unwrap().1.len(), tags(&movie).unwrap().1.len() + 131 * 3 + 38 * 4);
    }
}
