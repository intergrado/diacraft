//! What an Update of a master window does to the cells that the shapes of the master keep in rows of sections (Character, Geometry, Shape Data, User): the shapes on the pages keep the
//! saved value of an inherited cell, so an Update gives them the new value, takes out the rows the master lost and leaves every value a shape holds of its own.
//!
//! Each test names the wrong result it catches.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::master_window::master_window::glue_of;
use crate::sheetview::sheet_cross_pages::session_of;
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The corners of the outline of the master: `MoveTo` (0, 0), then `LineTo` (2, 0), (2, 1) and (0, 0).
const CORNERS: [(u32, &str, &str, &str); 4] = [(1, "MoveTo", "0", "0"), (2, "LineTo", "2", "0"), (3, "LineTo", "2", "1"), (4, "LineTo", "0", "0")];

/// The master "Card" (ID 1): one shape, 2 by 1, with a text size, an outline, a Shape Data row "Cost" and a second one, "Gone", and a User section.
fn card_master() -> MasterBuilder {
    let mut shape = ShapeBuilder::new(1).cell("Width", "2").cell("Height", "1").cell("PinX", "1").cell("PinY", "0.5");
    shape = shape.row_cell("Character", None, RowKey::Ix(0), "Size", "0.1666666666666667");
    for (ix, kind, x, y) in CORNERS {
        shape = shape.row_type("Geometry", Some(0), RowKey::Ix(ix), kind).row_cell("Geometry", Some(0), RowKey::Ix(ix), "X", x).row_cell(
            "Geometry",
            Some(0),
            RowKey::Ix(ix),
            "Y",
            y,
        );
    }
    for (row, value) in [("Cost", "10"), ("Gone", "7")] {
        shape = shape.row_cell("Property", None, RowKey::name(row), "Value", value);
    }
    shape = shape.row_cell("User", None, RowKey::name("Note"), "Value", "3");
    MasterBuilder::new().name("Card").shape(shape)
}

/// An instance of Card that keeps the saved value of every cell of the rows, as a file does.
fn inherited(id: u32, x: &str) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id).master(1).cell("PinX", x).cell("PinY", "5");
    shape = shape.row_inh("Character", None, RowKey::Ix(0), "Size", Some("0.1666666666666667"));
    for (ix, _, x, y) in CORNERS {
        shape = shape.row_inh("Geometry", Some(0), RowKey::Ix(ix), "X", Some(x)).row_inh("Geometry", Some(0), RowKey::Ix(ix), "Y", Some(y));
    }
    for (row, value) in [("Cost", "10"), ("Gone", "7")] {
        shape = shape.row_inh("Property", None, RowKey::name(row), "Value", Some(value));
    }
    shape.row_inh("User", None, RowKey::name("Note"), "Value", Some("3"))
}

/// An instance that holds its own text size, its own second corner, and its own values of both Shape Data rows.
fn own(id: u32, x: &str) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .master(1)
        .cell("PinX", x)
        .cell("PinY", "5")
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.5")
        .row_cell("Geometry", Some(0), RowKey::Ix(2), "X", "1.75")
        .row_cell("Property", None, RowKey::name("Cost"), "Value", "99")
        .row_cell("Property", None, RowKey::name("Gone"), "Value", "88")
        .row_cell("User", None, RowKey::name("Mine"), "Value", "4")
}

/// A drawing with Card, instance 10 that inherits everything and instance 11 that holds values of its own.
fn drawing() -> Session {
    let page = PageBuilder::new().shape(inherited(10, "3")).shape(own(11, "6"));
    session_of(DocBuilder::new().master(1, card_master()).page(1, page).build())
}

fn size() -> CellAddr {
    CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")
}

fn corner(ix: u32, cell: &str) -> CellAddr {
    CellAddr::in_row("Geometry", Some(0), RowKey::Ix(ix), cell)
}

fn data(row: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(row), "Value")
}

/// The number the shape `id` of page 1 reads in the cell at `addr`.
fn read(d: &Document, id: u32, addr: &CellAddr) -> f64 {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(d)
        .resolve(&sheet, addr)
        .and_then(|found| found.value.cell?.value.as_ref()?.number())
        .unwrap_or_else(|| panic!("shape {id} {addr:?}"))
}

/// The keys of the rows the shape `id` of page 1 has in a section.
fn rows(d: &Document, id: u32, section: &str, ix: Option<u32>) -> Vec<RowKey> {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let found = Resolver::new(d).effective_rows(&sheet, &SectionKey::new(section, ix)).unwrap_or_default();
    found.into_iter().map(|row| row.key).collect()
}

