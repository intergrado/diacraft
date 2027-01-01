//! The resolution a picture's header states, each way for itself: a JPEG's JFIF or Exif segment, a PNG's `pHYs`, a TIFF's first directory and a
//! BMP's pixels per metre. A ratio only, nothing stated and a GIF give none.

use super::{Format, MAX_SEGMENTS, MAX_TIFF_ENTRIES, be16, be32, jpeg_marker, le_i32, le16, le32};

/// The centimetres in an inch, and the metres.
const CM_PER_INCH: f64 = 2.54;
const METRES_PER_INCH: f64 = 0.0254;
/// The type of a TIFF entry that holds a fraction of two numbers.
const RATIONAL: u32 = 5;
/// The type of a TIFF entry that holds a number of 16 bits.
const SHORT: u32 = 3;

/// The pixels to the inch a header states, `None` for a way it states none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Resolution {
    pub(super) across: Option<f64>,
    pub(super) down: Option<f64>,
}

impl Resolution {
    /// The pixels to the inch of `across` and `down` in a unit that is `per_inch` to the inch. A number that is no resolution (0, less, or no number) is none.
    fn new(across: f64, down: f64, per_inch: f64) -> Resolution {
        let stated = |value: f64| Some(value * per_inch).filter(|v| v.is_finite() && *v > 0.0);
        Resolution { across: stated(across), down: stated(down) }
    }

    /// Each way, this one's, else `other`'s.
    fn or(self, other: Resolution) -> Resolution {
        Resolution { across: self.across.or(other.across), down: self.down.or(other.down) }
    }
}

/// The resolution the header of `bytes`, a file of `format`, states.
pub(super) fn stated(format: Format, bytes: &[u8]) -> Resolution {
    match format {
        Format::Png => png(bytes),
        Format::Jpeg => jpeg(bytes),
        Format::Tiff => directory(bytes),
        Format::Bmp => bmp(bytes),
        Format::Gif | Format::Emf | Format::Wmf | Format::Svg => Resolution::default(),
    }
}

/// A PNG's `pHYs` chunk, in pixels per metre: the chunks are walked to the image data, at most [`MAX_SEGMENTS`] of them.
fn png(b: &[u8]) -> Resolution {
    let mut at = 8usize;
    for _ in 0..MAX_SEGMENTS {
        let Some(length) = be32(b, at).and_then(|l| usize::try_from(l).ok()) else { break };
        match b.get(at..).and_then(|rest| rest.get(4..8)) {
            Some(b"pHYs") if length >= 9 && b.get(at + 16) == Some(&1) => {
                let per_metre = |from: usize| be32(b, from).map_or(0.0, f64::from);
                return Resolution::new(per_metre(at + 8), per_metre(at + 12), METRES_PER_INCH);
            }
            Some(b"pHYs" | b"IDAT" | b"IEND") | None => break,
            Some(_) => {}
        }
        let Some(next) = at.checked_add(12).and_then(|n| n.checked_add(length)) else { break };
        at = next;
    }
    Resolution::default()
}

/// A JPEG's JFIF segment, and for a way it states none its Exif segment: the segments are walked to the image data, at most [`MAX_SEGMENTS`] of them.
fn jpeg(b: &[u8]) -> Resolution {
    let (mut jfif, mut exif) = (None, None);
    let mut at = 2usize;
    for _ in 0..MAX_SEGMENTS {
        let Some((code, length_at)) = jpeg_marker(b, at) else { break };
        at = length_at;
        match code {
            0x00 | 0x01 | 0xD0..=0xD7 => continue,
            0xD9 | 0xDA => break,
            _ => {}
        }
        let Some(length) = be16(b, at).and_then(|l| usize::try_from(l).ok()).filter(|l| *l >= 2) else { break };
        // A segment that says more than the file has holds what there is.
        let rest = b.get(at + 2..).unwrap_or_default();
        let data = rest.get(..length - 2).unwrap_or(rest);
        if code == 0xE0 && jfif.is_none() {
            jfif = data.strip_prefix(b"JFIF\0").map(jfif_segment);
        }
        if code == 0xE1 && exif.is_none() {
            exif = data.strip_prefix(b"Exif\0\0").map(directory);
        }
        let Some(next) = at.checked_add(length) else { break };
        at = next;
    }
    jfif.unwrap_or_default().or(exif.unwrap_or_default())
}

/// A JFIF segment after its name: a version of two bytes, the unit (1 inch, 2 centimetre, 0 a ratio only), then the pixels per unit across and down.
fn jfif_segment(data: &[u8]) -> Resolution {
    let per_inch = match data.get(2) {
        Some(1) => 1.0,
        Some(2) => CM_PER_INCH,
        _ => return Resolution::default(),
    };
    let number = |at: usize| be16(data, at).map_or(0.0, f64::from);
    Resolution::new(number(3), number(5), per_inch)
}

/// A TIFF header and its first directory, which a TIFF file and an Exif segment both hold: tags 282 and 283 and the unit of 296 (inches when it says none).
/// A fraction said to be outside the bytes, in the header or in the directory is not followed, and no other directory is looked at.
fn directory(b: &[u8]) -> Resolution {
    let little = match b.get(..4) {
        Some(b"II*\0") => true,
        Some(b"MM\0*") => false,
        _ => return Resolution::default(),
    };
    let u16_at = |at: usize| if little { le16(b, at) } else { be16(b, at) };
    let u32_at = |at: usize| if little { le32(b, at) } else { be32(b, at) };
    let Some(ifd) = u32_at(4).and_then(|v| usize::try_from(v).ok()).filter(|v| *v >= 8) else { return Resolution::default() };
    let Some(count) = u16_at(ifd).and_then(|v| usize::try_from(v).ok()).filter(|v| *v <= MAX_TIFF_ENTRIES) else { return Resolution::default() };
    let entries_end = ifd.saturating_add(2 + 12 * count);
    let fraction = |entry: usize| {
        let at = usize::try_from(u32_at(entry + 8)?).ok()?;
        if at < 8 || (at < entries_end && at.checked_add(8)? > ifd) {
            return None;
        }
        let (num, den) = (u32_at(at)?, u32_at(at.checked_add(4)?)?);
        (den != 0).then(|| f64::from(num) / f64::from(den))
    };
    let (mut across, mut down, mut unit) = (None, None, 2);
    for n in 0..count {
        let entry = ifd.saturating_add(2 + 12 * n);
        let (Some(tag), Some(kind), Some(values)) = (u16_at(entry), u16_at(entry.saturating_add(2)), u32_at(entry.saturating_add(4))) else { break };
        match (tag, kind, values) {
            (282, RATIONAL, 1) => across = fraction(entry),
            (283, RATIONAL, 1) => down = fraction(entry),
            (296, SHORT, 1) => unit = u16_at(entry.saturating_add(8)).unwrap_or(0),
            _ => {}
        }
    }
    let per_inch = match unit {
        2 => 1.0,
        3 => CM_PER_INCH,
        _ => return Resolution::default(),
    };
    Resolution::new(across.unwrap_or(0.0), down.unwrap_or(0.0), per_inch)
}

/// A BMP's pixels per metre, in the headers of 40 bytes and more (the old header of 12 bytes states none).
fn bmp(b: &[u8]) -> Resolution {
    if le32(b, 14).is_none_or(|size| size < 40) {
        return Resolution::default();
    }
    let per_metre = |at: usize| le_i32(b, at).map_or(0.0, f64::from);
    Resolution::new(per_metre(38), per_metre(42), METRES_PER_INCH)
}
