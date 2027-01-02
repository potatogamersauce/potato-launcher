//! Reads a trophy's picture: a square PNG of eight bits a channel, with or without alpha, not interlaced. Anything else is no picture.

/// Premultiplied RGBA.
pub(super) struct Square {
    pub side: usize,
    pub pixels: Vec<[u8; 4]>,
}

const MOST: usize = 1024;

pub(super) fn rgba(file: &[u8]) -> Option<Square> {
    let mut rest = file.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    let (mut side, mut channels, mut packed) = (0, 0, Vec::new());
    loop {
        let length = u32::from_be_bytes(rest.get(..4)?.try_into().ok()?) as usize;
        let kind = rest.get(4..8)?;
        let data = rest.get(8..8usize.checked_add(length)?)?;
        match kind {
            b"IHDR" => {
                let wide = u32::from_be_bytes(data.get(..4)?.try_into().ok()?) as usize;
                let high = u32::from_be_bytes(data.get(4..8)?.try_into().ok()?) as usize;
                channels = match data.get(8..13)? {
                    [8, 6, 0, 0, 0] => 4,
                    [8, 2, 0, 0, 0] => 3,
                    _ => return None,
                };
                if wide != high || !(1..=MOST).contains(&wide) {
                    return None;
                }
                side = wide;
            }
            b"IDAT" => packed.extend_from_slice(data),
            b"IEND" => break,
            _ => {}
        }
        rest = rest.get(12 + length..)?;
    }
    if side == 0 {
        return None;
    }
    let row = side * channels;
    let mut raw = vec![0u8; (row + 1) * side];
    let (out, code) = zlib_rs::decompress_slice(&mut raw, &packed, zlib_rs::InflateConfig::default());
    if code != zlib_rs::ReturnCode::Ok || out.len() != (row + 1) * side {
        return None;
    }
    let mut above = vec![0u8; row];
    let mut pixels = Vec::with_capacity(side * side);
    for line in raw.chunks_exact_mut(row + 1) {
        let (filter, line) = line.split_first_mut()?;
        for i in 0..row {
            let left = if i >= channels { line[i - channels] } else { 0 };
            let corner = if i >= channels { above[i - channels] } else { 0 };
            let guess = match filter {
                0 => 0,
                1 => left,
                2 => above[i],
                3 => ((u16::from(left) + u16::from(above[i])) / 2) as u8,
                4 => paeth(left, above[i], corner),
                _ => return None,
            };
            line[i] = line[i].wrapping_add(guess);
        }
        above.copy_from_slice(line);
        pixels.extend(line.chunks_exact(channels).map(|p| {
            let alpha = p.get(3).copied().unwrap_or(255);
            let by = |v: u8| ((u16::from(v) * u16::from(alpha) + 127) / 255) as u8;
            [by(p[0]), by(p[1]), by(p[2]), alpha]
        }));
    }
    Some(Square { side, pixels })
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let guess = i16::from(a) + i16::from(b) - i16::from(c);
    let far = |v: u8| (guess - i16::from(v)).abs();
    if far(a) <= far(b) && far(a) <= far(c) {
        a
    } else if far(b) <= far(c) {
        b
    } else {
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_picture_is_read_and_others_are_not() {
        // One texel, half clear blue: stored without compression.
        let chunk = |kind: &[u8; 4], data: &[u8]| [&(data.len() as u32).to_be_bytes()[..], kind, data, &[0; 4]].concat();
        let adler = {
            let (mut a, mut b) = (1u32, 0u32);
            for v in [0u8, 0, 0, 255, 128] {
                a = (a + u32::from(v)) % 65521;
                b = (b + a) % 65521;
            }
            (b << 16 | a).to_be_bytes()
        };
        let packed = [&[0x78, 1, 1, 5, 0, 0xFA, 0xFF, 0, 0, 0, 255, 128][..], &adler].concat();
        let file = |head: &[u8]| [&b"\x89PNG\r\n\x1a\n"[..], &chunk(b"IHDR", head), &chunk(b"IDAT", &packed), &chunk(b"IEND", &[])].concat();
        let good = file(&[0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0]);
        let read = rgba(&good).expect("reads");
        assert_eq!((read.side, read.pixels), (1, vec![[0, 0, 128, 128]]));
        assert!(rgba(&good[..good.len() - 20]).is_none(), "cut short");
        assert!(rgba(&file(&[0, 0, 0, 2, 0, 0, 0, 1, 8, 6, 0, 0, 0])).is_none(), "not square");
        assert!(rgba(&file(&[0, 0, 0, 1, 0, 0, 0, 1, 16, 6, 0, 0, 0])).is_none(), "sixteen bits");
        assert!(rgba(b"no picture").is_none());
    }
}
