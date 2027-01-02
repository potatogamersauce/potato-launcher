// SPDX-License-Identifier: GPL-3.0-or-later
// Original work Copyright (C) larpcity/larp contributors (GNU GPL v3.0).
// Modifications Copyright (C) 2026 Moriz Brasco (AMER — https://github.com/MorizBrasco/amer).
// Rewritten for Potato, 2026-12-24: shapes, the logo, one set of colours and text by its middle
// for the menu, the performance panels and the loading card. The way a text is drawn large with
// GDI and averaged down is from the panel this file held before (Darner's).
//! What Potato's own screens are drawn with: a picture on the processor with smooth shapes and
//! Windows' own fonts, laid over the game by each pixel's alpha (`super::show_painted`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub type Rgb = [u8; 3];

/// Potato's colours: roasted browns for the ground, cream for text, one golden accent.
pub mod ink {
    use super::Rgb;
    pub const GROUND: Rgb = [22, 17, 13];
    pub const RAIL: Rgb = [30, 23, 17];
    pub const CARD: Rgb = [40, 31, 23];
    pub const CARD_HI: Rgb = [58, 44, 31];
    pub const EDGE: Rgb = [78, 61, 45];
    pub const TEXT: Rgb = [248, 240, 228];
    pub const SOFT: Rgb = [201, 184, 163];
    pub const FAINT: Rgb = [146, 126, 105];
    pub const ACCENT: Rgb = [246, 173, 66];
    pub const ACCENT_DEEP: Rgb = [226, 122, 44];
    pub const DARK: Rgb = [33, 22, 12];
    pub const GOOD: Rgb = [158, 216, 126];
    pub const WARN: Rgb = [255, 206, 92];
    pub const BAD: Rgb = [240, 106, 80];
}

/// The faces: Segoe UI, its semibold, and Windows' narrow Bahnschrift for headings and figures
/// (Segoe UI where Windows has not got it; Microsoft YaHei UI for all of them in Chinese).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Body,
    Strong,
    Head,
}

impl Face {
    fn name(self, chinese: bool) -> (&'static str, i32) {
        match self {
            Face::Body if chinese => ("Microsoft YaHei UI", 400),
            Face::Strong | Face::Head if chinese => ("Microsoft YaHei UI", 700),
            Face::Body => ("Segoe UI", 400),
            Face::Strong => ("Segoe UI Semibold", 600),
            Face::Head => ("Bahnschrift SemiBold Condensed", 600),
        }
    }
}

/// How a shape is filled.
#[derive(Clone, Copy, Debug)]
pub enum Fill {
    Flat(Rgb),
    /// From the top colour to the bottom one.
    Down(Rgb, Rgb),
    /// From the left colour to the right one.
    Across(Rgb, Rgb),
}

/// A box: left, top, right, bottom.
pub type Area = (f32, f32, f32, f32);

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round().clamp(0.0, 255.0) as u8)
}

/// A colour between two others.
pub fn between(a: Rgb, b: Rgb, t: f32) -> Rgb {
    mix(a, b, t.clamp(0.0, 1.0))
}

/// A picture, its colours multiplied by their alpha.
#[derive(Clone)]
pub struct Canvas {
    pub w: u32,
    pub h: u32,
    px: Vec<[u8; 4]>,
    /// Texts get a dark edge, for a panel whose ground is nearly see-through.
    pub halo: bool,
    /// Multiplied into the alpha of what is drawn from here on.
    pub fade: f32,
}

impl Canvas {
    pub fn new(w: u32, h: u32) -> Canvas {
        Canvas { w, h, px: vec![[0; 4]; (w * h) as usize], halo: false, fade: 1.0 }
    }

    #[inline]
    fn put(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let a = (a * self.fade).min(1.0);
        if a <= 0.002 {
            return;
        }
        let keep = 1.0 - a;
        let p = &mut self.px[(y as u32 * self.w + x as u32) as usize];
        for i in 0..3 {
            p[i] = (f32::from(c[i]) * a + f32::from(p[i]) * keep + 0.5) as u8;
        }
        p[3] = (255.0 * a + f32::from(p[3]) * keep + 0.5) as u8;
    }

