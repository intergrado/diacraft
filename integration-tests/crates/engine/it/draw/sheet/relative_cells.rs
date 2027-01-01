//! The cells of a `Geometry` row that are **shares of the shape's size** are plain numbers in the ShapeSheet: `X` and `Y` of `RelMoveTo`, `RelLineTo`, `RelCubBezTo`,
//! `RelQuadBezTo` and `RelEllipticalArcTo`, `A` and `B` of the last three and `C` and `D` of `RelCubBezTo`.
//! A share has no unit: it shows as `0.3333` and not as inches, a number typed into it is that number, and a formula that reads it reads the same
//! number. The elliptical rows' `C` (an angle) and `D` (a ratio) are no shares, and `LineTo` and the other absolute rows hold lengths.
//!
//! The drawing has a shape 3 by 2 inches whose path has one row of each kind.

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, SheetRef, Value as Held};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::support::odg_build::{Dir, open_bytes_in};
use crate::{blank_session, run};

/// A third and two thirds as a file holds them.
const THIRD: &str = "0.3333333333";
const TWO_THIRDS: &str = "0.6666666667";

fn session_of(doc: Document) -> Session {
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

fn one_shape(shape: ShapeBuilder) -> Session {
    session_of(DocBuilder::new().page(1, PageBuilder::new().name("Page-1").shape(shape)).build())
}

/// The shape `id` 3 by 2 inches, with no path yet.
fn boxed(id: u32) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id);
    for (name, value) in [("PinX", "4"), ("PinY", "4"), ("Width", "3"), ("Height", "2"), ("LocPinX", "1.5"), ("LocPinY", "1")] {
        shape = shape.cell(name, value);
    }
    shape
}

/// Adds the row `ix` of type `row_type` to the section `Geometry1`, with these cells.
fn row(shape: ShapeBuilder, ix: u32, row_type: &str, cells: &[(&str, &str)]) -> ShapeBuilder {
    let mut shape = shape.row_type("Geometry", Some(0), RowKey::Ix(ix), row_type);
    for (name, value) in cells {
        shape = shape.row_cell("Geometry", Some(0), RowKey::Ix(ix), name, value);
    }
    shape
}

/// A path with one row of each relative type, the line row the file holds, and the elliptical arc both ways.
fn wedge(shape: ShapeBuilder) -> ShapeBuilder {
    let shape = row(shape, 1, "RelMoveTo", &[("X", "0"), ("Y", "0")]);
    let shape = row(shape, 2, "RelLineTo", &[("X", THIRD), ("Y", TWO_THIRDS)]);
    let shape = row(shape, 3, "LineTo", &[("X", "1"), ("Y", "2")]);
    let shape = row(shape, 4, "RelCubBezTo", &[("X", THIRD), ("Y", "0.25"), ("A", THIRD), ("B", "0.25"), ("C", "0.75"), ("D", "0.125")]);
    let shape = row(shape, 5, "RelQuadBezTo", &[("X", THIRD), ("Y", "0.25"), ("A", THIRD), ("B", "0.25")]);
    let angle = |ix| CellAddr::in_row("Geometry", Some(0), RowKey::Ix(ix), "C");
    let turned = || Cell::constant(Held::from_text("0.5")).with_unit("DA");
    let shape = row(shape, 6, "RelEllipticalArcTo", &[("X", THIRD), ("Y", "0.25"), ("A", THIRD), ("B", "0.25"), ("D", "2")]).set(angle(6), turned());
    row(shape, 7, "EllipticalArcTo", &[("X", "1"), ("Y", "1"), ("A", "0.5"), ("B", "0.5"), ("D", "2")]).set(angle(7), turned())
}

/// `sheet.cell` of the cell `name` of the shape `id`.
fn cell(s: &mut Session, id: u32, name: &str) -> Value {
    run(s, "sheet.cell", json!({"id": id, "cell": name}))
}

/// The cell shows as the share `shown` in the Values view, `literal` in the Formulas view, and in no unit.
fn assert_share(s: &mut Session, id: u32, name: &str, shown: &str, literal: &str) {
    let c = cell(s, id, name);
    assert_eq!((c["shown"].as_str(), c["formula"].as_str(), c["unit"].clone()), (Some(shown), Some(literal), Value::Null), "{name}: {c}");
}

/// The cell shows as a length, `shown`.
fn assert_length(s: &mut Session, id: u32, name: &str, shown: &str) {
    let c = cell(s, id, name);
    assert_eq!((c["shown"].as_str(), c["unit"].as_str()), (Some(shown), Some("IN")), "{name}: {c}");
}

