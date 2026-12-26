use std::sync::Arc;

use diacraft_doc::{Cell, CellName, HeldStyleValue, OdfTextStyle, Passthrough, RawAttrs, Section, Text, TextGroup, TextPart, Value};

use super::*;
use crate::write::model::runs_model::characters_stamp;

const LETTERS: [(&str, u32); 2] = [("words ", 0), ("bold", 1)];
const BOLD: [(u32, &str, &str); 2] = [(0, "Size", "0.25"), (1, "Style", "1")];
const LEFT: [(u32, &str, &str); 1] = [(0, "HorzAlign", "0")];

/// The rows of a section, each as its `IX` and one cell.
type Rows<'a> = &'a [(u32, &'a str, &'a str)];

/// A shape whose text is `parts` (letters, and the `Character` row they are on), with the rows `characters` and `paragraphs`.
fn shape(parts: &[(&str, u32)], characters: Rows<'_>, paragraphs: Rows<'_>) -> Shape {
    let mut shape = Shape::new(1);
    for (name, rows) in [("Character", characters), ("Paragraph", paragraphs)] {
        let mut section = Section::new(name, None);
        for (ix, cell, value) in rows {
            let mut row = Row { ix: Some(*ix), ..Row::default() };
            row.cells.insert(CellName::new(cell), Cell::constant(Value::from_text(value)));
            section.rows.push(Arc::new(row));
        }
        Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
    }
    let parts = parts.iter().flat_map(|(letters, row)| [TextPart::Cp(*row), TextPart::Chars(Arc::from(*letters))]).collect();
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    shape
}

/// `shape` with the markup its text was read from: each paragraph with `spans` (the first paragraph's), stamped as the reader stamps them.
fn as_read(mut shape: Shape, spans: &[(u32, u32, u32)]) -> Shape {
    let none = |_: i64| -> Option<String> { None };
    let mut steps = 0;
    let mut text = (**shape.text.as_ref().unwrap()).clone();
    let mut letters = ModelRows::of(&shape.sheet, false, &none, &none, &mut steps);
    let mut rows = ModelRows::of(&shape.sheet, true, &none, &none, &mut steps);
    let model = shown_paragraphs(&text, &mut steps).unwrap();
    let mut paragraphs = Vec::new();
    for (at, para) in model.paras.iter().enumerate() {
        let spans = if at == 0 { spans } else { &[] };
        let run = |&(from, to, row): &(u32, u32, u32)| OdfRun {
            from,
            to,
            style: OdfTextStyle { name: Some(Arc::from("T1")), stamp: Some(letters.stamp(row)), held: Vec::new() },
            element: None,
        };
        let runs: Vec<OdfRun> = spans.iter().map(run).collect();
        let own = HeldStyleValue {
            group: TextGroup::Size,
            stamp: Some(letters.stamp(0)),
            attrs: RawAttrs::from_pairs([("fo:font-size", "18pt")]),
            kept: Passthrough::new(),
        };
        paragraphs.push(OdfParagraph {
            style: OdfTextStyle { name: Some(Arc::from("P1")), stamp: Some(rows.stamp(para.pp)), held: vec![own] },
            characters: Some(characters_stamp(para, runs.iter().map(|run| (run.from, run.to)))),
            runs,
            ..OdfParagraph::default()
        });
    }
    drop(model);
    text.ext.make_mut().odf.paragraphs = paragraphs;
    shape.text = Some(Arc::new(text));
    shape
}

/// The markup of `read` beside the text and the rows of `now`: what a change of the person's leaves.
fn changed(read: &Shape, mut now: Shape) -> Shape {
    let mut text = (**now.text.as_ref().unwrap()).clone();
    text.ext = read.text.as_ref().unwrap().ext.clone();
    now.text = Some(Arc::new(text));
    now
}

fn standing(shape: &Shape) -> Vec<Option<StandingParagraph>> {
    standing_text(shape, &mut 0).unwrap()
}

fn stands(at: usize, style: bool, own_text: bool, runs: &[bool]) -> Option<StandingParagraph> {
    Some(StandingParagraph { at, letters: true, style, own_text, runs: runs.to_vec() })
}

