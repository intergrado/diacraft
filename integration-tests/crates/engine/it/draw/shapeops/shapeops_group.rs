//! A whole group takes part in an operation with the outlines of its members, as if they lay there alone.
//! Numbers are inches on a page of the default scale.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Master, Owner, Shape, ShapeList, ShapeType, Text, TextPart, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::{Op, check_shape_ops};
use serde_json::{Value as Json, json};

use crate::draw::shapeops::shapeops::{
    Build, area, assert_near, assert_unchanged, at, doc, error_of, filled, ids, line, local, made, num, rect, session_with, top,
};
use crate::draw::shapeops::shapeops_cases::text_of;
use crate::{run, snapshot};

const RED: &str = "#FF0000";
const BLUE: &str = "#0000FF";
const GREEN: &str = "#00FF00";
const WHITE: &str = "#FFFFFF";

fn value(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn inches(n: f64) -> Cell {
    Cell::constant(Value::from_text(&format!("{n}"))).with_unit("IN")
}

/// The group `id` whose box is (`x0`, `y0`) to (`x1`, `y1`) on what holds it, with `members` whose places are in the group's own frame, back to front.
pub(crate) fn group(id: u32, (x0, y0, x1, y1): (f64, f64, f64, f64), members: Vec<Shape>) -> Shape {
    let (w, h) = (x1 - x0, y1 - y0);
    let mut shape = Build::new(id, w, h).pin((x0 + x1) / 2.0, (y0 + y1) / 2.0).build();
    shape.kind = ShapeType::Group;
    shape.children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    shape
}

/// G of V41 (ids 1, 2, 3), white with the words "G" of its own: M1 (1,1)-(3,3) red with the words "one" at the back, M2 (2,2)-(4,4) blue. C (id 4) is
/// the square (2.5,2.5)-(5,5) green with the words "C", in front of G.
fn g_and_c() -> Vec<Shape> {
    let m1 = rect(2, (0.0, 0.0, 2.0, 2.0)).cell("FillForegnd", value(RED)).text("one").build();
    let m2 = rect(3, (1.0, 1.0, 3.0, 3.0)).cell("FillForegnd", value(BLUE)).build();
    let mut g = group(1, (1.0, 1.0, 4.0, 4.0), vec![m1, m2]);
    std::sync::Arc::make_mut(&mut g.sheet).cells.insert(CellName::new("FillForegnd"), value(WHITE));
    g.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("G"))], ..Default::default() }));
    let c = rect(4, (2.5, 2.5, 5.0, 5.0)).cell("FillForegnd", value(GREEN)).text("C").build();
    vec![g, c]
}

fn fill(d: &diacraft_doc::Document, id: u32) -> Option<String> {
    local(d, id, "FillForegnd").and_then(|(_, v)| v)
}

fn gone(d: &diacraft_doc::Document, id: u32) -> bool {
    d.find_shape(Owner::Page(1), id).is_none()
}

fn operate(s: &mut Session, command: &str, named: &[u32]) -> Json {
    run(s, command, json!({"ids": named}))
}

/// A master whose group holds three unit rectangles, and an instance of it beside a unit rectangle that names only the master parts `listed`.
fn trio_master(listed: &[u32]) -> Session {
    let mut frame = Build::new(5, 3.0, 1.0).pin(1.5, 0.5).build();
    frame.kind = ShapeType::Group;
    let parts = [(6, (0.0, 0.0, 1.0, 1.0)), (7, (1.0, 0.0, 2.0, 1.0)), (8, (2.0, 0.0, 3.0, 1.0))]
        .into_iter()
        .map(|(id, box_of)| Arc::new(rect(id, box_of).build()))
        .collect();
    frame.children = ShapeList::from_vec(parts);
    let mut instance = Build::new(10, 3.0, 1.0).pin(4.0, 5.0).build();
    instance.kind = ShapeType::Group;
    instance.master = Some(1);
    let members = listed
        .iter()
        .enumerate()
        .map(|(k, of)| {
            let id = 11 + u32::try_from(k).expect("a member id");
            Arc::new(Shape { id, master_shape: Some(*of), ..Shape::new(id) })
        })
        .collect();
    instance.children = ShapeList::from_vec(members);
    let beside = rect(20, (5.0, 4.5, 6.0, 5.5)).build();
    let mut s = session_with(vec![instance, beside]);
    s.edit("add the trio master", |d| {
        d.add_master(Master { id: 1, shapes: ShapeList::from_vec(vec![Arc::new(frame)]), ..Master::default() }).expect("a master");
        Ok(())
    })
    .unwrap();
    s
}

