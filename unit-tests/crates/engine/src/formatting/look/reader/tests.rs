//! What one reading spends on the cells whose value is the theme's. It has no clock (an `.odg` save reads every shape of a drawing with one), so the steps are all that bounds it.

use diacraft_doc::{Cell, Owner, ShapeRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::theme::ThemeXml;

use super::super::eval_ctx;
use super::*;

/// The cells of the shape that is read. Each holds a number, 0 in the root style.
const CELLS: [&str; 6] = ["LineCap", "Rounding", "BeginArrow", "EndArrow", "ShdwPattern", "CompoundType"];

/// What the six cells of a shape read as, where each holds `formula` and the theme's marker, with the steps the formulas took and those that the answers kept by look took.
fn read(formula: &str) -> (Vec<Val>, u64, u64) {
    let shape = CELLS.iter().fold(ShapeBuilder::new(1), |shape, cell| shape.formula(cell, formula, "Themed"));
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let mut ctx = eval_ctx();
    let had = ctx.steps_left();
    let reader = Reader::new(&doc, &mut ctx);
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    let read = CELLS.iter().map(|cell| reader.val(&sheet, &CellAddr::direct(cell))).collect();
    let (left, by_look) = (reader.ev.borrow().steps_left(), reader.look_steps.get());
    (read, had - left, MAX_THEME_STEPS_PER_FRAME - by_look)
}

#[test]
fn a_long_formula_of_a_themed_cell_ends_at_the_steps_of_one_shape() {
    // A little over a million steps, and 7: a text of a thousand letters grown to a million, and each letter of that replaced.
    let thousand = "a".repeat(1_000);
    let (read, formulas, by_look) = read(&format!("LEN(SUBSTITUTE(SUBSTITUTE(\"{thousand}\",\"a\",\"{thousand}\"),\"a\",\"b\"))*0+7"));
    assert_eq!(read.iter().filter(|val| **val == Val::Num(7.0)).count(), 3, "the cells that four million steps answer: {read:?}");
    assert!(formulas <= diacraft_render::limits::MAX_THEME_STEPS_PER_SHAPE, "{formulas} steps");
    assert_eq!(by_look, 0, "no answer was the theme's own");
}

#[test]
fn an_answer_of_the_theme_itself_takes_nothing_from_the_formulas() {
    let (_, formulas, by_look) = read("THEMEVAL()");
    assert_eq!(formulas, 0);
    assert!((CELLS.len() as u64..1_000).contains(&by_look), "{by_look} steps for the theme's own answers");
}

/// A save reads every shape of a drawing with one reading, and a box that finds no steps left is written without its theme for good. The reading has fewer steps here than the page has themed
/// cells, so the theme's own answers cannot come out of them.
#[test]
fn every_box_of_a_long_page_has_the_theme_s_own_answers_from_one_reading() {
    const BOXES: u32 = 2_000;
    let page = (0..BOXES).fold(PageBuilder::new(), |page, i| {
        let schemes = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];
        let shape = schemes.iter().fold(ShapeBuilder::new(i + 1), |shape, cell| shape.cell(cell, "40"));
        let shape = shape.cell("QuickStyleLineMatrix", "2").cell("QuickStyleFillMatrix", "1");
        let cells = CELLS.iter().chain(&["LineWeight", "LineColor", "FillForegnd", "FillBkgnd"]);
        page.shape(cells.fold(shape, |shape, cell| shape.formula(cell, "THEMEVAL()", "Themed")))
    });
    let mut doc = DocBuilder::new().page(1, page).build();
    let of_no_theme = weights(&doc, 1);
    doc.themes.push(ThemeXml::default().part());
    let of_the_theme = weights(&doc, 1);
    assert_ne!(of_the_theme, of_no_theme, "the theme gives the line a weight of its own");
    let all = weights(&doc, BOXES);
    let lost = all.iter().filter(|weight| **weight != of_the_theme[0]).count();
    assert_eq!(lost, 0, "boxes of {BOXES} that have lost the theme's line");
}

/// The line weight of each of the first `n` boxes of page 1, read after the box's other themed cells, by a reading with 5,000 steps.
fn weights(doc: &Document, n: u32) -> Vec<Val> {
    let mut ctx = EvalCtx::new(EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() }, Budget::with_steps(5_000));
    let reader = Reader::new(doc, &mut ctx);
    (0..n)
        .map(|at| {
            let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), at));
            for cell in CELLS.iter().chain(&["LineColor", "FillForegnd", "FillBkgnd"]) {
                reader.val(&sheet, &CellAddr::direct(cell));
            }
            reader.val(&sheet, &CellAddr::direct("LineWeight"))
        })
        .collect()
}

