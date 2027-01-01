//! How the connection points of a new one-dimensional shape are named in the file.
//!
//! A line, an arc, a curve or a figure along a line is written as one element: a `draw:line`, or the outline it draws ([`crate::write::splice::shapes::poly`]). LibreOffice reads the `draw:glue-point`
//! children of either, so each connection point is one of them, and the shape's style says that they are its own (`diacraft:glue="own"`): a connector glued to a point is moved with
//! the shape in other programs too. A routed line is a `draw:connector`, which keeps no point, and is not one of these.

use std::collections::HashMap;

use diacraft_doc::{Connect, Sheet, connector_block};

use crate::write::elements::geometry::{GlueFrame, GlueRow, LineBox, line_rows_of};
use crate::write::elements::own;
use crate::write::elements::shapes::{
    Editor, Kind, NewShape, SECTION_FLAGS, WriteError, is_fixed_figure, is_new_picture, is_plain_line, standard_connection, standard_rows,
};
use crate::write::splice::shapes::poly::Placed;

/// How the connection points of a new one-dimensional shape are named in the file.
#[derive(Debug, PartialEq)]
pub(in crate::write::elements::shapes) enum LineGlue {
    /// By the numbers every shape's points have: the four at the middles of its sides, and past them the elements a line of another program had.
    Standard,
    /// Each by an element of its own, row *r* with the id *r* + 4: the rows that lie in the box of the shape's element, and the frame they are written in. **An end glued to a row that is not among them
    /// is written free**: the element can name no place there.
    Own { rows: Vec<GlueRow>, frame: GlueFrame },
    /// Not at all: the rows leave a gap in their numbers, or are the four side middles of a drawn line, which other programs have elsewhere. Every end glued to one is written free.
    Unsaid,
}

impl LineGlue {
    /// How the points of `n` are named when it is written as an element of `kind`: `None` for a shape that is no line, arc or outline of a line. Each row looked at is a step of `steps`.
    pub(in crate::write::elements::shapes) fn of(n: &NewShape, kind: Kind, steps: &mut u64) -> Option<LineGlue> {
        let sheet = &*n.shape.sheet;
        let of = match kind {
            Kind::Line => LineBox::Ends,
            Kind::Poly => LineBox::Outline,
            _ => return None,
        };
        if !sheet.cells.has_end("BeginX") || own::is_drawn_group(&n.shape) || is_new_picture(&n.shape) {
            return None;
        }
        let of_no_master = n.shape.master.is_none();
        if standard_connection(sheet) {
            return Some(if of_no_master && is_drawn_line_outline(sheet) { LineGlue::Unsaid } else { LineGlue::Standard });
        }
        // A line of another program has the four standard rows first, and an element for each row past them.
        if of_no_master && is_plain_line(sheet) && begins_with_the_standard_rows(sheet) {
            return Some(LineGlue::Standard);
        }
        let found = line_rows_of(sheet, &n.outer, of, steps).filter(|_| is_numbered_from_0(sheet));
        Some(found.map_or(LineGlue::Unsaid, |(rows, frame)| LineGlue::Own { rows, frame }))
    }

    /// Whether the points are the shape's own elements. A shape with no point is so too: one added to it later, in a save into the file, is then numbered the same way.
    pub(in crate::write::elements::shapes) fn is_own(&self) -> bool {
        matches!(self, LineGlue::Own { .. })
    }

    /// Whether an end glued to the part `part` of the shape (`ToPart`: 100 and the row for a connection point) is written free.
    pub(in crate::write::elements::shapes) fn is_free(&self, part: u32) -> bool {
        let Some(row) = part.checked_sub(100) else { return false };
        match self {
            LineGlue::Standard => false,
            LineGlue::Own { rows, .. } => usize::try_from(row).is_ok_and(|row| rows.binary_search_by_key(&row, |r| r.row).is_err()),
            LineGlue::Unsaid => true,
        }
    }
}

impl Editor<'_, '_> {
    /// How the points of each new one-dimensional shape are named ([`LineGlue`]), by the shape's place in the list. `polys` are the new shapes written as the outline they draw
    /// ([`Editor::polys_of`]), and `by_connector` the glue of each shape's own ends: a glued line is a connector.
    pub(in crate::write::elements::shapes) fn line_glues(
        &mut self,
        news: &[NewShape],
        polys: &[Option<Placed>],
        by_connector: &HashMap<u32, Vec<&Connect>>,
    ) -> Result<HashMap<usize, LineGlue>, WriteError> {
        let mut found = HashMap::new();
        for (i, n) in news.iter().enumerate().filter(|(_, n)| n.shape.sheet.cells.has_end("BeginX")) {
            let mut steps = 0;
            let kind = kind_of(n, polys.get(i).is_some_and(Option::is_some), by_connector.contains_key(&n.shape.id));
            if let Some(glue) = LineGlue::of(n, kind, &mut steps) {
                found.insert(i, glue);
            }
            self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        }
        Ok(found)
    }

