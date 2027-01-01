//! A text in a variable font is drawn at the weight it asks for, at every zoom.
//!
//! The letters of the made font are boxes, 0.45 of the size wide with nothing set, at the weight 100, and wider by a thousandth of the size
//! for each unit of weight: 0.75 at 400 and 1.05 at 700.

use diacraft_doc::{Document, RowKey};
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::{Renderer, View};
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// A renderer with, beside the bundled faces, a font from the weight 100 up to `most`.
fn renderer(most: i16) -> Renderer {
    let mut db = FontDb::bundled();
    assert_eq!(db.add_font_data(SynthFont::new("Thin Han").chars("H中", 600).weights(100, 100, most).build()).added, 1);
    Renderer::with_fonts(db)
}

/// One letter of 1 inch in the middle of a box at `y`, with `Char.Style` `style` (1 bold).
fn letter(id: u32, y: f64, text: &str, font: &str, style: u32) -> ShapeBuilder {
    rect(id, 0.5, y, 3.0, 1.5)
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .text(text)
        .row_cell("Character", None, RowKey::Ix(0), "Size", "1")
        .row_cell("Character", None, RowKey::Ix(0), "Color", "#000000")
        .row_cell("Character", None, RowKey::Ix(0), "Font", font)
        .row_cell("Character", None, RowKey::Ix(0), "Style", &style.to_string())
}

/// A plain letter in the upper half of the page and a bold one in the lower.
fn plain_over_bold(text: &str, font: &str) -> Document {
    one_page(vec![letter(1, 2.25, text, font, 0), letter(2, 0.25, text, font, 1)])
}

/// How wide the ink is of the upper letter and of the lower one, in inches, at `ppi` pixels to the inch.
fn widths(renderer: &mut Renderer, doc: &Document, ppi: f64) -> (f64, f64) {
    let view = View::fit_page(doc, 1, ppi).expect("the page has a size");
    let r = renderer.render(doc, 1, &view);
    let pic = Pic { page_h: f64::from(view.height) / ppi, r, ppi };
    // The row of pixels through each letter's lower half: a letter stands 0.7 of an inch high on its baseline.
    let across = |y: f64| pic.dark_runs_along_x(y, 0.1, 3.9).iter().map(|(_, len)| *len as f64 / ppi).sum();
    (across(2.95), across(0.95))
}

fn near(seen: (f64, f64), want: (f64, f64), ppi: f64) -> bool {
    // Two edges, each within a pixel.
    (seen.0 - want.0).abs() <= 2.0 / ppi && (seen.1 - want.1).abs() <= 2.0 / ppi
}

#[test]
fn a_plain_and_a_bold_letter_are_drawn_at_their_weights_at_two_zooms_and_back() {
    // One renderer, as the window has one: what it keeps of the one weight or zoom is never drawn for the other.
    let (mut renderer, doc) = (renderer(900), plain_over_bold("H", "Thin Han"));
    for ppi in [60.0, 150.0, 60.0] {
        let seen = widths(&mut renderer, &doc, ppi);
        assert!(near(seen, (0.75, 1.05), ppi), "{seen:?} at {ppi}");
    }
}

#[test]
fn a_letter_that_the_named_font_lacks_is_drawn_at_the_weight_of_its_text() {
    let (mut renderer, doc) = (renderer(900), plain_over_bold("中", "DejaVu Sans"));
    let seen = widths(&mut renderer, &doc, 100.0);
    assert!(near(seen, (0.75, 1.05), 100.0), "{seen:?}");
}

#[test]
fn a_font_whose_axis_ends_below_the_bold_weights_is_made_bolder_from_there() {
    // 0.85 at 500, and a stroke of 0.03 of the size about it.
    let seen = widths(&mut renderer(500), &plain_over_bold("H", "Thin Han"), 200.0);
    assert!(near(seen, (0.75, 0.88), 200.0), "{seen:?}");
}
