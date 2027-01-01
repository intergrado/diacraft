//! The shapes of the file whose layer the name that their element keeps would no longer say once the save is done: DiaCraft's data states it.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Cell, CellAddr, Shape, Sheet, Value};

use super::ComparePage;
use crate::read::document::layers::PRODUCER_LAYERS;
use crate::write::elements::layers::{LayerMove, PageLayers, held_layer};
use crate::write::elements::own::one_cell_same;
use crate::write::{WriteError, WriteWork};

/// The layers of one page whose rows the save changes, as the file will read them.
pub(super) struct UnsaidLayers<'a> {
    layers: PageLayers,
    moves: HashMap<u32, &'a LayerMove>,
    gone: &'a HashSet<String>,
}

impl<'a> UnsaidLayers<'a> {
    /// `None` for a page whose rows are as the drawing had them, and for a flat drawing, which holds no page's rows.
    pub(super) fn of(ctx: &ComparePage<'a, '_>, work: &mut WriteWork) -> Result<Option<UnsaidLayers<'a>>, WriteError> {
        let Some(writes) = ctx.writes.filter(|writes| writes.rows_changed && !work.flat) else { return Ok(None) };
        let layers = PageLayers::of(ctx.markup.as_deref(), &ctx.doc.sheet, ctx.added, work)?;
        work.charge_steps(writes.moves.len())?;
        let moves = writes.moves.iter().map(|step| (step.ord, step)).collect();
        Ok(Some(UnsaidLayers { layers, moves, gone: &writes.gone }))
    }

    /// The shape to compare the shape `now` with in place of `base`, where the name that the element `file` of the ordinal `ord` keeps after the save does not read as the layer that
    /// `now` is on: `base` with the number that the name is read as, or with none, so that the difference is carried. `None` where the name says it, and for a list of
    /// several layers, a shape on none and a shape whose layer the model changed, which the comparison carries itself.
    pub(super) fn base_for(&self, ord: u32, file: &Shape, base: &Shape, now: &Shape) -> Option<Shape> {
        let wanted = only_member(&now.sheet)?;
        if !one_cell_same(&base.sheet, &now.sheet, "LayerMember") {
            return None;
        }
        let held = held_layer(file)?;
        let name = match self.moves.get(&ord) {
            Some(step) if step.writes_over(held, self.gone) => step.now.as_str(),
            _ => held,
        };
        if PRODUCER_LAYERS.contains(&name) {
            return None;
        }
        let read = self.layers.row_named(name);
        if read == Some(wanted) {
            return None;
        }
        let mut patched = base.clone();
        let sheet = std::sync::Arc::make_mut(&mut patched.sheet);
        let address = CellAddr::direct("LayerMember");
        match read {
            Some(row) => {
                sheet.set_cell(&address, Cell::constant(Value::from_text(&row.to_string()))).ok()?;
            }
            None => {
                sheet.remove_cell(&address);
            }
        }
        Some(patched)
    }
}

/// The one layer of a shape's `LayerMember`, when it lists one.
fn only_member(sheet: &Sheet) -> Option<u32> {
    sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).and_then(|v| v.text().trim().parse().ok())
}
