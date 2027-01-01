//! The text chunks of a PNG: one written right after the header of a rendered picture, and the first one read back.

use std::ops::ControlFlow;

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

/// The text of the first `tEXt` chunk, when its keyword is `keyword`: a later one is not looked at. No pixel is decoded, and no other chunk's checksum is.
/// The text is empty when the chunk is cut short or its checksum is wrong, for the caller to refuse.
pub fn first<'a>(png: &'a [u8], keyword: &[u8]) -> Option<&'a [u8]> {
    let mut rest = png.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    loop {
        rest = match look(rest, keyword)? {
            ControlFlow::Break(text) => return Some(text),
            ControlFlow::Continue(after) => after,
        };
    }
}

/// What the chunk that `rest` begins with says to [`first`]: its text, or what is left behind it, which is twelve bytes shorter at least. `None` when no text follows.
fn look<'a>(rest: &'a [u8], keyword: &[u8]) -> Option<ControlFlow<&'a [u8], &'a [u8]>> {
    let (length, data) = rest.split_first_chunk()?;
    let size = usize::try_from(u32::from_be_bytes(*length)).ok()?.saturating_add(4);
    let (chunk, after) = data.split_at_checked(size).unwrap_or((data, &[]));
    let sum = after.first_chunk::<4>();
    if let Some(text) = chunk.strip_prefix(b"tEXt") {
        let text = text.strip_prefix(keyword)?.strip_prefix(&[0])?;
        return Some(ControlFlow::Break(if sum == Some(&crc32fast::hash(chunk).to_be_bytes()) { text } else { &[] }));
    }
    if chunk.starts_with(b"IEND") {
        return None;
    }
    after.get(4..).map(ControlFlow::Continue)
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/container/src/png_text/kani_proofs.rs"]
mod kani_proofs;
