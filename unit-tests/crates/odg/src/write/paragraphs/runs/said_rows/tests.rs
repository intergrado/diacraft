use std::sync::Arc;

use diacraft_doc::{Cell, CellName, OdfParagraph, OdfText, OdfTextStyle, Row, Section, Shape, Sheet, Text, TextPart, Value, stamp_text_row};

use super::{rides_anew, said_by_styles, shown_otherwise, shown_otherwise_in_lists};
use crate::write::paragraphs::runs::fixtures::no_palette;

/// A sheet whose `Character` section has a row for each of `rows`, with these cells.
fn sheet(rows: impl Iterator<Item = Vec<(&'static str, String)>>) -> Sheet {
    let mut section = Section::new("Character", None);
    for (ix, cells) in rows.enumerate() {
        let mut row = Row { ix: Some(u32::try_from(ix).unwrap()), ..Row::default() };
        for (name, value) in cells {
            row.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&value)));
        }
        section.rows.push(Arc::new(row));
    }
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(section));
    sheet
}

fn names(sheet: &Sheet) -> Vec<Vec<String>> {
    sheet.sections[0].rows.iter().map(|row| row.cells.keys().map(|name| name.as_str().to_owned()).collect()).collect()
}

/// A cell that no style says goes out of the text of the file and of the text that is written. The data carries the rows anew where the file has another value of it or none.
#[test]
fn a_cell_that_no_style_says_is_left_out_and_rides() {
    let row = |size: &str| vec![("Color", "#112233".to_owned()), ("Size", size.to_owned()), ("Font", "Themed".to_owned())];
    let old = sheet([row("-1")].into_iter());
    let new = sheet([row("-1"), row("-2")].into_iter());
    let (was, now) = said_by_styles(&old, &new, &no_palette, &mut 0);
    assert_eq!(names(&was), [["Color"]]);
    assert_eq!(names(&now), [["Color"], ["Color"]]);
    assert!(anew(&old, &new) && !anew(&new, &old) && !anew(&old, &old));
    let plain = sheet([vec![("Color", "#112233".to_owned())]].into_iter());
    let (was, now) = said_by_styles(&plain, &plain, &no_palette, &mut 0);
    assert!(matches!((was, now), (std::borrow::Cow::Borrowed(_), std::borrow::Cow::Borrowed(_))), "nothing is copied where every cell is said");
    assert!(anew(&plain, &old) && !anew(&old, &plain));
}

/// A cell that has no attribute stays, for it tells its row from another; it rides anew as one that is left out does. What an attribute says stays and rides with nothing.
#[test]
fn a_cell_with_no_attribute_stays_and_rides() {
    for (name, first, second, rides) in [("Locale", "1033", "1031", true), ("ColorTrans", "1.5", "2", true), ("ColorTrans", "0.25", "0.5", false)] {
        let row = |value: &str| vec![(name, value.to_owned())];
        let (old, new) = (sheet([row(first)].into_iter()), sheet([row(first), row(second)].into_iter()));
        let (was, now) = said_by_styles(&old, &new, &no_palette, &mut 0);
        assert_eq!((names(&was), names(&now)), (names(&old), names(&new)), "{name} {second}");
        assert_eq!((anew(&old, &new), anew(&new, &old)), (rides, false), "{name} {second}");
    }
}

/// Whether the rows of `new` ride anew in a file whose text has those of `old`.
fn anew(old: &Sheet, new: &Sheet) -> bool {
    let shape = |sheet: &Sheet| Shape { sheet: Arc::new(sheet.clone()), ..Shape::new(1) };
    rides_anew(&shape(old), &shape(new), &no_palette, &mut 0)
}

/// What a theme gives a cell that no style says is nothing new where the file has the word for the theme's value.
#[test]
fn the_value_of_a_theme_is_nothing_new_where_the_file_has_the_word_for_it() {
    let row = |size: &str| sheet([vec![("ComplexScriptSize", size.to_owned())]].into_iter());
    for (held, rides) in [("Themed", false), ("themed", false), ("0.2", false), ("0.1", true)] {
        assert_eq!(anew(&row(held), &row("0.2")), rides, "{held}");
    }
}

/// A tab stop marker rides anew where the text of the file has none.
#[test]
fn a_marker_that_the_file_has_not_rides() {
    let text = |parts: Vec<TextPart>| Shape { text: Some(Arc::new(Text { parts, ..Text::default() })), ..Shape::new(1) };
    let (plain, marked) = (text(vec![TextPart::Chars("a".into())]), text(vec![TextPart::Tp(0), TextPart::Chars("a".into())]));
    let anew = |old: &Shape, new: &Shape| rides_anew(old, new, &no_palette, &mut 0);
    assert!(anew(&plain, &marked) && !anew(&marked, &marked) && !anew(&marked, &plain));
}

/// The work follows the number of the rows: ten times the rows, each with a value of its own that no style says, take ten times the steps.
#[test]
fn the_steps_follow_the_number_of_the_rows() {
    let of = |rows: u32| {
        let text = sheet((0..rows).map(|at| vec![("Size", format!("-{at}.5")), ("Style", "1".to_owned())]));
        let mut steps = 0;
        let (was, _) = said_by_styles(&text, &text, &no_palette, &mut steps);
        assert!(names(&was).iter().all(|row| row == &["Style"]));
        steps
    };
    let (small, large) = (of(200), of(2_000));
    assert_eq!(large, small * 10, "{small} and {large}");
}

