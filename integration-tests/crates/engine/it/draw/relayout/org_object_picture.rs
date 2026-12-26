//! A position whose picture is an embedded object: the chart gives the picture to another member when it changes the position's look, and the object behind the
//! picture goes with it, also on a copy of the page, whose ids name rows of the part of the page copied.

use std::sync::Arc;

use diacraft_doc::{Owner, Shape, ShapeType};
use diacraft_engine::Session;
use diacraft_engine::draw::relayout::org_group::{self, Part};
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder};
use serde_json::{Value, json};

use crate::draw::shapeops::shapeops_cases::edit_shape;
use crate::io::across::across::png;
use crate::run;
use crate::support::native_common::{Dir, opened};

const CT_OLE: &str = "application/vnd.openxmlformats-officedocument.oleObject";

/// A compound file the test tells from another by its number.
fn object(number: u8) -> Vec<u8> {
    let mut bytes = vec![0u8; 1536];
    bytes[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    bytes[0x1A..0x1C].copy_from_slice(&3u16.to_le_bytes());
    bytes[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes());
    bytes[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    bytes[0x30..0x34].copy_from_slice(&1u32.to_le_bytes());
    bytes[1024 + 0x42] = 5;
    bytes[1024 + 0x50..1024 + 0x60].copy_from_slice(&[0xDE, 0xC0, 0xA0, 0xD1, 1, 0, 0, 0x40, 0x80, 0, 0, 0, 0, 0, 0xBE, number]);
    bytes
}

/// A VSDX file of one page with one shape (`ID` 1) that holds object number 1 with a picture of it.
fn a_page_with_an_object() -> Vec<u8> {
    let icon = format!("{DIR}/media/icon.png");
    let part = format!("{DIR}/embeddings/oleObject1.bin");
    let parts =
        Pkg::new().part(&icon, "image/png", png(60)).part(&part, CT_OLE, object(1)).rel(&part, "rId1", &format!("{OD}image"), "../media/icon.png");
    let cells = r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#;
    let data = r#"<ForeignData ForeignType="Object" ObjectType="2"><Rel r:id="rId1"/></ForeignData>"#;
    let shape = format!(r#"<Shape ID="1" Type="Foreign">{cells}{data}</Shape>"#);
    let size = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;
    let page = PageSpec::new(1, "P1").sheet(size).shapes(&shape).rel("rId1", &format!("{OD}oleObject"), "../embeddings/oleObject1.bin");
    VsdxBuilder::new().page(page).with(parts).build()
}

fn member(s: &Session, page: u32, position: u32, part: Part) -> u32 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), position).unwrap();
    org_group::parts(doc, &at).of(part).expect("the part").id
}

/// The drawing with a position of the chart on page `P1` whose picture is the object, and a copy of the page → the session, the position's `ID` and the copy's page `ID`.
fn chart_with_an_object_and_a_copy(dir: &Dir) -> (Session, u32, u32) {
    let mut s = opened(&dir.write("object.vsdx", &a_page_with_an_object()));
    let dropped = run(&mut s, "shape.drop", json!({"master": "orgchart.executive", "page": 1, "x": 5.0, "y": 5.0}));
    let position = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let picture = dir.write("face.png", &png(90));
    run(&mut s, "orgchart.picture_set", json!({"id": position, "path": picture}));
    let doc = s.document().unwrap();
    let from = doc.find_shape(Owner::Page(1), 1).expect("the object's shape");
    let foreign = doc.shape(&from).and_then(|shape| shape.foreign.clone()).expect("its object");
    let frame = member(&s, 1, position, Part::Frame);
    edit_shape(&mut s, frame, |shape| {
        shape.foreign = Some(Arc::clone(&foreign));
        shape.kind = ShapeType::Foreign;
    });
    run(&mut s, "shape.delete", json!({"ids": [1], "page": 1}));
    let copy = run(&mut s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap();
    (s, position, u32::try_from(copy).unwrap())
}

/// Shape `id` of the shapes of a page, at any depth.
fn shape_by_id<'a>(shapes: impl Iterator<Item = &'a Arc<Shape>>, id: u32) -> Option<&'a Shape> {
    let mut stack: Vec<&'a Arc<Shape>> = shapes.collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return Some(shape);
        }
        stack.extend(shape.children.iter());
    }
    None
}

/// The number of the object that the shape `id` of the page `name` of a VSDX file leads to; `None` for one that leads to no object.
fn object_of(bytes: &[u8], name: &str, id: u32) -> Option<u8> {
    let (doc, _) = diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).unwrap();
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let page = doc.pages.iter().find(|p| &*p.name == name).unwrap_or_else(|| panic!("no page {name}"));
    let shape = shape_by_id(page.shapes.iter(), id).unwrap_or_else(|| panic!("the page {name} has no shape {id}"));
    let rels = package.rels(page.part_name.as_deref().unwrap()).unwrap();
    let row = rels.get(shape.foreign.as_ref()?.rel_id.as_deref()?)?;
    let part = package.part(row.target.as_deref()?)?;
    row.ty.ends_with("/oleObject").then(|| part[1024 + 0x5F])
}

/// The words of a save about objects it could not write.
fn words_of_objects(saved: &Value) -> Vec<String> {
    let words = saved["warnings"].as_array().unwrap().iter().filter_map(Value::as_str);
    words.filter(|w| w.contains("object")).map(str::to_owned).collect()
}

/// Saves `s` as VSDX and says that the save names no object lost and that the frames of the position on both pages lead to object 1.
fn both_have_the_object(s: &mut Session, dir: &Dir, position: u32, copy: u32, what: &str) {
    let saved = run(s, "file.save_as", json!({"path": dir.path("out.vsdx")}));
    assert_eq!(words_of_objects(&saved), Vec::<String>::new(), "{what}: {saved}");
    let bytes = dir.read("out.vsdx");
    let names: Vec<String> = s.document().unwrap().pages.iter().map(|p| p.name.to_string()).collect();
    for (page, name) in [(1, &names[0]), (copy, &names[1])] {
        let frame = member(s, page, position, Part::Frame);
        assert_eq!(object_of(&bytes, name, frame), Some(1), "{what}: {name} has the object");
    }
}

#[test]
fn a_change_of_look_of_a_copied_position_keeps_the_object_behind_its_picture_in_a_vsdx_file() {
    let dir = Dir::new();
    let (mut s, position, copy) = chart_with_an_object_and_a_copy(&dir);
    run(&mut s, "orgchart.change_family", json!({"family": "round", "page": copy}));
    both_have_the_object(&mut s, &dir, position, copy, "after the change");
}

#[test]
fn a_change_of_look_of_a_copied_position_keeps_the_object_through_a_diacraft_file() {
    let dir = Dir::new();
    let (mut s, position, copy) = chart_with_an_object_and_a_copy(&dir);
    run(&mut s, "orgchart.change_family", json!({"family": "round", "page": copy}));
    run(&mut s, "file.save_as", json!({"path": dir.path("a.diacraft")}));
    let mut again = opened(&dir.path("a.diacraft"));
    both_have_the_object(&mut again, &dir, position, copy, "opened again");
}
