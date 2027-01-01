//! The route that the markup of a connector says, where DiaCraft's data has the rows: it is read for the data to be judged by, and gone once the rows of the data stand.

use std::sync::Arc;

use diacraft_doc::{Row, Section, Shape, Sheet};

use super::super::saved_bend::has_a_jump;
use super::Kindof;
use crate::error::OdgError;
use crate::ext::payload::{self, Tier2};
use crate::index::FileRoute;
use crate::read::{Affine, ITEM_BYTES, ITEMS_PER_CELL, Reader, cost};
use crate::write::splice::shapes::route;

/// The section of an outline.
const OUTLINE: &str = "Geometry";

/// The route that a connector's markup said, known by the first of its rows.
pub(super) struct MarkupRoute {
    first: Arc<Row>,
    /// What its section was charged.
    items: usize,
}

impl MarkupRoute {
    /// The first row of the route that the markup gave `sheet`, of a shape that is a connector: what the route is known by once it was judged.
    pub(super) fn first_row(kind: Kindof, sheet: &Sheet) -> Option<Arc<Row>> {
        if kind != Kindof::Connector {
            return None;
        }
        outline(sheet)?.rows.first().cloned()
    }

    /// Puts the data `tier2` on the shape and its sheet: what the data was charged for the map of its cells is given back, and what the route of the markup that begins with `first` was, where rows of the data take its place.
    ///
    /// **Where these rows have a line jump, the route of the markup is what the file holds of the connector** ([`FileRoute`]), as it is for the session whose save kept the path beside them. It is
    /// given for the index: a later save asks it whether the path is to be written.
    pub(super) fn put_data(
        r: &mut Reader,
        first: Option<Arc<Row>>,
        tier2: Tier2,
        (shape, sheet): (&mut Shape, &mut Sheet),
    ) -> Result<Option<Box<FileRoute>>, OdgError> {
        let replaced = MarkupRoute::replaced_by(&tier2, sheet, first);
        let jumps = tier2.sections.iter().any(|section| section.name.as_str() == OUTLINE && has_a_jump(section));
        let beside = if jumps && replaced.is_some() { route_of_the_file(r, sheet)? } else { None };
        let let_go = tier2.items_let_go(sheet);
        payload::apply(tier2, shape, sheet)?;
        r.give_back(let_go.saturating_add(replaced.map_or(0, MarkupRoute::items_let_go)));
        Ok(beside)
    }

    /// The route that begins with `first`, where the rows of `tier2` are to take its place on `sheet`. None where they are not: the route stands, or its rows are the data's now.
    fn replaced_by(tier2: &Tier2, sheet: &Sheet, first: Option<Arc<Row>>) -> Option<MarkupRoute> {
        let first = first?;
        let route = outline(sheet)?;
        let is_the_markups = route.rows.first().is_some_and(|row| Arc::ptr_eq(row, &first));
        let is_replaced = tier2.sections.iter().any(|section| section.name.as_str() == OUTLINE && section.ix == route.ix);
        (is_the_markups && is_replaced).then(|| MarkupRoute { first, items: items_of(route) })
    }

    /// The items that the route was charged, to give back now that the data is on the shape: none where a row of it is still held.
    fn items_let_go(self) -> usize {
        if Arc::strong_count(&self.first) == 1 { self.items } else { 0 }
    }
}

/// The route that the markup gave the connector of `sheet`, on the page: a member of a group is measured by the page until its group is. What the index holds of it is charged; its rows are counted by
/// what they were charged as they were made.
fn route_of_the_file(r: &mut Reader, sheet: &Sheet) -> Result<Option<Box<FileRoute>>, OdgError> {
    let mut steps = 0;
    let corners = route::corners(sheet, &Affine::IDENTITY, &mut steps);
    let Some((corners, jumps)) = corners.zip(route::jumps(sheet, &Affine::IDENTITY, &mut steps)) else { return Ok(None) };
    let held = FileRoute { corners, jumps };
    r.take_items(usize::try_from(held.bytes()).unwrap_or(usize::MAX).div_ceil(ITEM_BYTES))?;
    Ok(Some(Box::new(held)))
}

fn outline(sheet: &Sheet) -> Option<&Arc<Section>> {
    sheet.sections.iter().find(|section| section.name.as_str() == OUTLINE)
}

/// The items that a route was charged as it was made (`connectors::route`, `connectors::no_fill`): the section, the cell that says it has no fill, its rows and their cells. The formulas of its cells
/// are the reader's, which keeps them.
fn items_of(route: &Section) -> usize {
    let section = cost::SECTION.saturating_add(cost::SECTION_CELLS);
    let row = |row: &Arc<Row>| cost::ROW.saturating_add(row.cells.len().saturating_mul(ITEMS_PER_CELL));
    route.rows.iter().map(row).fold(section, usize::saturating_add)
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/odg/src/read/elements/shapes/frame_shows/shape_read/markup_route/tests.rs"]
mod tests;
