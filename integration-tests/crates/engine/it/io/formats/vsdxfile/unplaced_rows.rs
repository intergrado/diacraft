//! A row of a `.vsdx` file's list of connections for an end that no formula places glues nothing: the end stays where it is, and the row stays in the file.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::json;

use crate::draw::connect::connectors::connect_walkglue::page_part;
use crate::draw::connect::connectors::connect_whole::reopened;
use crate::run;
use crate::support::native_common::Dir;

/// The formula of an end on the one connection point of shape `to`.
fn glued_to(to: u32) -> String {
    format!("PAR(PNT(Sheet.{to}!Connections.X1,Sheet.{to}!Connections.Y1))")
}

/// A box of 2 by 1 inches with its pin at (`x`, `y`) and one connection point, on its right.
fn pointed_box(x: f64, y: f64) -> String {
    format!(
        r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Section N="Connection"><Row IX="0"><Cell N="X" V="2" F="Width"/><Cell N="Y" V="0.5" F="Height*0.5"/></Row></Section>"#
    )
}

/// The cells of a connector from `begin` to `end`, its end cells `formulas` where they are given.
fn line_cells(begin: (f64, f64), end: (f64, f64), formulas: (Option<String>, Option<String>)) -> String {
    let at = |name: &str, value: f64, formula: &Option<String>| match formula {
        Some(formula) => format!(r#"<Cell N="{name}" V="{value}" F="{formula}"/>"#),
        None => format!(r#"<Cell N="{name}" V="{value}"/>"#),
    };
    format!(
        r#"{}{}{}{}<Cell N="PinX" V="5" F="(BeginX+EndX)/2"/><Cell N="PinY" V="2" F="(BeginY+EndY)/2"/><Cell N="Width" V="4" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/><Cell N="ObjType" V="2"/>"#,
        at("BeginX", begin.0, &formulas.0),
        at("BeginY", begin.1, &formulas.0),
        at("EndX", end.0, &formulas.1),
        at("EndY", end.1, &formulas.1),
    )
}

/// The row of the end `cell` of line `from`, to the connection point of shape `to`.
fn row(from: u32, cell: &str, to: u32) -> String {
    let part = if cell == "BeginX" { 9 } else { 12 };
    format!(r#"<Connect FromSheet="{from}" FromCell="{cell}" FromPart="{part}" ToSheet="{to}" ToCell="Connections.X1" ToPart="100"/>"#)
}

/// Boxes 1, 2 and 6, line 3 whose begin a formula glues to box 6 and whose end only its row names on box 2, and line 4 that only its rows name on boxes 1 and 2.
fn drawing() -> Vec<u8> {
    let shapes = [
        shape(1, &pointed_box(2.0, 2.0)),
        shape(2, &pointed_box(8.0, 2.0)),
        shape(6, &pointed_box(2.0, 6.0)),
        shape(3, &line_cells((3.0, 6.0), (7.0, 2.0), (Some(glued_to(6)), None))),
        shape(4, &line_cells((3.0, 2.0), (7.0, 2.0), (None, None))),
    ]
    .concat();
    let rows = [row(3, "BeginX", 6), row(3, "EndX", 2), row(4, "BeginX", 1), row(4, "EndX", 2)].concat();
    VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shapes).connects(&rows)).build()
}

fn document(s: &Session) -> &Document {
    s.document().unwrap()
}

/// What the cell `name` of shape `id` of page 1 holds.
fn number(d: &Document, id: u32, name: &str) -> f64 {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(d).resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap()
}

fn opened(dir: &Dir, bytes: &[u8]) -> Session {
    let path = dir.path("rows.vsdx");
    std::fs::write(&path, bytes).unwrap();
    reopened(&path)
}

/// The shapes of each row of page 1 that the drawing has, and the cell of its end.
fn rows_of(s: &Session) -> Vec<(u32, String, u32)> {
    let page = document(s).page(1).unwrap();
    page.connects.iter().map(|c| (c.from_sheet, c.from_cell.as_deref().unwrap_or_default().to_owned(), c.to_sheet)).collect()
}

/// The `Connects` element of page 1 as `bytes` hold it.
fn listed(bytes: &[u8]) -> String {
    let xml = page_part(bytes);
    let start = xml.find("<Connects>").expect("the page has a list");
    xml[start..start + xml[start..].find("</Connects>").unwrap()].to_owned()
}

fn saved(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    std::fs::read(path).unwrap()
}

#[test]
fn a_row_with_no_formula_glues_no_end_and_stays_in_the_file() {
    let dir = Dir::new();
    let file = drawing();
    let mut s = opened(&dir, &file);
    assert_eq!(rows_of(&s), [(3, "BeginX".to_owned(), 6)]);
    assert_eq!(page_part(&saved(&mut s, &dir, "same.vsdx")), page_part(&file), "a save with no edit writes the file's own bytes");

    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0, "dy": 3}));
    for line in [3, 4] {
        assert_eq!((number(document(&s), line, "EndX"), number(document(&s), line, "EndY")), (7.0, 2.0), "line {line} stays");
    }
    let moved = saved(&mut s, &dir, "moved.vsdx");
    assert_eq!(listed(&moved), listed(&file), "every row is written back in its place");
    assert_eq!(rows_of(&reopened(&dir.path("moved.vsdx"))), [(3, "BeginX".to_owned(), 6)]);
}