/// A format that DiaCraft draws and no style says is shown otherwise by another program: only in a row that the text names, and not where the cell draws nothing.
#[test]
fn a_format_that_is_drawn_and_not_said_is_shown_otherwise() {
    let of = |row: usize, name: &'static str, value: &str, text: &str| {
        let rows = (0..=row).map(|at| if at == row { vec![(name, value.to_owned())] } else { Vec::new() });
        let text = Text { parts: vec![TextPart::Cp(0), TextPart::Chars(text.into())], ..Text::default() };
        let shape = Shape { sheet: Arc::new(sheet(rows)), text: Some(Arc::new(text)), ..Shape::new(1) };
        shown_otherwise(&shape, &no_palette, &mut 0)
    };
    assert!(of(0, "ColorTrans", "1.5", "words") && !of(0, "ColorTrans", "0", "words"));
    assert!(!of(0, "ColorTrans", "0.25", "words"), "a share from 0 to 1 has an attribute");
    assert!(!of(1, "ColorTrans", "1.5", "words"), "a row that no word names");
    assert!(!of(0, "Style", "64", "words") && of(0, "Style", "65", "words"), "the bold of a style that is out of range");
    assert!(!of(0, "ComplexScriptSize", "0.2", "words") && of(0, "ComplexScriptSize", "0.2", "\u{5e9}\u{5dc}\u{5d5}\u{5dd}"));
    assert!(!of(0, "Color", "#112233", "words"), "a style says it");
}

/// A tab stop marker is drawn where the words have a tab, and no style says it.
#[test]
fn a_marker_of_a_tab_stop_is_shown_otherwise_beside_a_tab() {
    let of = |marker: u32, text: &str, stops: bool| {
        let text = Text { parts: vec![TextPart::Tp(marker), TextPart::Chars(text.into())], ..Text::default() };
        let mut sheet = Sheet::default();
        sheet.sections.extend(stops.then(|| Arc::new(Section::new("Tabs", None))));
        let shape = Shape { sheet: Arc::new(sheet), text: Some(Arc::new(text)), ..Shape::new(1) };
        shown_otherwise(&shape, &no_palette, &mut 0)
    };
    assert!(of(1, "a\tb", true) && !of(0, "a\tb", true) && !of(1, "a b", true));
    assert!(!of(1, "a\tb", false), "a shape with no tab stops");
}

/// A long text whose rows the styles say is not read: the note costs the rows of the shape and none of its words.
#[test]
fn a_long_text_of_plain_rows_costs_its_rows() {
    let parts = (0..10_000).flat_map(|at| [TextPart::Cp(at % 2), TextPart::Chars("words".into())]).collect();
    let text = Some(Arc::new(Text { parts, ..Text::default() }));
    let cost = |name: &'static str, value: &str| {
        let sheet = sheet((0..2).map(|_| vec![(name, value.to_owned())]));
        let (mut steps, shape) = (0, Shape { sheet: Arc::new(sheet), text: text.clone(), ..Shape::new(1) });
        (shown_otherwise(&shape, &no_palette, &mut steps), steps)
    };
    assert_eq!(cost("Size", "0.25"), (false, 3));
    let (otherwise, steps) = cost("ColorTrans", "1.5");
    assert!(otherwise && steps > 10_000, "{steps}");
}

/// Twenty thousand paragraphs whose rows all differ in alignment cost one look each: the work counted stays linear in the rows.
#[test]
fn many_paragraph_rows_that_differ_in_alignment_cost_a_look_each() {
    let n = 20_000usize;
    let mut section = Section::new("Paragraph", None);
    let mut paragraphs = Vec::with_capacity(n);
    for at in 0..n {
        let mut row = Row { ix: Some(u32::try_from(at).unwrap()), ..Row::default() };
        row.cells.insert(CellName::new("HorzAlign"), Cell::constant(Value::from_text(&(at + 1).to_string())));
        row.cells.insert(CellName::new("TextPosAfterBullet"), Cell::constant(Value::from_text("0.5")));
        row.cells.insert(CellName::new("IndLeft"), Cell::constant(Value::from_text("0.272")));
        row.cells.insert(CellName::new("Bullet"), Cell::constant(Value::from_text("1")));
        paragraphs
            .push(OdfParagraph { style: OdfTextStyle { stamp: Some(stamp_text_row(&row)), ..OdfTextStyle::default() }, ..OdfParagraph::default() });
        section.rows.push(Arc::new(row));
    }
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(section));
    let mut text = Text { parts: vec![TextPart::Cp(0), TextPart::Pp(0), TextPart::Chars("words".into())], ..Text::default() };
    text.ext.make_mut().odf = OdfText { paragraphs, ..OdfText::default() };
    let shape = Shape { sheet: Arc::new(sheet), text: Some(Arc::new(text)), ..Shape::new(1) };
    let mut steps = 0u64;
    assert!(!shown_otherwise_in_lists(&shape, false, &no_palette, &mut steps));
    assert!(steps >= 10 * n as u64, "{n} rows took {steps} steps: fewer than ten for a row");
    assert!(steps <= 15 * n as u64, "{n} rows took {steps} steps: more than fifteen for a row");
}
