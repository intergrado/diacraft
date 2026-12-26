//! What the style sheets of a drawing say of the words of a new shape on them.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Ext, KeptStyle, Links, RawAttrs, Row, Section};

use super::*;
use crate::read::styling::words::Place;

const ONE_LINE: (&str, &str) = ("fo:wrap-option", "no-wrap");
const BREAKS: (&str, &str) = ("fo:wrap-option", "wrap");

/// A common graphic style `id` named `name`, based on `on`, whose graphic properties hold `says`.
fn sheet(id: u32, name: &str, on: u32, says: &[(&str, &str)]) -> Arc<Style> {
    let mut ext: Ext<OdfStyle> = Ext::default();
    let odf = &mut ext.make_mut().odf;
    odf.name = Some(Arc::from(name));
    odf.family = Some(Arc::from("graphic"));
    odf.unmapped = RawAttrs::from_pairs(says.iter().map(|(key, value)| (format!("style:graphic-properties/{key}"), *value)));
    let sheet = Sheet { links: Links { line: Some(on), fill: Some(on), text: Some(on) }, ..Sheet::default() };
    Arc::new(Style { id, sheet: Arc::new(sheet), ext, ..Style::default() })
}

/// The default graphic style of a file, whose graphic properties hold `says`.
fn default_style_of(says: &[(&str, &str)]) -> KeptStyle {
    let properties =
        RawElement { name: Arc::from("style:graphic-properties"), attrs: RawAttrs::from_pairs(says.iter().copied()), children: Vec::new() };
    let element = RawElement { name: Arc::from("style:default-style"), attrs: RawAttrs::new(), children: vec![RawNode::Element(properties)] };
    KeptStyle { family: Arc::from("common:graphic"), name: Arc::from(""), element: Arc::new(element) }
}

fn drawing(sheets: Vec<Arc<Style>>, default: Option<KeptStyle>) -> Document {
    let mut doc = Document::new_blank();
    sheets.into_iter().for_each(|sheet| doc.styles.push(sheet));
    doc.ext.make_mut().odf.styles.extend(default);
    // A drawing that was read from an `.odg` says so by what it holds of the file.
    doc.ext.make_mut().odf.styles.push(KeptStyle { family: Arc::from("common:list"), ..default_style_of(&[]) });
    doc
}

fn breaks(doc: &Document, sheet: u32) -> Option<bool> {
    WordsAbove::default().of(doc, sheet, &mut 0).breaks
}

#[test]
fn the_nearest_style_that_says_it_counts() {
    let doc = drawing(vec![sheet(41, "standard", 0, &[BREAKS]), sheet(42, "box", 41, &[ONE_LINE]), sheet(43, "small", 42, &[])], None);
    assert_eq!([41, 42, 43].map(|id| breaks(&doc, id)), [Some(true), Some(false), Some(false)]);
}

#[test]
fn a_shape_on_no_style_sheet_goes_on_to_the_standard_style() {
    let doc = drawing(vec![sheet(41, "standard", 0, &[ONE_LINE])], Some(default_style_of(&[BREAKS])));
    assert_eq!(breaks(&doc, 0), Some(false));
}

#[test]
fn a_chain_that_ends_in_another_style_does_not_reach_the_standard_one() {
    let doc = drawing(vec![sheet(41, "standard", 0, &[ONE_LINE]), sheet(42, "box", 0, &[])], Some(default_style_of(&[BREAKS])));
    assert_eq!(breaks(&doc, 42), Some(true));
}

#[test]
fn a_drawing_with_no_standard_style_breaks_the_words_of_a_shape_on_no_style_sheet() {
    assert_eq!(breaks(&drawing(Vec::new(), Some(default_style_of(&[ONE_LINE]))), 0), Some(true));
}

#[test]
fn a_silent_default_breaks_and_no_default_keeps_one_line() {
    let sheets = || vec![sheet(41, "standard", 0, &[])];
    assert_eq!(breaks(&drawing(sheets(), Some(default_style_of(&[]))), 41), Some(true));
    assert_eq!(breaks(&drawing(sheets(), Some(default_style_of(&[ONE_LINE]))), 41), Some(false));
    assert_eq!(breaks(&drawing(sheets(), None), 41), Some(false));
}

#[test]
fn a_height_in_a_cell_is_found_on_the_sheets_of_a_shape_or_on_the_standard_style() {
    let placing = |id: u32, name: &str| {
        let mut placing = sheet(id, name, 0, &[]);
        Arc::make_mut(&mut Arc::make_mut(&mut placing).sheet).cells.insert(CellName::new("VerticalAlign"), Cell::number(1.0));
        placing
    };
    let doc = drawing(vec![placing(41, "standard"), sheet(42, "box", 0, &[]), placing(43, "tall"), sheet(44, "small", 43, &[])], None);
    let mut above = WordsAbove::default();
    assert_eq!([0, 41, 42, 43, 44].map(|id| above.holds_height(&doc, id, &mut 0)), [true, true, false, true, true]);
    assert!(!WordsAbove::default().holds_height(&drawing(vec![sheet(41, "standard", 0, &[])], None), 0, &mut 0));
}

