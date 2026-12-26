//! A measure reads the text of a master as the picture draws it: a field whose value follows a call that answers
//! for the shape shows the shape's own answer, so that a box sized by its measure is as wide as the text it shows.

use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Value};
use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef, TextPart, Value as Held};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use crate::probe_addr;

/// The text the field shows on the day of the drawing's last save, and the one the master saved.
const DRAWN: &str = "wwwwwwwwwwwwwwwwwwww";
const SAVED: &str = "i";

/// The row cell `cell` of field 0.
fn field(cell: &str) -> CellAddr {
    CellAddr::in_row("Field", None, RowKey::Ix(0), cell)
}

/// A drawing last saved on 2030-04-05: instance 0 of a master whose field reads `formula` and caches `cached`, beside shape 1 with the text of its own `own`; each shape's `User.Probe` is
/// the width of its text.
fn drawing(formula: &str, cached: &str, own: &str) -> Document {
    let probe = |shape: ShapeBuilder| shape.row_formula("User", None, RowKey::name("Probe"), "Value", "TEXTWIDTH(TheText)", "0");
    let master = ShapeBuilder::new(6)
        .text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from(cached) }])
        .set(field("Value"), Cell::with_formula(formula, Some(Held::from_text(cached))).with_unit("STR"))
        .set(field("Format"), Cell::constant(Held::from_text("@")).with_unit("STR"));
    let page = PageBuilder::new()
        .shape(probe(ShapeBuilder::new(10).master(1)))
        .shape(probe(ShapeBuilder::new(11).text_parts(vec![TextPart::Chars(Arc::from(own))])));
    let mut doc = DocBuilder::new().master(1, MasterBuilder::new().shape(master)).page(1, page).build();
    Arc::make_mut(&mut doc.props).modified = Some(Arc::from("2030-04-05T12:00:00Z"));
    doc
}

/// The width that `User.Probe` of shape `at` of page 1 measures, and whether the measure met a loop.
fn width(doc: &Document, at: u32) -> (f64, u64, bool) {
    let address = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), at)), probe_addr());
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    let mut ev = Evaluator::new(doc, &mut ctx);
    let width = match ev.evaluate(&address) {
        Value::Number(q) => q.stored,
        other => panic!("not a number: {other:?}"),
    };
    (width, ev.stats().cycles, ev.exhausted())
}

#[test]
fn the_width_of_an_inherited_text_follows_the_worked_value() {
    let formula = format!("IF(YEAR(DOCLASTSAVE())>2025,\"{DRAWN}\",\"{SAVED}\")");
    let doc = drawing(&formula, SAVED, DRAWN);
    let (inherited, _, _) = width(&doc, 0);
    let (own, _, _) = width(&doc, 1);
    assert!((inherited - own).abs() < 1e-9, "as wide as the text the picture draws: {inherited} against {own}");
}

#[test]
fn a_field_that_reads_the_measure_of_its_own_text_ends_in_a_loop_and_the_measure_takes_the_saved_text() {
    let doc = drawing("IF(YEAR(DOCLASTSAVE())>2025,TEXTWIDTH(TheText),0)", SAVED, SAVED);
    let (measured, cycles, exhausted) = width(&doc, 0);
    assert!(cycles >= 1 && !exhausted, "the loop is met and ends: {cycles} cycles, exhausted {exhausted}");
    assert!(measured.is_finite() && measured > 0.0, "{measured}");
}
