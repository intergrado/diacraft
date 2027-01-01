//! The formulas that go on reading a shape after it has left the instance it was a part of.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, FormulaSlot, ShapeRef, SheetRef};

use super::{NewCell, ShapePlan, apply, charge, taken_by, written};
use crate::draw::Problem;
use crate::draw::remap::sheet_refs;
use crate::draw::worked::Worked;

/// Writes on each shape of `shapes` of page `page`, from its master, each cell whose formula names one of the shapes `named` by its number on the page, as the sheet shows it: it
/// goes on reading that shape when the shape is no part of its instance any more, where the master's number would name nothing. The work is charged against `left`. → the cells written, which are
/// to be worked out again.
pub(crate) fn keep_names(
    doc: &mut Document,
    page: u32,
    shapes: &[ShapeRef],
    named: &HashSet<u32>,
    left: &mut usize,
) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let mut plans: Vec<(ShapeRef, ShapePlan)> = Vec::new();
    {
        let worked = Worked::new(doc);
        for at in shapes {
            charge(left, 1)?;
            if let Some(taken) = taken_by(&worked, at, left)? {
                plans.push((at.clone(), only_naming(taken.plan, named)));
            }
        }
    }
    let mut changed = Vec::new();
    for (at, plan) in plans {
        changed.extend(written(&at, &plan));
        apply(doc, page, plan)?;
    }
    Ok(changed)
}

/// `plan` with only the cells whose formulas name one of `named`, and no section or row for none. A row's type is left to the master.
fn only_naming(mut plan: ShapePlan, named: &HashSet<u32>) -> ShapePlan {
    let names =
        |(_, cell): &NewCell| matches!(&cell.formula, FormulaSlot::Local(f) if sheet_refs(&f.source).iter().any(|(_, _, id)| named.contains(id)));
    plan.cells.retain(names);
    for section in &mut plan.sections {
        section.cells.retain(names);
        for row in &mut section.rows {
            row.row_type = None;
            row.cells.retain(names);
        }
        section.rows.retain(|row| !row.cells.is_empty());
    }
    plan.sections.retain(|section| !section.cells.is_empty() || !section.rows.is_empty());
    plan
}
