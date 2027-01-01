//! `TEXTWIDTH` of a text broken into lines: the census's texts of `Customer` and `Cust`, in a face of
//! the advances of Carlito Regular (Calibri's open twin). Every number is the margins, the advances and the space that the end of a line measures as.
//! `TEXTHEIGHT` and `TEXTWIDTH` of a text whose words stay whole count the lines that are drawn.

mod line_sizes;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Fonts, Value};
use diacraft_doc::{Owner, RowKey, ShapeRef, SheetRef};
use diacraft_fonts::synth::SynthFont;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::text_measure::{TERM, db_of, em, parts, pt, shape};
use crate::probe_addr;

/// `formula` on `shape`, in the face `Em`, whose letters are each 1/6 inch wide at 12 pt, on a page at 1:1.
fn measured(shape: ShapeBuilder, formula: &str) -> f64 {
    let shape = shape.row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0");
    let page = PageBuilder::new().cell("PageScale", "1").cell("DrawingScale", "1").shape(shape);
    let doc = DocBuilder::new().page(1, page).build();
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr());
    let mut ctx = EvalCtx::new(EvalOptions { fonts: Some(em()), ..EvalOptions::default() }, Budget::default());
    match Evaluator::new(&doc, &mut ctx).evaluate(&at) {
        Value::Number(q) => q.stored,
        other => panic!("{formula}: {other:?}"),
    }
}

/// How many lines of 0.2 inch `TEXTHEIGHT` counts for `shape` in a block as wide as the shape, which has margins of 4 pt.
fn lines_of(shape: ShapeBuilder) -> f64 {
    (measured(shape, "TEXTHEIGHT(TheText,Width)") - 8.0 / 72.0 - TERM) / 0.2
}

/// `TEXTWIDTH` of `text` at 12 pt with side margins of 4 pt, on a page at 1:1, in inches.
fn width_of(face: &SynthFont, text: &str) -> f64 {
    let shape = ShapeBuilder::new(1)
        .text_parts(parts(text))
        .row_cell("Character", None, RowKey::Ix(0), "Font", "Census")
        .row_cell("Character", None, RowKey::Ix(0), "Size", &pt(12.0).to_string())
        .cell("LeftMargin", &pt(4.0).to_string())
        .cell("RightMargin", &pt(4.0).to_string())
        .row_formula("User", None, RowKey::name("Probe"), "Value", "TEXTWIDTH(TheText)", "0");
    let page = PageBuilder::new().cell("PageScale", "1").cell("DrawingScale", "1").shape(shape);
    let doc = DocBuilder::new().page(1, page).build();
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr());
    let fonts = Fonts::new(db_of(std::slice::from_ref(face)));
    let mut ctx = EvalCtx::new(EvalOptions { fonts: Some(fonts), ..EvalOptions::default() }, Budget::default());
    match Evaluator::new(&doc, &mut ctx).evaluate(&at) {
        Value::Number(q) => q.stored,
        other => panic!("{text:?}: {other:?}"),
    }
}

/// Each broken text is as wide as its first line with a space after it, `Customer` 0.8084 inch, and not the 0.7707 it would be with the space
/// on the last line alone. `Cust` by itself is 0.4463.
#[test]
fn a_line_break_and_a_paragraph_break_leave_the_first_line_as_wide_as_the_text_alone() {
    let mut face = SynthFont::new("Census");
    face.units_per_em = 2048;
    for (ch, advance) in [('C', 1092), ('u', 1076), ('s', 801), ('t', 686), ('o', 1080), ('m', 1636), ('e', 1019), ('r', 714), (' ', 463)] {
        face = face.advance(ch, advance);
    }
    let broken = ["Customer", "Customer\u{2028}Cust", "Customer\nCust"];
    for text in broken {
        let width = width_of(&face, text);
        assert!((width - 0.8084).abs() < 1e-4, "{text:?}: {width}");
    }
    let width = width_of(&face, "Cust");
    assert!((width - 0.4463).abs() < 1e-4, "Cust: {width}");
}

/// A shape with room for five letters, whose words stay whole or not.
fn worded() -> ShapeBuilder {
    shape("aaa bbb cccccccccc", 12.0).cell("Width", &(5.0 / 6.0 + 8.0 / 72.0).to_string())
}

/// The row `User.DiaCraftWrap`, its value a constant.
fn with_row(value: &str) -> ShapeBuilder {
    worded().row_cell("User", None, RowKey::name("DiaCraftWrap"), "Value", value)
}

/// The lines are the lines drawn, `aaa bbb` and `cccccccccc`, and the width is that of the word that stands out of the block with the space at the end of
/// the text. Without the row the word is cut: `aaa`, `bbb`, `ccccc`, `ccccc`.
#[test]
fn a_text_whose_words_stay_whole_is_measured_as_it_is_drawn() {
    assert!((lines_of(with_row("1")) - 2.0).abs() < 1e-6, "{}", lines_of(with_row("1")));
    assert!((lines_of(worded()) - 4.0).abs() < 1e-6, "{}", lines_of(worded()));
    let width = measured(with_row("1"), "TEXTWIDTH(TheText,Width)");
    assert!((width - (11.0 / 6.0 + 8.0 / 72.0 + TERM)).abs() < 1e-6, "{width}");
}

#[test]
fn a_row_that_is_not_the_number_one_measures_as_no_row() {
    for value in ["0", "2", "yes", ""] {
        assert!((lines_of(with_row(value)) - 4.0).abs() < 1e-6, "{value:?}: {}", lines_of(with_row(value)));
    }
    // An error in the row is the row's own: the text is measured as it is drawn, and does not fail with it.
    let broken = worded().row_formula("User", None, RowKey::name("DiaCraftWrap"), "Value", "1/0", "0");
    assert!((lines_of(broken) - 4.0).abs() < 1e-6);
    let worked_out = worded().row_formula("User", None, RowKey::name("DiaCraftWrap"), "Value", "2-1", "1");
    assert!((lines_of(worked_out) - 2.0).abs() < 1e-6);
}

/// The words after a bullet start at the next stop, `DefaultTabStop` steps from the text area's edge, in a measure as on the page.
#[test]
fn bul_r4_a_measure_gives_the_words_after_a_bullet_the_room_from_the_next_stop() {
    let bulleted = |step: &str| {
        shape("aaaa bbbb", 12.0).row_cell("Paragraph", None, RowKey::Ix(0), "Bullet", "1").cell("DefaultTabStop", step).cell("Width", "2")
    };
    // 2 inches less the margins is 1.889. Nine letters of 1/6 inch are 1.5: they fit after a gap of 0.25 and not after the stop at 0.5.
    let wide = lines_of(bulleted("0.5"));
    assert!((wide - 2.0).abs() < 1e-6, "{wide}");
    let narrow = lines_of(bulleted("0.25"));
    assert!((narrow - 1.0).abs() < 1e-6, "{narrow}");
}