    /// The `draw:glue-point` elements of a line or an outline whose points are its own, put before its text, and the mark of its style in `dia`. Nothing for any other shape.
    pub(in crate::write::elements::shapes) fn line_points(
        &mut self,
        glue: Option<&LineGlue>,
        dia: &mut Vec<(String, String)>,
        pfx: &crate::write::markup::emit::Pfx,
    ) -> Result<String, WriteError> {
        let Some(LineGlue::Own { rows, frame }) = glue else { return Ok(String::new()) };
        dia.push(("glue".to_owned(), "own".to_owned()));
        self.glue_elements_of(rows.iter().map(|r| (r.row, &r.point)), frame, pfx)
    }
}

/// The element a new one-dimensional shape is written as: the outline it draws (`outlined`), a line, or a connector when it has a route, or an end that is `glued` (`connector.add` makes one with no
/// route cell).
pub(in crate::write::elements::shapes) fn kind_of(n: &NewShape, outlined: bool, glued: bool) -> Kind {
    let sheet = &*n.shape.sheet;
    if outlined {
        Kind::Poly
    } else if sheet.cell("ShapeRouteStyle").is_none() && sheet.cell("ConLineRouteExt").is_none() && !glued {
        Kind::Line
    } else {
        Kind::Connector
    }
}

/// Whether the `Geometry` of a line is the line between its ends as a drawn line writes it (the reference's own rows): one section of its
/// flags, with a move to `Width*0` and `Y` 0 and a line to `Width*1` and `Y` 0. It is written as a `draw:line` at any angle; the reader's form for that
/// element ([`super::line_outline::is_line_outline`]) has the value 0 for the first `X`, so the rows ride in DiaCraft's data.
pub(in crate::write) fn is_drawn_line_outline(sheet: &Sheet) -> bool {
    let sections: Vec<&std::sync::Arc<diacraft_doc::Section>> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
    let [section] = sections.as_slice() else { return false };
    if section.ix != Some(0) || section.cells.keys().any(|name| !SECTION_FLAGS.contains(&name.as_str())) || section.rows.len() != 2 {
        return false;
    }
    let (Some(a), Some(b)) = (section.rows.first(), section.rows.get(1)) else { return false };
    let formula = |row: &diacraft_doc::Row, cell: &str| row.cells.get(cell).and_then(|c| c.formula.text()).map(str::to_owned);
    let zero = |row: &diacraft_doc::Row, cell: &str| {
        row.cells.get(cell).is_some_and(|c| c.formula.text().is_none() && c.value.as_ref().and_then(|v| v.number()) == Some(0.0))
    };
    a.row_type.as_deref() == Some("MoveTo")
        && b.row_type.as_deref() == Some("LineTo")
        && formula(a, "X").as_deref() == Some("Width*0")
        && zero(a, "Y")
        && formula(b, "X").as_deref() == Some("Width*1")
        && zero(b, "Y")
        && a.cells.len() == 2
        && b.cells.len() == 2
}

/// Whether the shape of this sheet is a segment **with a geometry of its own**, which is written as the outline it draws where an outline says it: it is not routed (it has no route
/// cell, or the fixed geometry's), and its geometry is more than the plain line between its ends.
pub(in crate::write) fn is_own_figure(sheet: &Sheet) -> bool {
    // An outline along a route is a figure, though its connector is routed.
    if connector_block::has_outline(sheet) {
        return sheet.cells.has_end("BeginX");
    }
    // A route cell is no mark of a fixed figure unless it is the fixed geometry's own number.
    let unrouted = sheet.cell("ShapeRouteStyle").is_none() && sheet.cell("ConLineRouteExt").is_none();
    (unrouted || is_fixed_figure(sheet)) && sheet.cells.has_end("BeginX") && !is_plain_line(sheet) && !is_drawn_line_outline(sheet)
}

/// Whether the first four rows are the standard ones, which the reader gives a line of another program.
fn begins_with_the_standard_rows(sheet: &Sheet) -> bool {
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Connection" && !s.del);
    section.and_then(|section| section.rows.get(..4)).is_some_and(standard_rows)
}

/// Whether the rows are numbered 0, 1, 2 and on with none missing, the deleted ones left out: an element is numbered by its row, and a reader counts a list.
fn is_numbered_from_0(sheet: &Sheet) -> bool {
    let rows = sheet.sections.iter().find(|s| s.name.as_str() == "Connection" && !s.del).into_iter().flat_map(|s| s.rows.iter());
    rows.filter(|row| !row.del).enumerate().all(|(at, row)| row.ix.and_then(|ix| usize::try_from(ix).ok()) == Some(at))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/elements/shapes/connection_points/line_glue/tests.rs"]
mod tests;
