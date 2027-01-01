//! The outline that a save writes into a custom shape of the file, and whether the reader gives the rows back from it.

use diacraft_doc::{Section, Sheet};

use super::{NewOutline, PageWindow, enhanced_path, flags_of, geometry_sections, of_shown, outline_on, rounding};

/// **The path a save writes for a custom shape of the file whose outline changed, and whether the reader gives the model's sections back from it**: the plain path of DiaCraft's
/// basic shapes ([`enhanced_path`]) while the rows are its forms; else the path with the sets of R30 and the arcs of R33 ([`super::new_outline`]: a section not filled, not stroked or not shown, as an org
/// chart family hides a member's outline); else the path drawn by the rows' values ([`super::drawn_outline`]: a coordinate or a flag a formula gives). A path the reader does not give the rows back from
/// leaves them to DiaCraft's data on the shape's style (`compare.rs`, the shape's tier 2). When none can be made, the words say what no path at all has a place for.
pub(crate) fn file_outline(sheet: &Sheet) -> Result<(String, bool), &'static str> {
    file_outline_on(sheet, None)
}

/// [`file_outline_on`] with what is known of the path: its subpaths and whether they stand for the model's sections. (The plain path's do, and are not counted.)
pub(crate) fn written_outline(sheet: &Sheet, window: Option<PageWindow>) -> Result<NewOutline, &'static str> {
    of_shown(sheet, |sheet| match enhanced_path(sheet) {
        // (A flag that no path says, or that a formula gives, is not what the reader makes: its section is carried beside the path.)
        Ok(path) if rounding(sheet).is_none() => {
            let sections = geometry_sections(sheet);
            let reader_form = sections.iter().all(|section| flags_of(section).1);
            Ok(NewOutline { path, subpaths: sections.len(), reader_form, rows: 0, aligned: is_numbered(&sections) })
        }
        _ => outline_on(sheet, window),
    })
}

/// [`file_outline`] of a shape that stands as `window` says, so that a line with no end is written as what of it is on the page.
fn file_outline_on(sheet: &Sheet, window: Option<PageWindow>) -> Result<(String, bool), &'static str> {
    written_outline(sheet, window).map(|outline| (outline.path, outline.reader_form))
}

/// Whether the sections are numbered by their places, as the reader numbers those it makes.
pub(super) fn is_numbered(sections: &[&Section]) -> bool {
    sections.iter().enumerate().all(|(at, section)| section.ix.is_some_and(|ix| usize::try_from(ix).ok() == Some(at)))
}