#[test]
fn a_group_alone_is_taken_member_by_member_in_the_look_and_with_the_words_of_its_own_sheet() {
    let mut s = session_with(g_and_c());
    let before = snapshot(&s);
    let id = made(&operate(&mut s, "shape.union", &[1]));
    let d = doc(&s);
    assert_near("Union, the outline of all", area(d, id), 7.0);
    assert_eq!(fill(d, id).as_deref(), Some(WHITE), "the group's own look, not a member's");
    assert_eq!(text_of(d, id).as_deref(), Some("G"), "the group's own words");
    assert!([1, 2, 3].iter().all(|old| gone(d, *old)), "the group goes whole");
    assert_eq!(top(d), [4, id]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), before.document.as_ref().unwrap());
    for (command, want) in [("shape.combine", 6.0), ("shape.intersect", 1.0), ("shape.subtract", 3.0)] {
        let mut s = session_with(g_and_c());
        let id = made(&operate(&mut s, command, &[1]));
        let d = doc(&s);
        assert_near(&format!("{command} of the group alone"), area(d, id), want);
        assert_eq!((fill(d, id).as_deref(), text_of(d, id).as_deref()), (Some(WHITE), Some("G")), "{command}");
    }
}

#[test]
fn the_members_of_a_group_count_one_by_one_beside_another_shape() {
    for (command, named, want_area, want_fill, words) in [
        ("shape.union", [1, 4], 11.0, WHITE, "G"),
        ("shape.union", [4, 1], 11.0, GREEN, "C"),
        ("shape.intersect", [1, 4], 0.25, WHITE, "G"),
        ("shape.subtract", [4, 1], 4.0, GREEN, "C"),
        // The group's lowest member is what is cut, by the other member and by the square.
        ("shape.subtract", [1, 4], 3.0, WHITE, "G"),
    ] {
        let mut s = session_with(g_and_c());
        let id = made(&operate(&mut s, command, &named));
        let d = doc(&s);
        assert_near(&format!("{command} {named:?}: area"), area(d, id), want_area);
        assert_eq!(fill(d, id).as_deref(), Some(want_fill), "{command} {named:?}: fill");
        assert_eq!(text_of(d, id).as_deref(), Some(words), "{command} {named:?}: words");
        assert_eq!(top(d), [id], "{command} {named:?}: nothing else is left");
    }
}

#[test]
fn fragment_of_a_group_cuts_every_outline_and_gives_the_groups_look_and_no_words() {
    for (named, pieces) in [(vec![1], vec![1.0, 3.0, 3.0]), (vec![1, 4], vec![0.25, 0.5, 0.5, 0.75, 2.0, 3.0, 4.0])] {
        let mut s = session_with(g_and_c());
        let made = ids(&operate(&mut s, "shape.fragment", &named), "ids");
        let d = doc(&s);
        let mut areas: Vec<f64> = made.iter().map(|id| area(d, *id)).collect();
        areas.sort_by(f64::total_cmp);
        assert_eq!(areas.len(), pieces.len(), "{named:?}: {areas:?}");
        for (got, want) in areas.iter().zip(&pieces) {
            assert_near("a piece", *got, *want);
        }
        assert!(made.iter().all(|id| text_of(d, *id).is_none() && fill(d, *id).as_deref() == Some(WHITE)), "{named:?}");
    }
}

