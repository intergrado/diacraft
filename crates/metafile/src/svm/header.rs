//! The header of a StarView metafile: its frame and the count of its actions.

use crate::Error;

use super::MAGIC;
use super::cursor::Cursor;
use super::map_mode::MapMode;

/// What the header of a metafile says.
pub(super) struct Header {
    /// The frame's corner and size, in the header's unit.
    pub origin: [f64; 2],
    pub size: [f64; 2],
    /// The pixels one unit of the header is, along each axis.
    pub scale: [f64; 2],
    pub actions: u32,
}

impl Header {
    /// Reads the magic and the header's block, and leaves `c` at the first action.
    pub fn read(c: &mut Cursor) -> Result<Header, Error> {
        if c.take(MAGIC.len()) != Some(MAGIC) {
            return Err(Error::Undecodable("a StarView metafile without its magic"));
        }
        let cut = Error::Undecodable("a StarView metafile whose header is cut short");
        let (_, mut body) = c.block().ok_or_else(|| cut.clone())?;
        let header = Header::fields(&mut body).ok_or(cut)?;
        if !header.size.iter().all(|s| *s > 0.0) {
            return Err(Error::Undecodable("a StarView metafile with no size"));
        }
        Ok(header)
    }

    fn fields(body: &mut Cursor) -> Option<Header> {
        // How bitmaps were asked to be stored: each bitmap says it itself.
        body.u32()?;
        let map = MapMode::read(body)?;
        let size = body.point()?;
        let actions = body.u32()?;
        let per_unit = map.pixels_per_unit();
        let scale = map.scale.map(|s| if s.is_finite() && s != 0.0 { per_unit * s.abs() } else { per_unit });
        Some(Header { origin: map.origin, size, scale, actions })
    }
}
