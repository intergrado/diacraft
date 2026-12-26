//! The words of a handwritten page: what the mark of a page and of a drawing says, whose words follow it, and
//! that nothing else changes.

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Sheet, SheetRef, Value};
use diacraft_fonts::HANDWRITING_FAMILY;
use diacraft_render::{HANDWRITING_ROW, Renderer, is_handwritten};
use diacraft_testkit::build::{PageBuilder, ShapeBuilder};

use crate::lettering::text::text_font_zero::Runs;
use crate::support::*;

/// The page and the background under it.
const PAGE: u32 = 1;
const BACK: u32 = 2;

fn mark_cell() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(HANDWRITING_ROW), "Value")
}

fn mark(sheet: &mut Sheet, cell: Cell) {
    sheet.set_cell(&mark_cell(), cell).expect("a User row");
}

fn says(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

fn label(id: u32, y: f64, text: &str) -> ShapeBuilder {
    rect(id, 0.5, y, 3.0, 0.5).text(text).row_cell("Character", None, RowKey::Ix(0), "Font", "DejaVu Sans").row_cell(
        "Character",
        None,
        RowKey::Ix(0),
        "Size",
        "0.1111111111111111",
    )
}

fn marked(page: PageBuilder, value: Option<&str>) -> PageBuilder {
    value.into_iter().fold(page, |page, value| page.row_cell("User", None, RowKey::name(HANDWRITING_ROW), "Value", value))
}

/// A page with a label over a background with one, the drawing, the page and the background marked as given.
fn drawing(document: Option<&str>, over: Option<&str>, under: Option<&str>) -> Document {
    let mut doc = base()
        .page(PAGE, marked(page(4.0, 4.0).back_page(BACK).shape(label(1, 1.0, "over")), over))
        .page(BACK, marked(page(4.0, 4.0).background().shape(label(1, 3.0, "under")), under))
        .build();
    if let Some(value) = document {
        mark(std::sync::Arc::make_mut(&mut doc.sheet), says(value));
    }
    doc
}

/// The families the page's words are drawn in, the background's first.
fn faces(renderer: &mut Renderer, doc: &Document) -> Vec<String> {
    let mut drawn = Runs::default();
    renderer.draw_onto(doc, PAGE, &mut drawn);
    drawn.0.into_iter().map(|(family, _)| family).collect()
}

#[test]
fn the_pages_own_row_decides_and_then_the_drawings() {
    for (document, page, want) in [
        (None, None, false),
        (Some("1"), None, true),
        (Some("0"), None, false),
        (None, Some("1"), true),
        (Some("1"), Some("0"), false),
        (Some("0"), Some("1"), true),
        // A row that says neither is a row, and says no.
        (Some("1"), Some("2"), false),
        (Some("1"), Some("x"), false),
        (Some("1"), Some(""), false),
    ] {
        assert_eq!(is_handwritten(&drawing(document, page, None), PAGE), want, "the drawing says {document:?} and the page {page:?}");
    }
    assert!(!is_handwritten(&drawing(Some("1"), None, None), 77), "a page that is not there");
}

#[test]
fn only_the_number_one_means_yes() {
    let with = |cell: Cell| {
        let mut doc = drawing(None, None, None);
        mark(std::sync::Arc::make_mut(&mut doc.sheet), cell);
        is_handwritten(&doc, PAGE)
    };
    for yes in ["1", "1.0", "1E0"] {
        assert!(with(says(yes)), "{yes}");
    }
    for no in ["2", "-1", "0.9999999", "NaN", "1e308", "1e999", "1.#INF", "TRUE", "one", "Themed", "1 1"] {
        assert!(!with(says(no)), "{no}");
    }
    assert!(!with(says(&"1".repeat(1 << 20))), "a number of a million digits");
    assert!(!with(says("1").with_unit("STR")), "a text that reads as 1");
    assert!(!with(Cell { error: Some("#DIV/0!".into()), ..says("1") }), "an error over its last good value");
    assert!(!with(Cell::new()), "a cell with nothing in it");
    // A row without a `Value` cell is a row, and says no.
    let mut doc = drawing(Some("1"), None, None);
    let prompt = CellAddr::in_row("User", None, RowKey::name(HANDWRITING_ROW), "Prompt");
    doc.counted_mut(&SheetRef::Page(PAGE)).expect("the page").sheet.set_cell(&prompt, says("")).expect("a User row");
    assert!(!is_handwritten(&doc, PAGE));
}

#[test]
fn a_page_and_the_background_under_it_have_marks_of_their_own() {
    // One renderer draws them all, so a layout kept from one look is not taken for the other.
    let mut renderer = Renderer::new();
    let (hand, own) = (HANDWRITING_FAMILY, "DejaVu Sans");
    for (document, over, under, want) in [
        (None, None, None, [own, own]),
        (Some("1"), None, None, [hand, hand]),
        (Some("1"), None, Some("0"), [own, hand]),
        (None, None, Some("1"), [hand, own]),
        (None, Some("1"), None, [own, hand]),
        (None, None, None, [own, own]),
    ] {
        assert_eq!(faces(&mut renderer, &drawing(document, over, under)), want, "{document:?} {over:?} {under:?}");
    }
}

#[test]
fn a_ground_and_the_sketch_paper_keep_their_face_and_a_design_does_not() {
    let design = |mark: &str| label(1, 1.0, "words").row_cell("User", None, RowKey::name("DiaCraftDecor"), "Value", mark);
    let mut renderer = Renderer::new();
    for (shape, want) in [
        (design("background:shallow-sound"), HANDWRITING_FAMILY),
        (design("border:quiet-corners"), HANDWRITING_FAMILY),
        (design("title:quiet-corners"), HANDWRITING_FAMILY),
        (design("ground:background:shallow-sound"), "DejaVu Sans"),
        (design("background:sketch-paper"), "DejaVu Sans"),
        (design("ground:background:sketch-paper"), "DejaVu Sans"),
        // What a person groups with a piece of paper follows the group's own mark, member by member.
        (shape_at(5, 0.0, 0.0, 4.0, 4.0).group().child(design("background:sketch-paper")), "DejaVu Sans"),
        (shape_at(5, 0.0, 0.0, 4.0, 4.0).group().child(label(1, 1.0, "words")), HANDWRITING_FAMILY),
    ] {
        let doc = base().page(PAGE, marked(page(4.0, 4.0).shape(shape), Some("1"))).build();
        assert_eq!(faces(&mut renderer, &doc), [want]);
    }
}

#[test]
fn the_editor_lays_the_words_out_as_the_page_draws_them() {
    // The caret stands on this layout.
    let mut renderer = Renderer::new();
    for value in ["1", "0"] {
        let doc = drawing(None, Some(value), None);
        let mut drawn = Runs::default();
        renderer.draw_onto(&doc, PAGE, &mut drawn);
        let text = renderer.shape_text(&doc, PAGE, 1).expect("the label");
        let places: Vec<f64> = text.laid.lines.iter().flat_map(|line| &line.runs).flat_map(|run| &run.glyphs).map(|g| g.x).collect();
        assert_eq!(places.len(), 4);
        assert!(drawn.1.ends_with(&places), "{:?} and {places:?}", drawn.1);
        let em = if value == "1" { 10.0 } else { 8.0 };
        assert!((text.laid.lines[0].runs[0].size - em / 72.0).abs() < 1e-9);
        assert!((text.runs[0].char.size - 8.0 / 72.0).abs() < 1e-9, "the format of the run is the cell's");
    }
}