/// A connector that stays comes unglued from a member that goes with its group, whatever takes the group: no `Connect` row names a shape that is gone.
#[test]
fn a_connector_glued_to_a_member_comes_unglued_when_the_group_is_taken() {
    for command in ["shape.union", "shape.combine", "shape.fragment", "shape.intersect", "shape.subtract", "shape.join", "shape.trim"] {
        let mut s = session_with(g_and_c());
        let connector = crate::draw::shapeops::shapeops_cases::id_of(&run(&mut s, "connector.add", json!({"from": {"id": 4}, "to": {"id": 2}})));
        assert!(doc(&s).page(1).unwrap().connects.iter().any(|c| c.from_sheet == connector && c.to_sheet == 2), "{command}: glued to the member");
        operate(&mut s, command, &[1]);
        let d = doc(&s);
        assert!(d.find_shape(Owner::Page(1), connector).is_some(), "{command}: the connector stays");
        let glued: Vec<(u32, u32)> = d.page(1).unwrap().connects.iter().map(|c| (c.from_sheet, c.to_sheet)).collect();
        assert_eq!(glued, [(connector, 4)], "{command}: the end at C holds, and the end at the member is let go");
    }
}

#[test]
fn a_group_made_by_the_group_command_gives_its_own_white_fill_and_its_words() {
    let a = rect(2, (1.0, 1.0, 3.0, 3.0)).cell("FillForegnd", value(RED)).build();
    let b = rect(3, (2.0, 2.0, 4.0, 4.0)).cell("FillForegnd", value(BLUE)).build();
    let mut s = session_with(vec![a, b]);
    let g = crate::draw::shapeops::shapeops_cases::id_of(&run(&mut s, "shape.group", json!({"ids": [2, 3]})));
    run(&mut s, "shape.set_text", json!({"id": g, "text": "whole"}));
    let id = made(&operate(&mut s, "shape.union", &[g]));
    assert_eq!(run(&mut s, "shape.formatting", json!({"ids": [id]}))["shapes"][0]["fill"], json!("#ffffff"), "the group's own white");
    let d = doc(&s);
    assert_eq!(text_of(d, id).as_deref(), Some("whole"));
    assert_near("area", area(d, id), 7.0);
}

#[test]
fn join_and_trim_take_each_path_of_a_group_by_itself_and_offset_keeps_the_group() {
    let lines = || {
        let a = line(2, (0.0, 0.0), (2.0, 0.0)).build();
        let b = line(3, (2.0, 0.0), (2.0, 2.0)).build();
        vec![group(1, (1.0, 1.0, 3.0, 3.0), vec![a, b])]
    };
    let mut s = session_with(lines());
    let joined = ids(&operate(&mut s, "shape.join", &[1]), "ids");
    assert_eq!(joined.len(), 1, "one shape of the two lines that meet");
    for (cell, want) in [("Width", 2.0), ("Height", 2.0), ("PinX", 2.0), ("PinY", 2.0)] {
        assert_near(cell, num(doc(&s), joined[0], cell), want);
    }
    let mut s = session_with(lines());
    let trimmed = ids(&operate(&mut s, "shape.trim", &[1]), "ids");
    assert_eq!(trimmed.len(), 2, "each line comes back, no cut where only ends meet");
    assert!(trimmed.iter().all(|id| local(doc(&s), *id, "BeginX").is_some()), "as lines");
    let mut s = session_with(g_and_c());
    let copies = ids(&run(&mut s, "shape.offset", json!({"ids": [1], "distance": 0.25})), "ids");
    assert_eq!(copies.len(), 4, "two copies of each member's path");
    let d = doc(&s);
    assert!(!gone(d, 1) && !gone(d, 2), "Offset keeps the group");
    assert!(copies.iter().all(|id| local(d, *id, "FillPattern").and_then(|(_, v)| v).as_deref() == Some("0")), "a copy has no fill");
}

#[test]
fn a_turned_group_in_a_group_is_taken_where_it_is_drawn() {
    // G of V41 turned by 90 degrees about its middle, alone in H.
    let mut g = g_and_c().remove(0);
    let sheet = Arc::make_mut(&mut g.sheet);
    sheet.cells.insert(diacraft_doc::CellName::new("PinX"), inches(1.5));
    sheet.cells.insert(diacraft_doc::CellName::new("PinY"), inches(1.5));
    sheet.cells.insert(diacraft_doc::CellName::new("Angle"), value(&std::f64::consts::FRAC_PI_2.to_string()));
    let h = group(10, (1.0, 1.0, 4.0, 4.0), vec![g]);
    let mut s = session_with(vec![h]);
    let id = made(&operate(&mut s, "shape.union", &[10]));
    let d = doc(&s);
    for (cell, want) in [("Width", 3.0), ("Height", 3.0), ("PinX", 2.5), ("PinY", 2.5)] {
        assert_near(cell, num(d, id, cell), want);
    }
    assert_near("area", area(d, id), 7.0);
    // Turned by 90 degrees about the middle, M1, at the lower left, is at the lower right.
    assert!(filled(d, id, (3.5, 1.5)) && !filled(d, id, (1.5, 1.5)) && filled(d, id, (1.5, 3.5)), "the outline is turned");
}