#[test]
fn a_shape_that_goes_takes_the_rows_that_name_it() {
    let dir = Dir::new();
    let mut s = opened(&dir, &drawing());
    run(&mut s, "shape.delete", json!({"ids": [2]}));
    let after = listed(&saved(&mut s, &dir, "gone.vsdx"));
    assert!(!after.contains(r#"ToSheet="2""#), "{after}");
    assert!(after.contains(r#"<Connect FromSheet="4" FromCell="BeginX" "#), "{after}");
}

#[test]
fn an_end_that_is_glued_by_hand_has_one_row_again() {
    let dir = Dir::new();
    let mut s = opened(&dir, &drawing());
    run(&mut s, "connector.reconnect", json!({"id": 3, "end": "end", "target": {"id": 1, "point": 0}}));
    let after = listed(&saved(&mut s, &dir, "glued.vsdx"));
    assert_eq!(after.matches(r#"FromSheet="3" FromCell="EndX""#).count(), 1, "{after}");
    assert!(!after.contains(r#"FromSheet="3" FromCell="EndX" FromPart="12" ToSheet="2""#), "{after}");
    assert_eq!(after.matches(r#"FromSheet="4""#).count(), 2, "{after}");
}

#[test]
fn a_member_that_its_master_glues_by_formula_stays_glued() {
    let member_line = line_cells((3.0, 2.0), (7.0, 2.0), (Some(glued_to(6)), None));
    let inside = [shape(6, &pointed_box(2.0, 2.0)), shape(7, &member_line)].concat();
    let group = r#"<Cell N="PinX" V="5"/><Cell N="PinY" V="2"/><Cell N="Width" V="8"/><Cell N="Height" V="2"/>"#;
    let master = shape_with(5, r#" Type="Group""#, &format!("{group}<Shapes>{inside}</Shapes>"));
    let members = [shape_with(11, r#" MasterShape="6""#, ""), shape_with(12, r#" MasterShape="7""#, "")].concat();
    let instance = shape_with(10, r#" Type="Group" Master="4""#, &format!("{group}<Shapes>{members}</Shapes>"));
    let file = VsdxBuilder::new()
        .master(MasterSpec::new(4, "Pair").shapes(&master))
        .page(PageSpec::new(1, "Page-1").shapes(&instance).connects(&row(12, "BeginX", 11)))
        .build();
    let s = opened(&Dir::new(), &file);
    assert_eq!(rows_of(&s), [(12, "BeginX".to_owned(), 11)]);
}