/// A shape whose `LineCap` and `Rounding` take every step there is, and hold no saved value: each evaluates the last of forty cells, each of which evaluates the one before it twice, and the first
/// makes a long text.
fn endless(id: u32) -> ShapeBuilder {
    let row = |i: u32| CellAddr::in_row("User", None, RowKey::name(&format!("r{i}")), "Value");
    let held = |formula: &str| Cell::with_formula(formula, Some(Held::from_text("1")));
    let first = held("LEN(SUBSTITUTE(REPT(\"a\",100000),\"a\",\"bc\"))");
    let shape = (1..40).fold(ShapeBuilder::new(id).set(row(0), first), |shape, i| {
        shape.set(row(i), held(&format!("EVALCELL(User.r{0})+EVALCELL(User.r{0})", i - 1)))
    });
    ["LineCap", "Rounding"].iter().fold(shape, |shape, name| shape.set(CellAddr::direct(name), Cell::with_formula("EVALCELL(User.r39)", None)))
}

/// A page of a crafted shape, a shape whose line weight is a formula with no saved value that names the third, and that one.
fn crafted_and_plain() -> Document {
    let plain = ShapeBuilder::new(2).set(CellAddr::direct("LineWeight"), Cell::with_formula("Sheet.3!Width/4", None));
    DocBuilder::new().page(1, PageBuilder::new().shape(endless(1)).shape(plain).shape(ShapeBuilder::new(3).cell("Width", "1"))).build()
}

fn shape_sheet(at: u32) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), at))
}

/// A save reads a shape in several walks, and forgets its answers between two shapes of one of them: the crafted shape has the steps of one shape for all of them.
#[test]
fn a_shape_whose_formulas_never_end_takes_the_steps_of_one_shape_from_a_reading_and_the_next_is_read_whole() {
    let doc = crafted_and_plain();
    let mut ctx = eval_ctx();
    let reader = Reader::new(&doc, &mut ctx);
    let mut read = Vec::new();
    for _ in 0..2 {
        read.extend(["LineCap", "Rounding"].map(|name| reader.val(&shape_sheet(0), &CellAddr::direct(name))));
        reader.forget();
    }
    let spent = diacraft_render::UNSAVED_STEPS - reader.unsaved_left.get();
    assert!(spent <= 750_000, "{spent} steps for one shape");
    let before: Vec<Val> = ["LineCap", "Rounding"].iter().map(|name| reader.val(&shape_sheet(2), &CellAddr::direct(name))).collect();
    assert_eq!(read, [before.clone(), before].concat(), "the cells read as those of a shape that holds none");
    assert_eq!(reader.val(&shape_sheet(1), &CellAddr::direct("LineWeight")), Val::Num(0.25), "the next shape's formula is worked out");
}

/// The count of a shape's steps is kept while its cells are asked, and let go of with its answers where the steps were few: a drawing of any length has few that took many.
#[test]
fn a_reading_that_forgets_its_answers_keeps_the_counts_of_dear_shapes_alone() {
    let doc = crafted_and_plain();
    let mut ctx = eval_ctx();
    let reader = Reader::new(&doc, &mut ctx);
    reader.val(&shape_sheet(0), &CellAddr::direct("LineCap"));
    reader.val(&shape_sheet(1), &CellAddr::direct("LineWeight"));
    assert_eq!(reader.taken.borrow().len(), 2);
    reader.forget();
    assert_eq!(reader.taken.borrow().keys().cloned().collect::<Vec<_>>(), [shape_sheet(0)]);
}

/// The gallery of Quick Styles reads one shape with a reader for each tile. The first that runs out is the end for the rest.
#[test]
fn a_reader_whose_steps_ran_out_gives_none_back_to_the_command_and_one_that_did_not_gives_back_the_rest() {
    let doc = crafted_and_plain();
    let budget = UnsavedBudget::new(diacraft_render::UNSAVED_STEPS);
    let read = |at: u32, name: &str| {
        let mut ctx = eval_ctx();
        Reader::lending(&doc, &mut ctx, &budget).val(&shape_sheet(at), &CellAddr::direct(name));
        budget.left()
    };
    let left = read(1, "LineWeight");
    assert!((diacraft_render::UNSAVED_STEPS - 1_000..diacraft_render::UNSAVED_STEPS).contains(&left), "{left} steps left after a short formula");
    assert_eq!(read(0, "LineCap"), 0);
}