/// Every share of [`wedge`], and the cells beside them that are no shares.
fn assert_wedge(s: &mut Session, id: u32) {
    assert_share(s, id, "Geometry1.X2", "0.3333", "0.3333");
    assert_share(s, id, "Geometry1.Y2", "0.6667", "0.6667");
    for row in [4, 5, 6] {
        assert_share(s, id, &format!("Geometry1.X{row}"), "0.3333", "0.3333");
        assert_share(s, id, &format!("Geometry1.Y{row}"), "0.2500", "0.25");
        assert_share(s, id, &format!("Geometry1.A{row}"), "0.3333", "0.3333");
        assert_share(s, id, &format!("Geometry1.B{row}"), "0.2500", "0.25");
    }
    assert_share(s, id, "Geometry1.C4", "0.7500", "0.75");
    assert_share(s, id, "Geometry1.D4", "0.1250", "0.125");
    // The elliptical arc's angle and ratio are the same on a relative row as on an absolute one.
    for name in ["C", "D"] {
        let (rel, abs) = (cell(s, id, &format!("Geometry1.{name}6")), cell(s, id, &format!("Geometry1.{name}7")));
        assert_eq!((&rel["shown"], &rel["unit"]), (&abs["shown"], &abs["unit"]), "{name}: {rel} against {abs}");
    }
    assert_length(s, id, "Geometry1.X3", "1.0000 in");
    assert_length(s, id, "Geometry1.Y3", "2.0000 in");
    assert_length(s, id, "Geometry1.X7", "1.0000 in");
    assert_length(s, id, "Geometry1.A7", "0.5000 in");
}

/// The cell (value and unit) the model holds at `addr` of the shape, through inheritance.
fn held(s: &Session, id: u32, addr: &CellAddr) -> Cell {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(doc).resolve(&sheet, addr).unwrap().value.cell.unwrap().clone()
}

/// `Geometry1.X2`.
fn x2() -> CellAddr {
    CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), "X")
}

fn set(s: &mut Session, id: u32, name: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": name, "formula": formula}));
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The length of the first path, as a formula reads it.
fn path_length(s: &mut Session, id: u32) -> f64 {
    let made = run(s, "sheet.evaluate", json!({"id": id, "formula": "PATHLENGTH(Geometry1.Path)"}));
    made["value"].as_f64().unwrap_or_else(|| panic!("{made}"))
}

#[test]
fn the_shares_of_a_dropped_masters_relative_rows_show_as_plain_numbers_and_the_lengths_stay_lengths() {
    let master = MasterBuilder::new().named("Wedge", "Wedge").shape(wedge(boxed(5)));
    let page = PageBuilder::new().name("Page-1").cell("PageWidth", "11").cell("PageHeight", "8.5");
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, page).build());
    let made = run(&mut s, "shape.drop", json!({"master": "Wedge", "stencil": "document", "page": 1, "x": 4.0, "y": 4.0}));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    assert_wedge(&mut s, id);
    // What the answer says of the cell: its kind, and the default it would read.
    let x = cell(&mut s, id, "Geometry1.X2");
    assert_eq!((x["kind"].as_str(), x["default"]["shown"].as_str()), (Some("scalar"), Some("0")), "{x}");
    let length = cell(&mut s, id, "Geometry1.X3");
    assert_eq!(length["kind"], "length", "{length}");
}

#[test]
fn the_shares_of_relative_rows_read_from_a_vsdx_show_as_plain_numbers() {
    let cells = |all: &[(&str, &str)]| all.iter().map(|(n, v)| format!(r#"<Cell N="{n}" V="{v}"/>"#)).collect::<Vec<_>>().concat();
    let one = |ty: &str, ix: u32, all: &[(&str, &str)]| format!(r#"<Row T="{ty}" IX="{ix}">{}</Row>"#, cells(all));
    let rows = [
        one("RelMoveTo", 1, &[("X", "0"), ("Y", "0")]),
        // No `Y`: a share nobody holds reads 0, and as a share.
        one("RelLineTo", 2, &[("X", THIRD)]),
        one("LineTo", 3, &[("X", "1"), ("Y", "2")]),
        one("RelCubBezTo", 4, &[("X", THIRD), ("Y", "0.25"), ("A", THIRD), ("B", "0.25"), ("C", "0.75"), ("D", "0.125")]),
    ]
    .concat();
    let body = format!(
        "{}<Section N=\"Geometry\" IX=\"0\">{rows}</Section>",
        cells(&[("PinX", "4"), ("PinY", "4"), ("Width", "3"), ("Height", "2"), ("LocPinX", "1.5"), ("LocPinY", "1")])
    );
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shape(10, &body))).build();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "wedge.vsdx", &bytes);
    assert_share(&mut s, 10, "Geometry1.X2", "0.3333", "0.3333");
    assert_share(&mut s, 10, "Geometry1.Y2", "0", "0");
    assert_share(&mut s, 10, "Geometry1.X4", "0.3333", "0.3333");
    assert_share(&mut s, 10, "Geometry1.A4", "0.3333", "0.3333");
    assert_share(&mut s, 10, "Geometry1.D4", "0.1250", "0.125");
    assert_length(&mut s, 10, "Geometry1.X3", "1.0000 in");
}

