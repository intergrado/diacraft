//! What a file dropped on the window or the browser page is: a drawing `file.open` opens, or a picture
//! `insert.picture` takes. **The bytes decide**, from the first [`HEAD`] of them, and in the order of `file.open`: a drawing first, then a picture. Any other file is `file.open`'s, which
//! refuses it in its words.
//!
//! **An SVG or a PNG that holds a draw.io diagram or a scene is a drawing**: the draw.io reader is asked before the picture test, and its answer takes
//! the whole file, since the diagram may begin past the first bytes.

use std::path::Path;

use crate::draw::pictures::{self, svg};
use crate::file::FileError;

/// The most bytes of the file that are looked at.
const HEAD: usize = svg::HEAD_BYTES;

/// What a dropped file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropKind {
    /// For `file.open`: a drawing, or a file it refuses.
    Open,
    /// A picture `insert.picture` takes.
    Picture,
}

/// What the file at `path` is, by its first bytes, and an SVG or a PNG by whether it holds a diagram. The path is read under the automation roots, as `file.open` reads it.
///
/// # Errors
/// A file that is not there, is no file or may not be read.
pub fn drop_kind(path: &Path) -> Result<DropKind, FileError> {
    kind_of(path, &crate::file::read_head(path, HEAD)?)
}

fn kind_of(path: &Path, head: &[u8]) -> Result<DropKind, FileError> {
    use diacraft_mxfile::Kind;
    // A package (a VSDX type, `.diacraft` or `.odg`), a flat OpenDocument drawing and a draw.io file, whatever any of them is called.
    let drawing = head.starts_with(b"PK")
        || diacraft_native::sniff(head).is_some()
        || diacraft_odg::sniff(head).is_some()
        || matches!(diacraft_mxfile::sniff(head), Some(Kind::Document | Kind::Page | Kind::Library));
    if drawing {
        return Ok(DropKind::Open);
    }
    // An image that holds a diagram is a drawing too (the draw.io reader comes before the picture). The sniff says only that the file is an image.
    if matches!(diacraft_mxfile::sniff(head), Some(Kind::Svg | Kind::Png)) && holds_a_diagram(path)? {
        return Ok(DropKind::Open);
    }
    let picture = if svg::is_gzip(head) {
        svg::inflate_head(head).is_some_and(|inflated| diacraft_doc::standin::is_svg(&inflated))
    } else {
        pictures::sniff(head).is_some() || diacraft_doc::standin::is_svg(head)
    };
    Ok(if picture { DropKind::Picture } else { DropKind::Open })
}

/// Whether the image at `path` holds a diagram, by the reader's own answer. A file past the cap of a diagram file is not read, and is a picture. The file is read as its head is, which leaves
/// a file in memory where it is for the open or the insertion that follows.
fn holds_a_diagram(path: &Path) -> Result<bool, FileError> {
    let limits = diacraft_mxfile::Limits::default();
    let length = crate::file::file_len(path)?;
    if length > limits.max_file_bytes {
        return Ok(false);
    }
    let bytes = crate::file::read_head(path, usize::try_from(length).unwrap_or(usize::MAX))?;
    Ok(diacraft_mxfile::embed::holds_drawing(&bytes, &limits) || diacraft_scenejson::picture::find(&bytes).is_some())
}
