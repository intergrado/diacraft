//! Every line end that DiaCraft writes into a drawing says in the saved package that its group is a group and that each part of it is a shape, also after the drawing has
//! gone through `.odg` and `.diacraft` files, and an end picked again mends the parts of an older master in the same edit.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Master, ShapeList, ShapeType, Value};
use diacraft_engine::Session;
use diacraft_engine::line_styles::END_DESIGNS;
use diacraft_opc::xml::El;
use diacraft_opc::{Limits, Package};
use serde_json::json;

use crate::support::native_common::Dir;
use crate::{blank_session, for_a_sweep, kept_bytes, run, taken_bytes};

/// A connector on the page at `y` from `x` 1 to 7.
fn connector(s: &mut Session, y: f64) -> u32 {
    let made = run(s, "connector.add", json!({"from": {"x": 1.0, "y": y}, "to": {"x": 7.0, "y": y}}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// The master parts of a saved package.
fn master_parts(pkg: &Package) -> Vec<String> {
    pkg.parts()
        .filter(|name| {
            name.strip_prefix("/visio/masters/master")
                .and_then(|rest| rest.strip_suffix(".xml"))
                .is_some_and(|number| !number.is_empty() && number.chars().all(|digit| digit.is_ascii_digit()))
        })
        .map(str::to_owned)
        .collect()
}

/// Every `Shape` element of `el` and of its descendants, in document order.
fn shapes_in<'a>(el: &'a El, out: &mut Vec<&'a El>) {
    for child in el.elements() {
        if child.is("Shape") {
            out.push(child);
        }
        shapes_in(child, out);
    }
}

/// Checks that the one master part of a saved `.vsdx` package says its top shape is a `Group` and every part of it is a `Shape`.
fn check_master(bytes: &[u8], design: &str) {
    let pkg = Package::read(bytes, &Limits::default()).unwrap_or_else(|error| panic!("{design}: the package: {error}"));
    let parts = master_parts(&pkg);
    assert_eq!(parts.len(), 1, "{design}: master parts {parts:?}");
    let root = diacraft_opc::xml::parse(pkg.part(&parts[0]).unwrap()).unwrap_or_else(|error| panic!("{design}: the master part: {error}"));
    let mut shapes = Vec::new();
    shapes_in(&root, &mut shapes);
    let types: Vec<Option<&str>> = shapes.iter().map(|shape| shape.attr("Type")).collect();
    assert!(!types.is_empty(), "{design}: no Shape elements");
    assert!(types.iter().all(|kind| kind.is_some()), "{design}: every Shape has a Type: {types:?}");
    assert_eq!(types.first().copied().flatten(), Some("Group"), "{design}: the group is a Group: {types:?}");
    assert!(types.iter().skip(1).all(|kind| *kind == Some("Shape")), "{design}: every part is a Shape: {types:?}");
}

/// The kinds of the parts of the master `id` of the drawing.
fn part_kinds(s: &Session, id: u32) -> Vec<ShapeType> {
    let doc = s.document().unwrap();
    let master = doc.masters.iter().find(|master| master.id == id).unwrap();
    let group = master.shapes.get(0).unwrap();
    group.children.iter().map(|part| part.kind.clone()).collect()
}

#[test]
fn each_of_the_30_ends_writes_a_group_and_shape_parts_in_a_saved_vsdx() {
    let dir = Dir::new();
    let path = dir.path("end.vsdx");
    for design in END_DESIGNS {
        let mut s = blank_session();
        for_a_sweep(&mut s);
        let id = connector(&mut s, 4.0);
        let formatted = run(&mut s, "shape.format", json!({"ids": [id], "end_marker": design.id}));
        assert_eq!(formatted["formatted"], 1, "{}", design.id);
        run(&mut s, "file.save_as", json!({"path": path}));
        check_master(&taken_bytes(&path), design.id);
    }
}

#[test]
fn each_of_the_30_ends_writes_its_group_and_shape_parts_after_odg_and_diacraft() {
    let dir = Dir::new();
    let odg = dir.path("end.odg");
    let native = dir.path("end.diacraft");
    let vsdx = dir.path("end.vsdx");
    for design in END_DESIGNS {
        let mut s = blank_session();
        for_a_sweep(&mut s);
        let id = connector(&mut s, 4.0);
        run(&mut s, "shape.format", json!({"ids": [id], "end_marker": design.id}));
        run(&mut s, "file.save_as", json!({"path": odg}));
        kept_bytes(&odg);
        let mut from_odg = Session::isolated();
        run(&mut from_odg, "file.open", json!({"path": odg}));
        run(&mut from_odg, "file.save_as", json!({"path": native}));
        kept_bytes(&native);
        let mut from_native = Session::isolated();
        run(&mut from_native, "file.open", json!({"path": native}));
        run(&mut from_native, "file.save_as", json!({"path": vsdx}));
        check_master(&taken_bytes(&vsdx), design.id);
    }
}

/// The master as 0.3.0 left it, with its `UniqueID` set to `old_unique`.
fn old_master_for(s: &mut Session, master_id: u32, design: &str, old_unique: &Arc<str>) -> Master {
    let old = diacraft_engine::test_support::line_end_old_master(design).unwrap();
    let shapes = old.shapes.clone();
    let sheet = old.sheet.clone();
    s.edit("test: old master", |doc| {
        let at = doc.masters.iter().position(|master| master.id == master_id).unwrap();
        let master = Arc::make_mut(doc.masters.get_mut(at).unwrap());
        master.shapes = shapes.clone();
        master.sheet = sheet.clone();
        master.unique_id = Some(Arc::clone(old_unique));
        Ok(())
    })
    .unwrap();
    old
}

#[test]
fn picking_an_end_again_replaces_an_old_masters_shapes_and_sheet_in_one_undo_step() {
    let mut s = blank_session();
    let first = connector(&mut s, 4.0);
    let second = connector(&mut s, 2.0);
    let design = "reed-spear";
    run(&mut s, "shape.format", json!({"ids": [first], "end_marker": design}));
    let today = {
        let doc = s.document().unwrap();
        assert_eq!(doc.masters.len(), 1, "the first end made one master");
        doc.masters.iter().next().unwrap().clone()
    };
    let master_id = today.id;
    let (name, name_u, base) = (today.name.clone(), today.name_u.clone(), today.raw.get("BaseID").map(str::to_owned));
    let today_unique = today.unique_id.clone();
    let today_shapes = today.shapes.clone();
    let today_sheet = today.sheet.clone();
    let old_unique: Arc<str> = Arc::from("{00000000-0000-4000-8000-000000000001}");
    let old = old_master_for(&mut s, master_id, design, &old_unique);
    let kinds = part_kinds(&s, master_id);
    assert!(!kinds.is_empty(), "the old master has parts");
    assert!(kinds.iter().all(|kind| *kind == ShapeType::Unspecified), "the old master has no kinds: {kinds:?}");

    let formatted = run(&mut s, "shape.format", json!({"ids": [second], "end_marker": design}));
    assert_eq!(formatted["formatted"], 1);
    {
        let doc = s.document().unwrap();
        assert_eq!(doc.masters.len(), 1, "no second master is made");
        let master = doc.masters.iter().next().unwrap();
        assert_eq!((master.id, &master.name, &master.name_u), (master_id, &name, &name_u), "it keeps its ID and names");
        assert_eq!(master.raw.get("BaseID").map(str::to_owned), base, "it keeps its BaseID");
        assert_eq!(master.unique_id, today_unique, "it takes today's UniqueID");
        assert_eq!(master.shapes, today_shapes, "its shapes are today's");
        assert_eq!(master.sheet, today_sheet, "its page sheet is today's");
    }
    let kinds = part_kinds(&s, master_id);
    assert!(kinds.iter().all(|kind| *kind == ShapeType::Shape), "picking the end gave every part its kind: {kinds:?}");

    run(&mut s, "edit.undo", json!({}));
    {
        let doc = s.document().unwrap();
        assert_eq!(doc.masters.len(), 1, "no second master is left");
        let master = doc.masters.iter().next().unwrap();
        assert_eq!(master.shapes, old.shapes, "one undo took the old shapes back");
        assert_eq!(master.sheet, old.sheet, "one undo took the old page sheet back");
        assert_eq!(master.unique_id, Some(old_unique), "one undo took the old UniqueID back");
    }
    let kinds = part_kinds(&s, master_id);
    assert!(kinds.iter().all(|kind| *kind == ShapeType::Unspecified), "one undo took the kind back: {kinds:?}");
}

#[test]
fn picking_an_end_again_replaces_an_old_masters_guide_parts_in_one_undo_step() {
    let mut s = blank_session();
    let first = connector(&mut s, 4.0);
    let second = connector(&mut s, 2.0);
    let design = "kelp-eye";
    run(&mut s, "shape.format", json!({"ids": [first], "end_marker": design}));
    let today = {
        let doc = s.document().unwrap();
        assert_eq!(doc.masters.len(), 1);
        doc.masters.iter().next().unwrap().clone()
    };
    let master_id = today.id;
    let today_unique = today.unique_id.clone();
    let today_shapes = today.shapes.clone();
    let today_sheet = today.sheet.clone();
    let old_unique: Arc<str> = Arc::from("{00000000-0000-4000-8000-000000000002}");
    let old = old_master_for(&mut s, master_id, design, &old_unique);
    s.edit("test: guides as parts", |doc| {
        let at = doc.masters.iter().position(|master| master.id == master_id).unwrap();
        let master = Arc::make_mut(doc.masters.get_mut(at).unwrap());
        let group = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        for place in 0..group.children.len() {
            Arc::make_mut(group.children.get_mut(place).unwrap()).kind = ShapeType::Guide;
        }
        Ok(())
    })
    .unwrap();
    let kinds = part_kinds(&s, master_id);
    assert!(kinds.iter().all(|kind| *kind == ShapeType::Guide), "the setup made the parts guides: {kinds:?}");
    let guided_shapes = s.document().unwrap().masters.iter().next().unwrap().shapes.clone();

    let formatted = run(&mut s, "shape.format", json!({"ids": [second], "end_marker": design}));
    assert_eq!(formatted["formatted"], 1);
    {
        let doc = s.document().unwrap();
        assert_eq!(doc.masters.len(), 1, "no second master is made");
        let master = doc.masters.iter().next().unwrap();
        assert_eq!(master.unique_id, today_unique);
        assert_eq!(master.shapes, today_shapes);
        assert_eq!(master.sheet, today_sheet);
    }
    let kinds = part_kinds(&s, master_id);
    assert!(kinds.iter().all(|kind| *kind == ShapeType::Shape), "the guide parts became shapes: {kinds:?}");

    run(&mut s, "edit.undo", json!({}));
    let kinds = part_kinds(&s, master_id);
    assert!(kinds.iter().all(|kind| *kind == ShapeType::Guide), "one undo took the guide back: {kinds:?}");
    let doc = s.document().unwrap();
    assert_eq!(doc.masters.iter().next().unwrap().shapes, guided_shapes, "one undo took the guide shapes back");
    assert_eq!(doc.masters.iter().next().unwrap().sheet, old.sheet, "one undo took the old page sheet back");
    assert_eq!(doc.masters.iter().next().unwrap().unique_id, Some(old_unique), "one undo took the old UniqueID back");
}

/// The number of shapes in `shapes` and their descendants whose fill is red.
fn red_fills(shapes: &ShapeList) -> usize {
    shapes
        .iter()
        .map(|shape| {
            let fill = shape.sheet.cells.get(&CellName::new("FillForegnd")).and_then(|cell| cell.value.as_ref());
            usize::from(fill.is_some_and(|value| value.text().eq_ignore_ascii_case("#ff0000"))) + red_fills(&shape.children)
        })
        .sum()
}

#[test]
fn a_grouped_salt_lantern_with_a_red_dot_keeps_it_when_given_to_a_second_line() {
    let mut s = blank_session();
    let first = connector(&mut s, 4.0);
    let second = connector(&mut s, 2.0);
    run(&mut s, "shape.format", json!({"ids": [first], "end_marker": "salt-lantern"}));
    let parts: Vec<u32> = {
        let doc = s.document().unwrap();
        doc.masters.iter().next().unwrap().shapes.get(0).unwrap().children.iter().map(|part| part.id).collect()
    };
    let dot = parts[1];
    run(&mut s, "master.edit", json!({"master": "Salt Lantern"}));
    run(&mut s, "shape.group", json!({"page": 1, "ids": parts}));
    run(&mut s, "shape.format", json!({"page": 1, "ids": [dot], "fill": "#FF0000"}));
    run(&mut s, "master.close", json!({"update": true}));
    let formatted = run(&mut s, "shape.format", json!({"ids": [second], "end_marker": "salt-lantern"}));
    assert_eq!(formatted["formatted"], 1);
    let doc = s.document().unwrap();
    assert_eq!(doc.masters.len(), 1, "no second master is made");
    let master = doc.masters.iter().next().unwrap();
    assert_eq!(red_fills(&master.shapes), 1, "the dot stays red");
}

#[test]
fn a_master_whose_parts_are_all_shapes_is_left_alone() {
    let mut s = blank_session();
    let first = connector(&mut s, 4.0);
    let second = connector(&mut s, 2.0);
    let design = "reed-spear";
    run(&mut s, "shape.format", json!({"ids": [first], "end_marker": design}));
    let master_id = s.document().unwrap().masters.iter().next().unwrap().id;
    let mine: Arc<str> = Arc::from("{00000000-0000-4000-8000-000000000003}");
    s.edit("test: a person's master", |doc| {
        let at = doc.masters.iter().position(|master| master.id == master_id).unwrap();
        let master = Arc::make_mut(doc.masters.get_mut(at).unwrap());
        master.unique_id = Some(Arc::clone(&mine));
        let group = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let member = Arc::make_mut(group.children.get_mut(0).unwrap());
        Arc::make_mut(&mut member.sheet).cells.insert(CellName::new("Company"), Cell::constant(Value::from_text("Mine")));
        Ok(())
    })
    .unwrap();
    let before = s.document().unwrap().masters.iter().next().unwrap().clone();
    let formatted = run(&mut s, "shape.format", json!({"ids": [second], "end_marker": design}));
    assert_eq!(formatted["formatted"], 1);
    let doc = s.document().unwrap();
    assert_eq!(doc.masters.len(), 1);
    let master = doc.masters.iter().next().unwrap();
    assert_eq!(master.unique_id, Some(mine), "the UniqueID is the person's");
    assert_eq!(master.shapes, before.shapes, "the shapes are the person's");
    assert_eq!(master.sheet, before.sheet, "the page sheet is the person's");
}
