//! **A row is found by its number, not by its place**: a sheet's own rows are written to a file in the order of their `IX`, so whatever names a row by its number reads
//! the same row before a save, after it and from another file type, though row 1 was written first. A formula (`Scratch.A2`, `Connections.X3`, `Geometry1.X2`), an end glued to a connection point by its
//! row, a paragraph and a character run of a text, and the mark a deleted row leaves. A file of another program whose rows stand out of order keeps the order of the rows it holds when a shape of it is
//! edited.

use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::odg_build::Dir;

/// The cells that the reading of the shape 10 takes: what the formulas of the master make of the rows, and the rows themselves.
const CELLS: [&str; 15] = [
    "User.ScratchOne",
    "User.ScratchTwo",
    "User.PointTwo",
    "User.VertexTwo",
    "Scratch.A1",
    "Scratch.A2",
    "Connections.X1",
    "Connections.X2",
    "Connections.X3",
    "Geometry1.X1",
    "Geometry1.X2",
    "Char.Size[1]",
    "Char.Size[2]",
    "Para.HorzAlign[1]",
    "Para.HorzAlign[2]",
];

/// The file types that hold the rows of a sheet: the drawing package and its template, DiaCraft's own, and the drawing of the other suite, which carries the sheets DiaCraft wrote.
const KINDS: [&str; 4] = ["vsdx", "vstx", "diacraft", "odg"];

