use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, ShapeList, Sheet, Value};

use super::*;

/// Whether the formula `source` reads a cell that makes a figure a shape's own.
fn is_own(source: &str) -> bool {
    any_reference(&diacraft_formula::parse(source).ast.unwrap(), names_an_own_cell)
}

/// A `Geometry` section of one row for each of `rows`, each cell given by its name and what it holds.
fn section(rows: &[&[(&str, Cell)]]) -> Section {
    let mut out = Section::new("Geometry", Some(0));
    for (ix, cells) in (1..).zip(rows) {
        let mut row = Row { ix: Some(ix), row_type: Some(Arc::from("LineTo")), ..Row::default() };
        for (name, cell) in *cells {
            row.cells.insert(CellName::new(name), cell.clone());
        }
        out.rows.push(Arc::new(row));
    }
    out
}

fn formula(source: &str) -> Cell {
    Cell::with_formula(source, None)
}

#[test]
fn a_place_that_reads_a_handle_the_data_or_the_text_is_a_figure_of_its_own() {
    for source in [
        "Controls.Row_1",
        "Width-Controls.Row_1*0.6",
        "Height*0.5+(controls.Row_1.Y-Height*0.5)",
        "IF(Width>1,MAX(0,User.Depth),0)",
        "-Prop.Cost.Value",
        "Scratch.X1*50%",
        "Char.Size[1]",
        "Sheet.7!Controls.Row_1",
    ] {
        assert!(is_own(source), "{source}");
    }
}

#[test]
fn a_place_that_follows_the_size_the_ends_or_another_path_is_not() {
    for source in ["Width*0.5", "0.25 in", "SQRT((EndX-BeginX)^2)", "Geometry1.X2", "Controls", "IF(FlipX,Width,0)", "Connections.X1", "TxtWidth"] {
        assert!(!is_own(source), "{source}");
    }
}

#[test]
fn the_rows_a_shape_holds_say_whether_the_figure_is_its_own_its_masters_or_another() {
    let inherited = Cell::inherited(Some(Value::from_text("1")));
    let number = Cell::constant(Value::from_text("1"));
    let handle = formula("Controls.Row_1");
    let along = formula("POINTALONGPATH(Geometry1.Path,0.5)");
    for (what, held, want) in [
        ("no cell", section(&[&[]]), Held::Nothing),
        ("results alone", section(&[&[("X", inherited.clone())], &[("X", inherited.clone()), ("Y", inherited)]]), Held::Nothing),
        ("a handle's place", section(&[&[("X", number.clone())], &[("X", number.clone()), ("Y", handle.clone())]]), Held::Own),
        ("numbers", section(&[&[("X", number.clone()), ("Y", number.clone())]]), Held::Other),
        ("a size", section(&[&[("X", formula("Width*1"))]]), Held::Other),
        ("a section drawn along the route", section(&[&[("X", along)], &[("X", handle.clone())]]), Held::Other),
        ("a cell that says no place", section(&[&[("Prompt", handle)]]), Held::Nothing),
    ] {
        assert_eq!(held_in(&held), want, "{what}");
    }
    let mut gone = section(&[&[("X", number)]]);
    gone.rows.clear();
    gone.del = true;
    assert_eq!(held_in(&gone), Held::Other, "a section taken away");
}

/// A drawing with shape 1, whose paths are `sections`, and that shape.
fn drawing(sections: Vec<Section>) -> (Document, ShapeRef) {
    let sheet = Sheet { sections: sections.into_iter().map(Arc::new).collect(), ..Sheet::default() };
    let mut doc = Document::new_blank();
    let shape = Shape { sheet: Arc::new(sheet), ..Shape::new(1) };
    crate::draw::page_mut(&mut doc, 1).unwrap().shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
    (doc, at)
}

#[test]
fn a_look_at_a_path_is_charged_for_the_rows_that_were_taken_away_too() {
    let mut taken = section(&[&[], &[], &[], &[]]);
    taken.rows = taken.rows.iter().map(|row| Arc::new(Row { del: true, ..(**row).clone() })).collect();
    let mut handle = section(&[&[("X", formula("Controls.Row_1"))]]);
    handle.ix = Some(1);
    let (doc, at) = drawing(vec![taken, handle]);
    let (reader, sheet) = (Reader::new(&doc), SheetRef::Shape(at));
    let mut figures = OwnFigures { masters: HashMap::new(), rows_left: 5 };
    assert!(figures.sheet_draws(&reader, &sheet), "the handle moves the second path");
    assert_eq!(figures.rows_left, 0, "four rows that are gone, and the one that is drawn");
    assert!(!figures.sheet_draws(&reader, &sheet), "and a call that has no row left looks at no path");
}
