//! The routes that a file says for connectors it holds no path of.

use std::collections::HashMap;

use diacraft_doc::{ShapeRef, SheetRef};

use crate::draw::hand::follow_ends;
use crate::draw::read::Reader;
use crate::draw::route::P;

/// The routes that a file says for some connectors of a page, for [`route_given`](super::route_given).
#[derive(Clone, Debug, Default)]
pub(crate) struct GivenRoutes {
    /// The corners on the page, from the begin, in the lengths of the drawing, by the connector's `ID`.
    pub(crate) corners: HashMap<u32, Vec<P>>,
    /// How far an end may be from where its route has it and still be that end: the file rounds the places of its ends.
    pub(crate) near: f64,
}

impl GivenRoutes {
    /// The corners of the connector `id`, at `at`, brought square to where its ends are now. `None` for one with no route here and one that has an end elsewhere.
    pub(super) fn of(&self, reader: &Reader<'_>, id: u32, at: &ShapeRef) -> Option<Vec<P>> {
        let corners = self.corners.get(&id)?;
        let sheet = SheetRef::Shape(at.clone());
        let place = |x: &str, y: &str| reader.parent_to_page(at, (reader.number(&sheet, x), reader.number(&sheet, y)));
        let (begin, end) = (place("BeginX", "BeginY"), place("EndX", "EndY"));
        let is_near = |a: P, b: &P| (a.0 - b.0).abs() <= self.near && (a.1 - b.1).abs() <= self.near;
        if !(is_near(begin, corners.first()?) && is_near(end, corners.last()?)) {
            return None;
        }
        follow_ends(corners, begin, end).map(|followed| followed.points)
    }
}