/// Sets a cell of the master's shape in its window.
fn set(s: &mut Session, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": cell, "formula": formula}));
}

/// `master.edit`, then `edit` in the window, then Update.
fn update_with(s: &mut Session, edit: impl FnOnce(&mut Session)) {
    run(s, "master.edit", json!({"master": "Card"}));
    edit(s);
    run(s, "master.close", json!({"update": true}));
    assert_eq!(check_session(s), Ok(()));
}

/// Catches an Update that leaves the instances with the text size they kept from the master, and one that replaces the size a shape holds of its own.
#[test]
fn an_update_gives_the_instances_the_new_text_size() {
    let mut s = drawing();
    update_with(&mut s, |s| set(s, "Char.Size", "24 pt"));
    let d = doc(&s);
    assert!((read(d, 10, &size()) - 24.0 / 72.0).abs() < 1e-9, "the instance reads the new size: {}", read(d, 10, &size()));
    assert_eq!(read(d, 11, &size()), 0.5, "the size a shape holds of its own stays");
}

/// Catches an Update that leaves the instances with the outline they kept from the master, and one that replaces a corner a shape holds of its own.
#[test]
fn an_update_gives_the_instances_the_new_geometry_point() {
    let mut s = drawing();
    update_with(&mut s, |s| {
        set(s, "Geometry1.X2", "1.5");
        set(s, "Geometry1.X3", "Width*0.75");
    });
    let d = doc(&s);
    assert_eq!(read(d, 10, &corner(2, "X")), 1.5, "the instance reads the new corner");
    assert_eq!(read(d, 10, &corner(3, "X")), 1.5, "and the corner that has a formula now");
    assert_eq!(read(d, 11, &corner(2, "X")), 1.75, "the corner a shape holds of its own stays");
}

/// Catches an Update that leaves the instances with the Shape Data value they kept from the master, and one that replaces a value a shape holds of its own.
#[test]
fn an_update_gives_the_instances_the_new_shape_data_value() {
    let mut s = drawing();
    update_with(&mut s, |s| set(s, "Prop.Cost.Value", "25"));
    let d = doc(&s);
    assert_eq!(read(d, 10, &data("Cost")), 25.0, "the instance reads the new value");
    assert_eq!(read(d, 11, &data("Cost")), 99.0, "the value a shape holds of its own stays");
}

/// A row put in the middle of the outline moves the rows after it up by one. Catches an Update that leaves an instance with the old corners under the numbers of the new ones.
#[test]
fn an_update_gives_the_instances_a_row_the_window_put_in_the_outline() {
    let mut s = drawing();
    update_with(&mut s, |s| {
        run(s, "sheet.add_row", json!({"id": 1, "page": 1, "section": "Geometry1", "before": 3}));
        set(s, "Geometry1.X3", "1.25");
        set(s, "Geometry1.Y3", "0.75");
    });
    let d = doc(&s);
    assert_eq!(rows(d, 10, "Geometry", Some(0)), (1..=5).map(RowKey::Ix).collect::<Vec<_>>());
    let xs: Vec<f64> = (1..=5).map(|ix| read(d, 10, &corner(ix, "X"))).collect();
    let ys: Vec<f64> = (1..=5).map(|ix| read(d, 10, &corner(ix, "Y"))).collect();
    assert_eq!((xs, ys), (vec![0.0, 2.0, 1.25, 2.0, 0.0], vec![0.0, 0.0, 0.75, 1.0, 0.0]), "the outline of the master, row by row");
}

/// Catches an Update that leaves a row on the instances that the master no longer has, or takes a row a shape holds a value in.
#[test]
fn an_update_takes_the_rows_the_window_deleted_off_the_instances() {
    let mut s = drawing();
    update_with(&mut s, |s| {
        run(s, "sheet.delete_row", json!({"id": 1, "page": 1, "section": "Geometry1", "row": 3}));
        run(s, "sheet.delete_row", json!({"id": 1, "page": 1, "section": "Prop", "row": "Gone"}));
        run(s, "sheet.delete_section", json!({"id": 1, "page": 1, "section": "User"}));
    });
    let d = doc(&s);
    assert_eq!(rows(d, 10, "Geometry", Some(0)), (1..=3).map(RowKey::Ix).collect::<Vec<_>>(), "the corner that went");
    assert_eq!(read(d, 10, &corner(3, "X")), 0.0, "the row that moved up reads what the master holds now");
    assert_eq!(rows(d, 10, "Property", None), [RowKey::name("Cost")], "the Shape Data row that went");
    assert_eq!(rows(d, 11, "Property", None), [RowKey::name("Cost"), RowKey::name("Gone")], "a shape keeps a row it holds a value in");
    assert_eq!(read(d, 11, &data("Gone")), 88.0);
    assert!(rows(d, 10, "User", None).is_empty(), "the section that went: {:?}", rows(d, 10, "User", None));
    assert_eq!(rows(d, 11, "User", None), [RowKey::name("Mine")], "a shape keeps a section it holds a value in, without the row of the master's");
}

