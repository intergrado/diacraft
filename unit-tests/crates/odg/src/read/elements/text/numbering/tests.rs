use diacraft_doc::Cell;
use diacraft_doc::Value;

use super::{Numbering, TextRules, key_of};
use crate::limits::Limits;
use crate::read::Reader;
use crate::read::values::cells::SHORT_TEXT;

/// A cell holding `text` as a value of its own allocation.
fn valued(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A cell holding the shared value of `text`, as `StyleTexts::value` makes one.
fn shared(r: &mut Reader, text: &str) -> Cell {
    Cell::constant(r.shared_value(text).unwrap())
}

#[test]
fn a_value_of_the_short_limit_is_keyed_by_what_it_says_and_a_longer_one_by_where_it_is() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let of = |len: usize, c: char| c.to_string().repeat(len);
    // Two copies of a text of the limit make one key, and the key holds the text.
    let (a, b) = (valued(&of(SHORT_TEXT, 'a')), valued(&of(SHORT_TEXT, 'a')));
    assert_eq!(key_of(&r, &[("Font", a)]), key_of(&r, &[("Font", b)]));
    assert!(key_of(&r, &[("Font", valued(&of(SHORT_TEXT, 'a')))]).contains(&of(SHORT_TEXT, 'a')));
    // A text one byte longer is a shared value: equal texts are one value and one key, and a key holds an address and not the text.
    let (a, b) = (shared(&mut r, &of(SHORT_TEXT + 1, 'a')), shared(&mut r, &of(SHORT_TEXT + 1, 'a')));
    assert_eq!(key_of(&r, &[("Font", a)]), key_of(&r, &[("Font", b)]));
    // Two texts of one length that differ are two values and two keys.
    let (a, b) = (shared(&mut r, &of(SHORT_TEXT + 1, 'a')), shared(&mut r, &of(SHORT_TEXT + 1, 'b')));
    assert_ne!(key_of(&r, &[("Font", a)]), key_of(&r, &[("Font", b.clone())]));
    assert!(!key_of(&r, &[("Font", b)]).contains(&of(SHORT_TEXT, 'b')));
    // One value shown twice is one key, whatever its length.
    let long = shared(&mut r, &of(1_000, 'c'));
    assert_eq!(key_of(&r, &[("Font", long.clone())]), key_of(&r, &[("Font", long)]));
}

/// A long text that is not a shared value is refused where the key would name it by its address (debug builds): the address of a text
/// that is freed with the cell that held it could be taken by another, and two runs would then share a row.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "not a shared value")]
fn a_long_text_that_is_not_a_shared_value_is_refused_by_a_debug_build() {
    let limits = Limits::default();
    let r = Reader::new(&limits);
    key_of(&r, &[("Font", valued(&"a".repeat(SHORT_TEXT + 1)))]);
}

/// A text of the limit, or shorter, is keyed by its content and needs no registry.
#[test]
fn a_short_text_needs_no_shared_value() {
    let limits = Limits::default();
    let r = Reader::new(&limits);
    assert!(key_of(&r, &[("Font", valued(&"a".repeat(SHORT_TEXT)))]).contains("Font="));
}

/// A paragraph's row from 1 says the alignment of the root where its chain says none, and one it says is as it is; row 0 is left to what the shape gives.
#[test]
fn a_later_paragraph_row_says_an_alignment_and_the_first_one_only_its_own() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let mut rows = Numbering::default();
    let says = |rows: &Numbering, ix: usize| {
        let cells = rows.rows[ix].iter().filter(|(name, _)| *name == "HorzAlign");
        cells.map(|(_, cell)| cell.value.as_ref().and_then(Value::number)).collect::<Vec<_>>()
    };
    let indented = |by: &str| vec![("IndLeft", valued(by))];
    let at = [indented("1"), indented("2"), vec![("HorzAlign", valued("2"))], indented("2"), indented("1")]
        .map(|full| rows.paragraph_row(&mut r, &[], full).unwrap());
    assert_eq!(at, [0, 1, 2, 1, 0]);
    assert_eq!((says(&rows, 0), says(&rows, 1), says(&rows, 2)), (vec![], vec![Some(0.0)], vec![Some(2.0)]));
}

/// A paragraph's row from 1 says the line spacing of the root too where its chain says none, and one it says is as it is; row 0 is left to what the shape gives.
#[test]
fn a_later_paragraph_row_says_a_line_spacing_and_the_first_one_only_its_own() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let mut rows = Numbering::default();
    let says = |rows: &Numbering, ix: usize| {
        let cells = rows.rows[ix].iter().filter(|(name, _)| *name == "SpLine");
        cells.map(|(_, cell)| cell.value.as_ref().and_then(Value::number)).collect::<Vec<_>>()
    };
    let at = [vec![("IndLeft", valued("1"))], vec![("IndLeft", valued("2"))], vec![("SpLine", valued("-1.5"))]]
        .map(|full| rows.paragraph_row(&mut r, &[], full).unwrap());
    assert_eq!(at, [0, 1, 2]);
    assert_eq!((says(&rows, 0), says(&rows, 1), says(&rows, 2)), (vec![], vec![Some(-1.0)], vec![Some(-1.5)]));
}

/// A run's row from 1 says the automatic colour where its chain says none, and a colour it says is as it is; row 0 is left to what the shape gives.
#[test]
fn a_later_run_row_says_the_automatic_colour_and_the_first_one_only_its_own() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let mut rows = Numbering::default();
    let says = |rows: &Numbering, ix: usize| {
        let cells = rows.rows[ix].iter().filter(|(name, _)| *name == "Color");
        cells.map(|(_, cell)| (cell.value.as_ref().map(|v| v.text().to_owned()), cell.is_automatic_colour())).collect::<Vec<_>>()
    };
    let at = [vec![("Size", valued("1"))], vec![("Size", valued("2"))], vec![("Color", valued("0"))], vec![("Size", valued("2"))]]
        .map(|full| rows.run_row(&mut r, &[], full, TextRules::Current).unwrap());
    assert_eq!(at, [0, 1, 2, 1]);
    assert_eq!((says(&rows, 0), says(&rows, 1), says(&rows, 2)), (vec![], vec![(Some("0".to_owned()), true)], vec![(Some("0".to_owned()), false)]));
}
