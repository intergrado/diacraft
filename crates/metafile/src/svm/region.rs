//! A region block: everything, nothing, bands of pieces, or a polypolygon.

use crate::geom::P;

use super::cursor::Cursor;
use super::polygon;

/// The kinds of a region.
const EVERYTHING: u16 = 0;
const EMPTY: u16 = 1;
const ONE_RECTANGLE: u16 = 2;
const RECTANGLES: u16 = 3;
/// The marks of the list of bands.
const BAND: u16 = 0;
const PIECE: u16 = 1;
const END: u16 = 2;

/// What a region holds.
pub(super) enum Region {
    Everything,
    Empty,
    /// The pieces of the bands, `[left, top, right, bottom]`.
    Rects(Vec<[f64; 4]>),
    Outline(Vec<Vec<P>>),
}

/// Reads a region; `None` for a broken one.
pub(super) fn read(c: &mut Cursor) -> Option<Region> {
    let (_, mut body) = c.block()?;
    body.u16()?;
    match body.u16()? {
        EVERYTHING => Some(Region::Everything),
        EMPTY => Some(Region::Empty),
        ONE_RECTANGLE | RECTANGLES => {
            let rects = bands(&mut body)?;
            // From version 2 on a polypolygon may replace the bands.
            if body.left() > 0 && body.flag()? {
                return polygon::polygons(&mut body).map(Region::Outline);
            }
            Some(Region::Rects(rects))
        }
        _ => None,
    }
}

fn bands(body: &mut Cursor) -> Option<Vec<[f64; 4]>> {
    let mut rects = Vec::new();
    let mut band: Option<[f64; 2]> = None;
    loop {
        match body.u16()? {
            BAND => band = Some(body.point()?),
            PIECE => {
                let [left, right] = body.point()?;
                let [top, bottom] = band?;
                rects.push([left, top, right, bottom]);
            }
            END => return Some(rects),
            _ => return None,
        }
    }
}
