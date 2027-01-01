//! `TEXTWIDTH` and `TEXTHEIGHT` of a text whose first words stand before any marker: a marker holds from where it stands, so those words are measured
//! by row 0, as they are drawn, and not by the row of the marker behind them.

use std::sync::Arc;

use diacraft_doc::{RowKey, TextPart};
use diacraft_testkit::build::ShapeBuilder;

use super::text_measure::{TERM, pt, shape, width};

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

/// A shape with the text `parts`, whose rows 0 and 1 differ in the size of the letters, in what stands round a paragraph and in the place of the first tab stop.
fn two_rows(parts: Vec<TextPart>) -> ShapeBuilder {
    shape("", 12.0)
        .text_parts(parts)
        .row_cell("Character", None, RowKey::Ix(1), "Font", "Em")
        .row_cell("Character", None, RowKey::Ix(1), "Size", &pt(24.0).to_string())
        .row_cell("Paragraph", None, RowKey::Ix(0), "SpAfter", &pt(3.0).to_string())
        .row_cell("Paragraph", None, RowKey::Ix(1), "SpLine", "-1.2")
        .row_cell("Paragraph", None, RowKey::Ix(1), "HorzAlign", "0")
        .row_cell("Paragraph", None, RowKey::Ix(1), "IndLeft", "2")
        .row_cell("Paragraph", None, RowKey::Ix(1), "SpBefore", &pt(6.0).to_string())
        .row_cell("Tabs", None, RowKey::Ix(0), "Position0", "1")
        .row_cell("Tabs", None, RowKey::Ix(1), "Position0", "3")
}

/// "ab" at 12 pt and "c" at 24 pt, with the space at the end of the text at 24 pt, are an inch wide, where the row of the marker behind it would make "ab" as large as "c".
#[test]
fn words_before_the_first_marker_are_as_large_as_row_zero_says() {
    let m = 8.0 / 72.0;
    let wide = width(two_rows(vec![chars("ab"), TextPart::Cp(1), chars("c")]), "TEXTWIDTH(TheText)");
    assert!((wide - (2.0 * pt(12.0) + 2.0 * pt(24.0) + m + TERM)).abs() < 1e-6, "{wide}");
}

/// Markers of row 0 before the first words say what holds without them, for the letters, the paragraphs and the tab stops.
#[test]
fn a_text_measures_the_same_with_the_markers_of_row_zero_before_it_and_without() {
    let first = || vec![TextPart::Cp(0), TextPart::Pp(0), TextPart::Tp(0)];
    let texts = [
        vec![chars("ab"), TextPart::Cp(1), chars("c")],
        vec![chars("ab"), TextPart::Cp(1), chars("c"), TextPart::Cp(0), chars("d")],
        vec![chars("a\n"), TextPart::Pp(1), chars("b")],
        vec![chars("a\n"), TextPart::Cp(1), TextPart::Pp(1), chars("b")],
        vec![chars("a\tb\n"), TextPart::Tp(1), chars("c")],
        vec![TextPart::Fld { ix: 0, text: Arc::from("12") }, TextPart::Cp(1), chars("c")],
        vec![TextPart::Cp(1), chars("ab\n"), TextPart::Pp(1), chars("c")],
    ];
    for text in texts {
        let marked = if text.first() == Some(&TextPart::Cp(1)) { vec![TextPart::Pp(0), TextPart::Tp(0)] } else { first() };
        for formula in ["TEXTWIDTH(TheText)", "TEXTHEIGHT(TheText,4 in)", "TEXTWIDTH(TheText,0.5 in)"] {
            let plain = width(two_rows(text.clone()), formula);
            let with = width(two_rows([marked.clone(), text.clone()].concat()), formula);
            assert!((plain - with).abs() < 1e-9, "{formula} of {text:?}: {plain}, and {with} with the markers of row 0");
        }
    }
}
