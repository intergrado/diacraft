//! Write a text chunk immediately after the header of a rendered PNG.

/// Insert a PNG tEXt chunk. `keyword` and `text` are already in the PNG's Latin-1 encoding.
/// Only the signature and the first, fixed-size IHDR chunk are inspected; the rendered picture is copied unchanged.
pub fn insert(png: &[u8], keyword: &[u8], text: &[u8], max_bytes: usize) -> Option<Vec<u8>> {
    const HEADER: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR";
    const END_OF_HEADER: usize = 8 + 8 + 13 + 4;
    if !png.starts_with(HEADER) || !(1..=79).contains(&keyword.len()) || keyword.contains(&0) || text.contains(&0) {
        return None;
    }
    let (head, rest) = png.split_at_checked(END_OF_HEADER)?;
    let size = keyword.len().checked_add(1)?.checked_add(text.len())?;
    let length = u32::try_from(size).ok()?;
    let total = png.len().checked_add(12)?.checked_add(size)?;
    if total > max_bytes {
        return None;
    }
    let mut crc = crc32fast::Hasher::new();
    let mut out = Vec::new();
    out.try_reserve_exact(total).ok()?;
    out.extend_from_slice(head);
    out.extend_from_slice(&length.to_be_bytes());
    for part in [&b"tEXt"[..], keyword, &[0], text] {
        crc.update(part);
        out.extend_from_slice(part);
    }
    out.extend_from_slice(&crc.finalize().to_be_bytes());
    out.extend_from_slice(rest);
    Some(out)
}