#[test]
fn a_row_add_row_makes_holds_shares_when_it_is_relative_and_a_change_of_kind_starts_at_zero() {
    let mut s = one_shape(row(boxed(10), 1, "RelMoveTo", &[("X", THIRD), ("Y", TWO_THIRDS)]));
    let add = |s: &mut Session, row_type: &str| run(s, "sheet.add_row", json!({"id": 10, "section": "Geometry1", "type": row_type}));
    // A relative row after a relative one takes its `X` and `Y`.
    add(&mut s, "RelLineTo");
    assert_share(&mut s, 10, "Geometry1.X2", "0.3333", "0.3333");
    assert_share(&mut s, 10, "Geometry1.Y2", "0.6667", "0.6667");
    add(&mut s, "RelCubBezTo");
    assert_share(&mut s, 10, "Geometry1.X3", "0.3333", "0.3333");
    for name in ["A", "B", "C", "D"] {
        assert_share(&mut s, 10, &format!("Geometry1.{name}3"), "0", "0");
    }
    // From a relative row to a line row the numbers do not carry over: they are 0 inches.
    add(&mut s, "LineTo");
    assert_length(&mut s, 10, "Geometry1.X4", "0.0000 in");
    assert_length(&mut s, 10, "Geometry1.Y4", "0.0000 in");
    // And back: 0, and no unit.
    add(&mut s, "RelLineTo");
    assert_share(&mut s, 10, "Geometry1.X5", "0", "0");
    assert_share(&mut s, 10, "Geometry1.Y5", "0", "0");
}

#[test]
fn a_number_typed_into_a_share_is_that_number_and_the_outline_goes_to_the_full_width() {
    let shape = row(row(boxed(10).cell("Width", "4"), 1, "RelMoveTo", &[("X", "0"), ("Y", "0")]), 2, "RelLineTo", &[("X", "0.25"), ("Y", "0")]);
    let mut s = one_shape(shape);
    assert!(near(path_length(&mut s, 10), 1.0));
    set(&mut s, 10, "Geometry1.X2", "1");
    let x = held(&s, 10, &x2());
    assert_eq!((x.value.as_ref().and_then(Held::number), x.unit.clone()), (Some(1.0), None), "{x:?}");
    assert!(near(path_length(&mut s, 10), 4.0), "the line reaches the full width");
    assert_share(&mut s, 10, "Geometry1.X2", "1", "1");
    // A number typed with its unit is kept as typed.
    set(&mut s, 10, "Geometry1.X2", "0.5 in");
    let x = cell(&mut s, 10, "Geometry1.X2");
    assert_eq!((x["shown"].as_str(), x["unit"].as_str()), (Some("0.5000 in"), Some("IN")), "{x}");
    assert_eq!(held(&s, 10, &x2()).value.as_ref().and_then(Held::number), Some(0.5));
}

#[test]
fn a_formula_typed_into_a_share_shows_its_result_plain_and_is_never_given_a_unit() {
    let shape = row(row(boxed(10).cell("Width", "4"), 1, "RelMoveTo", &[("X", "0"), ("Y", "0")]), 2, "RelLineTo", &[("X", "0.25"), ("Y", "0")]);
    let mut s = one_shape(shape);
    set(&mut s, 10, "Geometry1.X2", "Width*0");
    let x = cell(&mut s, 10, "Geometry1.X2");
    assert_eq!((x["formula"].as_str(), x["shown"].as_str(), x["unit"].clone()), (Some("Width*0"), Some("0"), Value::Null), "{x}");
    set(&mut s, 10, "Geometry1.X2", "Width*0.5");
    let x = cell(&mut s, 10, "Geometry1.X2");
    assert_eq!((x["shown"].as_str(), x["unit"].clone()), (Some("2"), Value::Null), "{x}");
    assert_eq!(held(&s, 10, &x2()).unit, None, "a recalculation writes no unit into a share");
    // A change that the formula follows writes the new number, and still no unit.
    set(&mut s, 10, "Width", "6");
    let x = held(&s, 10, &x2());
    assert_eq!((x.value.as_ref().and_then(Held::number), x.unit.clone()), (Some(3.0), None), "{x:?}");
    assert_share(&mut s, 10, "Geometry1.X2", "3", "Width*0.5");
}

