//! The words after a bullet: the page draws them at the next stop, and `TEXTHEIGHT` counts the lines that are drawn.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Fonts, Value};
use diacraft_doc::{CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::Renderer;

use crate::lettering::text::text_font_zero::Runs;
use crate::support::*;

/// One face, `Em`, with every printable ASCII character and the mark of bullet 1, each an em wide.
fn faces() -> FontDb {
    let mut db = FontDb::empty();
    assert_eq!(db.add_font_data(SynthFont::new("Em").ascii(1000).chars("\u{2022}", 1000).build()).added, 1);
    db
}

/// A box 1.9 inches wide with margins of 0, showing `aaaa bbbb` at 12 pt (a letter 1/6 inch wide) behind a bullet, with `DefaultTabStop` `step`.
fn bulleted(step: &str) -> Document {
    let shape = rect(1, 1.0, 1.0, 1.9, 1.0)
        .cell("DefaultTabStop", step)
        .row_cell("Character", None, RowKey::Ix(0), "Font", "Em")
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.1666666666666667")
        .row_cell("Paragraph", None, RowKey::Ix(0), "Bullet", "1")
        .row_cell("Paragraph", None, RowKey::Ix(0), "HorzAlign", "0")
        .row_formula("User", None, RowKey::name("High"), "Value", "TEXTHEIGHT(TheText,Width)", "0")
        .text("aaaa bbbb");
    base().page(1, page(4.0, 4.0).shape(shape)).build()
}

/// The left edge of every glyph of the words, from the block's left, and the height that `TEXTHEIGHT` gives. The bullet's glyph is not handed to the target.
fn drawn_and_measured(step: &str) -> (Vec<f64>, f64) {
    let doc = bulleted(step);
    let mut drawn = Runs::default();
    Renderer::with_fonts(faces()).draw_onto(&doc, 1, &mut drawn);
    let high = CellAddr::in_row("User", None, RowKey::name("High"), "Value");
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), high);
    let mut ctx = EvalCtx::new(EvalOptions { fonts: Some(Fonts::new(faces())), ..EvalOptions::default() }, Budget::default());
    let Value::Number(height) = Evaluator::new(&doc, &mut ctx).evaluate(&at) else { panic!("the measure gives no number") };
    (drawn.1, height.stored)
}

#[test]
fn bul_r4_the_words_after_a_bullet_are_drawn_from_the_next_stop_and_measured_so() {
    // The bullet stands at the block's left, so the words start one step on. A step of 0.5 leaves no room for nine letters on the first line.
    for (step, start, lines) in [("0.5", 0.5, 2.0), ("0.25", 0.25, 1.0), ("0.3", 0.3, 1.0)] {
        let (xs, height) = drawn_and_measured(step);
        assert!((xs[0] - start).abs() < 1e-9, "step {step}: {xs:?}");
        // Lines of 0.2 inch (`SpLine` -1.2, the default) and the small term of a measure.
        let counted = (height - 0.000_05) / 0.2;
        assert!((counted - lines).abs() < 1e-6, "step {step}: {height}");
    }
}
