//! Pages of colors from a palette: each sample is the place of its color in the color map.
//!
//! The `tiff` crate does not decode a palette page, but it decodes a gray one of the same bits, so it is shown the file as one.

use ::tiff::tags::Tag;

use super::{Patch, Reader, bits_of, check_pieces, decoded, number, open, unpack, unread};

/// The straight RGBA of the page of `width` by `height` pixels.
pub(super) fn rgba(decoder: &mut Reader<'_>, bytes: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let bits = bits_of(decoder)?.first().copied().unwrap_or(1);
    let samples = number(decoder, Tag::SamplesPerPixel)?.unwrap_or(1);
    let Ok(bits @ (1 | 2 | 4 | 8)) = u8::try_from(bits) else {
        return Err("a TIFF of a color palette that is not one place of 1, 2, 4 or 8 bits a pixel".to_owned());
    };
    if samples != 1 {
        return Err("a TIFF of a color palette that is not one place of 1, 2, 4 or 8 bits a pixel".to_owned());
    }
    let colors = colors(decoder, bits)?;
    let patch = black_is_zero(bytes).ok_or_else(|| "a TIFF that does not read".to_owned())?;
    let mut gray = open(bytes, Some(patch))?;
    check_pieces(&mut gray, width, height)?;
    let (columns, rows) = (width as usize, height as usize);
    let places = decoded(&mut gray)?;
    let places = if bits < 8 { unpack(&places, columns, rows, bits, 1) } else { places };
    let pixels = columns * rows;
    if places.len() < pixels {
        return Err("a TIFF that ends before its last pixel".to_owned());
    }
    let mut rgba = Vec::with_capacity(pixels.saturating_mul(4));
    for &place in places.iter().take(pixels) {
        let [r, g, b] = colors.get(usize::from(place)).copied().unwrap_or_default();
        rgba.extend_from_slice(&[r, g, b, 255]);
    }
    Ok(rgba)
}

/// The color of each place of a map of 16-bit values, all reds, then all greens, then all blues: the high byte of each, or the value itself when the
/// whole map is below 256, which some programs write for 8-bit colors.
fn colors(decoder: &mut Reader<'_>, bits: u8) -> Result<Vec<[u8; 3]>, String> {
    let map = decoder.find_tag_unsigned_vec::<u16>(Tag::ColorMap).map_err(unread)?;
    let map = map.ok_or_else(|| "a TIFF of a color palette without a color map".to_owned())?;
    let places = 1usize << bits;
    if map.len() < places.saturating_mul(3) {
        return Err("a TIFF of a color palette whose color map is too short".to_owned());
    }
    let narrow = map.iter().all(|&v| v < 256);
    let part = map.len() / 3;
    let value = |at: usize| map.get(at).map_or(0, |&v| if narrow { v.to_be_bytes()[1] } else { v.to_be_bytes()[0] });
    Ok((0..places).map(|i| [value(i), value(part + i), value(part * 2 + i)]).collect())
}

/// The bytes to read in place of those of the first directory of `bytes`, so that its photometric interpretation is 1, black is zero. `None` for a
/// directory that has no such entry or has two: one place is shown another value, and each read of the file looks at it.
fn black_is_zero(bytes: &[u8]) -> Option<Patch> {
    let little = match bytes.get(..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let read = |at: usize, size: usize| -> Option<u64> {
        let field = bytes.get(at..at.checked_add(size)?)?;
        let take = |all: u64, byte: &u8| all << 8 | u64::from(*byte);
        Some(if little { field.iter().rev().fold(0, take) } else { field.iter().fold(0, take) })
    };
    let big = read(2, 2)? == 43;
    let (directory, count_size, entry, value) = if big { (read(8, 8)?, 8, 20, 12) } else { (read(4, 4)?, 2, 12, 8) };
    let directory = usize::try_from(directory).ok()?;
    let count = usize::try_from(read(directory, count_size)?).ok()?.min(usize::from(u16::MAX));
    let mut patch = None;
    for index in 0..count {
        let at = directory.checked_add(count_size)?.checked_add(index.checked_mul(entry)?)?;
        if read(at, 2)? != 262 {
            continue;
        }
        let length = match read(at.checked_add(2)?, 2)? {
            1 => 1,
            3 => 2,
            4 => 4,
            _ => return None,
        };
        let mut one = [0; 4];
        *one.get_mut(if little { 0 } else { length - 1 })? = 1;
        let place = u64::try_from(at.checked_add(value)?).ok()?;
        if patch.replace(Patch { place, bytes: one, length }).is_some() {
            return None;
        }
    }
    patch
}
