//! A paste on a page of another drawing scale takes the shapes that hold one another as a whole: a container with its members, a structure of
//! lanes, a callout with its target, a door in its wall and a shape with its data graphic look on the paper as they did, and stay tied to one another.
//!
//! Page 1 is 11 by 8.5 inches at 1:1; the page pasted on is at 1/4 in = 1 ft, so a length on the paper is 48 times as long in its drawing units.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run};

const RATIO: f64 = 48.0;

/// The shapes at the top of page `page`, in drawing order.
fn top(d: &Document, page: u32) -> Vec<u32> {
    d.page(page).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// Copies every shape of page 1, pastes them on a page at 1/4 in = 1 ft, and holds each copy to the look of its original on the paper → the new page.
#[track_caller]
fn assert_same_on_paper(what: &str, s: &mut Session) -> u32 {
    let page = id_of(&run(s, "page.add", json!({})));
    run(s, "page.scale", json!({"page": page, "preset": "arch_1_4"}));
    run(s, "edit.copy", json!({"page": 1}));
    run(s, "edit.paste", json!({ "page": page }));
    check_session(s).unwrap();
    let d = doc(s);
    let (originals, copies) = (top(d, 1), top(d, page));
    assert_eq!(originals.len(), copies.len(), "{what}");
    let mut wrong = Vec::new();
    for (place, (original, copy)) in originals.iter().zip(&copies).enumerate() {
        let (was, now) = (shape_corners(d, 1, *original).unwrap(), shape_corners(d, page, *copy).unwrap());
        let same = was.iter().zip(&now).all(|(w, n)| (w.0 * RATIO - n.0).abs() < 1.0e-4 && (w.1 * RATIO - n.1).abs() < 1.0e-4);
        if !same {
            wrong.push(format!("shape {original} (at place {place}): on paper {:?}, was {was:?}", now.map(|p| (p.0 / RATIO, p.1 / RATIO))));
        }
    }
    assert!(wrong.is_empty(), "{what}:\n{}", wrong.join("\n"));
    page
}

#[test]
fn a_container_and_its_members_keep_their_look_and_their_ties() {
    let mut s = blank_session();
    let ids = [drop_shape(&mut s, "rectangle", 3.0, 4.0), drop_shape(&mut s, "ellipse", 6.0, 5.0)];
    run(&mut s, "container.add", json!({"ids": ids, "page": 1}));
    let page = assert_same_on_paper("a container", &mut s);
    assert_same_headings(&s, page);
    let copies = top(doc(&s), page);
    let info = run(&mut s, "container.info", json!({"ids": copies, "page": page}));
    let containers = info["containers"].as_array().unwrap();
    assert_eq!(containers.len(), 1, "{info}");
    assert_eq!(containers[0]["members"].as_array().map(Vec::len), Some(2), "{info}");
}

#[test]
fn a_structure_of_lanes_keeps_its_look() {
    let mut s = blank_session();
    run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 2}));
    let page = assert_same_on_paper("lanes", &mut s);
    assert_same_headings(&s, page);
}

/// The text block of each heading lies on the paper as it did.
#[track_caller]
fn assert_same_headings(s: &Session, page: u32) {
    let d = doc(s);
    let res = Resolver::new(d);
    let block = |page: u32, id: u32| {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap());
        ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight"]
            .map(|name| res.resolve(&at, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap_or(0.0))
    };
    for (original, copy) in top(d, 1).into_iter().zip(top(d, page)) {
        let (was, now) = (block(1, original), block(page, copy));
        assert!(was.iter().zip(now).all(|(w, n)| (w * RATIO - n).abs() < 1.0e-4), "the heading of shape {original}: {now:?}, was {was:?}");
    }
}

#[test]
fn a_callout_keeps_its_place_beside_its_target() {
    let mut s = blank_session();
    let target = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "callout.insert", json!({"ids": [target], "style": "speech_round_box", "text": "Look here"}));
    assert_same_on_paper("a callout", &mut s);
}

#[test]
fn a_door_stays_in_its_wall() {
    let mut s = blank_session();
    drop_shape(&mut s, "walls-doors-windows.wall", 5.0, 4.0);
    drop_shape(&mut s, "walls-doors-windows.door", 5.2, 4.0);
    let page = assert_same_on_paper("a wall with a door", &mut s);
    let copies = top(doc(&s), page);
    let held = |cell: &str| {
        let d = doc(&s);
        let door = d.shape(&d.find_shape(Owner::Page(page), copies[1]).unwrap()).unwrap();
        door.sheet.cell(cell).and_then(|c| c.formula.text().map(str::to_owned)).unwrap_or_default()
    };
    for cell in ["PinX", "PinY"] {
        assert!(held(cell).contains(&format!("Sheet.{}!", copies[0])), "the wall's copy holds the door's: {cell} is {:?}", held(cell));
    }
}

/// The dimension of a wall stands out from it by a length its formulas hold.
#[test]
fn a_dimension_stands_as_far_from_its_wall() {
    let mut s = blank_session();
    let wall = drop_shape(&mut s, "walls-doors-windows.wall", 5.0, 4.0);
    run(&mut s, "shape.run_action", json!({"id": wall, "page": 1, "row": "AddaDimension"}));
    assert_eq!(top(doc(&s), 1).len(), 2, "the wall and its dimension");
    assert_same_on_paper("a wall with its dimension", &mut s);
}

#[test]
fn a_classifier_and_a_figure_with_compartments_keep_their_look() {
    for master in ["uml-class.class", "uml-class.data-type", "bpmn.expanded-sub-process", "c4.boundary"] {
        let mut s = blank_session();
        drop_shape(&mut s, master, 5.0, 4.0);
        assert_same_on_paper(master, &mut s);
    }
}
