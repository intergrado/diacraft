//! A page without a BPMN element: one table of its shapes that hold visible Shape Data.

use diacraft_doc::{ShapeRef, SheetRef};
use diacraft_report::{Cell, Table};

use super::content::Telling;
use super::draft::{cell, table_of};
use super::element::label_of;
use super::page_read::PageRead;
use super::words::Label;
use crate::draw::shapedata::read_capped;
use crate::draw::{Problem, scan_every};
use crate::webpage::shape_name;

/// The shapes of the page that have a visible Shape Data row with a value, in the order they were added, each with those rows.
pub(super) fn shapes(telling: &Telling<'_, '_>, page: &PageRead<'_>) -> Result<Table, Problem> {
    let reader = telling.reader;
    let mut every: Vec<(u32, ShapeRef)> = scan_every(reader.doc(), page.page.id)?.into_iter().collect();
    every.sort_by_key(|(id, _)| *id);
    let mut rows: Vec<Vec<Cell>> = Vec::new();
    for (id, at) in every {
        let sheet = SheetRef::Shape(at.clone());
        let (listed, _) = read_capped(reader.doc(), reader.resolver(), &sheet)?;
        let held = listed.fields.iter().filter(|field| !field.invisible && !field.shown.trim().is_empty());
        let lines: Vec<String> = held.map(|field| format!("{}: {}", label_of(&field.label, &field.row), field.shown)).collect();
        if lines.is_empty() || page.hidden.holds(reader, id, &at) {
            continue;
        }
        let name = reader.resolver().shape(&at).map_or_else(String::new, |shape| shape_name(reader.resolver(), &at, shape));
        rows.push(vec![cell(&name), cell(&lines.join("\n"))]);
    }
    let header = [Label::Shape, Label::ShapeData].map(|label| telling.words.of(label));
    Ok(table_of(&[1, 2], &header, rows))
}