#[test]
fn a_style_says_the_place_the_alignment_and_the_direction_too() {
    let mut styled = sheet(41, "standard", 0, &[("draw:textarea-horizontal-align", "right"), ("draw:auto-grow-height", "false")]);
    let cells = &mut Arc::make_mut(&mut Arc::make_mut(&mut styled).sheet).cells;
    cells.insert(CellName::new("TextDirection"), Cell::number(1.0));
    let said = WordsAbove::default().of(&drawing(vec![styled], Some(default_style_of(&[]))), 41, &mut 0);
    assert_eq!((said.place, said.grows_high, said.vertical), (Some(Place::Right), Some(false), Some(true)));
}

#[test]
fn style_sheets_based_on_one_another_in_a_ring_end_the_walk() {
    let doc = drawing(vec![sheet(41, "a", 42, &[]), sheet(42, "b", 41, &[])], Some(default_style_of(&[])));
    let mut steps = 0;
    assert_eq!(WordsAbove::default().of(&doc, 41, &mut steps).breaks, Some(true));
    assert!(steps <= u64::try_from(MOST_SHEETS).unwrap());
}

#[test]
fn the_alignment_of_a_paragraph_style_is_its_own_or_that_of_one_it_is_based_on() {
    let mut centred = sheet(41, "middle", 0, &[]);
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.append_row(Arc::new(Row {
        ix: Some(0),
        cells: [(CellName::new("HorzAlign"), Cell::number(1.0))].into_iter().collect(),
        ..Row::default()
    }));
    Arc::make_mut(&mut Arc::make_mut(&mut centred).sheet).push_section(Arc::new(paragraph));
    let doc = drawing(vec![centred, sheet(42, "below", 41, &[]), sheet(43, "standard", 0, &[])], None);
    let mut above = WordsAbove::default();
    assert_eq!([41, 42, 43, 0].map(|id| above.centred(&doc, id, &mut 0)), [Some(true), Some(true), None, None]);
}

#[test]
fn a_number_above_is_the_nearest_sheets_then_the_roots_and_is_looked_for_once() {
    let mut near = sheet(41, "near", 0, &[]);
    Arc::make_mut(&mut Arc::make_mut(&mut near).sheet).cells.insert(CellName::new("TopMargin"), Cell::number(0.5));
    let mut doc = drawing(vec![near, sheet(42, "below", 41, &[])], None);
    let root = doc.styles.get_mut(0).unwrap();
    assert_eq!(root.id, 0);
    Arc::make_mut(&mut Arc::make_mut(root).sheet).cells.insert(CellName::new("BottomMargin"), Cell::number(0.25));
    let (mut above, mut steps) = (WordsAbove::default(), 0);
    assert_eq!(above.number(&doc, (42, "TopMargin", false), &mut steps), Some(0.5));
    assert_eq!(steps, 2);
    assert_eq!(above.number(&doc, (42, "TopMargin", false), &mut steps), Some(0.5));
    assert_eq!(steps, 2, "a chain is walked once for a cell");
    assert_eq!([false, true].map(|root| above.number(&doc, (42, "BottomMargin", root), &mut steps)), [None, Some(0.25)]);
}

/// A read goes on to `standard` for a shape that names no style sheet, which the shape itself does not show.
#[test]
fn a_read_counts_what_the_standard_style_says_above_a_shape_on_no_style_sheet() {
    let mut standard = sheet(41, "standard", 0, &[]);
    Arc::make_mut(&mut Arc::make_mut(&mut standard).sheet).cells.insert(CellName::new("VerticalAlign"), Cell::number(0.0));
    let doc = drawing(vec![standard, sheet(42, "box", 0, &[]), sheet(43, "small", 41, &[])], None);
    let mut above = WordsAbove::default();
    assert_eq!([0, 41, 42, 43].map(|id| above.number_read(&doc, (id, "VerticalAlign"), &mut 0)), [Some(0.0), Some(0.0), None, Some(0.0)]);
    assert_eq!(above.number(&doc, (0, "VerticalAlign", false), &mut 0), None);
    let bare = drawing(vec![sheet(42, "box", 0, &[])], None);
    assert_eq!(WordsAbove::default().number_read(&bare, (0, "VerticalAlign"), &mut 0), None);
}
