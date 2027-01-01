//! The own size of a TIFF, by its first image file directory (TIFF 6.0).

use super::{CENTIMETRE, INCH, Resolution, array, of_pixels};

/// The tags of the width, the height, the two resolutions and their unit.
const WIDTH: u16 = 256;
const HEIGHT: u16 = 257;
const ACROSS: u16 = 282;
const DOWN: u16 = 283;
const UNIT: u16 = 296;

/// The sides of the first image, in micrometres.
pub(super) fn size(bytes: &[u8]) -> Option<[u32; 2]> {
    let big = bytes.starts_with(b"MM");
    let half = |at| array(bytes, at).map(if big { u16::from_be_bytes } else { u16::from_le_bytes });
    let word = |at| array(bytes, at).map(if big { u32::from_be_bytes } else { u32::from_le_bytes });
    let directory = usize::try_from(word(4)?).ok()?;
    let (mut width, mut height, mut across, mut down) = (None, None, None, None);
    // Inches, where no unit is said.
    let mut unit = 2;
    for entry in 0..usize::from(half(directory)?) {
        let at = directory.checked_add(2)?.checked_add(entry.checked_mul(12)?)?;
        let value = at.checked_add(8)?;
        // A short value stands in the first two bytes of the value's four.
        let number = || match half(at.checked_add(2)?)? {
            3 => half(value).map(u32::from),
            4 => word(value),
            _ => None,
        };
        let rational = || {
            let from = usize::try_from(word(value)?).ok()?;
            let (over, under) = (word(from)?, word(from.checked_add(4)?)?);
            (under != 0).then(|| f64::from(over) / f64::from(under))
        };
        match half(at)? {
            WIDTH => width = number(),
            HEIGHT => height = number(),
            ACROSS => across = rational(),
            DOWN => down = rational(),
            UNIT => unit = number().unwrap_or(2),
            _ => {}
        }
    }
    let length = match unit {
        2 => Some(INCH),
        3 => Some(CENTIMETRE),
        _ => None,
    };
    let resolution = |dots: Option<f64>| -> Resolution { Some((dots?, length?)) };
    of_pixels(width?, height?, [resolution(across), resolution(down)])
}
