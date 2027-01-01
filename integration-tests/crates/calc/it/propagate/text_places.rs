//! What shapes the words of a sheet, which the reader index lists under one place: a change of any of it works out again every cell that measures the words, through an index kept from the edit
//! before. The saved measures are a stale 9, so that one that is worked out shows, and what the commit writes is held to a recalculation of the whole page.

use std::sync::Arc;

use diacraft_calc::{Budget, Changes, EvalOptions, ReaderIndex, Scope, changes_between_with, commit_changed_across, commit_in};
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Lookup, Owner, RowKey, SectionKey, ShapeRef, SheetRef, Text, Value as DocValue, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};

use crate::functions::text_measure::{em, parts, pt, shape as words};

const STALE: &str = "9";

fn options() -> EvalOptions {
    EvalOptions { fonts: Some(em()), ..EvalOptions::default() }
}

fn top(page: u32, place: u32) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(page), place))
}

fn in_row(section: &str, row: u32, cell: &str) -> CellAddr {
    CellAddr::in_row(section, None, RowKey::Ix(row), cell)
}

fn keeps_whole() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name("DiaCraftWrap"), "Value")
}

/// A block of the shape's own words, as a connector's label has it.
fn block(shape: ShapeBuilder) -> ShapeBuilder {
    shape.formula("TxtWidth", "TEXTWIDTH(TheText)", STALE).formula("TxtHeight", "TEXTHEIGHT(TheText,TxtWidth)", STALE)
}

/// Page 1: shape 1 with a block of its words, which hold a tab; shape 2, which measures them; shape 3, whose block and left margin are its master's; shape 4, whose left margin is a style's.
/// Page 2: a shape that measures the words of shape 1.
fn drawing() -> Document {
    let one = block(words("ab\tc\n", 12.0))
        .row_cell("Tabs", None, RowKey::Ix(0), "Position0", "1")
        .set(keeps_whole(), Cell::constant(DocValue::from_text("0")));
    let direct = [("VerticalAlign", "1"), ("TextDirection", "0"), ("DefaultTabStop", "0.5")];
    let one = direct.into_iter().fold(one, |shape, (name, value)| shape.cell(name, value));
    let two = ShapeBuilder::new(2).formula("Width", "TEXTWIDTH(Sheet.1!TheText)", STALE);
    let looks = |shape: ShapeBuilder| {
        shape.text_parts(parts("abc\n")).row_cell("Character", None, RowKey::Ix(0), "Font", "Em").row_cell(
            "Character",
            None,
            RowKey::Ix(0),
            "Size",
            &pt(12.0).to_string(),
        )
    };
    let three = looks(ShapeBuilder::new(3).master(1).inh("TxtWidth", Some(STALE)).inh("TxtHeight", Some(STALE)));
    let four = block(looks(ShapeBuilder::new(4).links(None, None, Some(1))));
    let away = ShapeBuilder::new(5).formula("Width", "TEXTWIDTH(Pages[Page-1]!Sheet.1!TheText)", STALE);
    DocBuilder::new()
        .style(1, StyleBuilder::new().name("Wide").cell("LeftMargin", "0.1"))
        .master(1, MasterBuilder::new().shape(block(ShapeBuilder::new(5)).cell("LeftMargin", "0.1")))
        .page(1, PageBuilder::new().name("Page-1").shape(one).shape(two).shape(three).shape(four))
        .page(2, PageBuilder::new().name("Page-2").shape(away))
        .build()
}

fn saved(doc: &Document, sheet: &SheetRef, name: &str) -> String {
    let SheetRef::Shape(at) = sheet else { panic!("{sheet:?}") };
    match doc.shape(at).expect("a shape").sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(cell) => cell.value.as_ref().map(|value| value.text().to_owned()).unwrap_or_default(),
        other => panic!("{other:?}"),
    }
}

