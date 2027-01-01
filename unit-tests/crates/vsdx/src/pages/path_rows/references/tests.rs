//! The formulas that name a row of a path, after the row got another number: on the path's own shape, on others, on the page, and in a master.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Master, Page, Row, RowKey, Section, Shape, ShapeList, Sheet, Value};

use crate::pages::path_rows::path_rows;

/// A shape with a path of the rows 1, 2, 3, 5, 6, 8, and the formula of each pair of `cells` in the cell it names.
fn shape(id: u32, name: Option<&str>, cells: &[(&str, &str)]) -> Shape {
    let mut shape = Shape { name_u: name.map(Arc::from), ..Shape::new(id) };
    let mut path = Section::new("Geometry", Some(0));
    path.rows.extend([1, 2, 3, 5, 6, 8].map(|ix| Row::indexed(ix, Some("LineTo"), vec![("X", Cell::constant(Value::from_text("1")))])));
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections = vec![Arc::new(path)];
    put(sheet, cells);
    shape
}

/// A shape with no path.
fn plain(id: u32, cells: &[(&str, &str)]) -> Shape {
    let mut shape = Shape::new(id);
    put(Arc::make_mut(&mut shape.sheet), cells);
    shape
}

fn put(sheet: &mut Sheet, cells: &[(&str, &str)]) {
    for (name, source) in cells {
        sheet.cells.insert(CellName::new(name), Cell::with_formula(source, Some(Value::from_text("0.25"))));
    }
}

fn list(shapes: Vec<Shape>) -> ShapeList {
    ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect())
}

fn page(id: u32, name: &str, shapes: Vec<Shape>) -> Page {
    let mut page = Page::new(id, name);
    page.shapes = list(shapes);
    page
}

fn drawing(pages: Vec<Page>) -> Document {
    let mut doc = Document::empty();
    pages.into_iter().for_each(|page| doc.pages.push(Arc::new(page)));
    doc
}

fn formula(sheet: &Sheet, name: &str) -> String {
    let cell = sheet.cells.get(name).unwrap();
    assert_eq!(cell.value.as_ref().map(Value::text), Some("0.25"), "the value stays");
    let FormulaSlot::Local(formula) = &cell.formula else { panic!("{name} holds no formula") };
    formula.source.to_string()
}

/// What the formula `source`, in a cell of shape 9 beside the shape 5 with the path, is written as.
fn beside(source: &str) -> String {
    let inner = Shape { children: list(vec![shape(6, Some("Inside"), &[])]), ..Shape::new(4) };
    let doc = drawing(vec![
        page(1, "Plan", vec![shape(5, Some("Box"), &[]), shape(7, Some("Box"), &[]), shape(9, None, &[("Width", source)]), inner]),
        page(2, "Other", vec![shape(5, None, &[])]),
    ]);
    let out = path_rows(&doc, None).unwrap();
    formula(&out.pages.get(0).unwrap().shapes.get(2).unwrap().sheet, "Width")
}

#[test]
fn a_row_named_by_its_number_is_named_by_the_number_it_is_written_with() {
    for (source, written) in [
        ("Geometry1.X5", "Geometry1.X4"),
        ("Geometry1.X1+Geometry1.X8*2", "Geometry1.X1+Geometry1.X6*2"),
        ("Geometry1.X[6]", "Geometry1.X[5]"),
        ("geometry1.X08", "geometry1.X6"),
        ("Sheet.5!Geometry1.X5", "Sheet.5!Geometry1.X4"),
        ("Sheet.6!Geometry1.X8", "Sheet.6!Geometry1.X6"),
        ("Box!Geometry1.X6", "Box!Geometry1.X5"),
        ("Box.7!Geometry1.X6", "Box.7!Geometry1.X5"),
        ("Pages[Other]!Sheet.5!Geometry1.X5", "Pages[Other]!Sheet.5!Geometry1.X4"),
        ("IF(Geometry1.X3>0,MAX(Geometry1.X5, Sheet.7!Geometry1.X8),0)", "IF(Geometry1.X3>0,MAX(Geometry1.X4, Sheet.7!Geometry1.X6),0)"),
        ("SETF(GetRef(Geometry1.X5),1)", "SETF(GetRef(Geometry1.X4),1)"),
    ] {
        assert_eq!(beside(source), written, "{source}");
    }
}

