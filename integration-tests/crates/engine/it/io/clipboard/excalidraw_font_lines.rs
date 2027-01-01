//! The line height of a text that is written as Excalidraw, in a drawing that measures its lines by the height of the font: the editor holds a share of the letters' size, so the share is worked out
//! from the lines that are drawn.

use diacraft_doc::{LineMeasure, RowKey};

use crate::io::clipboard::excalidraw_write::{font, rect_px, saved};
use crate::io::formats::drawiofile::drawio_save_shapes::{letter, one_page};

/// The `lineHeight` of a text of three lines in DejaVu Sans, whose spacing is `share` of its measure.
fn line_height(measure: LineMeasure, share: &str) -> f64 {
    let shape = font(rect_px(1, 0.0, 0.0, 200.0, 200.0), "DejaVu Sans", 12.0).text("one\ntwo\nthree");
    let mut doc = one_page(letter().shape(shape.row_cell("Paragraph", None, RowKey::Ix(0), "SpLine", share)));
    doc.line_measure = measure;
    saved(&doc).at(1, "text")["lineHeight"].as_f64().expect("a line height")
}

#[test]
fn a_text_is_written_with_the_line_height_that_is_drawn() {
    // DejaVu Sans reaches 1901 up and 483 down of 2048.
    let face = f64::from(1901 + 483) / 2048.0;
    for (share, times) in [("-1", 1.0), ("-1.5", 1.5), ("-0.8", 0.8)] {
        let (by_font, by_size) = (line_height(LineMeasure::Font, share), line_height(LineMeasure::Size, share));
        assert!((by_font - times * face).abs() < 1e-3, "{share} by the font: {by_font}");
        assert!((by_size - times).abs() < 1e-3, "{share} by the size: {by_size}");
    }
}
