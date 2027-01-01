//! TIFF files made in the tests, and the way their pixels and refusals are read.

use std::io::Cursor;

use ::tiff::decoder::Decoder;
use ::tiff::tags::Tag;

use super::super::decode_tiff;

/// The values of a field, in the type that the file gives them.
pub(super) enum Value {
    Short(Vec<u16>),
    Long(Vec<u32>),
    /// Type `UNDEFINED`, as the tables of a JPEG are.
    Bytes(Vec<u8>),
}

/// A little-endian TIFF of one page: the strips or the tiles (`tiled`) one after another, then the directory of `fields` with the offsets and the
/// byte counts of the pieces.
pub(super) fn file(mut fields: Vec<(u16, Value)>, pieces: &[&[u8]], tiled: bool) -> Vec<u8> {
    let mut out = b"II*\0\0\0\0\0".to_vec();
    let (mut offsets, mut counts) = (Vec::new(), Vec::new());
    for piece in pieces {
        offsets.push(u32::try_from(out.len()).expect("a small file"));
        counts.push(u32::try_from(piece.len()).expect("a small piece"));
        out.extend_from_slice(piece);
        out.resize(out.len().next_multiple_of(2), 0);
    }
    let (offsets_tag, counts_tag) = if tiled { (324, 325) } else { (273, 279) };
    // A test that says where the pieces lie itself keeps its own words.
    if fields.iter().all(|(tag, _)| *tag != offsets_tag) {
        fields.push((offsets_tag, Value::Long(offsets)));
        fields.push((counts_tag, Value::Long(counts)));
    }
    fields.sort_by_key(|(tag, _)| *tag);
    let at = u32::try_from(out.len()).expect("a small file");
    out[4..8].copy_from_slice(&at.to_le_bytes());
    directory(&mut out, &fields);
    out
}

fn directory(out: &mut Vec<u8>, fields: &[(u16, Value)]) {
    let values_at = out.len() + 2 + 12 * fields.len() + 4;
    let mut after = Vec::new();
    out.extend(u16::try_from(fields.len()).expect("a few tags").to_le_bytes());
    for (tag, value) in fields {
        let (kind, count, bytes) = match value {
            Value::Short(v) => (3u16, v.len(), v.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()),
            Value::Long(v) => (4, v.len(), v.iter().flat_map(|v| v.to_le_bytes()).collect()),
            Value::Bytes(v) => (7, v.len(), v.clone()),
        };
        out.extend(tag.to_le_bytes());
        out.extend(kind.to_le_bytes());
        out.extend(u32::try_from(count).expect("a few values").to_le_bytes());
        if bytes.len() <= 4 {
            let mut inline = bytes;
            inline.resize(4, 0);
            out.extend(inline);
        } else {
            out.extend(u32::try_from(values_at + after.len()).expect("a small file").to_le_bytes());
            after.extend(bytes);
            after.resize(after.len().next_multiple_of(2), 0);
        }
    }
    out.extend([0; 4]);
    out.extend(after);
}

/// The bytes of each strip of the first page of a file the tests made or hold.
pub(super) fn strips(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut decoder = Decoder::new(Cursor::new(bytes)).expect("a TIFF");
    let offsets = decoder.find_tag_unsigned_vec::<u64>(Tag::StripOffsets).expect("read").expect("strips");
    let counts = decoder.find_tag_unsigned_vec::<u64>(Tag::StripByteCounts).expect("read").expect("counts");
    let piece = |(at, count): (&u64, &u64)| {
        let at = usize::try_from(*at).expect("small");
        bytes[at..at + usize::try_from(*count).expect("small")].to_vec()
    };
    offsets.iter().zip(&counts).map(piece).collect()
}

/// The pixels of the page, row by row.
pub(super) fn pixels(bytes: &[u8]) -> Vec<[u8; 4]> {
    let decoded = decode_tiff(bytes, None).unwrap_or_else(|why| panic!("{why}"));
    decoded.rgba.as_chunks::<4>().0.to_vec()
}

/// The pixel at (`x`, `y`) of a page `width` pixels wide.
pub(super) fn at(pixels: &[[u8; 4]], width: usize, x: usize, y: usize) -> [u8; 4] {
    pixels[y * width + x]
}

/// Why the file is not drawn.
pub(super) fn refusal(bytes: &[u8]) -> String {
    decode_tiff(bytes, None).err().expect("refused")
}

/// Whether each channel of `seen` is within `by` of `wanted`, which is opaque.
pub(super) fn close(seen: [u8; 4], wanted: [u8; 3], by: u8) -> bool {
    seen[3] == 255 && seen.iter().zip(wanted).take(3).all(|(a, b)| a.abs_diff(b) <= by)
}