/// The cells that measure the words of shape 1, on its own page and on the other.
fn measures_of_shape_1() -> [(SheetRef, &'static str); 4] {
    [(top(1, 0), "TxtWidth"), (top(1, 0), "TxtHeight"), (top(1, 1), "Width"), (top(2, 0), "Width")]
}

/// Makes `edit`, which gives what it changed or leaves it to be found, on a drawing whose index is kept from the edit before, and asks that `measures` are worked out, to what a recalculation of
/// their pages gives, and that no other is.
fn works_out(what: &str, measures: &[(SheetRef, &str)], edit: impl FnOnce(&mut Document) -> Option<Changes>) {
    let (mut doc, mut index) = (drawing(), ReaderIndex::new());
    let mut commit = |doc: &mut Document, before: &Document, changes: Option<Changes>| {
        let changes = changes.unwrap_or_else(|| changes_between_with(&mut index, before, doc, 1));
        let report = commit_changed_across(&mut index, doc, &Budget::default(), options(), 1, &changes);
        assert!(!report.budget_exhausted && !changes.whole_page, "{what}: {report:?}");
        assert!(index.held_bytes() > 0, "{what}: the index is kept");
    };
    let before = doc.clone();
    doc.write_cell(&top(1, 1), &CellAddr::direct("PinX"), CellEdit::Value(DocValue::from_text("7")), WriteOrigin::Drawing).expect("a write");
    commit(&mut doc, &before, None);
    let every = measures_of_shape_1().into_iter().chain([2, 3].into_iter().flat_map(|at| ["TxtWidth", "TxtHeight"].map(|name| (top(1, at), name))));
    let every: Vec<(SheetRef, &str)> = every.collect();
    assert!(every.iter().all(|(sheet, name)| saved(&doc, sheet, name) == STALE), "{what}: a move works out no measure");
    let before = doc.clone();
    let changes = edit(&mut doc);
    commit(&mut doc, &before, changes);
    let mut whole = doc.clone();
    for page in [1, 2] {
        commit_in(&mut whole, &Budget::default(), options(), Scope::Page(page));
    }
    for (sheet, name) in &every {
        let (is, right) = (saved(&doc, sheet, name), saved(&whole, sheet, name));
        assert_ne!(right, STALE, "{what}: {sheet:?} {name}");
        let wanted = if measures.contains(&(sheet.clone(), name)) { right.as_str() } else { STALE };
        assert_eq!(is, wanted, "{what}: {sheet:?} {name}");
    }
}

fn written(sheet: SheetRef, addr: CellAddr, value: &'static str) -> impl FnOnce(&mut Document) -> Option<Changes> {
    move |doc| {
        doc.write_cell(&sheet, &addr, CellEdit::Value(DocValue::from_text(value)), WriteOrigin::Automation).expect("a write");
        None
    }
}

/// Each of the eleven places, a cell of it written.
#[test]
fn a_change_of_each_cell_that_shapes_the_words_works_their_measures_out() {
    let places = [
        ("the size of a run", in_row("Character", 0, "Size"), "0.2"),
        ("the spacing of a paragraph", in_row("Paragraph", 0, "SpLine"), "-2"),
        ("a tab stop", in_row("Tabs", 0, "Position0"), "2"),
        ("the left margin", CellAddr::direct("LeftMargin"), "0.5"),
        ("the right margin", CellAddr::direct("RightMargin"), "0.5"),
        ("the top margin", CellAddr::direct("TopMargin"), "0.5"),
        ("the bottom margin", CellAddr::direct("BottomMargin"), "0.5"),
        ("the side the words stand at", CellAddr::direct("VerticalAlign"), "2"),
        ("the way the words run", CellAddr::direct("TextDirection"), "1"),
        ("the space between tab stops", CellAddr::direct("DefaultTabStop"), "0.7"),
        ("the row that keeps the words whole", keeps_whole(), "1"),
    ];
    for (what, addr, value) in places {
        works_out(what, &measures_of_shape_1(), written(top(1, 0), addr, value));
    }
}

/// A run, a paragraph and a row of tab stops that is added, and the one there is taken away.
#[test]
fn a_run_a_paragraph_or_a_row_of_tab_stops_added_or_taken_away_works_the_measures_out() {
    for (section, cell, value) in [("Character", "Size", "0.3"), ("Paragraph", "SpLine", "-1"), ("Tabs", "Position0", "3")] {
        works_out(&format!("a row added to {section}"), &measures_of_shape_1(), written(top(1, 0), in_row(section, 1, cell), value));
        works_out(&format!("a row taken from {section}"), &measures_of_shape_1(), |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
            let shape = Arc::make_mut(page.shapes.get_mut(0).expect("a shape"));
            Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new(section, None)).expect("a section").remove_rows(&[0]);
            None
        });
    }
}

/// A margin that a shape takes from its master, and one that it takes from a style: the write is to a sheet that no page holds.
#[test]
fn a_margin_of_a_master_or_a_style_works_out_the_measures_of_the_shape_that_takes_it() {
    for (what, sheet, place) in
        [("the master's margin", SheetRef::Shape(ShapeRef::top(Owner::Master(1), 0)), 2), ("the style's margin", SheetRef::Style(1), 3)]
    {
        works_out(what, &[(top(1, place), "TxtWidth"), (top(1, place), "TxtHeight")], |doc| {
            let margin = CellAddr::direct("LeftMargin");
            written(sheet.clone(), margin.clone(), "0.6")(doc);
            Some(Changes { cells: vec![(sheet, margin)], ..Changes::default() })
        });
    }
}

/// The words themselves, which a command says it changed by the cell `TheText`.
#[test]
fn a_change_of_the_words_works_their_measures_out() {
    works_out("the words", &measures_of_shape_1(), |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
        let shape = Arc::make_mut(page.shapes.get_mut(0).expect("a shape"));
        shape.text = Some(Arc::new(Text { parts: parts("abcdef\n"), ..Text::default() }));
        Some(Changes { cells: vec![(top(1, 0), CellAddr::direct("TheText"))], ..Changes::default() })
    });
}

/// The scale of the page the words are on is read by every measure of them.
#[test]
fn the_scale_of_the_page_works_out_every_measure_of_its_words() {
    for name in ["PageScale", "DrawingScale"] {
        let every =
            measures_of_shape_1().into_iter().chain([2, 3].into_iter().flat_map(|at| ["TxtWidth", "TxtHeight"].map(|name| (top(1, at), name))));
        works_out(name, &every.collect::<Vec<_>>(), written(SheetRef::Page(1), CellAddr::direct(name), "2"));
    }
}