    /// Every pixel near `(x0, y0, x1, y1)`, given how far outside the shape it is.
    fn each(&mut self, (x0, y0, x1, y1): Area, grow: f32, fill: Fill, a: f32, cover: impl Fn(f32, f32) -> f32) {
        let (left, right) = (((x0 - grow).floor() as i32).max(0), ((x1 + grow).ceil() as i32).min(self.w as i32));
        let (top, bottom) = (((y0 - grow).floor() as i32).max(0), ((y1 + grow).ceil() as i32).min(self.h as i32));
        for y in top..bottom {
            let py = y as f32 + 0.5;
            let row = match fill {
                Fill::Flat(c) => c,
                Fill::Down(c, d) => between(c, d, (py - y0) / (y1 - y0).max(1.0)),
                Fill::Across(c, _) => c,
            };
            for x in left..right {
                let px = x as f32 + 0.5;
                let k = cover(px, py);
                if k > 0.0 {
                    let c = match fill {
                        Fill::Across(c, d) => between(c, d, (px - x0) / (x1 - x0).max(1.0)),
                        _ => row,
                    };
                    self.put(x, y, c, a * k);
                }
            }
        }
    }

    /// A box with round corners of `r`.
    pub fn block(&mut self, area: Area, r: f32, fill: Fill, a: f32) {
        let d = distance(area, r);
        self.each(area, 1.0, fill, a, |x, y| (0.5 - d(x, y)).clamp(0.0, 1.0));
    }

    /// The line around such a box, `t` thick, inside it.
    pub fn frame(&mut self, area: Area, r: f32, t: f32, c: Rgb, a: f32) {
        let d = distance(area, r);
        self.each(area, 1.0, Fill::Flat(c), a, |x, y| (0.5 - ((d(x, y) + t / 2.0).abs() - t / 2.0)).clamp(0.0, 1.0));
    }

