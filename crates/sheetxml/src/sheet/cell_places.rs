//! Where the cells of a sheet that a file held after a section go when the sheet is written whole.
//!
//! The model holds the cells of a sheet and its sections as two lists. A file may hold a cell after a section, so a reader notes the name of each such cell with the number of sections before
//! it, as an attribute of the entry [`KEY`] in the VSDX side of the sheet's slot. The slot travels through `.diacraft` as it is. A sheet whose cells all stand first has no entry.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellPlace, Kept, RawAttrs, Sheet};

/// The key of the entry. It is the name of no element.
pub(crate) const KEY: &str = "CellPlaces";

/// What a sheet notes of its cells: the name of each that stood after a section, and how many sections stood before it.
pub(crate) fn noted(sheet: &Sheet) -> Option<&RawAttrs> {
    sheet.ext.get()?.vsdx.0.iter().find(|(key, _)| &**key == KEY).map(|(_, kept)| &kept.raw)
}

/// Notes that the cell `name` stood after `sections` sections.
pub(crate) fn note(sheet: &mut Sheet, name: &str, sections: &str) {
    let entries = &mut sheet.ext.make_mut().vsdx.0;
    match entries.iter_mut().find(|(key, _)| &**key == KEY) {
        Some((_, kept)) => kept.raw.push(name, sections),
        None => entries.push((Arc::from(KEY), Kept { raw: RawAttrs::from_pairs([(name, sections)]), ..Kept::default() })),
    }
}

/// Makes the notes of `sheet` those a reader takes of it once a writer has written it whole: for a sheet that was given cells after it was read. A new cell goes right after the one
/// before it ([`sections_before`]), which may stand after a section. A sheet that notes nothing stays so.
pub fn note_as_written(sheet: &mut Sheet) {
    let Some(places) = sections_before(sheet) else { return };
    let after: Vec<(String, String)> = sheet
        .cells
        .written(CellPlace::Sheet)
        .into_iter()
        .zip(places)
        .filter(|(_, sections)| *sections > 0)
        .map(|((name, _), sections)| (name.as_str().to_owned(), sections.to_string()))
        .collect();
    let entries = &mut sheet.ext.make_mut().vsdx.0;
    entries.retain(|(key, _)| !after.is_empty() || &**key != KEY);
    if let Some((_, kept)) = entries.iter_mut().find(|(key, _)| &**key == KEY) {
        kept.raw = RawAttrs::from_pairs(after.iter().map(|(name, sections)| (name.as_str(), sections.as_str())));
    }
}

/// `sheet` without what it notes of where its cells stood, or `None` for one that notes nothing.
pub fn without_cell_places(sheet: &Sheet) -> Option<Sheet> {
    noted(sheet)?;
    let mut sheet = sheet.clone();
    sheet.ext.make_mut().vsdx.0.retain(|(key, _)| &**key != KEY);
    sheet.ext.tidy();
    Some(sheet)
}

/// How many sections each cell of `sheet` goes after, in the order the cells are written; `None` for a sheet that notes nothing.
///
/// A cell goes after as many sections as it stood after, while the sheet holds so many. Any other cell goes right after the cell before it: one that is new, one whose sections are gone, and
/// one whose note is no number. So **the cells keep the order they are written in**, which is content.
pub(crate) fn sections_before(sheet: &Sheet) -> Option<Vec<usize>> {
    let noted: HashMap<&str, &str> = noted(sheet)?.iter().collect();
    let mut place = 0usize;
    let places = sheet.cells.written(CellPlace::Sheet).into_iter().map(|(name, _)| {
        let own = noted.get(name.as_str()).and_then(|sections| sections.parse::<usize>().ok()).filter(|sections| *sections <= sheet.sections.len());
        place = place.max(own.unwrap_or(0));
        place
    });
    Some(places.collect())
}
