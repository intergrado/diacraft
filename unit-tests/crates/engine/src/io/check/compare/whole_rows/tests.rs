//! The same words before and after a save to a VSDX file, which numbers their runs and states every cell of each row past the first.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::lang::reading_language;
use diacraft_doc::whole_row::{Unsaid, whole_row_cells};
use diacraft_doc::{Document, RowKey, TextPart};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::super::super::{Class, Outcome, compare, explain};

const RED: &[(&str, &str)] = &[("Color", "#FF0000"), ("Size", "0.25")];
const BLUE: &[(&str, &str)] = &[("Color", "#0000FF"), ("Size", "0.125")];

/// A shape with these rows of letters, each with a few cells, whose words stand on the rows `runs`.
fn drawing(rows: &[(u32, &[(&str, &str)])], runs: &[(u32, &str)]) -> Document {
    let mut shape = ShapeBuilder::new(1);
    for (ix, cells) in rows {
        for (name, value) in *cells {
            shape = shape.row_cell("Character", None, RowKey::Ix(*ix), name, value);
        }
    }
    let parts = runs.iter().flat_map(|(ix, words)| [TextPart::Cp(*ix), TextPart::Chars(Arc::from(*words))]).collect();
    DocBuilder::new().page(1, PageBuilder::new().name("Page-1").shape(shape.text_parts(parts))).build()
}

/// The cells of a row with `said`, and every other cell of a whole row as the drawing `doc` gives it.
fn whole(doc: &Document, said: &[(&str, &str)]) -> Vec<(String, String)> {
    let language = reading_language(doc);
    let unsaid = Unsaid::of(doc, language.as_str());
    let owned = |(name, value): (&str, &str)| (name.to_owned(), value.to_owned());
    let mut row: BTreeMap<String, String> = whole_row_cells("Character", &unsaid).map(owned).collect();
    row.extend(said.iter().copied().map(owned));
    row.into_iter().collect()
}

fn found(before: &Document, after: &Document) -> Vec<(Class, u64)> {
    match compare(before, after, false) {
        Outcome::Checked(checked) => checked.classes.iter().map(|d| (d.class, d.count)).collect(),
        Outcome::Unchecked(why) => panic!("the check did not finish: {why}"),
    }
}

fn cells(row: &[(String, String)]) -> Vec<(&str, &str)> {
    row.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect()
}

/// Words on the rows 0, 1 and 0: a save writes the last ones on a row 2 of their own, and each row past the first whole.
#[test]
fn words_that_a_save_numbers_have_the_formats_they_had() {
    let before = drawing(&[(0, BLUE), (1, RED)], &[(0, "a"), (1, "b"), (0, "c")]);
    let (red, blue) = (whole(&before, RED), whole(&before, BLUE));
    let after = |last: &[(String, String)]| {
        let rows: [(u32, &[(&str, &str)]); 3] = [(0, BLUE), (1, &cells(&red)), (2, &cells(last))];
        drawing(&rows, &[(0, "a"), (1, "b"), (2, "c")])
    };
    let same = after(&blue);
    assert_eq!(found(&before, &same), [], "{:?}", explain(&before, &same));
    assert_eq!(found(&before, &after(&red)), [(Class::TextFormatting, 1)], "the last word is red in the file");
}

/// The rows have the numbers they had, and state more.
#[test]
fn a_row_that_states_what_the_drawing_leaves_unsaid_is_the_same_row() {
    let before = drawing(&[(0, BLUE), (1, RED)], &[(0, "a"), (1, "b")]);
    let row = whole(&before, RED);
    let said = |changed: Option<(&str, &str)>| {
        let as_said = |(name, value)| changed.filter(|(of, _)| *of == name).unwrap_or((name, value));
        let row: Vec<(&str, &str)> = cells(&row).into_iter().map(as_said).collect();
        drawing(&[(0, BLUE), (1, &row)], &[(0, "a"), (1, "b")])
    };
    assert_eq!(found(&before, &said(None)), [], "{:?}", explain(&before, &said(None)));
    for (name, value) in [("LangID", "de-DE"), ("FontScale", "0.5"), ("Style", "1"), ("ColorTrans", "0.5")] {
        assert_eq!(found(&before, &said(Some((name, value)))), [(Class::TextFormatting, 1)], "{name} {value}");
    }
}

/// The first row of a text states no more than the drawing does.
#[test]
fn a_language_that_the_file_adds_to_the_first_row_is_told() {
    let before = drawing(&[(0, BLUE)], &[(0, "a")]);
    let after = drawing(&[(0, &[("Color", "#0000FF"), ("Size", "0.125"), ("LangID", "en-US")])], &[(0, "a")]);
    assert_eq!(found(&before, &after), [(Class::TextFormatting, 1)]);
}
