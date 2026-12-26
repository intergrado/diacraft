//! A shape whose words stay whole: the row `User.DiaCraftWrap` 1, its own or its master's, as the letters on the page show it.
//!
//! Every letter of `quill` advances 0.6 of an em, so at 0.2 inch `HHHHHHHHHH` is 1.2 inches wide, twice as wide as the box of 0.6 inch it is in.

use diacraft_doc::{Document, RowKey};
use diacraft_render::Renderer;
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder};

use crate::support::*;

fn quill() -> Renderer {
    let mut db = diacraft_fonts::FontDb::bundled();
    db.add_font_data(diacraft_fonts::synth::SynthFont::new("quill").ascii(600).build());
    Renderer::with_fonts(db)
}

/// The text of a box, its paragraphs aligned as `halign` says.
fn worded(shape: ShapeBuilder, halign: &str) -> ShapeBuilder {
    shape
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .text("HH HH HHHHHHHHHH")
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.2")
        .row_cell("Character", None, RowKey::Ix(0), "Font", "quill")
        .row_cell("Character", None, RowKey::Ix(0), "Color", "#000000")
        .row_cell("Paragraph", None, RowKey::Ix(0), "SpLine", "-1.2")
        .row_cell("Paragraph", None, RowKey::Ix(0), "HorzAlign", halign)
}

/// A box 0.6 inch wide in the middle of the page (1.7 to 2.3), with no margins.
fn boxed(halign: &str) -> ShapeBuilder {
    worded(rect(1, 1.7, 1.0, 0.6, 2.0), halign)
}

fn row(shape: ShapeBuilder, value: &str) -> ShapeBuilder {
    shape.row_cell("User", None, RowKey::name("DiaCraftWrap"), "Value", value)
}

/// The left and right ends of the ink, and how tall it is.
fn ink(doc: &Document) -> (f64, f64, f64) {
    let (left, low, right, high) = draw_with(&mut quill(), doc).ink_box().expect("drawn");
    (left, right, high - low)
}

fn ink_of(shape: ShapeBuilder) -> (f64, f64, f64) {
    ink(&one_page(vec![shape]))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.04
}

#[test]
fn a_long_word_stands_out_of_its_box_at_the_side_the_alignment_leaves_free() {
    // The box runs from 1.7 to 2.3 and the word is 1.2 wide.
    for (halign, left, right) in [("0", 1.7, 2.9), ("1", 1.4, 2.6), ("2", 1.1, 2.3)] {
        let (a, b, tall) = ink_of(row(boxed(halign), "1"));
        assert!(near(a, left) && near(b, right), "HorzAlign {halign}: {a} to {b}");
        assert!(tall < 0.5, "two lines: {tall}");
        let (a, b, tall) = ink_of(boxed(halign));
        assert!(a > 1.66 && b < 2.34, "without the row it is cut at the box: {a} to {b}");
        assert!(tall > 0.6, "HorzAlign {halign}: four lines: {tall}");
    }
}

#[test]
fn a_row_that_says_anything_but_one_changes_nothing() {
    let plain = ink_of(boxed("1"));
    for value in ["0", "2", "yes", ""] {
        assert_eq!(ink_of(row(boxed("1"), value)), plain, "{value:?}");
    }
}

#[test]
fn a_masters_row_counts_for_its_instances() {
    let master = row(worded(rect(5, 0.0, 0.0, 0.6, 2.0), "1"), "1");
    let instance =
        |shape: ShapeBuilder| base().master(4, MasterBuilder::new().shape(master.clone())).page(1, page(4.0, 4.0).shape(shape.master(4))).build();
    let (a, b, _) = ink(&instance(boxed("1")));
    assert!(near(a, 1.4) && near(b, 2.6), "{a} to {b}");
    // The instance's own row goes before it.
    let (a, b, _) = ink(&instance(row(boxed("1"), "0")));
    assert!(a > 1.66 && b < 2.34, "{a} to {b}");
}
