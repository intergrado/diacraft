//! What a page that grows on the left or the bottom does with the shapes held to its guides.

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, ShapeRef, ShapeType, SheetRef};

use super::super::Axis;
use super::stand::{Stand, boxes_of};
use super::{
    Form, Held, Posed, Verdict, axis_of, beside_the_line, carried_place, compose, guarded, guide_cells, guides_of, holds_the_line, line_at,
    plan_writes, rows_of, verdict,
};
use crate::draw::{Problem, Reader, units_per_inch, write_cells};

/// What [`shift_holds`] gives: the `ID`s it left out of the carrying, and the cells it wrote.
pub(crate) type Carried = (HashSet<u32>, Vec<(SheetRef, CellAddr)>);

/// **And holds**: before a page that grows on the left or the bottom carries its top-level shapes by `by` (drawing units), the shapes
/// held whole to guides are taken out of the carrying, since their guides carry them: one held at a crossing is left as it is, and one held to a guide has
/// its hold written at its place moved by `by` (the guide carries the glued axis, and the place the free one). → the `ID`s left out of the carrying, and
/// the cells written. A shape whose hold is broken is carried as any other and released by the recalculation. One that a file holds beside the line ([`holds_the_line`]) is carried with its
/// formulas, as one that follows another shape is, and so is one that follows a guide with no row ([`carried_place`]).
pub(crate) fn shift_holds(doc: &mut Document, page: u32, by: (f64, f64)) -> Result<Carried, Problem> {
    let tops: HashSet<u32> = doc.page(page).map(|p| p.shapes.iter().map(|s| s.id).collect()).unwrap_or_default();
    let rows = rows_of(doc, page, &tops);
    let mut kept: HashSet<u32> = HashSet::new();
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    let (k, guides) = (units_per_inch(doc, page), guides_of(doc, page));
    {
        let Some(p) = doc.page(page) else { return Ok((HashSet::new(), Vec::new())) };
        let reader = Reader::new(doc);
        let tops = p.shapes.iter().enumerate().filter(|(_, shape)| rows.contains_key(&shape.id));
        let sheets = tops.filter_map(|(i, shape)| Some((shape.id, SheetRef::Shape(ShapeRef::top(Owner::Page(page), u32::try_from(i).ok()?)))));
        let boxes = boxes_of(doc, page, sheets);
        for (i, shape) in p.shapes.iter().enumerate() {
            let Ok(i) = u32::try_from(i) else { continue };
            let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(page), i));
            let cells = guide_cells(shape);
            let Some(own) = rows.get(&shape.id) else {
                // One that follows its guide with no row is carried as any other, by its pins' formulas, which read the cells written here.
                if !cells.is_empty() && !guarded(&reader, &sheet) {
                    writes.extend(carried_place::carried_cells(&reader, &sheet, shape, &guides, by));
                }
                continue;
            };
            if shape.kind == ShapeType::Guide
                || !matches!(verdict(&reader, &sheet, &Held { cells: &cells, rows: own, guides: &guides }, Posed::default(), None, k), Verdict::Keep)
                || guarded(&reader, &sheet)
            {
                continue;
            }
            let axes: BTreeSet<bool> = own.keys().map(|cell| axis_of(cell) == Some(Axis::X)).collect();
            match (own.len(), own.iter().next()) {
                (2, _) if axes.len() == 2 => {
                    kept.insert(shape.id);
                }
                (1, Some((glued, guide))) => {
                    let Some(stand) = Stand::of(&reader, &sheet, shape.id, k, &boxes).map(|stand| stand.carried(by)) else { continue };
                    let line = line_at(&reader, &guides, glued, *guide);
                    if !holds_the_line(&reader, &sheet, glued, line, k) {
                        // Its formulas are a file's: it is carried as a shape that follows another, with the place along the guide that its middle cell holds.
                        writes.extend(line.and_then(|_| beside_the_line::carried_cell(&reader, &sheet, glued, *guide, stand.middle(), by)));
                        continue;
                    }
                    // The guide is carried too, and its cell with it.
                    let value = reader.number(&sheet, glued) + if axis_of(glued) == Some(Axis::X) { by.0 } else { by.1 };
                    let form = Form::One { glued, guide: *guide, value };
                    let _row = plan_writes(compose(shape.id, sheet, &form, &stand), &mut writes);
                    kept.insert(shape.id);
                }
                _ => {}
            }
        }
    }
    let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
    if !writes.is_empty() {
        crate::tally::snap::cells_written(writes.len());
        write_cells(doc, writes)?;
    }
    Ok((kept, changed))
}
