//! Where a door, a window, an opening or a wall fixture let go over a page would sit: what the window draws
//! while a master is dragged. The walls and the sides of the rooms are read once for a drag, and asked for each place of the pointer.

use std::collections::HashSet;

use diacraft_doc::Document;

use super::Kind;
use super::hosted::{left_of, wall_under};
use super::kinds::{kind_of_id, masters_of};
use super::rooms::holders;
use super::sides::Across;
use super::walls::Band;
use crate::draw::units_per_inch;

/// The walls and the sides of rooms of a page that take the master of a drag.
#[derive(Clone, Debug)]
pub struct Seats {
    walls: Vec<Band>,
    kind: Kind,
    /// Drawing units to a paper inch.
    scale: f64,
}

/// Where a dropped shape would sit in a wall, on paper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    /// The middle of the shape, in paper inches.
    pub centre: P,
    /// Its height in paper inches: the wall's thickness for a door, a window or an opening, and for a fixture its own.
    pub height: f64,
    /// The turn of its picture in radians, counterclockwise.
    pub angle: f64,
}

type P = (f64, f64);

impl Seats {
    /// The walls and the sides of rooms on `page` of `doc` that take the built-in master `master`. `None` for a master that sits in no wall, and for a page with none.
    pub fn of(doc: &Document, page: u32, master: &str) -> Option<Seats> {
        let kind = kind_of_id(master).filter(|kind| matches!(kind, Kind::Opening | Kind::Fixture))?;
        let walls = holders(doc, page, &masters_of(doc), None);
        (!walls.is_empty()).then(|| Seats { walls, kind, scale: units_per_inch(doc, page) })
    }

    /// Where the master, `width` by `height` on paper, would sit if it were let go with its middle at `centre` (all in paper inches). `None` over no wall.
    pub fn at(&self, centre: P, (width, height): (f64, f64)) -> Option<Seat> {
        let pin = (centre.0 * self.scale, centre.1 * self.scale);
        let (wall, (x, y)) = wall_under(&self.walls, pin, &HashSet::new())?;
        let opens = self.kind == Kind::Opening;
        let inside = left_of(wall, y);
        let (width, out) = (width * self.scale, height * self.scale / 2.0);
        let across = if opens { Across::Between } else { Across::Against { inside, out } };
        let stands = wall.place(x, opens.then_some(width), across);
        let middle = wall.pose.up(stands);
        let seat = Seat {
            centre: (middle.0 / self.scale, middle.1 / self.scale),
            height: if opens { wall.thickness / self.scale } else { height },
            angle: wall.turn(across),
        };
        [seat.centre.0, seat.centre.1, seat.height, seat.angle].iter().all(|v| v.is_finite()).then_some(seat)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/floorplan/seats/tests.rs"]
mod tests;