#[test]
fn a_row_whose_type_the_instance_overrides_takes_the_kind_of_its_own_type() {
    let shape = row(boxed(5), 1, "RelMoveTo", &[("X", "0"), ("Y", "0")]);
    let shape = row(shape, 2, "LineTo", &[("X", "1"), ("Y", "1")]);
    let shape = row(shape, 3, "RelLineTo", &[("X", "0.5"), ("Y", "0.5")]);
    let shape = row(shape, 4, "RelLineTo", &[("X", "0.5"), ("Y", "0.5")]);
    let master = MasterBuilder::new().shape(shape);
    let instance = ShapeBuilder::new(10).master(1).cell("PinX", "4").cell("PinY", "4");
    let instance = row(instance, 2, "RelLineTo", &[("X", THIRD), ("Y", "0.25")]);
    let instance = row(instance, 3, "LineTo", &[("X", "1.5"), ("Y", "1")]);
    // A row of the instance's own that states no type reads the master's.
    let instance = instance.row_cell("Geometry", Some(0), RowKey::Ix(4), "X", THIRD);
    let page = PageBuilder::new().name("Page-1").shape(instance);
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, page).build());
    assert_share(&mut s, 10, "Geometry1.X2", "0.3333", "0.3333");
    assert_length(&mut s, 10, "Geometry1.X3", "1.5000 in");
    assert_share(&mut s, 10, "Geometry1.X4", "0.3333", "0.3333");
    assert_share(&mut s, 10, "Geometry1.Y4", "0.5000", "0.5");
}

#[test]
fn a_formula_that_reads_a_share_gives_the_number_it_gave() {
    let shape = row(row(boxed(10), 1, "RelMoveTo", &[("X", "0"), ("Y", "0")]), 2, "RelLineTo", &[("X", THIRD), ("Y", TWO_THIRDS)]);
    let mut s = one_shape(shape);
    let (x, y) = (0.333_333_333_3_f64, 0.666_666_666_7_f64);
    let number = |s: &mut Session, formula: &str| {
        let made = run(s, "sheet.evaluate", json!({"id": 10, "formula": formula}));
        assert_eq!(made["error"], Value::Null, "{formula}: {made}");
        made["value"].as_f64().unwrap_or_else(|| panic!("{formula}: {made}"))
    };
    for (formula, want) in [
        ("Geometry1.X2", x),
        ("Geometry1.X2*Width", x * 3.0),
        ("Geometry1.X2+1", x + 1.0),
        ("Geometry1.X2+1 mm", x * 25.4 + 1.0),
        ("Width/Geometry1.X2", 3.0 / x),
        ("Geometry1.X2*Geometry1.Y2", x * y),
        ("INT(Geometry1.X2*Width+1.5)", 2.0),
        ("Geometry1.X2*Width+Height", x * 3.0 + 2.0),
        ("ABS(Geometry1.X2-Geometry1.Y2)", y - x),
        ("PATHLENGTH(Geometry1.Path)", f64::hypot(x * 3.0, y * 2.0)),
    ] {
        let got = number(&mut s, formula);
        assert!(near(got, want), "{formula}: {got} for {want}");
    }
    let made = run(&mut s, "sheet.evaluate", json!({"id": 10, "formula": "Geometry1.X2>0.3"}));
    assert_eq!(made["value"], json!(true), "{made}");
    // A share times a length is a length: a pin that says so stands there, and holds no unit of an area.
    set(&mut s, 10, "PinX", "Geometry1.X2*Width");
    let pin = held(&s, 10, &CellAddr::direct("PinX"));
    assert!(pin.value.as_ref().and_then(Held::number).is_some_and(|got| near(got, x * 3.0)), "{pin:?}");
    assert_eq!(pin.unit, None, "{pin:?}");
}

#[test]
fn a_row_moved_by_an_insert_into_an_inherited_path_gets_no_unit_on_a_share_it_lacked() {
    // The master's second row holds no `Y`, its third is a `LineTo` that does. An insert before the second moves it to the third place, where it takes a `Y` of its own.
    let shape = row(boxed(5), 1, "RelMoveTo", &[("X", "0"), ("Y", "0")]);
    let shape = row(shape, 2, "RelLineTo", &[("X", "0.5")]);
    let master = MasterBuilder::new().shape(row(shape, 3, "LineTo", &[("X", "1"), ("Y", "2")]));
    let instance = ShapeBuilder::new(10).master(1).cell("PinX", "4").cell("PinY", "4");
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().name("Page-1").shape(instance)).build());
    run(&mut s, "sheet.add_row", json!({"id": 10, "section": "Geometry1", "type": "RelLineTo", "before": 2}));
    assert_share(&mut s, 10, "Geometry1.X3", "0.5000", "0.5");
    assert_share(&mut s, 10, "Geometry1.Y3", "0", "0");
}
