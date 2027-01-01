//! Whether bytes are a whole ICO file: the header and directory say how many pictures there are, each entry names a picture inside the file and after the directory,
//! and each picture is a PNG by its signature or a bitmap whose pixels and mask fit inside the bytes the entry gives.

/// The first bytes of a PNG file.
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// The bytes of an ICO header.
const HEADER: usize = 6;

/// The bytes of one ICO directory entry.
const ENTRY: usize = 16;

/// The bytes of a bitmap header.
const BITMAP_HEADER: usize = 40;

/// Whether `bytes` are a whole ICO file.
pub(crate) fn whole_ico(bytes: &[u8]) -> bool {
    if le16(bytes, 0) != Some(0) || le16(bytes, 2) != Some(1) {
        return false;
    }
    let Some(count) = le16(bytes, 4).filter(|count| *count > 0) else { return false };
    let Some(dir_end) = usize::from(count).checked_mul(ENTRY).and_then(|end| end.checked_add(HEADER)) else { return false };
    if bytes.len() < dir_end {
        return false;
    }
    for index in 0..usize::from(count) {
        let Some(at) = index.checked_mul(ENTRY).and_then(|at| at.checked_add(HEADER)) else { return false };
        let Some(at_end) = at.checked_add(ENTRY) else { return false };
        let Some(entry) = bytes.get(at..at_end) else { return false };
        let Some(planes) = le16(entry, 4) else { return false };
        if planes > 1 {
            return false;
        }
        let Some(size) = le32(entry, 8).and_then(|size| usize::try_from(size).ok()) else { return false };
        let Some(offset) = le32(entry, 12).and_then(|offset| usize::try_from(offset).ok()) else { return false };
        if offset < dir_end {
            return false;
        }
        let Some(end) = offset.checked_add(size) else { return false };
        let Some(picture) = bytes.get(offset..end) else { return false };
        let Some(&height) = entry.get(1) else { return false };
        if !whole_picture(picture, height) {
            return false;
        }
    }
    true
}

/// Whether `picture`, the bytes one directory entry gives, is a PNG by its signature or a bitmap whose pixels and mask lie inside it.
fn whole_picture(picture: &[u8], directory_height: u8) -> bool {
    if picture.starts_with(&PNG_SIGNATURE) {
        return true;
    }
    let Some(header) = picture.get(..BITMAP_HEADER) else { return false };
    if le32(header, 0) != Some(40) {
        return false;
    }
    let (Some(width), Some(raw_height), Some(bits)) = (
        le32(header, 4).and_then(|width| i32::try_from(width).ok()),
        le32(header, 8).and_then(|height| i32::try_from(height).ok()),
        le16(header, 14),
    ) else {
        return false;
    };
    let height = if directory_height == 0 { 256_u32 } else { u32::from(directory_height) };
    let Ok(width) = u32::try_from(width) else { return false };
    if i64::from(raw_height) != 2 * i64::from(height) || !matches!(bits, 1 | 4 | 8 | 16 | 24 | 32) {
        return false;
    }
    let Some(used) = le32(header, 32) else { return false };
    let palette_entries = if bits <= 8 {
        let all = 1_u64 << bits;
        if used == 0 { all } else { u64::from(used).min(all) }
    } else {
        0
    };
    let Some(palette) = palette_entries.checked_mul(4) else { return false };
    let width = u64::from(width);
    let rows = u64::from(height);
    let bits = u64::from(bits);
    let Some(row_bits) = width.checked_mul(bits) else { return false };
    let Some(pixel_stride) = row_bits.checked_add(31).map(|n| n / 32).and_then(|n| n.checked_mul(4)) else { return false };
    let Some(pixels) = pixel_stride.checked_mul(rows) else { return false };
    let Some(mask_stride) = width.checked_add(31).map(|n| n / 32).and_then(|n| n.checked_mul(4)) else { return false };
    let Some(mask) = mask_stride.checked_mul(rows) else { return false };
    let Some(total) = u64::try_from(BITMAP_HEADER).ok().and_then(|n| n.checked_add(palette)) else { return false };
    let Some(total) = total.checked_add(pixels).and_then(|n| n.checked_add(mask)) else { return false };
    u64::try_from(picture.len()).is_ok_and(|available| total <= available)
}

/// The little-endian 16-bit word of `bytes` at `at`, when those bytes are there.
fn le16(bytes: &[u8], at: usize) -> Option<u16> {
    let value: [u8; 2] = bytes.get(at..at.checked_add(2)?)?.try_into().ok()?;
    Some(u16::from_le_bytes(value))
}

/// The little-endian 32-bit word of `bytes` at `at`, when those bytes are there.
fn le32(bytes: &[u8], at: usize) -> Option<u32> {
    let value: [u8; 4] = bytes.get(at..at.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_le_bytes(value))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/icon/whole/tests.rs"]
mod tests;