fn cell(name: &str, value: &str) -> String {
    format!(r#"<Cell N="{name}" V="{value}"/>"#)
}

fn formula(name: &str, value: &str, text: &str) -> String {
    format!(r#"<Cell N="{name}" V="{value}" F="{text}"/>"#)
}

fn row(attrs: &str, cells: &str) -> String {
    format!("<Row {attrs}>{cells}</Row>")
}

fn section(name: &str, rows: &str) -> String {
    format!(r#"<Section N="{name}">{rows}</Section>"#)
}

fn frame(width: &str, height: &str) -> String {
    [cell("Width", width), cell("Height", height), formula("LocPinX", "2", "Width*0.5"), formula("LocPinY", "1", "Height*0.5")].concat()
}

/// The `User` rows of the master, each a formula that names a row by its number.
fn named_by_number() -> String {
    let user = |name: &str, value: &str, text: &str| row(&format!(r#"N="{name}""#), &formula("Value", value, text));
    section(
        "User",
        &[
            user("ScratchOne", "1", "Scratch.A1"),
            user("ScratchTwo", "2", "Scratch.A2"),
            user("PointTwo", "1.5", "Connections.X2"),
            user("VertexTwo", "4", "Geometry1.X2"),
        ]
        .concat(),
    )
}

fn geometry(rows: &str) -> String {
    format!(r#"<Section N="Geometry" IX="0">{}{rows}</Section>"#, cell("NoFill", "0"))
}

/// The rows of a `Geometry` section: a path of three vertices.
fn path() -> String {
    let at = |ix: u32, kind: &str, x: &str| row(&format!(r#"T="{kind}" IX="{ix}""#), &[cell("X", x), cell("Y", "0")].concat());
    geometry(&[at(1, "MoveTo", "0"), at(2, "LineTo", "4"), at(3, "LineTo", "2")].concat())
}

/// The shape of the master: rows `IX` 0 and 1 of `Scratch`, `Character` and `Paragraph`, three connection points, a path and a text of two runs, each in a paragraph of its own.
fn master_shape() -> String {
    let scratch = [(0, "1"), (1, "2")].map(|(ix, a)| row(&format!(r#"IX="{ix}""#), &cell("A", a))).concat();
    let points = [(0, "0.5"), (1, "1.5"), (2, "2.5")].map(|(ix, x)| row(&format!(r#"IX="{ix}""#), &[cell("X", x), cell("Y", "1")].concat())).concat();
    let characters =
        [(0, "0.1111111111111111"), (1, "0.1388888888888889")].map(|(ix, size)| row(&format!(r#"IX="{ix}""#), &cell("Size", size))).concat();
    let paragraphs = [(0, "0"), (1, "1")].map(|(ix, align)| row(&format!(r#"IX="{ix}""#), &cell("HorzAlign", align))).concat();
    let sections = [
        named_by_number(),
        section("Scratch", &scratch),
        section("Connection", &points),
        section("Character", &characters),
        section("Paragraph", &paragraphs),
        path(),
    ]
    .concat();
    let text = "<Text><cp IX=\"0\"/><pp IX=\"0\"/>ab\n<cp IX=\"1\"/><pp IX=\"1\"/>cd</Text>";
    format!(r#"<Shape ID="5" Type="Shape">{}{}{sections}{text}</Shape>"#, cell("PinX", "2"), frame("4", "2"))
}

/// A drawing whose page holds the shapes 10 and 11, both instances of the master, with no rows of their own.
fn drawing() -> Vec<u8> {
    let instance = |id: u32, x: &str| format!(r#"<Shape ID="{id}" Type="Shape" Master="1">{}{}</Shape>"#, cell("PinX", x), cell("PinY", "4"));
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Rows").shapes(&master_shape()))
        .page(PageSpec::new(1, "First").shapes(&[instance(10, "3"), instance(11, "9")].concat()))
        .build()
}

fn opened(dir: &Dir, name: &str, bytes: &[u8]) -> Session {
    let path = dir.path(name);
    std::fs::write(&path, bytes).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

fn set(s: &mut Session, cell: &str, text: &str) {
    run(s, "sheet.set_cell", json!({ "id": 10, "cell": cell, "formula": text }));
}

/// The rows of the shape 10 written each time with the row of the higher number first: the sheet holds none of its own until then.
fn written_later_first(s: &mut Session) {
    for (second, first) in [("Scratch.A2", "Scratch.A1"), ("Connections.X2", "Connections.X1"), ("Geometry1.X2", "Geometry1.X1")] {
        set(s, second, "1.75 in");
        set(s, first, "0.25 in");
    }
    set(s, "Char.Size[2]", "20 pt");
    set(s, "Char.Size[1]", "16 pt");
    set(s, "Para.HorzAlign[2]", "2");
    set(s, "Para.HorzAlign[1]", "1");
}

/// What the shape 10 reads: the cells, and the size and the alignment of each run of its text.
fn reading(s: &mut Session) -> (Vec<Value>, Vec<Value>) {
    let cells = CELLS.map(|name| {
        let read = run(s, "sheet.cell", json!({ "id": 10, "cell": name }));
        json!([name, read["value"], read["formula"]])
    });
    let runs = [(0, 2), (3, 5)].map(|(start, end)| {
        let read = run(s, "shape.formatting", json!({ "ids": [10], "start": start, "end": end }));
        json!([read["shapes"][0]["size"], read["shapes"][0]["align"]])
    });
    (cells.to_vec(), runs.to_vec())
}

/// The value of the cell `name` in a reading.
fn value_of(reading: &(Vec<Value>, Vec<Value>), name: &str) -> f64 {
    let held = reading.0.iter().find(|c| c[0] == name).unwrap_or_else(|| panic!("no cell {name}"));
    held[1].as_f64().unwrap_or_else(|| panic!("{name} is no number: {held}"))
}

/// The `IX` of the rows of each section of the shape `id` in the part of the first page, in the order the file holds them.
fn row_numbers(bytes: &[u8], id: u32) -> Vec<(String, Vec<u32>)> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let page = String::from_utf8(package.part(concat!("/vis", "io/pages/page1.xml")).unwrap().to_vec()).unwrap();
    let start = page.find(&format!("<Shape ID=\"{id}\"")).unwrap_or_else(|| panic!("no shape {id}: {page}"));
    let shape = &page[start..start + page[start..].find("</Shape>").unwrap()];
    let number = |row: &str| row.split_once("IX=\"").and_then(|(_, rest)| rest.split('"').next()).and_then(|n| n.parse::<u32>().ok());
    shape
        .split("<Section ")
        .skip(1)
        .map(|held| {
            let name = held.split('"').nth(1).unwrap().to_owned();
            (name, held.split("<Row ").skip(1).filter_map(|row| number(row.split('>').next().unwrap())).collect())
        })
        .collect()
}

/// Saves the drawing of `s` as each of the other types and reads it again, and the reading it gives there is `before`; and the sheets of a drawing package hold their rows in the order of their
/// numbers.
#[track_caller]
fn read_the_same(s: &mut Session, dir: &Dir, before: &(Vec<Value>, Vec<Value>)) {
    for kind in KINDS {
        let path = dir.path(&format!("out.{kind}"));
        run(s, "file.save_as", json!({ "path": path }));
        let bytes = std::fs::read(&path).unwrap();
        if kind.starts_with("vs") {
            for (name, numbers) in row_numbers(&bytes, 10) {
                assert!(numbers.is_sorted_by(|a, b| a < b), "{kind}: the rows of {name} are numbered {numbers:?}");
            }
        }
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(&reading(&mut again), before, "{kind}: the reading after the save");
    }
}

/// The row of a shape that the end of the connector at `cell` is glued to, as the part and cell that say it, and where the end stands.
fn end_of(s: &mut Session, connector: u32, cell: &str) -> (Option<(u32, Option<u32>, String)>, f64) {
    let page = doc(s).pages.get(0).unwrap();
    let row = page.connects.iter().find(|c| c.from_sheet == connector && c.from_cell.as_deref() == Some(cell));
    let glued = row.map(|c| (c.to_sheet, c.to_part, c.to_cell.as_deref().unwrap_or("").to_owned()));
    let at = run(s, "sheet.cell", json!({ "id": connector, "cell": cell }))["value"].as_f64().unwrap();
    (glued, at)
}

/// A drawing of another program whose shape 7 holds its rows out of order, and whose connector's begin is glued to its third point (`ToPart` 102).
fn foreign() -> Vec<u8> {
    let scratch = [(2, "3"), (0, "1"), (1, "2")].map(|(ix, a)| row(&format!(r#"IX="{ix}""#), &cell("A", a))).concat();
    let points = [(2, "2.5"), (0, "0.5"), (1, "1.5")].map(|(ix, x)| row(&format!(r#"IX="{ix}""#), &[cell("X", x), cell("Y", "1")].concat())).concat();
    let characters =
        [(1, "0.1388888888888889"), (0, "0.1111111111111111")].map(|(ix, size)| row(&format!(r#"IX="{ix}""#), &cell("Size", size))).concat();
    let sections = [section("Scratch", &scratch), section("Connection", &points), section("Character", &characters)].concat();
    let shape = format!(
        r#"<Shape ID="7" Type="Shape">{}{}{}{sections}<Text><cp IX="0"/>ab<cp IX="1"/>cd</Text></Shape>"#,
        cell("PinX", "3"),
        cell("PinY", "4"),
        frame("4", "2")
    );
    let connector = format!(
        r#"<Shape ID="8" Type="Shape">{}{}{}{}</Shape>"#,
        formula("BeginX", "3.5", "PAR(PNT(Sheet.7!Connections.X3,Sheet.7!Connections.Y3))"),
        formula("BeginY", "4", "PAR(PNT(Sheet.7!Connections.X3,Sheet.7!Connections.Y3))"),
        cell("EndX", "8"),
        cell("EndY", "4")
    );
    let connects = r#"<Connect FromSheet="8" FromCell="BeginX" FromPart="9" ToSheet="7" ToCell="Connections.X3" ToPart="102"/>"#;
    VsdxBuilder::new().page(PageSpec::new(1, "First").shapes(&[shape, connector].concat()).connects(connects)).build()
}

#[test]
fn rows_written_later_first_are_read_by_their_numbers_before_the_save_after_it_and_in_the_other_types() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.vsdx", &drawing());
    written_later_first(&mut s);
    let before = reading(&mut s);
    for (name, value) in [
        ("User.ScratchTwo", 1.75),
        ("User.ScratchOne", 0.25),
        ("User.PointTwo", 1.75),
        ("User.VertexTwo", 1.75),
        ("Connections.X3", 2.5),
        ("Geometry1.X1", 0.25),
    ] {
        assert_eq!(value_of(&before, name), value, "{name}");
    }
    read_the_same(&mut s, &dir, &before);
}

#[test]
fn the_units_of_two_rows_each_edited_in_its_own_save_are_kept_by_the_drawing_of_the_other_suite() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.vsdx", &drawing());
    set(&mut s, "Connections.X2", "40 mm");
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let units =
        |s: &mut Session| ["Connections.X1", "Connections.X2"].map(|name| run(s, "sheet.cell", json!({ "id": 10, "cell": name }))["unit"].clone());
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
    set(&mut again, "Connections.X1", "20 mm");
    let before = units(&mut again);
    assert_eq!(before, [json!("MM"), json!("MM")]);
    run(&mut again, "file.save", json!({}));
    let mut third = Session::isolated();
    run(&mut third, "file.open", json!({ "path": dir.path("a.odg") }));
    assert_eq!(units(&mut third), before);
}

#[test]
fn an_end_glued_to_a_row_is_on_that_row_before_the_save_after_it_and_in_the_other_types() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.vsdx", &drawing());
    written_later_first(&mut s);
    let added = run(&mut s, "connector.add", json!({ "from": { "id": 10, "point": 1 }, "to": { "id": 11, "point": 2 } }));
    let connector = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    let ends = |s: &mut Session| [end_of(s, connector, "BeginX"), end_of(s, connector, "EndX")];
    let before = ends(&mut s);
    // The shape 10 has its left side at 1 inch, so its point of the second row stands at 2.75; 11 has it at 7, and the point of its third row is inherited.
    assert_eq!(before[0], (Some((10, Some(101), "Connections.X2".to_owned())), 2.75));
    assert_eq!(before[1], (Some((11, Some(102), "Connections.X3".to_owned())), 9.5));
    for kind in KINDS {
        let path = dir.path(&format!("glued.{kind}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(ends(&mut again), before, "{kind}");
    }
}

#[test]
fn the_marks_of_rows_deleted_later_first_delete_those_rows_before_the_save_after_it_and_in_the_other_types() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.vsdx", &drawing());
    for (section, row) in [("Scratch", 2), ("Scratch", 1), ("Connections", 3), ("Connections", 2)] {
        run(&mut s, "sheet.delete_row", json!({ "id": 10, "section": section, "row": row }));
    }
    let listed = |s: &mut Session| {
        let read = run(s, "sheet.read", json!({ "id": 10, "sections": ["Scratch", "Connections"] }));
        read["lines"].as_array().unwrap().iter().filter(|l| l["kind"] == "row").map(|l| l["row"]["key"].clone()).collect::<Vec<_>>()
    };
    let before = listed(&mut s);
    assert_eq!(before, [json!(1)], "the only row left of the two sections is the first connection point");
    for kind in KINDS {
        let path = dir.path(&format!("gone.{kind}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        if kind.starts_with("vs") {
            for (name, numbers) in row_numbers(&std::fs::read(&path).unwrap(), 10) {
                assert!(numbers.is_sorted_by(|a, b| a < b), "{kind}: the marks of {name} are numbered {numbers:?}");
            }
        }
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(listed(&mut again), before, "{kind}");
    }
}

#[test]
fn an_edit_of_a_shape_whose_rows_stand_out_of_order_leaves_the_rows_where_they_stood() {
    let dir = Dir::new();
    let bytes = foreign();
    let mut s = opened(&dir, "a.vsdx", &bytes);
    let read = |s: &mut Session, id: u32, name: &str| run(s, "sheet.cell", json!({ "id": id, "cell": name }))["value"].as_f64().unwrap();
    assert_eq!([read(&mut s, 7, "Scratch.A1"), read(&mut s, 7, "Scratch.A2"), read(&mut s, 7, "Scratch.A3")], [1.0, 2.0, 3.0]);
    assert_eq!([read(&mut s, 7, "Connections.X1"), read(&mut s, 7, "Connections.X3")], [0.5, 2.5]);
    let before = row_numbers(&bytes, 7);
    run(&mut s, "sheet.set_cell", json!({ "id": 7, "cell": "Scratch.A1", "formula": "10" }));
    run(&mut s, "sheet.set_cell", json!({ "id": 7, "cell": "Connections.X3", "formula": "3 in" }));
    run(&mut s, "sheet.set_cell", json!({ "id": 7, "cell": "Char.Size[1]", "formula": "20 pt" }));
    // The glued end follows the point of the third row, which stands first in the file.
    assert_eq!(read(&mut s, 8, "BeginX"), 3.0 - 2.0 + 3.0);
    run(&mut s, "file.save", json!({}));
    let saved = std::fs::read(dir.path("a.vsdx")).unwrap();
    assert_ne!(saved, bytes, "the edits are in the file");
    assert_eq!(row_numbers(&saved, 7), before);
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("a.vsdx") }));
    assert_eq!([read(&mut again, 7, "Scratch.A1"), read(&mut again, 7, "Scratch.A2"), read(&mut again, 7, "Scratch.A3")], [10.0, 2.0, 3.0]);
    assert_eq!([read(&mut again, 7, "Connections.X1"), read(&mut again, 7, "Connections.X3"), read(&mut again, 8, "BeginX")], [0.5, 3.0, 4.0]);
}
