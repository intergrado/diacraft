//! A bitmap of a device, a WMF's `Bitmap16` (MS-WMF 2.2.2.1): rows of pixels from the top, padded to two bytes, with no colours of its own.

use crate::bytes::Bytes;
use crate::dib::{Decoded, Refusal};
use crate::limits::{Budget, MAX_BITMAP_PIXELS, MAX_BITMAP_SIDE};

/// Decodes the object that starts at `b` to straight RGBA: its type, width, height, row length, planes and bits to a pixel, then the rows. A
/// bitmap of 1 bit holds no colours, and a 0 takes `colours[0]`, the text colour, a 1 `colours[1]`, the background colour, as the device
/// does. Pixels of 24 and 32 bits are read as they stand: blue, green, red and an unused byte. Any other depth is not read.
pub(super) fn decode(b: Bytes, colours: [[u8; 4]; 2], budget: &mut Budget) -> Result<Decoded, Refusal> {
    let (Some(width), Some(height), Some(planes), Some(bits)) = (b.i16(2), b.i16(4), b.u8(8), b.u8(9)) else { return Err(Refusal::Undecodable) };
    let (Ok(width), Ok(height)) = (u32::try_from(width), u32::try_from(height)) else { return Err(Refusal::Undecodable) };
    if width == 0 || height == 0 || planes != 1 || !matches!(bits, 1 | 24 | 32) {
        return Err(Refusal::Undecodable);
    }
    let pixels = u64::from(width) * u64::from(height);
    if width > MAX_BITMAP_SIDE || height > MAX_BITMAP_SIDE || pixels > MAX_BITMAP_PIXELS {
        return Err(Refusal::TooBig);
    }
    // The bytes the rows take are checked before anything is allocated for the pixels the header claims.
    let row = (width as usize * usize::from(bits)).div_ceil(16) * 2;
    let rows = row.checked_mul(height as usize).and_then(|n| b.slice(10, n)).ok_or(Refusal::Undecodable)?;
    if !budget.pixels(pixels) || !budget.work(pixels / 4 + 1) {
        return Err(Refusal::TooBig);
    }
    let mut rgba = Vec::with_capacity(usize::try_from(pixels * 4).map_err(|_| Refusal::TooBig)?);
    for line in rows.chunks_exact(row) {
        for x in 0..width as usize {
            rgba.extend(pixel(line, x, bits, colours).ok_or(Refusal::Undecodable)?);
        }
    }
    Ok(Decoded { width, height, bottom_up: false, rgba })
}

fn pixel(line: &[u8], x: usize, bits: u8, colours: [[u8; 4]; 2]) -> Option<[u8; 4]> {
    if bits == 1 {
        return colours.get(usize::from((*line.get(x / 8)? >> (7 - x % 8)) & 1)).copied();
    }
    let at = x * usize::from(bits / 8);
    let [b, g, r] = <[u8; 3]>::try_from(line.get(at..at + 3)?).ok()?;
    Some([r, g, b, 255])
}
