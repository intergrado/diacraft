//! One bounded scan of a page for a report.
//!
//! The walk is the one the page's other readers make (`draw/scan.rs`): depth first in document order, a group before its members, no deeper than
//! the model allows. It reads **at most [`MAX_REPORT_SHAPES`] shapes** (top-level shapes and members together) and keeps **at most
//! [`MAX_REPORT_ROWS`] rows**; past either it stops, reports what it has and says so in its notes, and never walks on. A shape that is a report's own
//! table (`User.DiaCraftReport`) is passed over with its members, so a second run does not report the first one's table.
//!
//! **What a cell holds is plain text** ([`plain`]): the value is data and never markup or a field. A control character, a line or paragraph
//! separator, the object replacement character and the two non-characters become a blank, and the text is cut at [`MAX_CELL_CHARS`]
//! characters with an ellipsis.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, MAX_SHAPE_DEPTH, Owner, RowKey, ShapeList, ShapeRef, SheetRef, TextPart};

use super::defs::{BILL_OF_MATERIALS, Column, Match, Report, Section, Source};
use crate::draw::Problem;
use crate::draw::shapedata::{Field, read_at};
use crate::draw::worked::Worked;

/// The most shapes a scan reads, top-level shapes and members together.
pub const MAX_REPORT_SHAPES: usize = 20_000;
/// The most rows a report keeps.
pub const MAX_REPORT_ROWS: usize = 500;
/// The most columns a definition holds.
pub const MAX_REPORT_COLUMNS: usize = 16;
/// The most characters a cell keeps.
pub const MAX_CELL_CHARS: usize = 160;
/// The `User` row that marks a report's table, holding the id of its report.
pub const REPORT_ROW: &str = "DiaCraftReport";

/// What a scan found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scanned {
    /// How many shapes matched, the ones past the row cap counted too.
    pub matched: usize,
    /// One row for each match kept, a cell for each column of the report, in order (named so that no list of the model is taken for it).
    pub kept: Vec<Vec<String>>,
    /// How many shapes the scan read.
    pub read: usize,
    /// Whether the scan stopped at a cap: the rows are the first ones.
    pub cut: bool,
    /// What the caller is told besides: a cap met, a shape whose data could not be read.
    pub notes: Vec<String>,
}

/// `text` as plain text for a cell: control characters and separators as blanks, the blanks at either end left out, at most [`MAX_CELL_CHARS`]
/// characters (a longer text ends in an ellipsis).
pub fn plain(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{fffc}' | '\u{fffe}' | '\u{ffff}') { ' ' } else { c })
        .collect();
    let trimmed = cleaned.trim();
    match trimmed.char_indices().nth(MAX_CELL_CHARS) {
        None => trimmed.to_owned(),
        Some((at, _)) => {
            let kept = trimmed.get(..at).unwrap_or_default();
            let mut out: String = kept.chars().take(MAX_CELL_CHARS.saturating_sub(1)).collect();
            out.push('\u{2026}');
            out
        }
    }
}

/// The text of the `Value` cell of the row `row` of `section` (`Property` or `User`) of the shape at `at`, saved or worked out; `None` for a row the
/// shape does not have, its master's included.
fn row_value(worked: &Worked<'_>, at: &ShapeRef, section: &str, row: &str) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::in_row(section, None, RowKey::Name(Arc::from(row)), "Value");
    let found = worked.resolver().resolve(&sheet, &addr)?;
    worked.text_of(&sheet, &addr, &found)
}

/// Whether the shape at `at` passes one of the report's tests.
fn passes(worked: &Worked<'_>, at: &ShapeRef, filter: &[Match]) -> bool {
    filter.iter().any(|test| {
        let section = match test.section {
            Section::Prop => "Property",
            Section::User => "User",
        };
        row_value(worked, at, section, test.row).is_some_and(|v| test.values.iter().any(|want| v.trim().eq_ignore_ascii_case(want)))
    })
}

/// Whether the shape at `at` is a report's own table.
fn is_table(worked: &Worked<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::in_row("User", None, RowKey::Name(Arc::from(REPORT_ROW)), "Value");
    // A resolver answers for a row a shape lacks too, with no cell: the mark is a row whose cell is there, the shape's own or its master's.
    worked.resolver().resolve(&sheet, &addr).is_some_and(|found| found.value.cell.is_some())
}

/// The text the shape at `at` shows, its fields' results in place.
fn shown_text(worked: &Worked<'_>, at: &ShapeRef) -> String {
    let mut out = String::new();
    for part in crate::draw::shown_parts_with(worked.resolver(), at).iter() {
        match part {
            TextPart::Chars(s) => out.push_str(s),
            TextPart::Fld { text, .. } => out.push_str(text),
            _ => {}
        }
        // The cell keeps a few hundred characters: a text of a megabyte is not copied whole to be cut.
        if out.len() > MAX_CELL_CHARS.saturating_mul(8) {
            break;
        }
    }
    out
}

