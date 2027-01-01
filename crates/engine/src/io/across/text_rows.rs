//! The text rows a VSDX file is given (`docs/commands/file.md`). A
//! reader of a VSDX file takes a cell that a `Character` or `Paragraph` row of `IX` 1 or more lacks from the master's row of that `IX` alone, and
//! reads 0 where there is none: a `FontScale` of 0 piles the letters of the run on one another, a `HorzAlign` of 0 puts the paragraph at the left.
//!
//! [`fit`] gives each such row of a drawing whose rows are DiaCraft's to state (`diacraft_doc::root_text::rows_are_ours_to_state`: one that came from
//! no VSDX package) each cell of `diacraft_doc::root_text::row_cells` that it lacks and takes from nowhere else, with the value the drawing reads for
//! it. A cell the row holds, row 0 and a deleted row are left as they are, and a VSDX package's own rows are written as read on every route. It is
//! the copy the writer is given that changes, never the drawing; the held styles of an `.odg` stand beside the rows given cells ([`restamp`]).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::restamp::{GivenRow, restamp};
use diacraft_doc::root_text::{complete_row_valued, odf_row_value, row_lacks, rows_are_ours_to_state};
use diacraft_doc::{CellAddr, Document, MAX_SHAPE_DEPTH, OdfShape, Owner, Resolver, Row, RowKey, Shape, ShapeList, ShapeRef, SheetRef};

use super::hold::{put_on_master, put_on_page};
use super::{MAX_STEPS, TOO_BIG};

/// The sections whose rows past the first are made whole.
const TEXT_SECTIONS: [&str; 2] = ["Character", "Paragraph"];

/// One more step of the walk, refused past [`MAX_STEPS`].
fn step(steps: &mut u64, by: u64) -> Result<(), &'static str> {
    *steps = steps.saturating_add(by);
    if *steps > MAX_STEPS { Err(TOO_BIG) } else { Ok(()) }
}

/// Whether the text of `shape` is one an `.odg` gave: the shape holds the data of an element of one, or its text holds the styles its paragraphs and runs named there. The rows of such a text say what the
/// format says: a paragraph that states no alignment is left-aligned ([`odf_row_value`]).
fn is_odg_text(shape: &Shape) -> bool {
    shape.ext.get().is_some_and(|data| data.odf != OdfShape::default())
        || shape.text.as_ref().is_some_and(|text| text.ext.get().is_some_and(|data| data.odf.is_of_a_file()))
}

/// The rows of the `Paragraph` and `Character` sections of `shape`, each with whether it is a paragraph's.
fn text_rows_of(shape: &Shape) -> Vec<(bool, Arc<Row>)> {
    let mut rows = Vec::new();
    for section in shape.sheet.sections.iter().filter(|section| section.ix.is_none() && !section.del) {
        let paragraph = match section.name.as_str() {
            "Paragraph" => true,
            "Character" => false,
            _ => continue,
        };
        rows.extend(section.rows.iter().map(|row| (paragraph, Arc::clone(row))));
    }
    rows
}

