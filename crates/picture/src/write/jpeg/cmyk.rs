//! CMYK color: the ink amounts of a pixel, and the segments of a file of four components.

/// The ink amounts of a pixel, 0 for none: black is the least of the three complements, and the others are what is left of them
/// over what is not black. No colour profile.
pub(super) fn inks([r, g, b, _]: [u8; 4]) -> [u8; 4] {
    let complements = [r, g, b].map(|channel| u32::from(u8::MAX - channel));
    let black = complements.into_iter().min().unwrap_or(0);
    let rest = 255 - black;
    let [c, m, y] = complements.map(|complement| ((complement - black) * 255 + rest / 2).checked_div(rest).unwrap_or(0));
    [c, m, y, black].map(|ink| u8::try_from(ink).unwrap_or(u8::MAX))
}

/// Puts an Exif segment with the resolution where the encoder put its JFIF segment: a JFIF segment describes one or three
/// components only.
pub(super) fn relabel(file: &mut Vec<u8>, dots: (u16, u16)) {
    // The start of the image, then the marker of the JFIF segment and its length in two bytes.
    let Some(&[0xFF, 0xD8, 0xFF, 0xE0, high, low]) = file.first_chunk::<6>() else { return };
    let end = 4 + usize::from(u16::from_be_bytes([high, low]));
    if file.get(6..11) == Some(b"JFIF\0".as_slice()) && end <= file.len() {
        file.splice(2..end, exif(dots));
    }
}

/// An APP1 segment of Exif holding the resolution: a big-endian TIFF of one directory of `XResolution`, `YResolution` and
/// `ResolutionUnit`, the inch.
fn exif((across, down): (u16, u16)) -> Vec<u8> {
    // The rationals follow the header of 8, the count, three entries of 12 and the place of the next directory.
    const RATIONALS: u32 = 8 + 2 + 3 * 12 + 4;
    // Big-endian, 42, and the directory 8 bytes on.
    let mut tiff = b"MM\0\x2a\0\0\0\x08".to_vec();
    tiff.extend(3_u16.to_be_bytes());
    // Each entry: its tag, its type (3 a short, 5 a rational), a count of 1, then its value or the place of it.
    for (tag, kind, value) in [(282_u16, 5_u16, RATIONALS.to_be_bytes()), (283, 5, (RATIONALS + 8).to_be_bytes()), (296, 3, [0, 2, 0, 0])] {
        tiff.extend(tag.to_be_bytes());
        tiff.extend(kind.to_be_bytes());
        tiff.extend(1_u32.to_be_bytes());
        tiff.extend(value);
    }
    tiff.extend(0_u32.to_be_bytes());
    for dots in [across, down] {
        tiff.extend(u32::from(dots).to_be_bytes());
        tiff.extend(1_u32.to_be_bytes());
    }
    let name = b"Exif\0\0";
    let mut segment = vec![0xFF, 0xE1];
    // The length counts its own two bytes.
    segment.extend(u16::try_from(2 + name.len() + tiff.len()).unwrap_or(u16::MAX).to_be_bytes());
    segment.extend_from_slice(name);
    segment.extend(tiff);
    segment
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/picture/src/write/jpeg/cmyk/tests.rs"]
mod tests;
