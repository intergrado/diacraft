//! The parts of a group stand where they belong in a program that works no formulas out: a save as VSDX writes the local pin on each grouped instance that holds
//! a pin or a size of its own, as inherited. LibreOffice Draw takes a `LocPinX` or `LocPinY` that a part does not hold as 0, and draws the part half its size off.

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

const PAGE_XML: &str = concat!("/vis", "io/pages/page1.xml");

/// The members of the drawing that are changed on their own.
struct Made {
    /// The member of the resized group whose local pin is its own.
    own: u32,
    /// The member of the group in a group that is turned and flipped.
    turned: u32,
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y, "snap": false})))
}

fn group(s: &mut Session, ids: &[u32]) -> u32 {
    id_of(&run(s, "shape.group", json!({ "ids": ids })))
}

fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
}

/// Two dropped boxes grouped and the group made twice as wide; a cube (a master that is a group) and a box grouped, and that group grouped with a box.
fn drawing() -> (Session, Made) {
    let mut s = blank_session();
    let a = drop_at(&mut s, "rectangle", 1.5, 6.0);
    let b = drop_at(&mut s, "rectangle", 4.0, 6.0);
    let pair = group(&mut s, &[a, b]);
    let cube = drop_at(&mut s, "cube", 6.0, 6.0);
    let c = drop_at(&mut s, "rectangle", 8.5, 6.0);
    let inner = group(&mut s, &[cube, c]);
    let d = drop_at(&mut s, "rectangle", 6.0, 3.0);
    group(&mut s, &[inner, d]);
    run(&mut s, "shape.resize", json!({"id": pair, "x": 0.5, "y": 5.0, "width": 8.0, "height": 1.0}));
    set(&mut s, b, "LocPinX", "Width*0.25");
    set(&mut s, c, "Angle", "30 deg");
    set(&mut s, c, "FlipX", "1");
    (s, Made { own: b, turned: c })
}

/// Every member of a group of the pages, at any depth, with the path to it.
fn members(d: &Document) -> Vec<(ShapeRef, Shape)> {
    let mut out = Vec::new();
    for page in d.pages.iter() {
        let mut stack: Vec<(Vec<u32>, Shape)> = page.shapes.iter().enumerate().map(|(i, shape)| (vec![i as u32], Shape::clone(shape))).collect();
        while let Some((path, shape)) = stack.pop() {
            for (i, child) in shape.children.iter().enumerate() {
                let mut below = path.clone();
                below.push(i as u32);
                stack.push((below, Shape::clone(child)));
            }
            if path.len() > 1 {
                out.push((ShapeRef { owner: Owner::Page(page.id), path }, shape));
            }
        }
    }
    out.sort_by_key(|(_, shape)| shape.id);
    out
}

/// Whether the member holds a pin or a size of its own.
fn holds_a_box_cell(shape: &Shape) -> bool {
    ["PinX", "PinY", "Width", "Height"].iter().any(|name| shape.sheet.cells.contains_key(*name))
}

/// The value DiaCraft reads for the cell of the member.
fn value_of(d: &Document, at: &ShapeRef, name: &str) -> Option<String> {
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name))?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

/// The members of `saved`, as the file reads, that hold a pin or a size of their own and have a master: each holds both cells, inherited but for its own, and
/// says what `drawn` reads for it. → how many there were.
fn assert_pins(saved: &Document, drawn: &Document, made: &Made) -> usize {
    let resolver = Resolver::new(saved);
    let drawn_members: BTreeMap<u32, ShapeRef> = members(drawn).into_iter().map(|(at, shape)| (shape.id, at)).collect();
    let mut count = 0;
    for (at, shape) in members(saved) {
        if !holds_a_box_cell(&shape) || resolver.master_step(&at).ok().flatten().is_none() {
            continue;
        }
        count += 1;
        for name in ["LocPinX", "LocPinY"] {
            let cell = shape.sheet.cells.get(name).unwrap_or_else(|| panic!("member {} holds no {name}", shape.id));
            let own = shape.id == made.own && name == "LocPinX";
            assert_eq!(cell.formula == FormulaSlot::Inherit, !own, "member {} {name}: {cell:?}", shape.id);
            assert_eq!(
                cell.value.as_ref().map(|v| v.text().to_owned()),
                value_of(drawn, &drawn_members[&shape.id], name),
                "member {} {name}",
                shape.id
            );
        }
    }
    count
}

fn parts(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    package.parts().map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

fn page_part(bytes: &[u8]) -> Vec<u8> {
    parts(bytes).remove(PAGE_XML).unwrap()
}

fn read_back(bytes: &[u8]) -> Document {
    diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).unwrap().0
}

/// The page of `session` saved to `file`, with the answer of the save.
fn save_as(s: &mut Session, dir: &Dir, file: &str) -> Value {
    run(s, "file.save_as", json!({ "path": dir.path(file) }))
}

#[test]
fn a_save_as_vsdx_writes_the_local_pin_of_each_grouped_instance() {
    let dir = Dir::new();
    let (mut s, made) = drawing();
    let drawn = doc(&s).clone();
    let without = members(&drawn).iter().filter(|(_, shape)| holds_a_box_cell(shape) && !shape.sheet.cells.contains_key("LocPinY")).count();
    assert!(without > 0, "the drawing has members that hold a box cell and no local pin, or this test proves nothing");
    let saved = save_as(&mut s, &dir, "groups.vsdx");
    assert_eq!(saved["checked"], json!({ "done": true, "classes": [], "as_values": false, "reason": null }), "{saved}");
    let bytes = dir.read("groups.vsdx");
    let count = assert_pins(&read_back(&bytes), &drawn, &made);
    assert!(count >= 5, "the two boxes of the pair, the cube, the box grouped with it and the box grouped with their group: {count}");
    // A shape on the page itself is given none: LibreOffice reads it right.
    let file = read_back(&bytes);
    let page = &file.pages.get(0).unwrap().shapes;
    for shape in page.iter().filter(|shape| !shape.sheet.cells.contains_key("LocPinX")) {
        assert!(!shape.sheet.cells.contains_key("LocPinY"), "shape {}", shape.id);
    }
}

#[test]
fn the_drawing_opened_again_keeps_the_cells_inherited_and_saves_the_same_page() {
    let dir = Dir::new();
    let (mut s, made) = drawing();
    let drawn = doc(&s).clone();
    save_as(&mut s, &dir, "groups.vsdx");
    let first = dir.read("groups.vsdx");
    // A second save of the same session, whose drawing holds no cell the save added, writes the same page.
    run(&mut s, "file.save", json!({}));
    assert_eq!(page_part(&dir.read("groups.vsdx")), page_part(&first), "a second save of the session");
    // Opened again, saved again (with no edit and after a move and its undo), the page is the same.
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("groups.vsdx")}));
    assert_pins(doc(&back), &drawn, &made);
    save_as(&mut back, &dir, "again.vsdx");
    assert_eq!(page_part(&dir.read("again.vsdx")), page_part(&first), "a save with no edit");
}

#[test]
fn a_part_resized_after_the_file_is_opened_follows_its_master() {
    let dir = Dir::new();
    let (mut s, made) = drawing();
    save_as(&mut s, &dir, "groups.vsdx");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("groups.vsdx")}));
    let id = made.turned;
    set(&mut back, id, "Width", "3 in");
    let (at, _) = members(doc(&back)).into_iter().find(|(_, shape)| shape.id == id).unwrap();
    assert_eq!(value_of(doc(&back), &at, "LocPinX").as_deref(), Some("1.5"), "half of the new width");
}