/// The shape at `at` with the text rows past the first given the cells they lack and take from nowhere else. → the copy, when a row changed.
fn fitted(res: &Resolver<'_>, shape: &Shape, at: &ShapeRef, steps: &mut u64) -> Result<Option<Shape>, &'static str> {
    let sheet = SheetRef::Shape(at.clone());
    let odg = is_odg_text(shape);
    let mut own: Option<Shape> = None;
    let mut done: Vec<GivenRow> = Vec::new();
    for (place, section) in shape.sheet.sections.iter().enumerate() {
        let name = section.name.as_str();
        if !TEXT_SECTIONS.contains(&name) || section.ix.is_some() || section.del {
            continue;
        }
        for (row_at, row) in section.rows.iter().enumerate() {
            step(steps, 1)?;
            let Some(RowKey::Ix(ix)) = row.key(name) else { continue };
            if ix == 0 || row.del || !row_lacks(name, row) {
                continue;
            }
            // A cell the row lacks that a master's row of its `IX` (or a style) gives it is left to them: a reader merges the two rows cell by cell. What is put in is what no step gives.
            let mut made = Row::clone(row);
            let mut walked: Result<(), &'static str> = Ok(());
            let added = complete_row_valued(name, &mut made, |cell| {
                walked = walked.and_then(|()| step(steps, 1));
                let from_elsewhere = walked.is_err() || res.inherits(&sheet, &CellAddr::in_row(name, None, RowKey::Ix(ix), cell.name));
                (!from_elsewhere).then(|| if odg { odf_row_value(cell) } else { cell.value })
            });
            walked?;
            if added == 0 {
                continue;
            }
            let copy = own.get_or_insert_with(|| Shape::clone(shape));
            let sheet_mut = Arc::make_mut(&mut copy.sheet);
            let Some(section_mut) = sheet_mut.sections.get_mut(place) else { continue };
            let section_mut = Arc::make_mut(section_mut);
            if let Some(slot) = section_mut.rows.get_mut(row_at) {
                done.push(GivenRow::of(name == "Paragraph", row, made.clone()));
                *slot = Arc::new(made);
            }
        }
    }
    // The held styles of an `.odg`'s paragraphs and runs stand beside the rows that were given cells (`restamp`).
    if odg
        && !done.is_empty()
        && let Some(copy) = own.as_mut()
        && let Some(text) = copy.text.as_mut()
    {
        restamp(text, &done, &text_rows_of(shape), &mut |by| step(steps, by))?;
    }
    Ok(own)
}

/// The shape `now`, which is the shape `was` with other colours in its `Character` rows ([`super::automatic_letters`]), with the held styles of its text on the rows as they are now: a copy, or `None` for
/// a text of no `.odg` and one whose rows are the same.
pub(super) fn recoloured(was: &Shape, now: &Shape, steps: &mut u64) -> Result<Option<Shape>, &'static str> {
    if Arc::ptr_eq(&was.sheet, &now.sheet) || now.text.is_none() || !is_odg_text(now) {
        return Ok(None);
    }
    let rows = text_rows_of(was);
    let of_now: HashMap<u32, Arc<Row>> =
        text_rows_of(now).into_iter().filter(|(paragraph, _)| !paragraph).filter_map(|(_, row)| Some((row.ix?, row))).collect();
    step(steps, (rows.len() as u64).saturating_add(of_now.len() as u64))?;
    let characters = rows.iter().filter(|(paragraph, _)| !paragraph).map(|(_, row)| row);
    let changed = characters.filter_map(|row| Some((row, of_now.get(&row.ix?)?))).filter(|(row, new)| !Arc::ptr_eq(row, new));
    let done: Vec<GivenRow> = changed.map(|(row, new)| GivenRow::of(false, row, Row::clone(new))).collect();
    if done.is_empty() {
        return Ok(None);
    }
    let mut own = Shape::clone(now);
    if let Some(text) = own.text.as_mut() {
        restamp(text, &done, &rows, &mut |by| step(steps, by))?;
    }
    Ok(Some(own))
}

/// The shapes of `list` (the shapes of `owner` at `path`) with their text rows given what they lack, group members included. → the list, when a shape changed.
fn fitted_list(
    res: &Resolver<'_>,
    list: &ShapeList,
    owner: Owner,
    path: &[u32],
    steps: &mut u64,
    count: &mut u64,
) -> Result<Option<ShapeList>, &'static str> {
    if path.len() >= MAX_SHAPE_DEPTH {
        return Err(TOO_BIG);
    }
    let mut kept: Vec<Arc<Shape>> = Vec::new();
    let mut changed = false;
    for (place, shape) in list.iter().enumerate() {
        step(steps, 1)?;
        let mut here = path.to_vec();
        here.push(u32::try_from(place).map_err(|_| TOO_BIG)?);
        let at = ShapeRef { owner, path: here };
        let mut copy = fitted(res, shape, &at, steps)?;
        *count = count.saturating_add(u64::from(copy.is_some()));
        if !shape.children.is_empty()
            && let Some(members) = fitted_list(res, &shape.children, owner, &at.path, steps, count)?
        {
            copy.get_or_insert_with(|| Shape::clone(shape)).children = members;
        }
        match copy {
            Some(own) => {
                changed = true;
                kept.push(Arc::new(own));
            }
            None => kept.push(Arc::clone(shape)),
        }
    }
    Ok(changed.then(|| ShapeList::from_vec(kept)))
}

/// The drawing with every text row past the first of a page's or a master's shapes given the cells it lacks (see the module documentation), and how many shapes were; `None` when none is (and
/// then the count is 0). The copy shares everything it does not change.
pub(crate) fn fit(doc: &Document, steps: &mut u64) -> Result<(u64, Option<Document>), &'static str> {
    // **A drawing that came from a VSDX package holds that file's rows, which are written as they were read**: the rows of a new drawing and those an `.odg` gave are the ones
    // that lack cells for a reason this program can state.
    if !rows_are_ours_to_state(doc) {
        return Ok((0, None));
    }
    let res = Resolver::new(doc);
    let mut count = 0u64;
    let mut out: Option<Document> = None;
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at) else { continue };
        if let Some(shapes) = fitted_list(&res, &page.shapes, Owner::Page(page.id), &[], steps, &mut count)? {
            put_on_page(doc, &mut out, at, shapes);
        }
    }
    for at in 0..doc.masters.len() {
        let Some(master) = doc.masters.get(at) else { continue };
        if let Some(shapes) = fitted_list(&res, &master.shapes, Owner::Master(master.id), &[], steps, &mut count)? {
            put_on_master(doc, &mut out, at, shapes);
        }
    }
    Ok((count, out))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/text_rows/tests.rs"]
mod tests;
