//! Who is worked out again when a style or a master changes, for an instance whose own style goes before its master. Each case is held to a full evaluation.

use diacraft_calc::{Budget, Changes, CommitReport, EvalOptions, ReaderIndex, commit, commit_changed_across, recalc_all};
use diacraft_doc::{CellAddr, CellEdit, Document, Lookup, Owner, RowKey, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};

fn reads(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn the_masters_shape() -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Master(1), 0))
}

/// Style 1 is the master's, with a weight of 5 and a cap of 1, and style 2 a person's, with a weight of 7. The master's shape holds a weight of 3. The first shape has style 2 for its line, the second no
/// link. Each reads three times its weight and its cap. `saved` are the values the two hold of the weight.
fn drawing(saved: [&str; 2]) -> Document {
    let reader = |id: u32, saved: &str| {
        let row = |shape: ShapeBuilder, name, formula, value: &str| shape.row_formula("User", None, RowKey::name(name), "Value", formula, value);
        row(row(ShapeBuilder::new(id).master(1), "Weight", "LineWeight*3", saved), "Cap", "LineCap*3", "3")
    };
    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).links(Some(1), None, None).cell("LineWeight", "3"));
    DocBuilder::new()
        .style(1, StyleBuilder::new().cell("LineWeight", "5").cell("LineCap", "1"))
        .style(2, StyleBuilder::new().cell("LineWeight", "7"))
        .master(1, master)
        .page(1, PageBuilder::new().shape(reader(10, saved[0]).links(Some(2), None, None)).shape(reader(11, saved[1])))
        .build()
}

/// Writes a number to the cell `name` of `sheet` and works out what reads it.
fn write(doc: &mut Document, sheet: SheetRef, name: &str, text: &str) -> CommitReport {
    let addr = CellAddr::direct(name);
    doc.write_cell(&sheet, &addr, CellEdit::Value(Value::from_text(text)), WriteOrigin::Automation).unwrap();
    let changes = Changes { cells: vec![(sheet, addr)], ..Changes::default() };
    commit_changed_across(&mut ReaderIndex::new(), doc, &Budget::default(), EvalOptions::default(), 1, &changes)
}

fn held(doc: &Document, place: u32, name: &str) -> String {
    let shape = doc.shape(&ShapeRef::top(Owner::Page(1), place)).unwrap();
    match shape.sheet.lookup(&reads(name)) {
        Lookup::Found(cell) => cell.value.as_ref().unwrap().text().to_owned(),
        _ => panic!("shape {place} holds no {name}"),
    }
}

fn agrees_with_a_full_evaluation(doc: &Document) {
    let report = recalc_all(doc, &Budget::default());
    assert!(report.differed.is_empty() && !report.budget_exhausted, "{:?}", report.differed);
}

#[test]
fn a_change_of_the_shapes_own_style_reaches_it_though_the_master_holds_the_cell() {
    let mut doc = drawing(["21", "9"]);
    let report = write(&mut doc, SheetRef::Style(2), "LineWeight", "8");
    assert_eq!((held(&doc, 0, "Weight"), held(&doc, 1, "Weight")), ("24".to_owned(), "9".to_owned()), "{report:?}");
    assert_eq!(report.written, 1, "the one cell that reads it, once: {report:?}");
    agrees_with_a_full_evaluation(&doc);
}

/// The value the first shape holds is wrong on purpose: it reads nothing of what changed, and is not worked out.
#[test]
fn a_change_of_the_masters_cell_leaves_a_shape_whose_own_style_holds_it() {
    let mut doc = drawing(["99", "9"]);
    let report = write(&mut doc, the_masters_shape(), "LineWeight", "4");
    assert_eq!((held(&doc, 0, "Weight"), held(&doc, 1, "Weight")), ("99".to_owned(), "12".to_owned()), "{report:?}");
    assert_eq!(report.written, 1, "{report:?}");
}

/// The shape's own style says no cap, and neither does the master's shape: the style of the master's shape does.
#[test]
fn a_change_of_the_masters_style_reaches_a_shape_for_what_its_own_style_does_not_say() {
    let mut doc = drawing(["21", "9"]);
    let report = write(&mut doc, SheetRef::Style(1), "LineCap", "2");
    assert_eq!((held(&doc, 0, "Cap"), held(&doc, 1, "Cap")), ("6".to_owned(), "6".to_owned()), "{report:?}");
    assert_eq!(report.written, 2, "{report:?}");
    agrees_with_a_full_evaluation(&doc);
}

/// A shape with a formula of its own style for an inherited cell, worked out on the shape: twice the master's, whose formula is not run.
#[test]
fn an_inherited_cell_holds_what_the_formula_of_the_own_style_gives_on_the_shape() {
    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).cell("Width", "2").formula("Rounding", "Width*1", "2"));
    let shape = ShapeBuilder::new(10).master(1).links(Some(2), None, None).cell("Width", "3").inh("Rounding", Some("6"));
    let doc = DocBuilder::new()
        .style(2, StyleBuilder::new().formula("Rounding", "Width*2", "0"))
        .master(1, master)
        .page(1, PageBuilder::new().shape(shape))
        .build();
    agrees_with_a_full_evaluation(&doc);
}

/// The master works its weight out by the size of the instance, and the shape's own style says another: the shape is given no cell for it, by the whole of the drawing worked out.
#[test]
fn a_shape_is_given_no_result_of_a_masters_formula_that_its_own_style_goes_before() {
    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).cell("Width", "2").formula("LineWeight", "Width*1", "2"));
    let shape = |id: u32| ShapeBuilder::new(id).master(1).cell("Width", "3");
    let page = PageBuilder::new().shape(shape(10).links(Some(2), None, None)).shape(shape(11));
    let mut doc = DocBuilder::new().style(2, StyleBuilder::new().cell("LineWeight", "7")).master(1, master).page(1, page).build();
    let report = commit(&mut doc, &Budget::default(), EvalOptions::default());
    let held = |place: u32| {
        let shape = doc.shape(&ShapeRef::top(Owner::Page(1), place)).unwrap();
        shape.sheet.cell("LineWeight").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned())
    };
    assert_eq!((held(0), held(1).as_deref()), (None, Some("3")), "{report:?}");
}