/// [`stands`] of a paragraph whose letters were changed.
fn stands_changed(at: usize, style: bool, own_text: bool, runs: &[bool]) -> Option<StandingParagraph> {
    stands(at, style, own_text, runs).map(|standing| StandingParagraph { letters: false, ..standing })
}

#[test]
fn the_markup_of_a_text_that_nobody_changed_stands_whole() {
    let read = as_read(shape(&LETTERS, &BOLD, &LEFT), &[(6, 10, 1)]);
    assert_eq!(standing(&read), [stands(0, true, true, &[true])]);
}

#[test]
fn a_run_given_another_row_stands_no_more_and_the_rest_of_its_paragraph_does() {
    let read = as_read(shape(&LETTERS, &BOLD, &LEFT), &[(6, 10, 1)]);
    let now = changed(&read, shape(&LETTERS, &[BOLD[0], (1, "Color", "#c00000")], &LEFT));
    assert_eq!(standing(&now), [stands(0, true, true, &[false])]);
    let now = changed(&read, shape(&LETTERS, &[(0, "Size", "0.5"), BOLD[1]], &LEFT));
    assert_eq!(standing(&now), [stands(0, true, false, &[true])], "the letters under no span");
}

#[test]
fn a_paragraph_given_another_row_keeps_its_spans_alone() {
    let read = as_read(shape(&LETTERS, &BOLD, &LEFT), &[(6, 10, 1)]);
    let now = changed(&read, shape(&LETTERS, &BOLD, &[(0, "HorzAlign", "2")]));
    assert_eq!(standing(&now), [stands(0, false, false, &[true])]);
}

#[test]
fn a_paragraph_whose_letters_changed_keeps_its_style_and_none_of_its_spans_and_one_put_before_moves_the_others() {
    let read = as_read(shape(&LETTERS, &BOLD, &LEFT), &[(6, 10, 1)]);
    let now = changed(&read, shape(&[("more words ", 0), ("bold", 1)], &BOLD, &LEFT));
    assert_eq!(standing(&now), [stands_changed(0, true, true, &[false])]);
    let now = changed(&read, shape(&[("more words ", 0), ("bold", 1)], &BOLD, &[(0, "HorzAlign", "2")]));
    assert_eq!(standing(&now), [stands_changed(0, false, false, &[false])], "its row changed too");
    let now = changed(&read, shape(&[("first\n", 0), LETTERS[0], LETTERS[1]], &BOLD, &LEFT));
    assert_eq!(standing(&now), [stands(1, true, true, &[true])], "a paragraph put before it");
}

#[test]
fn a_paragraph_with_no_stamp_of_its_letters_is_taken_to_stand_where_it_was() {
    let mut read = as_read(shape(&LETTERS, &BOLD, &LEFT), &[(6, 10, 1)]);
    let mut text = (**read.text.as_ref().unwrap()).clone();
    text.ext.make_mut().odf.paragraphs[0].characters = None;
    read.text = Some(Arc::new(text));
    assert_eq!(standing(&changed(&read, shape(&[("other", 0)], &BOLD, &LEFT))), [stands(0, true, true, &[true])]);
    assert_eq!(standing_text(&Shape::new(1), &mut 0), None, "a shape of no text");
}

#[test]
fn a_span_over_many_stretches_stands_while_each_is_on_the_row_it_was_read_with() {
    let two = [("ab", 1), ("cd", 2)];
    let read = as_read(shape(&two, &[BOLD[0], BOLD[1], (2, "Style", "1")], &LEFT), &[(0, 4, 1)]);
    assert_eq!(standing(&read), [stands(0, true, false, &[true])], "two rows of the same cells");
    let now = changed(&read, shape(&two, &[BOLD[0], BOLD[1], (2, "Style", "2")], &LEFT));
    assert_eq!(standing(&now), [stands(0, true, false, &[false])], "one of the two is another");
}

#[test]
fn a_paragraph_that_was_taken_out_stands_no_more_and_those_beside_it_do() {
    let three = [("one\ntwo\nthree", 0)];
    let read = as_read(shape(&three, &BOLD, &LEFT), &[]);
    let now = changed(&read, shape(&[("one\nthree", 0)], &BOLD, &LEFT));
    assert_eq!(standing(&now), [stands(0, true, true, &[]), None, stands(1, true, true, &[])]);
}
