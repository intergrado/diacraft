//! `TEXTHEIGHT` in a drawing that measures its lines by the height of the font, beside the same words in one that measures them by the size of the
//! letters. The width of a text is the same in both.

use std::sync::{Arc, OnceLock};

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Fonts, Value};
use diacraft_doc::{LineMeasure, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_fonts::FontDb;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::text_measure::{parts, pt};
use crate::probe_addr;

const HEIGHT: &str = "TEXTHEIGHT(TheText,4 in)";

fn bundled() -> Fonts {
    static DB: OnceLock<Arc<FontDb>> = OnceLock::new();
    Fonts::shared(Arc::clone(DB.get_or_init(|| Arc::new(FontDb::bundled()))))
}

/// `text` in DejaVu Sans of 12 points, `SpLine` as given and margins of 4 points.
fn shape(text: &str, spacing: &str) -> ShapeBuilder {
    ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"]
        .into_iter()
        .fold(ShapeBuilder::new(1).text_parts(parts(text)), |shape, margin| shape.cell(margin, &pt(4.0).to_string()))
        .row_cell("Character", None, RowKey::Ix(0), "Font", "DejaVu Sans")
        .row_cell("Character", None, RowKey::Ix(0), "Size", &pt(12.0).to_string())
        .row_cell("Paragraph", None, RowKey::Ix(0), "SpLine", spacing)
}

/// `formula` on `shape` in a drawing that measures its lines by `measure`, inches.
fn measured(shape: ShapeBuilder, measure: LineMeasure, formula: &str) -> f64 {
    let shape = shape.row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0");
    let page = PageBuilder::new().cell("PageScale", "1").cell("DrawingScale", "1").shape(shape);
    let mut doc = DocBuilder::new().page(1, page).build();
    doc.line_measure = measure;
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr());
    let mut ctx = EvalCtx::new(EvalOptions { fonts: Some(bundled()), ..EvalOptions::default() }, Budget::default());
    match Evaluator::new(&doc, &mut ctx).evaluate(&at) {
        Value::Number(q) => q.stored,
        other => panic!("{formula}: {other:?}"),
    }
}

#[test]
fn the_height_of_a_text_is_that_of_its_lines_as_the_drawing_measures_them() {
    for (text, by_font, by_size) in [("one\ntwo\nthree", 0.693_192, 0.611_161), ("", 0.305_122, 0.277_778)] {
        for (measure, want) in [(LineMeasure::Font, by_font), (LineMeasure::Size, by_size)] {
            let got = measured(shape(text, "-1"), measure, HEIGHT);
            assert!((got - want).abs() < 2e-6, "{text:?} by {measure:?}: {got}, not {want}");
        }
    }
}

#[test]
fn a_spacing_that_is_a_length_and_the_width_of_a_text_are_the_same_by_both_measures() {
    for (spacing, formula) in [("0.25", HEIGHT), ("-1", "TEXTWIDTH(TheText)"), ("-1.5", "TEXTWIDTH(TheText,1 in)")] {
        let [font, size] = [LineMeasure::Font, LineMeasure::Size].map(|measure| measured(shape("one\ntwo\nthree", spacing), measure, formula));
        assert_eq!(font.to_bits(), size.to_bits(), "{formula} at {spacing}: {font} and {size}");
    }
}
