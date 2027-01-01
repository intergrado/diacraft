//! The one form that a save gives a master whatever file and drawing it goes to: what tells a master of a drawing from the one a stencil holds compares the two in it.

use std::sync::Arc;

use diacraft_doc::lang::preferred_language;
use diacraft_doc::whole_row::{Unsaid, names_no_face};
use diacraft_doc::{Cell, CellName, Document, Master, Row, Section, Sheet, Value};
use diacraft_sheetxml::without_cell_places;

use crate::pages::follow::each_shape;
use crate::pages::place::shape_mut;
use crate::pages::{fit_for_readers, for_other_programs};
use crate::write::master_numbers::numbered_as_saved;
use crate::write::run_numbers::numbered;

/// `master` of `doc` as a save writes one that is new to its file, in a drawing with no shape made from it: with the shape numbers (`master_numbers.rs`), the cells for other programs, the numbers of
/// its runs and what [`fit_for_readers`] gives. **The writer's own passes say what is added and with which values**, so that no second list can fall behind them.
///
/// **Two masters are the same but for what a save did when they have one form.** The form that a file has cannot be told from a master alone: a save leaves out a part of this where a shape of a page
/// needs it so (a row of letters that only its words name, a path in whose gap it has a row), where the file cannot take other numbers and where its root names the face. Here both masters get what
/// was left out. So a master never differs from another by this alone: a cell that a save would give it with the same value, a row of letters, paragraphs or tabs that none of its words name, the
/// numbers of the rows of a path and of the runs, whose order stays, a face that is left unsaid where the other names the default face, and where a cell stands among the sections. A person sees none of
/// it.
pub fn as_saved_alone(doc: &Document, master: &Master) -> Master {
    let mut alone = doc.clone();
    alone.pages = Default::default();
    // (What the writer gives a fill colour goes by the themes that the drawing holds.)
    alone.themes = Default::default();
    alone.masters = std::iter::once(Arc::new(numbered_as_saved(master).unwrap_or_else(|| master.clone()))).collect();
    let (with, _) = for_other_programs(&alone, None);
    let so_far = with.unwrap_or(alone);
    let so_far = numbered(&so_far, None, preferred_language().as_ref()).unwrap_or(so_far);
    let so_far = fit_for_readers(&so_far, None).unwrap_or(so_far);
    let mut written = so_far.masters.get(0).map_or_else(|| master.clone(), |written| Master::clone(written));
    even(&mut written);
    written
}

/// Takes from each sheet of `master` what two files may say otherwise of the same: where a cell stood among the sections, and a face that names none beside the default face.
fn even(master: &mut Master) {
    if let Some(sheet) = without_cell_places(&master.sheet) {
        master.sheet = Arc::new(sheet);
    }
    let mut paths = Vec::new();
    each_shape(&master.shapes, |path, _| paths.push(path.to_vec()));
    for path in paths {
        let Some(shape) = shape_mut(&mut master.shapes, &path) else { continue };
        if let Some(sheet) = without_cell_places(&shape.sheet) {
            shape.sheet = Arc::new(sheet);
        }
        if letters(&shape.sheet).flat_map(|section| section.rows.iter()).any(|row| faceless(row).is_some()) {
            name_the_face(Arc::make_mut(&mut shape.sheet));
        }
    }
}

fn letters(sheet: &Sheet) -> impl Iterator<Item = &Arc<Section>> {
    sheet.sections.iter().filter(|section| section.name.as_str() == "Character")
}

/// The name of the cell of `row` that is a face and names none.
fn faceless(row: &Row) -> Option<&CellName> {
    row.cells.iter().find(|(name, cell)| names_no_face(name.as_str(), cell)).map(|(name, _)| name)
}

/// Names the default face in each row of letters of `sheet` whose face names none, as a save does under a root that names it.
fn name_the_face(sheet: &mut Sheet) {
    let face = Cell::constant(Value::from_text(Unsaid::under_a_root(true, "").face));
    for section in sheet.sections.iter_mut().filter(|section| section.name.as_str() == "Character") {
        for row in Arc::make_mut(section).rows.iter_mut() {
            if let Some(name) = faceless(row).cloned() {
                // (The row holds the cell, so that it has room for it.)
                let _ = Arc::make_mut(row).put_cell(&name, face.clone());
            }
        }
    }
}
