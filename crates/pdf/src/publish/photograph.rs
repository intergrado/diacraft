//! A photograph's own JPEG file as a published file may hold it: what the picture is made of and nothing else. A camera writes much beside the picture (where and when it was taken, the
//! camera's number, a small copy of the picture as it was before it was cut), and a person who publishes a drawing has not been asked about any of it.

/// The two bytes a JPEG begins with, and the two it ends with.
const START: [u8; 2] = [0xff, 0xd8];
const END: [u8; 2] = [0xff, 0xd9];

/// The length of a `JFIF` segment with no small copy of the picture, and where the size of that copy stands in it.
const JFIF: usize = 18;
const COPY_SIZE: usize = 16;

/// The length of an `Adobe` segment.
const ADOBE: usize = 16;

/// The photograph `file` without what is said about it: its tables, its frame, its scans and the two segments that say how its colours are meant. What follows the picture's end is left out
/// too. `None` for a file that is not whole, for a kind of JPEG that a PDF cannot hold, and for one whose colours readers do not agree on.
pub(super) fn bare(file: &[u8]) -> Option<Vec<u8>> {
    let mut rest = file.strip_prefix(&START)?;
    let mut kept = Vec::with_capacity(file.len());
    kept.extend_from_slice(&START);
    // Whether a segment has said how the colours are meant, and what has been read of the picture.
    let (mut meant, mut framed, mut scanned) = (false, false, false);
    loop {
        let &[0xff, marker, ref after @ ..] = rest else { return None };
        if marker == 0xff {
            // A marker may stand after any number of these.
            rest = rest.get(1..)?;
            continue;
        }
        if marker == 0xd9 {
            kept.extend_from_slice(&END);
            return scanned.then_some(kept);
        }
        // The length of a segment counts itself and not the marker.
        let length = usize::from(u16::from_be_bytes(*after.first_chunk()?)).checked_add(2)?;
        let (segment, next) = rest.split_at_checked(length)?;
        rest = next;
        match marker {
            0xe0 if segment.get(4..9) == Some(&b"JFIF\0"[..]) => {
                meant = true;
                let mut jfif: [u8; JFIF] = cut(segment)?;
                jfif.get_mut(COPY_SIZE..)?.fill(0);
                kept.extend_from_slice(&jfif);
            }
            0xee if segment.get(4..9) == Some(&b"Adobe"[..]) => {
                meant = true;
                kept.extend_from_slice(&cut::<ADOBE>(segment)?);
            }
            // Any other segment of a program, and a remark.
            0xe0..=0xef | 0xfe => {}
            // The tables, and how often a scan starts anew.
            0xc4 | 0xdb | 0xdd => kept.extend_from_slice(segment),
            0xc0..=0xc2 if !framed && colours_are_known(segment, meant) => {
                framed = true;
                kept.extend_from_slice(segment);
            }
            0xda if framed => {
                scanned = true;
                kept.extend_from_slice(segment);
                let (scan, next) = rest.split_at_checked(scan_length(rest)?)?;
                kept.extend_from_slice(scan);
                rest = next;
            }
            _ => return None,
        }
    }
}

/// The first `N` bytes of `segment`, with that for its length.
fn cut<const N: usize>(segment: &[u8]) -> Option<[u8; N]> {
    let mut kept: [u8; N] = *segment.first_chunk()?;
    let length = u16::try_from(N.checked_sub(2)?).ok()?;
    kept.get_mut(2..4)?.copy_from_slice(&length.to_be_bytes());
    Some(kept)
}

/// How many of `bytes` belong to the scan they begin with. A 0xff of the picture itself is followed by a 0, and the marks where a scan starts anew are part of it.
fn scan_length(bytes: &[u8]) -> Option<usize> {
    bytes.windows(2).position(|pair| matches!(pair, [0xff, next] if !matches!(next, 0x00 | 0xd0..=0xd7)))
}

/// Whether the frame header `segment` is of 8 bits and of one component, a grey, or of three that every reader takes for the same colours. The four inks of a print are turned to colours in
/// as many ways as there are readers. `meant`: a segment before it has said how the colours are meant.
fn colours_are_known(segment: &[u8], meant: bool) -> bool {
    let names = [10, 13, 16].map(|at| segment.get(at).copied());
    match (segment.get(4), segment.get(9)) {
        (Some(8), Some(1)) => true,
        // With no word of it, components that are called R, G and B are taken for these by some readers only.
        (Some(8), Some(3)) => meant || names != (*b"RGB").map(Some),
        _ => false,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/publish/photograph/tests.rs"]
mod tests;