#[test]
fn what_names_no_row_that_moves_stays() {
    for source in [
        // The section itself, a path that the shape has not, a number that no row has, and a shape that is not there.
        "Geometry1.NoFill",
        "Geometry2.X5",
        "Geometry1.X4",
        "Geometry1.X12",
        "Sheet.99!Geometry1.X5",
        // Another section, a text, and a sheet that the formula chooses when it runs.
        "Scratch.X5",
        "\"Geometry1.X5\"",
        "LISTSHEETREF()!Geometry1.X5",
        // A formula that does not read.
        "Geometry1.X5+",
    ] {
        assert_eq!(beside(source), source);
    }
}

/// Every sheet can hold such a formula: the page, a row of another section, a row of the path itself, a connector's end.
#[test]
fn the_formulas_of_every_sheet_follow() {
    let mut own = shape(5, None, &[]);
    let sheet = Arc::make_mut(&mut own.sheet);
    let named = |source: &str| Cell::with_formula(source, Some(Value::from_text("0.25")));
    let last = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(8), "X");
    sheet.set_cell(&last, named("Geometry1.X5")).unwrap();
    let scratch = CellAddr::in_row("Scratch", None, RowKey::Ix(0), "A");
    sheet.set_cell(&scratch, named("Geometry1.X6")).unwrap();
    let mut doc = drawing(vec![page(1, "Plan", vec![own, plain(9, &[("BeginX", "PNT(Sheet.5!Geometry1.X5,0)")])])]);
    put(Arc::make_mut(&mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).sheet), &[("PageScale", "Sheet.5!Geometry1.X8")]);
    let out = path_rows(&doc, None).unwrap();
    let page = out.pages.get(0).unwrap();
    let source = |addr: &CellAddr| match page.shapes.get(0).unwrap().sheet.lookup(addr) {
        diacraft_doc::Lookup::Found(Cell { formula: FormulaSlot::Local(formula), .. }) => formula.source.to_string(),
        other => panic!("{addr:?}: {other:?}"),
    };
    assert_eq!(source(&CellAddr::in_row("Geometry", Some(0), RowKey::Ix(6), "X")), "Geometry1.X4", "in the last row, which is the sixth");
    assert_eq!(source(&scratch), "Geometry1.X5");
    assert_eq!(formula(&page.shapes.get(1).unwrap().sheet, "BeginX"), "PNT(Sheet.5!Geometry1.X4,0)");
    assert_eq!(formula(&page.sheet, "PageScale"), "Sheet.5!Geometry1.X6");
}

/// A shape that holds no path of its own shows its master's: a formula on the page that names a row there follows, and so does one in the master.
#[test]
fn a_row_that_comes_from_the_master_is_followed() {
    let mut doc = drawing(vec![page(
        1,
        "Plan",
        vec![Shape { master: Some(1), ..plain(2, &[("Height", "Geometry1.X5")]) }, plain(3, &[("Width", "Sheet.2!Geometry1.X8")])],
    )]);
    doc.masters.push(Arc::new(Master {
        id: 1,
        shapes: list(vec![shape(5, None, &[("Width", "Geometry1.X6"), ("Height", "Sheet.5!Geometry1.X5")])]),
        ..Master::default()
    }));
    let out = path_rows(&doc, None).unwrap();
    let page = out.pages.get(0).unwrap();
    assert_eq!(formula(&page.shapes.get(0).unwrap().sheet, "Height"), "Geometry1.X4");
    assert_eq!(formula(&page.shapes.get(1).unwrap().sheet, "Width"), "Sheet.2!Geometry1.X6");
    let master = out.masters.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!((formula(&master.sheet, "Width"), formula(&master.sheet, "Height")), ("Geometry1.X5".to_owned(), "Sheet.5!Geometry1.X4".to_owned()));
}
