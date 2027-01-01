//! The own size of a PNG, a JPEG, a BMP, a GIF and a WebP, by their headers.

use super::{CENTIMETRE, INCH, METRE, Resolution, array, of_pixels};

/// A PNG's `IHDR`, and its `pHYs` with the unit 1 (dots a meter), each axis by itself.
pub(super) fn png(bytes: &[u8]) -> Option<[u32; 2]> {
    if bytes.get(12..16) != Some(b"IHDR") {
        return None;
    }
    let word = |at| array(bytes, at).map(u32::from_be_bytes);
    let resolution = png_dots(bytes).map_or([None, None], |dots| dots.map(|d| Some((f64::from(d), METRE))));
    of_pixels(word(16)?, word(20)?, resolution)
}

/// The dots a meter across and down of the `pHYs` chunk that stands before the picture's data.
fn png_dots(bytes: &[u8]) -> Option<[u32; 2]> {
    let word = |at| array(bytes, at).map(u32::from_be_bytes);
    let mut at = 8usize;
    loop {
        let length = usize::try_from(word(at)?).ok()?;
        match bytes.get(at.checked_add(4)?..at.checked_add(8)?)? {
            b"IDAT" | b"IEND" => return None,
            b"pHYs" if length == 9 => {
                let data = at.checked_add(8)?;
                let (x, y) = (word(data)?, word(data.checked_add(4)?)?);
                return (bytes.get(data.checked_add(8)?) == Some(&1)).then_some([x, y]);
            }
            _ => at = at.checked_add(length)?.checked_add(12)?,
        }
    }
}

/// A JPEG's frame header, and the density of the JFIF segment with the unit 1 (inch) or 2 (centimeter). The resolution of an Exif segment is never used.
pub(super) fn jpeg(bytes: &[u8]) -> Option<[u32; 2]> {
    let half = |at| array(bytes, at).map(u16::from_be_bytes);
    let mut at = 2usize;
    let mut density = None;
    loop {
        if *bytes.get(at)? != 0xFF {
            return None;
        }
        let marker = *bytes.get(at.checked_add(1)?)?;
        match marker {
            0xFF => at += 1,
            0x01 | 0xD0..=0xD8 => at = at.checked_add(2)?,
            0xD9 | 0xDA => return None,
            _ => {
                let length = usize::from(half(at.checked_add(2)?)?);
                let data = bytes.get(at.checked_add(4)?..at.checked_add(2)?.checked_add(length)?)?;
                if marker == 0xE0 && density.is_none() {
                    density = jfif(data);
                } else if matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
                    let side = |from| array(data, from).map(u16::from_be_bytes).map(u32::from);
                    return of_pixels(side(3)?, side(1)?, density.unwrap_or([None, None]));
                }
                at = at.checked_add(2)?.checked_add(length)?;
            }
        }
    }
}

/// The two resolutions of a JFIF segment's data: after the name, the version, the unit and the two densities.
fn jfif(data: &[u8]) -> Option<[Resolution; 2]> {
    let body = data.strip_prefix(b"JFIF\0")?;
    let length = match body.get(2)? {
        1 => INCH,
        2 => CENTIMETRE,
        _ => return None,
    };
    let dots = |at| array(body, at).map(u16::from_be_bytes).map(|d| (f64::from(d), length));
    Some([dots(3), dots(5)])
}

/// A BMP's information header: its sides in pixels, and its dots a meter.
pub(super) fn bmp(bytes: &[u8]) -> Option<[u32; 2]> {
    let header = array(bytes, 14).map(u32::from_le_bytes)?;
    if header == 12 {
        let half = |at| array(bytes, at).map(u16::from_le_bytes).map(u32::from);
        return of_pixels(half(18)?, half(20)?, [None, None]);
    }
    if header < 40 {
        return None;
    }
    let long = |at| array(bytes, at).map(i32::from_le_bytes);
    let dots = |at| long(at).and_then(|d| u32::try_from(d).ok()).map(|d| (f64::from(d), METRE));
    // A height below 0 says the rows go from the top down.
    of_pixels(long(18)?.unsigned_abs(), long(22)?.unsigned_abs(), [dots(38), dots(42)])
}

/// A GIF's logical screen.
pub(super) fn gif(bytes: &[u8]) -> Option<[u32; 2]> {
    let half = |at| array(bytes, at).map(u16::from_le_bytes).map(u32::from);
    of_pixels(half(6)?, half(8)?, [None, None])
}

/// A WebP's canvas: of its extended header, or of the lossy or lossless picture that is its first chunk.
pub(super) fn webp(bytes: &[u8]) -> Option<[u32; 2]> {
    let (width, height) = match bytes.get(12..16)? {
        b"VP8X" => {
            let three = |at| array(bytes, at).map(|[a, b, c]| u32::from_le_bytes([a, b, c, 0]) + 1);
            (three(24)?, three(27)?)
        }
        b"VP8L" if bytes.get(20) == Some(&0x2F) => {
            let bits = array(bytes, 21).map(u32::from_le_bytes)?;
            ((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1)
        }
        b"VP8 " if bytes.get(23..26) == Some(&[0x9D, 0x01, 0x2A]) => {
            let half = |at| array(bytes, at).map(u16::from_le_bytes).map(|s| u32::from(s & 0x3FFF));
            (half(26)?, half(28)?)
        }
        _ => return None,
    };
    of_pixels(width, height, [None, None])
}
