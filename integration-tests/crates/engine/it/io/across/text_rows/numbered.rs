//! The numbers of the rows that the texts of a saved file name, beside the checks of the cells of the rows.

use diacraft_testkit::fixtures::misnumbered_texts;

use super::{Saved, sound};

/// The rows of the file are sound, and its texts name them as the program that opens it reads them: the marks of each kind are 0, 1, 2 and so on, each with a row.
pub(super) fn sound_and_numbered(file: &[u8], what: &str) {
    let saved = Saved::read(file);
    sound(&saved, what);
    // The face is looked for in the file: the drawing that is opened from it does not hold the default one.
    let rows = saved.shapes.iter().flat_map(|shape| shape.rows.iter().map(move |row| (shape, row)));
    let letters = rows.filter(|(_, row)| row.section == "Character" && row.ix > 0 && !row.del);
    let faceless: Vec<String> =
        letters.filter(|(_, row)| !row.cells.contains_key("Font")).map(|(shape, row)| format!("{}: the row {}", shape.at(), row.ix)).collect();
    assert!(faceless.is_empty(), "{what}: {} rows name no face: {:?}", faceless.len(), &faceless[..faceless.len().min(8)]);
    let faults = misnumbered_texts(&diacraft_vsdx::read(file, &diacraft_vsdx::Limits::default()).unwrap().0);
    assert!(faults.is_empty(), "{what}: {} texts are numbered otherwise: {:?}", faults.len(), &faults[..faults.len().min(8)]);
}
