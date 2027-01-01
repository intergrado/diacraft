//! The rows of a list that another program wrote again. The files themselves are held by the integration tests (`io::disk::written::list_heads`).

use serde_json::json;

use super::*;
use crate::Session;

const ROOM: &str = "msvSDContainerMargin";

/// A drawing with a list box, whose master gets a margin of half a point in the file.
fn drawing() -> Document {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    s.execute("shape.drop", &json!({"master": "ui-controls.list-box", "page": 1, "x": 3.0, "y": 8.0})).unwrap();
    s.document().unwrap().clone()
}

/// The list box of the master and the one of the page.
fn lists(d: &Document) -> [ShapeRef; 2] {
    let id = d.masters.iter().find(|master| master.name_u.as_deref() == Some("List box")).unwrap().id;
    let place = d.page(1).unwrap().shapes.iter().position(|shape| shape.master == Some(id)).unwrap();
    [ShapeRef::top(Owner::Master(id), 0), ShapeRef::top(Owner::Page(1), u32::try_from(place).unwrap())]
}

/// `d` with `cell` in the row of the margin of the shape at `at`.
fn with_room(d: &Document, at: &ShapeRef, cell: Cell) -> Document {
    let mut out = d.clone();
    let sheet = Arc::make_mut(sheet_mut(&mut out, at).unwrap());
    sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(ROOM), "Value"), cell).unwrap();
    out
}

/// What the row of the margin of the master holds in a file.
fn room(with: &Document) -> Cell {
    let user = SectionKey::new("User", None);
    with.shape(&lists(with)[0]).unwrap().sheet.section(&user).unwrap().row(&RowKey::name(ROOM)).unwrap().cells.get("Value").unwrap().clone()
}

/// A program that works a formula out again writes its value with other digits.
#[test]
fn a_length_that_was_worked_out_again_goes_too() {
    let plain = drawing();
    let with = put_in(&plain, None).unwrap();
    assert!(taken_out(&with).unwrap() == plain, "as the save wrote it");
    let [master, _] = lists(&plain);
    let formula_and = |digits: &str| Cell { value: Some(Value::from_text(digits)), ..room(&with) };
    let digits = with_room(&with, &master, Cell::constant(Value::from_text("0.00694444444444444")).with_unit("IN"));
    for (what, file) in
        [("other digits", digits), ("the formula and a value on another scale", with_room(&with, &master, formula_and("0.0347222222222222")))]
    {
        assert!(taken_out(&file).unwrap() == plain, "{what}");
        assert!(put_in(&plain, Some(&file)).unwrap() == file, "{what}: the row of the file again");
    }
}

/// A person's formula that comes to our margin at the moment is theirs, in the master and in the list of the page.
#[test]
fn a_formula_that_reads_another_cell_stays_while_it_comes_to_our_word() {
    let plain = drawing();
    for at in lists(&plain) {
        let typed = with_room(&plain, &at, Cell::with_formula("Width/288", Some(Value::from_text("0.006944444"))).with_unit("IN"));
        let file = put_in(&typed, None).unwrap();
        assert!(taken_out(&file).unwrap() == typed, "{at:?}");
    }
}

/// In a drawing with a scale the value of the list on the page is another one than its master's, so the page's holds it as an inherited one.
#[test]
fn an_inherited_length_goes_with_the_row_of_the_master() {
    let plain = drawing();
    let with = put_in(&plain, None).unwrap();
    let [master, made] = lists(&plain);
    let inherited = Cell {
        formula: diacraft_doc::FormulaSlot::Inherit,
        value: Some(Value::from_text("0.0347222222222222")),
        unit: Some("IN".into()),
        ..Cell::default()
    };
    let file = with_room(&with, &made, inherited.clone());
    assert!(taken_out(&file).unwrap() == plain);
    assert!(put_in(&plain, Some(&file)).unwrap() == file, "the row of the file again");
    // A margin that the other program chose for the master is its own, and what the list inherits of it stays with it.
    let theirs = with_room(&file, &master, Cell::constant(Value::from_text("0.0277777777777778")).with_unit("IN"));
    let left = taken_out(&theirs).unwrap();
    let held = |d: &Document, at: &ShapeRef| word_of(&d.shape(at).unwrap().sheet, ROOM).map(str::to_owned);
    assert_eq!((held(&left, &master).as_deref(), held(&left, &made).as_deref()), (Some("0.0277777777777778"), Some("0.0347222222222222")));
    assert_eq!(word_of(&left.shape(&master).unwrap().sheet, DIRECTION), None, "the other rows are ours");
}
