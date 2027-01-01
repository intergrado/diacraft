//! Where the ends of a right-angled connector stand when LibreOffice loads it from an `.odg`, and the ways it leaves the shapes there: what the writer
//! works out LibreOffice's own route from.

mod end_glue;

use std::collections::HashMap;

use diacraft_doc::{ShapeRef, SheetRef};

use self::end_glue::{Glue, nearest_side};
use super::odg_glue::{Kind, Other, Target, pair, toward};
use crate::draw::connectors::Which;
use crate::draw::read::{GluedPoints, Reader};
use crate::draw::reroute::MAX_CROSSING_POINT_ROWS;
use crate::draw::route::P;
use crate::draw::style::{PathStyle, path_style};

/// Two sides of a box nearer to each other than this in their distance from a point are as near: 0.01 cm, in inches of the paper.
const AS_NEAR: f64 = 0.01 / 2.54;

/// Where one end stands, in the lengths of the drawing, y up. A way out is a unit vector along an axis of the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OdgStand {
    /// The `ID` of the shape it is glued to.
    pub(crate) target: u32,
    pub(crate) at: P,
    /// The way out at one of the shape's four standard points; `None` for another point, and where two sides are as near.
    pub(crate) standard_way: Option<P>,
    /// The way out at a point of the shape's own.
    pub(crate) own_way: Option<P>,
}

/// Finds where the ends of the connectors of one page stand.
pub(crate) struct OdgStands<'r, 'd> {
    reader: &'r Reader<'d>,
    page: u32,
    /// [`AS_NEAR`] in the lengths of the drawing.
    as_near: f64,
    points: GluedPoints,
}

impl<'r, 'd> OdgStands<'r, 'd> {
    /// For the page `page` of a drawing whose paper has `per_inch` lengths of the drawing to an inch.
    pub(crate) fn new(reader: &'r Reader<'d>, page: u32, per_inch: f64) -> OdgStands<'r, 'd> {
        OdgStands { reader, page, as_near: AS_NEAR * per_inch, points: GluedPoints::new(MAX_CROSSING_POINT_ROWS) }
    }

    /// The ends of the connector at `at`, its begin first, each `None` when it is glued to nothing. `glue` is the shape and the `ToPart` of each, and `paths` says where the shapes are. `None` for
    /// a connector that is not drawn in right angles, and when it is not known where LibreOffice puts an end: one on another connector, both on the whole of one shape, a glue of a kind it does
    /// not have.
    pub(crate) fn of(&mut self, paths: &HashMap<u32, ShapeRef>, at: &ShapeRef, glue: [Option<(u32, u32)>; 2]) -> Option<[Option<OdgStand>; 2]> {
        let sheet = SheetRef::Shape(at.clone());
        if path_style(self.reader, self.page, &sheet) != PathStyle::RightAngle {
            return None;
        }
        let [begin, end] = glue.map(|end| Glue::of(self.reader, paths, (&mut self.points, self.as_near), end));
        placed((self.reader, at, &sheet), self.as_near, begin?, end?)
    }
}

/// Where the connector at `at`, whose cells are `sheet`, has the ends glued to `begin` and `end`.
fn placed((reader, at, sheet): (&Reader<'_>, &ShapeRef, &SheetRef), as_near: f64, begin: Glue, end: Glue) -> Option<[Option<OdgStand>; 2]> {
    let free = |which: Which| Other::Free(reader.parent_to_page(at, (reader.number(sheet, which.x_cell()), reader.number(sheet, which.y_cell()))));
    Some(match (begin, end) {
        (Glue::Whole(a, _), Glue::Whole(b, _)) if a == b => return None,
        (Glue::Whole(a, from), Glue::Whole(b, to)) => {
            let (p, q) = pair(Kind::Standard, &from, &to)?;
            [Some(on_spot(a, &from, p, as_near)), Some(on_spot(b, &to, q, as_near))]
        }
        (Glue::Whole(id, target), other) => {
            let p = toward(Kind::Standard, &target, other.seen(|| free(Which::End)))?;
            [Some(on_spot(id, &target, p, as_near)), other.stand()]
        }
        (other, Glue::Whole(id, target)) => {
            let p = toward(Kind::Standard, &target, other.seen(|| free(Which::Begin)))?;
            [other.stand(), Some(on_spot(id, &target, p, as_near))]
        }
        (begin, end) => [begin.stand(), end.stand()],
    })
}

/// The end at the standard point `at` of the shape `target`, which a connector names by the shape alone.
fn on_spot(id: u32, target: &Target, at: P, as_near: f64) -> OdgStand {
    OdgStand { target: id, at, standard_way: nearest_side(at, target, as_near), own_way: None }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/odg_stand/tests.rs"]
mod tests;