/// The cell of `column` for the shape at `at`, whose Shape Data rows are `fields`.
fn cell(worked: &Worked<'_>, at: &ShapeRef, fields: &[Field], column: &Column) -> String {
    let raw = match column.source {
        Source::Text => shown_text(worked, at),
        Source::Prop(row) => fields
            .iter()
            .find(|f| f.row.eq_ignore_ascii_case(row))
            .filter(|f| column.even_hidden || !f.invisible)
            .map(|f| f.shown.clone())
            .unwrap_or_default(),
        Source::User(row) => row_value(worked, at, "User", row).unwrap_or_default(),
        // These are populated from the grouped scan, not from an individual shape.
        Source::MasterName | Source::Quantity => String::new(),
    };
    plain(&raw)
}

/// Reads page `page` of `doc` for `report`.
pub fn scan(doc: &Document, page: u32, report: &Report) -> Result<Scanned, Problem> {
    let top = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.shapes;
    let worked = Worked::new(doc);
    let mut out = Scanned::default();
    let inventory = report.id == BILL_OF_MATERIALS.id;
    let mut quantities = BTreeMap::<u32, usize>::new();
    let mut unread = 0_usize;
    let mut stack: Vec<(&ShapeList, usize)> = vec![(top, 0)];
    let mut path: Vec<u32> = Vec::new();
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        if out.read >= MAX_REPORT_SHAPES {
            out.cut = true;
            out.notes.push(format!("The page holds more than {MAX_REPORT_SHAPES} shapes: the report read the first {MAX_REPORT_SHAPES}."));
            break;
        }
        out.read = out.read.saturating_add(1);
        let depth = stack.len();
        path.truncate(depth.saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        let here = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        // A report's own table is not read, nor its members.
        if is_table(&worked, &here) || (inventory && shape.del) {
            continue;
        }
        if inventory && let Some(master) = shape.master {
            out.matched += 1;
            if let Some(quantity) = quantities.get_mut(&master) {
                *quantity += 1;
            } else if quantities.len() < MAX_REPORT_ROWS {
                quantities.insert(master, 1);
            } else if !out.cut {
                out.cut = true;
                out.notes.push(format!("More than {MAX_REPORT_ROWS} parts match: the report keeps the first {MAX_REPORT_ROWS} master types."));
            }
            // A whole instance is one part; its internal drawing elements are not parts.
            continue;
        }
        if !inventory && passes(&worked, &here, report.filter) {
            out.matched = out.matched.saturating_add(1);
            if out.kept.len() < MAX_REPORT_ROWS {
                let fields = match read_at(doc, &here) {
                    Ok(listed) => listed.fields,
                    Err(_) => {
                        unread = unread.saturating_add(1);
                        Vec::new()
                    }
                };
                out.kept.push(report.columns.iter().take(MAX_REPORT_COLUMNS).map(|c| cell(&worked, &here, &fields, c)).collect());
            } else if !out.cut {
                out.cut = true;
                out.notes.push(format!("More than {MAX_REPORT_ROWS} shapes match: the report keeps the first {MAX_REPORT_ROWS}."));
            }
        }
        if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    if inventory {
        // Resolve names in one pass over the master table. Keep the first entry if a file repeats an ID.
        let mut names = BTreeMap::new();
        for master in doc.masters.iter() {
            if quantities.contains_key(&master.id) {
                names.entry(master.id).or_insert_with(|| master.name.as_deref().or(master.name_u.as_deref()).map(plain));
            }
        }
        out.kept.extend(quantities.into_iter().map(|(id, quantity)| {
            let name = names.remove(&id).flatten().filter(|name| !name.is_empty()).unwrap_or_else(|| format!("Master {id}"));
            vec![name, quantity.to_string()]
        }));
    }
    if unread > 0 {
        out.notes.push(format!("The Shape Data of {unread} shapes could not be read whole, and their cells are empty."));
    }
    Ok(out)
}

/// The words a run that matches nothing answers.
pub fn nothing_matched(report: &Report) -> String {
    format!("No shape on the page matches the {} report, so nothing was placed.", report.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_is_plain_text_cut_at_the_cap() {
        assert_eq!(plain("  <b>bold</b> & \"quotes\"  "), "<b>bold</b> & \"quotes\"", "markup is kept as the characters it is");
        assert_eq!(plain("a\u{0}b\u{7}c\td\ne\u{2028}f\u{fffc}g\u{ffff}"), "a b c d e f g");
        let long = "x".repeat(MAX_CELL_CHARS * 3);
        let cut = plain(&long);
        assert_eq!(cut.chars().count(), MAX_CELL_CHARS);
        assert!(cut.ends_with('\u{2026}'));
        let exact = "y".repeat(MAX_CELL_CHARS);
        assert_eq!(plain(&exact), exact, "a text of the cap's length is kept whole");
        assert_eq!(plain(""), "");
        assert_eq!(plain("\u{0}\u{1}"), "");
    }
}