    /// A soft shadow around such a box, `blur` wide.
    pub fn shadow(&mut self, area: Area, r: f32, blur: f32, a: f32) {
        let d = distance(area, r);
        self.each(area, blur, Fill::Flat([0, 0, 0]), a, |x, y| {
            let t = (1.0 - (d(x, y) / blur).clamp(0.0, 1.0)).clamp(0.0, 1.0);
            t * t
        });
    }

    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: Rgb, a: f32) {
        self.block((x - r, y - r, x + r, y + r), r, Fill::Flat(c), a);
    }

    /// A line with round ends, `t` thick.
    pub fn line(&mut self, (ax, ay): (f32, f32), (bx, by): (f32, f32), t: f32, c: Rgb, a: f32) {
        let (dx, dy) = (bx - ax, by - ay);
        let len = (dx * dx + dy * dy).max(1e-6);
        let r = t / 2.0;
        self.each((ax.min(bx) - r, ay.min(by) - r, ax.max(bx) + r, ay.max(by) + r), 1.0, Fill::Flat(c), a, |x, y| {
            let s = (((x - ax) * dx + (y - ay) * dy) / len).clamp(0.0, 1.0);
            (0.5 - (((x - ax - s * dx).powi(2) + (y - ay - s * dy).powi(2)).sqrt() - r)).clamp(0.0, 1.0)
        });
    }

    /// A filled shape by its corners.
    pub fn poly(&mut self, points: &[(f32, f32)], fill: Fill, a: f32) {
        let low = |f: fn(&(f32, f32)) -> f32| points.iter().map(f).fold(f32::MAX, f32::min);
        let high = |f: fn(&(f32, f32)) -> f32| points.iter().map(f).fold(f32::MIN, f32::max);
        let area = (low(|p| p.0), low(|p| p.1), high(|p| p.0), high(|p| p.1));
        let inside = |x: f32, y: f32| {
            let mut odd = false;
            let mut j = points.len() - 1;
            for i in 0..points.len() {
                let ((xi, yi), (xj, yj)) = (points[i], points[j]);
                if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                    odd = !odd;
                }
                j = i;
            }
            odd
        };
        self.each(area, 1.0, fill, a, |x, y| {
            let mut n = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    n += u32::from(inside(x - 0.375 + sx as f32 * 0.25, y - 0.375 + sy as f32 * 0.25));
                }
            }
            n as f32 / 16.0
        });
    }

    /// The potato, `size` wide and high with its top left corner at `(x, y)`.
    pub fn logo(&mut self, x: f32, y: f32, size: f32) {
        const SIDE: usize = 128;
        static LOGO: &[u8; SIDE * SIDE * 4] = include_bytes!("../../assets/potato-128.rgba");
        let n = size.round().max(1.0) as usize;
        let step = SIDE as f32 / n as f32;
        for ty in 0..n {
            for tx in 0..n {
                let (y0, y1) = ((ty as f32 * step) as usize, (((ty + 1) as f32 * step).ceil() as usize).min(SIDE));
                let (x0, x1) = ((tx as f32 * step) as usize, (((tx + 1) as f32 * step).ceil() as usize).min(SIDE));
                let (mut sum, mut alpha, mut count) = ([0f32; 3], 0f32, 0f32);
                for sy in y0..y1 {
                    for sx in x0..x1 {
                        let p = &LOGO[(sy * SIDE + sx) * 4..][..4];
                        let a = f32::from(p[3]) / 255.0;
                        for i in 0..3 {
                            sum[i] += f32::from(p[i]) * a;
                        }
                        alpha += a;
                        count += 1.0;
                    }
                }
                if alpha > 0.0 {
                    let c = sum.map(|v| (v / alpha).round() as u8);
                    self.put(x.round() as i32 + tx as i32, y.round() as i32 + ty as i32, c, alpha / count);
                }
            }
        }
    }

    /// Draws the embedded 192×192 3D trophy cup icon (standard or winged gold), premultiplied RGBA.
    pub fn trophy_cup(&mut self, x: f32, y: f32, size: f32, rich: bool) {
        const SIDE: usize = 192;
        static CUPS_ZLIB: [&[u8]; 2] = [include_bytes!("trophy.rgba.zlib"), include_bytes!("trophy-gold.rgba.zlib")];
        static PIXELS: [std::sync::OnceLock<Vec<[u8; 4]>>; 2] = [const { std::sync::OnceLock::new() }; 2];
        let cup = PIXELS[rich as usize].get_or_init(|| {
            let count = SIDE * SIDE;
            let mut raw = vec![0u8; count * 4];
            let (out, rc) = zlib_rs::decompress_slice(&mut raw, CUPS_ZLIB[rich as usize], zlib_rs::InflateConfig::default());
            if rc != zlib_rs::ReturnCode::Ok || out.len() != count * 4 {
                return vec![[0; 4]; count];
            }
            raw.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
        });
        self.square(x, y, size, SIDE, cup);
    }

    /// Draws a square picture of `side` pixels, premultiplied RGBA, scaled to `size`.
    pub fn square(&mut self, x: f32, y: f32, size: f32, side: usize, picture: &[[u8; 4]]) {
        let n = size.round().max(1.0) as usize;
        let step = side as f32 / n as f32;
        for ty in 0..n {
            for tx in 0..n {
                let (y0, y1) = ((ty as f32 * step) as usize, (((ty + 1) as f32 * step).ceil() as usize).min(side));
                let (x0, x1) = ((tx as f32 * step) as usize, (((tx + 1) as f32 * step).ceil() as usize).min(side));
                let (mut sum, mut alpha, mut count) = ([0f32; 3], 0f32, 0f32);
                for sy in y0..y1 {
                    for sx in x0..x1 {
                        let p = picture[sy * side + sx];
                        for i in 0..3 {
                            sum[i] += f32::from(p[i]);
                        }
                        alpha += f32::from(p[3]) / 255.0;
                        count += 1.0;
                    }
                }
                if alpha > 0.01 {
                    let c = sum.map(|v| (v / alpha).round().clamp(0.0, 255.0) as u8);
                    self.put(x.round() as i32 + tx as i32, y.round() as i32 + ty as i32, c, (alpha / count).min(1.0));
                }
            }
        }
    }

    /// Potato's dusk picture over `area`, its top corners round by `r`, fading into `under` in its
    /// lowest quarter.
    pub fn dusk(&mut self, area: Area, r: f32, under: Rgb) {
        const WIDE: usize = 1040;
        const HIGH: usize = 448;
        static DUSK: &[u8; WIDE * HIGH * 3] = include_bytes!("../../assets/dusk-1040x448.rgb");
        let (x0, y0, x1, y1) = area;
        let round = distance((x0, y0, x1, y1 + 2.0 * r), r);
        for y in (y0.round() as i32).max(0)..(y1.round() as i32).min(self.h as i32) {
            let down = (y as f32 + 0.5 - y0) / (y1 - y0);
            let sy = (down * HIGH as f32 - 0.5).clamp(0.0, HIGH as f32 - 1.0);
            let (sy0, fy) = (sy as usize, sy.fract());
            let sy1 = (sy0 + 1).min(HIGH - 1);
            let fade = ((down - 0.72) / 0.28).clamp(0.0, 1.0);
            for x in (x0.round() as i32).max(0)..(x1.round() as i32).min(self.w as i32) {
                let sx = ((x as f32 + 0.5 - x0) / (x1 - x0) * WIDE as f32 - 0.5).clamp(0.0, WIDE as f32 - 1.0);
                let (sx0, fx) = (sx as usize, sx.fract());
                let sx1 = (sx0 + 1).min(WIDE - 1);
                let of = |sx: usize, sy: usize, i: usize| f32::from(DUSK[(sy * WIDE + sx) * 3 + i]);
                let c: Rgb = std::array::from_fn(|i| {
                    let upper = of(sx0, sy0, i) * (1.0 - fx) + of(sx1, sy0, i) * fx;
                    let lower = of(sx0, sy1, i) * (1.0 - fx) + of(sx1, sy1, i) * fx;
                    (upper * (1.0 - fy) + lower * fy).round() as u8
                });
                let inside = (0.5 - round(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0);
                self.put(x, y, mix(c, under, fade * fade * (3.0 - 2.0 * fade)), inside);
            }
        }
    }

    /// `text` from `x` with the middle of its capitals at `mid`; how wide it is.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, x: f32, mid: f32, size: f32, face: Face, c: Rgb, a: f32, text: &str) -> f32 {
        let Some((found, middle)) = with_gdi(|g| Some((g.cached(size, face, text)?, g.middle(size, face)))) else {
            return 0.0;
        };
        let (w, h, mask) = (found.0, found.1, &found.2);
        let (x0, y0) = (x.round() as i32, (mid - middle).round() as i32);
        let one = [(0, 0, c, a)];
        let off = (size / 16.0).round().max(1.0) as i32;
        let dark = [
            (off, off, [0u8; 3], 0.55 * a),
            (-off, 0, [0u8; 3], 0.30 * a),
            (off, 0, [0u8; 3], 0.30 * a),
            (0, -off, [0u8; 3], 0.30 * a),
            (0, 0, c, a),
        ];
        for &(dx, dy, c, a) in if self.halo { &dark[..] } else { &one[..] } {
            for yy in 0..h {
                for xx in 0..w {
                    let m = mask[(yy * w + xx) as usize];
                    if m > 0 {
                        self.put(x0 + xx as i32 + dx, y0 + yy as i32 + dy, c, a * f32::from(m) / 255.0);
                    }
                }
            }
        }
        found.3
    }

    pub fn text_right(&mut self, right: f32, mid: f32, size: f32, face: Face, c: Rgb, a: f32, text: &str) -> f32 {
        let w = width(size, face, text);
        self.text(right - w, mid, size, face, c, a, text);
        w
    }

    pub fn text_center(&mut self, at: f32, mid: f32, size: f32, face: Face, c: Rgb, a: f32, text: &str) {
        let w = width(size, face, text);
        self.text(at - w / 2.0, mid, size, face, c, a, text);
    }

    /// The part `w` x `h` from the top left corner.
    pub fn cut(self, w: u32, h: u32) -> Canvas {
        let (w, h) = (w.clamp(1, self.w), h.clamp(1, self.h));
        let px = (0..h).flat_map(|y| self.px[(y * self.w) as usize..][..w as usize].iter().copied()).collect();
        Canvas { w, h, px, ..self }
    }

    /// The picture as the overlay takes it: colours not multiplied by the alpha.
    pub fn done(self) -> (u32, u32, Vec<[u8; 4]>) {
        let px = self
            .px
            .into_iter()
            .map(|[r, g, b, a]| {
                if a == 0 {
                    return [0; 4];
                }
                let un = |c: u8| ((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8;
                [un(r), un(g), un(b), a]
            })
            .collect();
        (self.w, self.h, px)
    }
}

/// How far a point is outside (above 0) or inside a box with round corners.
fn distance((x0, y0, x1, y1): Area, r: f32) -> impl Fn(f32, f32) -> f32 {
    let (hx, hy) = (((x1 - x0) / 2.0).max(0.0), ((y1 - y0) / 2.0).max(0.0));
    let (cx, cy, r) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, r.min(hx).min(hy).max(0.0));
    move |x, y| {
        let (qx, qy) = ((x - cx).abs() - (hx - r), (y - cy).abs() - (hy - r));
        if qx > 0.0 && qy > 0.0 { (qx * qx + qy * qy).sqrt() - r } else { qx.max(qy) - r }
    }
}

