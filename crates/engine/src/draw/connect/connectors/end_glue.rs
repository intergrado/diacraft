//! What an end of a connector is glued to.

use std::collections::HashSet;

use diacraft_doc::{Cell, CellAddr, CellEdit, Connect, Connects, Document, SheetRef, Value};

use super::{Anchor, End, Which, aim, connect_row, end_cells, whole_anchor};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan::Named;
use crate::draw::{Problem, page_mut, write_cells};

/// What an end of a connector is glued to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndGlue {
    /// Connection point `index` of shape `shape` (`ToPart` 100 plus the `IX`).
    Point { shape: u32, index: u32 },
    /// The whole of shape `shape` (`ToPart` 3): the end's cells hold the `_WALKGLUE` formulas with a place as their result, which the
    /// engine puts on the shape.
    Whole { shape: u32 },
}

impl EndGlue {
    /// The `ID` of the shape the end is glued to.
    pub fn shape(self) -> u32 {
        match self {
            EndGlue::Point { shape, .. } | EndGlue::Whole { shape } => shape,
        }
    }

    /// Glues each of `ends`, a connector and which end of it, to the whole of shape `shape`, whatever connection points it has, as `glue_whole_unsettled` glues one: with one read of the
    /// page, one write of the cells, one rebuild of its `Connect` rows and one placing of the ends for them all. The other end of each keeps its glue. A shape that
    /// takes no whole glue is refused, and a path edited by hand is undone. The caller settles.
    pub(in crate::draw) fn put_on_whole(doc: &mut Document, page: u32, ends: &[(u32, Which)], shape: u32) -> Result<(), Problem> {
        if ends.is_empty() {
            return Ok(());
        }
        let writes = whole_writes(doc, page, ends, shape)?;
        write_cells(doc, writes)?;
        let again: HashSet<(u32, Which)> = ends.iter().copied().collect();
        let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
        let stays = |row: &&Connect| Which::of_cell(row.from_cell.as_deref()).is_none_or(|which| !again.contains(&(row.from_sheet, which)));
        let mut glue: Vec<Connect> = p.connects.iter().filter(stays).cloned().collect();
        glue.extend(ends.iter().map(|(id, which)| connect_row(*id, *which, EndGlue::Whole { shape })));
        p.connects = Connects::from_vec(glue);
        // A shape a connector is glued to is placeable, so that a route goes round it.
        crate::draw::obstacle::make_placeable(doc, page, shape)?;
        // The place of a whole-shape end depends on the other end, so both are put where the rule says, as those of a new connector are.
        let ids: Vec<u32> = ends.iter().map(|(id, _)| *id).collect();
        crate::draw::glue::place_new_ends(doc, page, &ids, &[Which::Begin, Which::End])?;
        Ok(())
    }

    /// What the end `which` of the connector `connector`, at `at` on the page, holds when it is glued so: its two cells by their names, and its `Connect` row. For an importer that glues an
    /// end of a connector it has made.
    pub(crate) fn on_end(self, connector: u32, which: Which, at: P) -> ([(&'static str, Cell); 2], Connect) {
        let (x, y) = end_cells(which, &Anchor { glue: Some(self), at, side: None, taken: false, new_row: None });
        ([(which.x_cell(), x), (which.y_cell(), y)], connect_row(connector, which, self))
    }
}

/// The cells of `ends`, each glued to the whole of shape `shape` and facing the connector's other end.
fn whole_writes(doc: &Document, page: u32, ends: &[(u32, Which)], shape: u32) -> Result<Vec<(SheetRef, CellAddr, CellEdit)>, Problem> {
    let named = Named::of(doc, page, ends.iter().map(|(id, _)| *id))?;
    let reader = Reader::new(doc);
    let at = reader.find(page, shape).ok_or_else(|| Problem::bad(format!("page {page} has no shape {shape}")))?;
    crate::draw::connector_glue::unglued(&reader, page, shape, &at)?;
    let mut writes = Vec::with_capacity(ends.len().saturating_mul(3));
    for (id, which) in ends {
        let sheet = SheetRef::Shape(named.require(*id)?);
        let other = End::Point { x: reader.number(&sheet, which.other().x_cell()), y: reader.number(&sheet, which.other().y_cell()) };
        let anchor = whole_anchor(&reader, shape, &at, aim(&reader, page, &other))?;
        let (x, y) = end_cells(*which, &anchor);
        let trigger = crate::draw::walkglue::trigger_name(*which);
        for (name, cell) in [(which.x_cell(), x), (which.y_cell(), y), (trigger, crate::draw::walkglue::trigger_cell(shape))] {
            writes.push((sheet.clone(), CellAddr::direct(name), CellEdit::Cell(cell)));
        }
        if (reader.number(&sheet, "ConFixedCode") - crate::draw::hand::HAND_EDITED).abs() < 0.5 {
            writes.push((sheet, CellAddr::direct("ConFixedCode"), CellEdit::Value(Value::from_text("0"))));
        }
    }
    Ok(writes)
}
