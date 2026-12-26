//! The Shape Data of a page itself: its rows are read, entered and made as a shape's are, on the page's sheet.

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellName, Document, RowKey, SheetRef, WriteOutcome};

use super::{Applied, FieldSpec, Listed, MAX_FIELDS, Plan, Queue, key, q, read_sheet, value_end};
use crate::draw::settle::settle_cells;
use crate::draw::{Problem, require_page};

/// The fields of page `page`, every one (hidden too), in the order listed.
pub(crate) fn read(doc: &Document, page: u32) -> Result<Listed, Problem> {
    require_page(doc, page)?;
    read_sheet(doc, &SheetRef::Page(page))
}

/// Applies `specs` to the rows of page `page`: each names a row that the page has, or is a row to make (no `row`). The checks are those of a shape's rows. A refusal writes nothing.
pub(crate) fn apply(doc: &mut Document, page: u32, specs: &[FieldSpec]) -> Result<Applied, Problem> {
    if specs.len() > MAX_FIELDS {
        return Err(Problem::bad(format!("a page holds at most {MAX_FIELDS} shape data fields")));
    }
    let current = read(doc, page)?;
    has_rows(&current, specs)?;
    let sheet = SheetRef::Page(page);
    let mut plan = Plan::new(&current, current.fields.iter().map(|f| f.row.to_lowercase()).collect(), false);
    let mut finals = Vec::with_capacity(specs.len());
    for (n, spec) in specs.iter().enumerate() {
        finals.push(plan.field(spec, n + 1)?);
    }
    if current.fields.len().saturating_add(finals.iter().filter(|f| f.is_new).count()) > MAX_FIELDS {
        return Err(Problem::bad(format!("a page holds at most {MAX_FIELDS} shape data fields")));
    }
    let mut queue = Queue::default();
    for f in &finals {
        match (f.is_new, plan.by_row.get(f.field.row.as_str())) {
            (true, _) => queue.made(&sheet, f),
            (false, Some(now)) => queue.changed(&sheet, f, now, false, value_end(doc, &sheet, &f.field.row, now.formula.as_deref())),
            (false, None) => {}
        }
    }
    let (notes, cut_values) = (plan.take_notes(), plan.cut_values());
    let rows: Vec<String> = finals.iter().map(|f| f.field.row.clone()).collect();
    if queue.writes.is_empty() {
        return Ok(Applied { changed: false, values: 0, notes, rows, cut_values });
    }
    let Queue { writes, unit_patches, values } = queue;
    let touched: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(s, w)| (s.clone(), w.addr.clone())).collect();
    let outcomes = doc.write_batch(writes).map_err(Problem::from)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("a cell of the field is protected by GUARD and cannot be changed here"));
    }
    put_units(doc, page, unit_patches)?;
    settle_cells(doc, page, touched)?;
    Ok(Applied { changed: true, values, notes, rows, cut_values })
}

/// Refused at the first row that a value names and the page does not have, naming the rows it does.
fn has_rows(current: &Listed, specs: &[FieldSpec]) -> Result<(), Problem> {
    for (n, row) in specs.iter().enumerate().filter_map(|(n, spec)| Some((n, spec.row.as_deref()?))) {
        if current.fields.iter().any(|field| field.row == row) {
            continue;
        }
        let have: Vec<&str> = current.fields.iter().take(20).map(|field| field.row.as_str()).collect();
        let have = if have.is_empty() { "none".to_owned() } else { have.join(", ") };
        return Err(Problem::bad(format!("field {}: the page has no shape data row named {} (it has {have})", n + 1, q(row))));
    }
    Ok(())
}

/// Puts the units on the `Value` cells the writes made.
fn put_units(doc: &mut Document, page: u32, patches: Vec<(String, Option<String>)>) -> Result<(), Problem> {
    let sheet = SheetRef::Page(page);
    for (row, unit) in patches {
        let mut counted = doc.counted_mut(&sheet).ok_or_else(|| Problem::failed("the page went away"))?;
        let found = counted.row_mut(&key(), &RowKey::name(&row)).map_err(|e| Problem::failed(e.to_string()))?;
        if let Some(cell) = found.cells.get_mut(&CellName::new("Value")) {
            cell.unit = unit.map(|u| Arc::from(u.as_str()));
        }
    }
    Ok(())
}