/// How wide `text` is.
pub fn width(size: f32, face: Face, text: &str) -> f32 {
    with_gdi(|g| g.width(size, face, text)).unwrap_or(0.0)
}

/// `text` cut with "…" to `room`.
pub fn fitted(size: f32, face: Face, text: &str, room: f32) -> String {
    if width(size, face, text) <= room {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len())
        .rev()
        .map(|n| chars[..n].iter().collect::<String>().trim_end().to_owned() + "…")
        .find(|cut| width(size, face, cut) <= room)
        .unwrap_or_default()
}

/// `text` in lines no wider than `room`.
pub fn wrapped(size: f32, face: Face, text: &str, room: f32) -> Vec<String> {
    let wide = text.chars().any(|c| larp_core::i18n::char_width(c) > 1);
    let pieces: Vec<String> = if wide {
        text.chars().map(String::from).collect()
    } else {
        text.split_whitespace().map(|w| format!("{w} ")).collect()
    };
    let (mut lines, mut line) = (Vec::new(), String::new());
    for piece in pieces {
        let next = format!("{line}{piece}");
        if !line.is_empty() && width(size, face, next.trim_end()) > room {
            lines.push(line.trim_end().to_owned());
            line = piece;
        } else {
            line = next;
        }
    }
    if !line.trim().is_empty() {
        lines.push(line.trim_end().to_owned());
    }
    lines
}