/// An instance that keeps the saved values of the connection points follows the master as one that holds none does. Catches a connector left on the number of a point that is gone, or of
/// another point, because the instance seemed to have connection points of its own.
#[test]
fn an_update_moves_the_glue_on_an_instance_that_kept_the_saved_values_of_its_points() {
    let points = [(0, "0", "0.5"), (1, "1", "1"), (2, "2", "0.5")];
    let mut shape = ShapeBuilder::new(1)
        .cell_u("Width", "2", "IN")
        .cell_u("Height", "1", "IN")
        .cell_u("PinX", "1", "IN")
        .cell_u("PinY", "0.5", "IN")
        .cell_u("LocPinX", "1", "IN")
        .cell_u("LocPinY", "0.5", "IN");
    let mut ten = ShapeBuilder::new(10).master(1).cell_u("PinX", "3", "IN").cell_u("PinY", "4", "IN");
    for (ix, x, y) in points {
        shape = shape.row_cell("Connection", None, RowKey::Ix(ix), "X", x).row_cell("Connection", None, RowKey::Ix(ix), "Y", y);
        ten = ten.row_inh("Connection", None, RowKey::Ix(ix), "X", Some(x)).row_inh("Connection", None, RowKey::Ix(ix), "Y", Some(y));
    }
    let eleven = ShapeBuilder::new(11).master(1).cell_u("PinX", "9", "IN").cell_u("PinY", "4", "IN");
    let master = MasterBuilder::new().name("Card").shape(shape);
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(ten).shape(eleven)).build());
    let top = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 10, "point": 1}, "to": {"id": 11, "point": 0}})));
    let right = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 10, "point": 2}, "to": {"id": 11, "point": 0}})));
    update_with(&mut s, |s| {
        run(s, "sheet.delete_row", json!({"id": 1, "page": 1, "section": "Connection", "row": 2}));
    });
    assert_eq!(rows(doc(&s), 10, "Connection", None), [RowKey::Ix(0), RowKey::Ix(1)], "the point that went");
    assert_eq!(glue_of(&s, top), Some((10, 3, "PinX".to_owned())), "the end whose point went is glued to the whole shape");
    assert_eq!(glue_of(&s, right), Some((10, 101, "Connections.X2".to_owned())), "the end on the point that moved up names its new row");
}

/// Catches an Update of a section cell that is more than one step, or that undo does not take back.
#[test]
fn an_update_of_section_cells_is_one_step_that_undo_takes_back() {
    let mut s = drawing();
    let before = snapshot(&s);
    update_with(&mut s, |s| {
        set(s, "Geometry1.X2", "1.5");
        set(s, "Prop.Cost.Value", "25");
    });
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one step");
    run(&mut s, "edit.undo", json!({}));
    let d = doc(&s);
    assert_eq!((read(d, 10, &corner(2, "X")), read(d, 10, &data("Cost"))), (2.0, 10.0), "undo gives the old values back");
}

/// Catches a saved file that holds the values the instances had before the Update.
#[test]
fn a_vsdx_saved_after_the_update_holds_the_new_values() {
    let mut s = drawing();
    update_with(&mut s, |s| {
        set(s, "Char.Size", "24 pt");
        set(s, "Geometry1.X2", "1.5");
        set(s, "Prop.Cost.Value", "25");
    });
    let dir = Dir::new();
    let path = dir.path("card.vsdx");
    let _saved: Value = run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = blank_session();
    run(&mut back, "file.open", json!({"path": path}));
    let d = doc(&back);
    assert!((read(d, 10, &size()) - 24.0 / 72.0).abs() < 1e-9);
    assert_eq!((read(d, 10, &corner(2, "X")), read(d, 10, &data("Cost"))), (1.5, 25.0));
}