#[test]
fn a_member_with_no_path_goes_with_the_group_and_is_counted() {
    let text = Build::new(5, 1.0, 1.0).pin(0.5, 0.5).text("t").build();
    let mut picture = Build::new(6, 1.0, 1.0).pin(0.5, 0.5).build();
    picture.kind = ShapeType::Foreign;
    let m1 = rect(2, (0.0, 0.0, 2.0, 2.0)).build();
    let m2 = rect(3, (1.0, 1.0, 3.0, 3.0)).build();
    let mut s = session_with(vec![group(1, (1.0, 1.0, 4.0, 4.0), vec![m1, m2, text, picture])]);
    let result = operate(&mut s, "shape.union", &[1]);
    assert_eq!(result["without_path"], json!(2), "{result}");
    assert_near("area", area(doc(&s), made(&result)), 7.0);
    // A group with no path at all is refused in the words a shape without a path gets.
    let words = |id| Build::new(id, 1.0, 1.0).pin(0.5, 0.5).text("t").build();
    let mut s = session_with(vec![group(1, (1.0, 1.0, 2.0, 2.0), vec![words(2), words(3)])]);
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.union", &json!({"ids": [1]}));
    assert!(error.to_string().contains("no geometry to draw"), "{error}");
    assert_unchanged(&s, &before, "a refused Union");
}

#[test]
fn a_group_that_leaves_a_part_to_its_master_is_refused_by_union_and_with_all_its_parts_unites() {
    for listed in [&[][..], &[6, 7][..]] {
        let mut s = trio_master(listed);
        let before = snapshot(&s);
        let error = error_of(&mut s, "shape.union", &json!({"ids": [10, 20]}));
        assert!(error.to_string().contains("shows parts that only its master holds, and they would be lost"), "{listed:?}: {error}");
        assert_unchanged(&s, &before, "a refused Union");
    }
    let mut s = trio_master(&[6, 7, 8]);
    let id = made(&operate(&mut s, "shape.union", &[10, 20]));
    assert_near("the union of the whole group and the square", area(doc(&s), id), 3.5);
}

#[test]
fn the_locks_of_a_group_and_not_of_its_members_refuse_as_delete_does_and_fit_curve_still_refuses_a_group() {
    let mut members = g_and_c().remove(0);
    let mut m1 = (**members.children.get(0).unwrap()).clone();
    Arc::make_mut(&mut m1.sheet).cells.insert(diacraft_doc::CellName::new("LockDelete"), value("1"));
    members.children = ShapeList::from_vec(vec![Arc::new(m1), Arc::clone(members.children.get(1).unwrap())]);
    let mut s = session_with(vec![members]);
    let _ = made(&operate(&mut s, "shape.union", &[1]));
    let mut held = g_and_c().remove(0);
    Arc::make_mut(&mut held.sheet).cells.insert(diacraft_doc::CellName::new("LockDelete"), value("1"));
    let mut s = session_with(vec![held]);
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.union", &json!({"ids": [1]}));
    assert!(error.to_string().contains("cannot be deleted"), "{error}");
    assert_unchanged(&s, &before, "a locked group");
    let s = session_with(g_and_c());
    let d = doc(&s);
    for op in [Op::Union, Op::Combine, Op::Intersect, Op::Subtract, Op::Join, Op::Fragment, Op::Trim, Op::Offset] {
        assert_eq!(check_shape_ops(d, 1, op, &[1]), Ok(()), "{}", op.id());
    }
    assert!(check_shape_ops(d, 1, Op::FitCurve, &[1]).unwrap_err().contains("is a group"));
    assert_eq!(at(d, 1).path, [0]);
}
