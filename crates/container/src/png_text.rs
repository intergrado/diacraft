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

/// Look for a named Latin-1 text chunk without decoding any pixels. Only the matching chunk's
/// checksum matters here. A bad checksum gives an empty payload so the caller can warn about it.
pub fn find<'a>(png: &'a [u8], keyword: &[u8]) -> Option<&'a [u8]> {
    const HEADER: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR";
    if !png.starts_with(HEADER) {
        return None;
    }
    let mut rest = png.get(33..)?;
    for _ in 0..65_536 {
        let (len, data) = rest.split_at_checked(4)?;
        let size = usize::try_from(u32::from_be_bytes(len.try_into().ok()?)).ok()?;
        let (chunk, tail) = data.split_at_checked(size.checked_add(4)?)?;
        let (checksum, next) = tail.split_at_checked(4)?;
        if chunk.starts_with(b"IEND") {
            break;
        }
        if let Some(text) = chunk.strip_prefix(b"tEXt").and_then(|v| v.strip_prefix(keyword)).and_then(|v| v.strip_prefix(&[0])) {
            return Some(if crc32fast::hash(chunk).to_be_bytes() == checksum { text } else { &[] });
        }
        rest = next;
    }
    None
}
