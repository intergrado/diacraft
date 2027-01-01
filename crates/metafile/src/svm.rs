//! StarView metafiles (`VCLMTF`), the pictures an `.odg` file keeps for objects and tables: the header, the
//! actions and what each draws.
//!
//! The old form (`SVGDI`) is known by its magic and not drawn. Every length and count is checked against the bytes before it sizes
//! anything, the walk is charged to the picture's budget, and what is left out is in the report.

mod bitmap;
mod bounds;
mod clipping;
mod color;
mod cursor;
mod dispatch;
mod font;
mod gradient;
mod hatch;
mod header;
mod images;
mod lines;
mod map_mode;
mod nested;
mod opacity;
mod places;
mod player;
mod polygon;
mod region;
mod settings;
mod shapes;
mod state;
mod strings;
mod text;

use crate::canvas::Canvas;
use crate::geom::P;
use crate::limits::Budget;
use crate::model::{Kind, Picture};
use crate::{Error, Frame};

use cursor::Cursor;
use header::Header;
use player::Player;

/// The first bytes of a StarView metafile.
const MAGIC: &[u8] = b"VCLMTF";
/// The first bytes of its old form.
const OLD_MAGIC: &[u8] = b"SVGDI";

/// Whether the bytes start as a StarView metafile, in either form.
pub(crate) fn is_svm(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC) || bytes.starts_with(OLD_MAGIC)
}

/// Whether the header reads, of a metafile of the new form.
pub(crate) fn header_reads(bytes: &[u8]) -> bool {
    header::Header::read(&mut cursor::Cursor::new(bytes)).is_ok()
}

/// The width and height in inches that the header states: its size by its map mode, in pixels of 96 to the inch.
pub(crate) fn size_inches(bytes: &[u8]) -> Option<[f64; 2]> {
    let header = Header::read(&mut Cursor::new(bytes)).ok()?;
    Some([header.size[0] * header.scale[0] / 96.0, header.size[1] * header.scale[1] / 96.0])
}

/// Reads a StarView metafile to a picture; the point is the one the picture's (0, 0) stands for.
pub(crate) fn read(bytes: &[u8], budget: &mut Budget, depth: u32) -> Result<(Picture, P), Error> {
    if bytes.starts_with(OLD_MAGIC) {
        return Err(Error::Undecodable("a StarView metafile of the old form"));
    }
    let mut rest = Cursor::new(bytes);
    let header = Header::read(&mut rest)?;
    let frame = Frame { width: header.size[0] * header.scale[0], height: header.size[1] * header.scale[1], known: true };
    let mut cv = Canvas::new(budget);
    Player::new(&mut cv, &header, depth).play(header.actions, rest);
    let (items, clips, report) = cv.finish();
    Ok(crate::assemble(Kind::Svm, frame, [0.0, 0.0], items, clips, report))
}