/// A text's picture: its size, one byte of coverage a pixel, and how far the next text starts.
type Drawn = (u32, u32, Vec<u8>, f32);

thread_local! {
    static GDI: RefCell<Option<Gdi>> = const { RefCell::new(None) };
}

fn with_gdi<T>(f: impl FnOnce(&mut Gdi) -> Option<T>) -> Option<T> {
    GDI.with(|g| {
        let mut g = g.borrow_mut();
        let g = g.get_or_insert_with(Gdi::new);
        g.language();
        f(g)
    })
}

/// A memory device context with a 32-bit picture to draw text into, and the fonts made so far.
struct Gdi {
    dc: windows_sys::Win32::Graphics::Gdi::HDC,
    bits: *mut u8,
    bitmap: windows_sys::Win32::Graphics::Gdi::HBITMAP,
    bw: u32,
    bh: u32,
    chinese: bool,
    fonts: HashMap<(Face, u32, bool), windows_sys::Win32::Graphics::Gdi::HFONT>,
    /// Whether Windows has the narrow face (it gives another for a name it has not got).
    narrow: Option<bool>,
    texts: HashMap<(Face, u32, String), Rc<Drawn>>,
    widths: HashMap<(Face, u32, String), f32>,
    middles: HashMap<(Face, u32), f32>,
}

impl Drop for Gdi {
    fn drop(&mut self) {
        use windows_sys::Win32::Graphics::Gdi::{DeleteDC, DeleteObject};
        // SAFETY: our DC, deleted first so that nothing of ours is selected into a live one,
        // then the bitmap and the fonts we made; none is used after.
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bitmap);
            for &font in self.fonts.values() {
                DeleteObject(font);
            }
        }
    }
}

