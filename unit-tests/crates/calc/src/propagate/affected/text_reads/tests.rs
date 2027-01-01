//! The one place that the cells which measure the words of a sheet are listed under, held to the walk of the page (`oracle.rs`), which keeps a list of its own of what a measure reads and looks
//! each cell of it up by itself.

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, RowKey, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::shapes_the_words;
use crate::propagate::affected::place_of;
use crate::propagate::affected::tests::oracle::text_reads;
use crate::propagate::affected::tests::{graph_matches_the_walk, reached_by_index, reached_by_walk};
use crate::propagate::changes::changes_between;
use crate::propagate::index::ReaderIndex;
use crate::rules::{READER_SHEET_BYTES, READING_BYTES};

fn in_row(section: &str, row: RowKey, cell: &str) -> CellAddr {
    CellAddr::in_row(section, None, row, cell)
}

/// A cell of each of the eleven places that a measure reads.
fn cells() -> Vec<CellAddr> {
    let rows = [("Character", "Size"), ("Paragraph", "SpLine"), ("Tabs", "Position0")].map(|(section, cell)| in_row(section, RowKey::Ix(0), cell));
    let direct = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin", "VerticalAlign", "TextDirection", "DefaultTabStop"].map(CellAddr::direct);
    rows.into_iter().chain(direct).chain([in_row("User", RowKey::name("DiaCraftWrap"), "Value")]).collect()
}

/// Shape 1 measures its words and holds a cell in each place; shape 2 measures them too, and reads one of the cells by its name; shapes 3 and 4 are instances of a master that measures its words.
fn page_of_measures() -> Document {
    let master = ShapeBuilder::new(5).formula("TxtWidth", "TEXTWIDTH(TheText)", "1").formula("TxtHeight", "TEXTHEIGHT(TheText,TxtWidth)", "1");
    let one = ShapeBuilder::new(1).formula("TxtWidth", "TEXTWIDTH(TheText)", "1").formula("TxtHeight", "TEXTHEIGHT(TheText,TxtWidth)", "1");
    let one = cells().iter().fold(one, |shape, addr| shape.set(addr.clone(), diacraft_doc::Cell::constant(Value::from_text("0"))));
    let two = ShapeBuilder::new(2).formula("LocPinX", "Sheet.1!LeftMargin*2", "0").formula("Width", "TEXTWIDTH(Sheet.1!TheText)", "1");
    let instance = |id: u32| {
        cells().iter().fold(ShapeBuilder::new(id).master(1), |s, addr| s.set(addr.clone(), diacraft_doc::Cell::constant(Value::from_text("0"))))
    };
    let page = PageBuilder::new().shape(two).shape(one).shape(instance(3)).shape(instance(4));
    DocBuilder::new().master(1, MasterBuilder::new().shape(master)).page(1, page).build()
}

fn shape(at: u32) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), at))
}

/// Every place on the walk's list is one of the words, with every cell of a section that is on it, and no other cell is.
#[test]
fn the_places_of_the_words_are_those_of_the_walk_and_no_other() {
    let read = text_reads();
    assert_eq!(read.len(), 11);
    for place in &read {
        assert!(shapes_the_words(place), "{place:?}");
    }
    let places: Vec<_> = cells().iter().map(place_of).collect();
    for place in &places {
        assert!(shapes_the_words(place), "{place:?}");
        assert!(read.iter().any(|on| on == place || (on.0.is_some() && on.0 == place.0 && on.1.is_none())), "{place:?} is not on the walk's list");
    }
    for written in ["diacraftwrap", "DIACRAFTWRAP"] {
        assert!(shapes_the_words(&place_of(&in_row("User", RowKey::name(written), "Value"))), "{written}");
    }
    let others = [
        CellAddr::direct("Width"),
        CellAddr::direct("TxtWidth"),
        CellAddr::direct("TheText"),
        CellAddr::direct("Size"),
        in_row("User", RowKey::name("DiaCraftWrap"), "Prompt"),
        in_row("User", RowKey::name("Other"), "Value"),
        in_row("Property", RowKey::name("DiaCraftWrap"), "Value"),
        in_row("Field", RowKey::Ix(0), "Value"),
        CellAddr::in_row("Geometry", Some(0), RowKey::Ix(1), "X"),
    ];
    for addr in others {
        assert!(!shapes_the_words(&place_of(&addr)), "{addr:?}");
    }
}

/// A change of each cell reaches, through an index kept from one edit to the next, the cells that the walk of the page reaches, in the same order: the two sizes on the sheet itself, those of the other
/// shape, and those that an instance takes from its master.
#[test]
fn a_change_of_each_place_reaches_what_the_walk_of_the_page_reaches() {
    let mut doc = page_of_measures();
    let mut index = ReaderIndex::new();
    graph_matches_the_walk(&mut index, &doc).unwrap();
    for (at, who) in [(1, "the shape"), (2, "an instance")] {
        for addr in cells() {
            let before = doc.clone();
            doc.write_cell(&shape(at), &addr, CellEdit::Value(Value::from_text("1")), WriteOrigin::Drawing).unwrap();
            let changes = changes_between(&before, &doc, 1);
            let reached = reached_by_index(&mut index, &doc, &changes, 7);
            assert_eq!(reached, reached_by_walk(&doc, &changes, 7), "{who}, {addr:?}");
            for size in ["TxtWidth", "TxtHeight"] {
                assert!(reached.contains(&(shape(at), CellAddr::direct(size))), "{who}, {addr:?}: {size}");
            }
            assert_eq!(
                reached.contains(&(shape(0), CellAddr::direct("Width"))),
                at == 1,
                "{who}, {addr:?}: the shape that measures the words of shape 1"
            );
            graph_matches_the_walk(&mut index, &doc).unwrap();
        }
    }
}

/// A formula that names the words of a sheet many times is listed once for them and once for each of the two cells of the page's scale.
#[test]
fn a_formula_is_listed_once_for_the_words_however_often_it_names_them() {
    let charge = |formula: &str| {
        let shape = ShapeBuilder::new(1).formula("Width", formula, "1");
        let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
        let mut index = ReaderIndex::new();
        graph_matches_the_walk(&mut index, &doc).unwrap();
        index.held_bytes()
    };
    let once = 3 * READING_BYTES + READER_SHEET_BYTES;
    assert_eq!(charge("TEXTWIDTH(TheText)"), once);
    assert_eq!(charge("MAX(TEXTWIDTH(TheText),TEXTWIDTH(TheText,3),TEXTHEIGHT(TheText,TEXTWIDTH(TheText)))"), once);
}
