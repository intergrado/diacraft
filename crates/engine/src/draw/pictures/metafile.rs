//! A compressed metafile, `.emz` or `.wmz`: a gzip stream (RFC 1952) whose start inflates to an EMF or a WMF. The bytes decide and never the name, and the inflated bytes are what a
//! drawing holds, as an SVGZ's are. The cap is the plain picture's own (`MAX_PICTURE_BYTES`), not the SVG reader's of `svg.rs`: a program takes back what it writes, and Export
//! writes a metafile of up to that. The inflation stops at the byte past the cap.

use diacraft_container::Work;
use diacraft_container::inflate::{self, InflateError};

use super::{Format, MAX_PICTURE_BYTES, sniff, svg};
use crate::draw::Problem;

/// Whether `bytes` are a gzip stream that starts to inflate to an EMF or a WMF.
pub(crate) fn is_compressed(bytes: &[u8]) -> bool {
    svg::is_gzip(bytes) && svg::inflate_head(bytes).is_some_and(|head| matches!(sniff(&head), Some(Format::Emf | Format::Wmf)))
}

/// `bytes`, inflated when they are a compressed metafile and as they are otherwise.
///
/// # Errors
/// In words, for a compressed metafile that is damaged or cut short, one that inflates past the cap, and memory that ran out.
pub(crate) fn unpacked(bytes: Vec<u8>) -> Result<Vec<u8>, Problem> {
    if !is_compressed(&bytes) {
        return Ok(bytes);
    }
    let limits = inflate::Limits { max_out: MAX_PICTURE_BYTES, ratio: None };
    inflate::gzip(&bytes, &limits, &mut Work::default()).map_err(|e| match e {
        InflateError::TooLarge { .. } => {
            Problem::bad(format!("the compressed metafile inflates to more than the {} MiB a picture may be", MAX_PICTURE_BYTES / (1024 * 1024)))
        }
        InflateError::OutOfMemory => Problem::failed("there is not enough memory to inflate the compressed metafile"),
        InflateError::Damaged | InflateError::Ratio => Problem::bad("the compressed metafile is broken or cut short: its gzip stream cannot be read"),
    })
}