impl Gdi {
    fn new() -> Gdi {
        use windows_sys::Win32::Graphics::Gdi::*;
        let (bw, bh) = (4096u32, 384u32);
        // SAFETY: a memory DC and a DIB section of our own, selected into it for the run.
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = bw as i32;
            bi.bmiHeader.biHeight = -(bh as i32);
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            bi.bmiHeader.biCompression = BI_RGB;
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, 0x00FF_FFFF);
            Gdi {
                dc,
                bits: bits.cast(),
                bitmap,
                bw,
                bh,
                chinese: false,
                fonts: HashMap::new(),
                narrow: None,
                texts: HashMap::new(),
                widths: HashMap::new(),
                middles: HashMap::new(),
            }
        }
    }

    /// The fonts follow the language shown.
    fn language(&mut self) {
        let chinese = larp_core::i18n::language().starts_with("zh");
        if chinese != self.chinese {
            self.chinese = chinese;
            self.texts.clear();
            self.widths.clear();
            self.middles.clear();
        }
    }

    fn select(&mut self, px: u32, face: Face) {
        use windows_sys::Win32::Graphics::Gdi::*;
        let mut face = face;
        if face == Face::Head && !self.chinese {
            if self.narrow.is_none() {
                self.narrow = Some(true);
                self.select(20, Face::Head);
                let mut name = [0u16; 64];
                // SAFETY: our DC, with the font just selected; the buffer and its length.
                let n = unsafe { GetTextFaceW(self.dc, name.len() as i32, name.as_mut_ptr()) };
                let got = String::from_utf16_lossy(&name[..(n.max(0) as usize).min(name.len())]);
                self.narrow = Some(got.trim_end_matches('\0').starts_with("Bahnschrift"));
            }
            if self.narrow == Some(false) {
                face = Face::Strong;
            }
        }
        let font = *self.fonts.entry((face, px, self.chinese)).or_insert_with(|| {
            let (name, weight) = face.name(self.chinese);
            let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
            // SAFETY: a plain font creation; deleted with the rest.
            unsafe {
                CreateFontW(
                    -(px as i32),
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    u32::from(DEFAULT_CHARSET),
                    u32::from(OUT_TT_PRECIS),
                    u32::from(CLIP_DEFAULT_PRECIS),
                    u32::from(ANTIALIASED_QUALITY),
                    u32::from(VARIABLE_PITCH | FF_SWISS),
                    name.as_ptr(),
                )
            }
        });
        // SAFETY: our DC and a font of ours.
        unsafe { SelectObject(self.dc, font) };
    }

    /// How many times as large a text is drawn before it is brought down: GDI fits small letters
    /// to the pixels, which opens holes in words; averaged down they keep their shapes.
    fn times(&self, size: f32) -> u32 {
        (self.bh / (size.round().max(1.0) as u32 * 3 / 2)).clamp(1, 4)
    }

    fn width(&mut self, size: f32, face: Face, text: &str) -> Option<f32> {
        if text.is_empty() {
            return Some(0.0);
        }
        let key = (face, (size * 4.0).round() as u32, text.to_owned());
        if let Some(&w) = self.widths.get(&key) {
            return Some(w);
        }
        if self.widths.len() > 4000 {
            self.widths.clear();
        }
        let times = self.times(size);
        self.select((size * times as f32).round() as u32, face);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut sz = windows_sys::Win32::Foundation::SIZE::default();
        // SAFETY: our DC, the string and its length.
        unsafe { windows_sys::Win32::Graphics::Gdi::GetTextExtentPoint32W(self.dc, wide.as_ptr(), wide.len() as i32, &mut sz) };
        let w = sz.cx.max(0) as f32 / times as f32;
        self.widths.insert(key, w);
        Some(w)
    }

    /// Where the middle of the capitals is in a text's picture, from its top.
    fn middle(&mut self, size: f32, face: Face) -> f32 {
        let key = (face, (size * 4.0).round() as u32);
        if let Some(&m) = self.middles.get(&key) {
            return m;
        }
        let m = self.draw(size, face, "H").map_or(size * 0.7, |(w, h, mask, _)| {
            let rows: Vec<u32> = (0..h).filter(|&y| (0..w).any(|x| mask[(y * w + x) as usize] > 110)).collect();
            match (rows.first(), rows.last()) {
                (Some(&a), Some(&b)) => (a + b + 1) as f32 / 2.0,
                _ => size * 0.7,
            }
        });
        self.middles.insert(key, m);
        m
    }

    fn cached(&mut self, size: f32, face: Face, text: &str) -> Option<Rc<Drawn>> {
        let key = (face, (size * 4.0).round() as u32, text.to_owned());
        if let Some(found) = self.texts.get(&key) {
            return Some(found.clone());
        }
        if self.texts.len() > 1200 {
            self.texts.clear();
        }
        let made = Rc::new(self.draw(size, face, text)?);
        self.texts.insert(key, made.clone());
        Some(made)
    }

    fn draw(&mut self, size: f32, face: Face, text: &str) -> Option<Drawn> {
        use windows_sys::Win32::Graphics::Gdi::*;
        if self.dc.is_null() || self.bits.is_null() || text.is_empty() {
            return None;
        }
        let times = self.times(size);
        self.select((size * times as f32).round() as u32, face);
        let wide: Vec<u16> = text.encode_utf16().collect();
        let mut sz = windows_sys::Win32::Foundation::SIZE::default();
        // SAFETY: our DC, its DIB's memory (bw x bh x 4 bytes), the string and its length.
        unsafe {
            GetTextExtentPoint32W(self.dc, wide.as_ptr(), wide.len() as i32, &mut sz);
            let (w, h) = (
                ((sz.cx.max(1) as u32).div_ceil(times) + 4).min(self.bw / times),
                ((sz.cy.max(1) as u32).div_ceil(times) + 2).min(self.bh / times),
            );
            let (lw, lh) = (w * times, h * times);
            for row in 0..lh {
                std::ptr::write_bytes(self.bits.add((row * self.bw * 4) as usize), 0, (lw * 4) as usize);
            }
            TextOutW(self.dc, 0, 0, wide.as_ptr(), wide.len() as i32);
            GdiFlush();
            let mut sum = vec![0u32; (w * h) as usize];
            for row in 0..lh {
                for col in 0..lw {
                    let p = self.bits.add(((row * self.bw + col) * 4) as usize);
                    let cover = (*p).max(*p.add(1)).max(*p.add(2));
                    sum[((row / times) * w + col / times) as usize] += u32::from(cover);
                }
            }
            // (Thin strokes averaged down look faint: lifted a little.)
            let whole = (times * times * 255) as f32;
            let mask = sum.iter().map(|&v| ((v as f32 / whole).powf(0.8) * 255.0).round() as u8).collect();
            Some((w, h, mask, sz.cx.max(0) as f32 / times as f32))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_cover_what_they_should() {
        let mut c = Canvas::new(40, 40);
        c.block((10.0, 10.0, 30.0, 30.0), 6.0, Fill::Flat([200, 100, 50]), 1.0);
        let (_, _, px) = c.done();
        let at = |x: usize, y: usize| px[y * 40 + x];
        assert_eq!(at(20, 20), [200, 100, 50, 255]);
        assert_eq!(at(5, 5)[3], 0, "outside");
        assert!(at(10, 10)[3] < 60, "a corner is round");
        assert_eq!(at(20, 10)[3], 255, "an edge is not");
    }

    #[test]
    fn half_see_through_keeps_its_colour() {
        let mut c = Canvas::new(4, 4);
        c.block((0.0, 0.0, 4.0, 4.0), 0.0, Fill::Flat([200, 100, 50]), 0.5);
        let (_, _, px) = c.done();
        assert!(px[5][3].abs_diff(128) <= 1);
        assert!(px[5][0].abs_diff(200) <= 1 && px[5][1].abs_diff(100) <= 1 && px[5][2].abs_diff(50) <= 1);
    }

    #[test]
    fn text_is_drawn_measured_and_cut() {
        let mut c = Canvas::new(300, 60);
        let w = c.text(4.0, 30.0, 24.0, Face::Body, [255; 3], 1.0, "Potato");
        assert!(w > 40.0 && w < 120.0, "{w}");
        assert!((w - width(24.0, Face::Body, "Potato")).abs() < 0.5);
        let cut = fitted(24.0, Face::Body, "Potatoes for everyone", 100.0);
        assert!(cut.ends_with('…') && width(24.0, Face::Body, &cut) <= 100.0);
        assert!(wrapped(24.0, Face::Body, "Potatoes for everyone who plays", 150.0).len() > 1);
        let (_, _, px) = c.done();
        assert!(px.iter().any(|p| p[3] > 200));
    }
}
