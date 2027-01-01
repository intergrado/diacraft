//! The file of a TIFF: the header, one image file directory, the values too long for its entries, then the strips.

use super::samples::Samples;
use super::strips::{strip, strip_rows};
use crate::{PictureError, TiffCompression};

/// The bytes before the directory: the byte order, 42 and the directory's place.
const HEADER: usize = 8;

/// The tag of the field that places the strips.
const STRIP_OFFSETS: u16 = 273;

/// A field of the directory: its tag, the type and count of its values, and their bytes, little-endian.
struct Field {
    tag: u16,
    kind: u16,
    count: usize,
    bytes: Vec<u8>,
}

/// The bytes of the TIFF file of `samples` in `compression`, at `ppi` pixels to the inch.
pub(super) fn file(samples: &Samples<'_>, compression: TiffCompression, ppi: (f64, f64)) -> Result<Vec<u8>, PictureError> {
    let height = samples.size.1;
    let rows = strip_rows(samples, compression);
    let step = (rows as usize).max(1);
    // The header and the directory are as long whatever the strips hold: written first with every place 0, then again.
    let mut places = vec![(0, 0); (height as usize).div_ceil(step)];
    let mut out = head(samples, compression, ppi, rows, &places)?;
    for (first, strip_place) in (0..height).step_by(step).zip(&mut places) {
        let start = out.len();
        strip(samples, compression, first..height.min(first.saturating_add(rows)), &mut out)?;
        *strip_place = (place(start)?, place(out.len().saturating_sub(start))?);
        // Each strip starts on a word boundary.
        out.resize(out.len().next_multiple_of(2), 0);
    }
    // The end of the file: every place in it is below this one.
    place(out.len())?;
    let placed = head(samples, compression, ppi, rows, &places)?;
    if let Some(start) = out.get_mut(..placed.len()) {
        start.copy_from_slice(&placed);
    }
    Ok(out)
}

/// The header, the directory and its long values, of strips of `rows` rows that stand at `places`: offset and length.
fn head(samples: &Samples<'_>, compression: TiffCompression, ppi: (f64, f64), rows: u32, places: &[(u32, u32)]) -> Result<Vec<u8>, PictureError> {
    let fields = fields(samples, compression, ppi, rows, places);
    // The entry count, 12 bytes an entry, and no next directory.
    let values_at = HEADER + 2 + 12 * fields.len() + 4;
    let mut out = Vec::new();
    directory(&mut out, &fields, values_at)?;
    Ok(out)
}

/// The fields in the order of their tags.
fn fields(samples: &Samples<'_>, compression: TiffCompression, ppi: (f64, f64), rows: u32, places: &[(u32, u32)]) -> Vec<Field> {
    let (offsets, lengths): (Vec<u32>, Vec<u32>) = places.iter().copied().unzip();
    vec![
        long(256, &[samples.size.0]),
        long(257, &[samples.size.1]),
        short(258, &vec![samples.bits; usize::from(samples.channels)]),
        short(259, &[code(compression)]),
        short(262, &[samples.photometric]),
        long(STRIP_OFFSETS, &offsets),
        short(277, &[samples.channels]),
        long(278, &[rows]),
        long(279, &lengths),
        rational(282, ppi.0),
        rational(283, ppi.1),
        // The samples of a pixel stand together.
        short(284, &[1]),
        // The resolution is to the inch.
        short(296, &[2]),
    ]
}

/// Writes the header, the directory and the values that do not fit its entries, which start at `values_at`.
fn directory(out: &mut Vec<u8>, fields: &[Field], values_at: usize) -> Result<(), PictureError> {
    out.extend_from_slice(b"II");
    out.extend(42_u16.to_le_bytes());
    out.extend(place(HEADER)?.to_le_bytes());
    out.extend(u16::try_from(fields.len()).unwrap_or(u16::MAX).to_le_bytes());
    let mut values = Vec::new();
    for field in fields {
        out.extend(field.tag.to_le_bytes());
        out.extend(field.kind.to_le_bytes());
        out.extend(place(field.count)?.to_le_bytes());
        if field.bytes.len() <= 4 {
            // Left-justified in the value field.
            let mut value = field.bytes.clone();
            value.resize(4, 0);
            out.extend(value);
        } else {
            out.extend(place(values_at.saturating_add(values.len()))?.to_le_bytes());
            values.extend_from_slice(&field.bytes);
            values.resize(values.len().next_multiple_of(2), 0);
        }
    }
    out.extend(0_u32.to_le_bytes());
    out.extend(values);
    Ok(())
}

/// A field of 16-bit values.
fn short(tag: u16, values: &[u16]) -> Field {
    Field { tag, kind: 3, count: values.len(), bytes: values.iter().flat_map(|value| value.to_le_bytes()).collect() }
}

/// A field of 32-bit values.
fn long(tag: u16, values: &[u32]) -> Field {
    Field { tag, kind: 4, count: values.len(), bytes: values.iter().flat_map(|value| value.to_le_bytes()).collect() }
}

/// A field of one rational: a resolution to a ten-thousandth.
fn rational(tag: u16, ppi: f64) -> Field {
    let bytes = [ten_thousandths(ppi).to_le_bytes(), 10_000_u32.to_le_bytes()].concat();
    Field { tag, kind: 5, count: 1, bytes }
}

/// `ppi` in ten-thousandths of a pixel to the inch.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`Pixels` holds a resolution of 1 to 65,535, whose ten-thousandths fit u32"
)]
fn ten_thousandths(ppi: f64) -> u32 {
    (ppi * 10_000.0).round() as u32
}

/// A place, a length or a count in the file, which holds them in 32 bits.
fn place(at: usize) -> Result<u32, PictureError> {
    u32::try_from(at).map_err(|_| PictureError::Refused("the picture is too large for a TIFF, which holds at most 4 GiB".to_owned()))
}

/// The value of the compression field.
fn code(compression: TiffCompression) -> u16 {
    match compression {
        TiffCompression::None => 1,
        TiffCompression::ModifiedHuffman => 2,
        TiffCompression::Group3 => 3,
        TiffCompression::Group4 => 4,
        TiffCompression::Lzw => 5,
        TiffCompression::Packbits => 32_773,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/picture/src/write/tiff/directory/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/picture/src/write/tiff/directory/kani_proofs.rs"]
mod kani_proofs;
