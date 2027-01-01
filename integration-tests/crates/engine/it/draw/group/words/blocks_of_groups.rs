//! **The text block tools of a group move the words that are seen** (of `docs/commands/text.md`): `text.block`, `text.block_move`, `text.block_resize` and
//! `text.block_rotate` on a group whose words stand on a member act on that member's block, and the answer names the shape asked for. The Reposition Text handle of an event,
//! which is not shown, and the move of its block stay together. A save as a draw.io file names the group's data by the words.

use diacraft_doc::{Owner, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::typing_target;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::stencil::model::figure_scale::page_at;
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, run};

/// A Task with the words "Review", and the member that holds them.
fn task(s: &mut Session) -> (u32, u32) {
    named(s, "bpmn.task", "Review")
}

/// A shape of `master` at (4, 5) with the words `words`, and the shape that typing on it reaches.
fn named(s: &mut Session, master: &str, words: &str) -> (u32, u32) {
    let page = doc(s).pages.get(0).unwrap().id;
    let id = id_of(&run(s, "shape.drop", json!({"master": master, "page": page, "x": 4.0, "y": 5.0})));
    run(s, "shape.set_text", json!({"id": id, "text": words}));
    (id, typing_target(doc(s), page, id))
}

/// What `text.block` says of the shape `id`.
fn block(s: &mut Session, id: u32) -> Value {
    run(s, "text.block", json!({"id": id}))
}

/// The corners of a block of [`block`], on the page, in inches.
fn corners(block: &Value) -> Vec<(f64, f64)> {
    block["corners"].as_array().unwrap().iter().map(|c| (c[0].as_f64().unwrap(), c[1].as_f64().unwrap())).collect()
}

/// The corners of the block of `id`.
fn at(s: &mut Session, id: u32) -> Vec<(f64, f64)> {
    corners(&block(s, id))
}

#[track_caller]
fn same(a: &[(f64, f64)], b: &[(f64, f64)], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    for (p, q) in a.iter().zip(b) {
        assert!((p.0 - q.0).abs() < 1e-4 && (p.1 - q.1).abs() < 1e-4, "{what}: {a:?} and {b:?}");
    }
}

/// `corners` moved by (`dx`, `dy`).
fn by(corners: &[(f64, f64)], (dx, dy): (f64, f64)) -> Vec<(f64, f64)> {
    corners.iter().map(|c| (c.0 + dx, c.1 + dy)).collect()
}

/// The characters the shape `id` holds itself.
fn own_words(s: &Session, id: u32) -> String {
    let d = doc(s);
    let page = d.pages.get(0).unwrap().id;
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    let parts = d.shape(&at).and_then(|shape| shape.text.as_ref()).map(|text| text.parts.clone()).unwrap_or_default();
    parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect::<String>().trim_end().to_owned()
}

#[test]
fn the_block_commands_of_a_task_move_resize_and_turn_the_block_that_holds_its_words() {
    let mut s = page_at(1.0);
    let (task, label) = task(&mut s);
    assert_ne!(label, task);
    let first = at(&mut s, label);
    same(&at(&mut s, task), &first, "text.block of the Task is the block of its words");
    assert_eq!(block(&mut s, task)["id"], task, "the answer names the shape asked for");

    let moved = run(&mut s, "text.block_move", json!({"id": task, "dx": 0.5, "dy": 0.25}));
    assert_eq!((&moved["id"], &moved["changed"]), (&json!(task), &json!(true)));
    let after = by(&first, (0.5, 0.25));
    same(&at(&mut s, label), &after, "the words moved by the distance");

    let corner = after[0];
    let sized = run(&mut s, "text.block_resize", json!({"id": task, "x": corner.0, "y": corner.1, "width": 2.0, "height": 0.5}));
    assert_eq!(sized["id"], task);
    let block_of_words = block(&mut s, label);
    assert!((block_of_words["width"].as_f64().unwrap() - 2.0).abs() < 1e-6 && (block_of_words["height"].as_f64().unwrap() - 0.5).abs() < 1e-6);
    same(&corners(&block_of_words)[..1], &[corner], "the corner stays where it was asked");

    let direction = block_of_words["direction"].as_f64().unwrap();
    assert_eq!(run(&mut s, "text.block_rotate", json!({"id": task, "by": 30.0}))["id"], task);
    assert!((block(&mut s, label)["direction"].as_f64().unwrap() - direction - 30.0).abs() < 1e-6);

    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    same(&at(&mut s, label), &first, "one undo step for each command");
    assert_eq!(own_words(&s, label), "Review");
}

#[test]
fn a_turned_and_flipped_task_moves_its_words_by_the_distance_on_the_page() {
    let mut s = page_at(1.0);
    let (task, label) = task(&mut s);
    run(&mut s, "shape.rotate", json!({"ids": [task], "by": 30}));
    run(&mut s, "shape.flip", json!({"ids": [task], "axis": "horizontal"}));
    let before = at(&mut s, label);
    same(&at(&mut s, task), &before, "turned and flipped");
    run(&mut s, "text.block_move", json!({"id": task, "dx": 0.5, "dy": -0.25}));
    same(&at(&mut s, label), &by(&before, (0.5, -0.25)), "the words");
}

/// The place of the Reposition Text handle of the event `id` on the page.
fn handle(s: &mut Session, id: u32) -> (f64, f64) {
    let handles = run(s, "shape.controls", json!({"id": id}));
    let handle = &handles["handles"][0];
    (handle["x"].as_f64().unwrap(), handle["y"].as_f64().unwrap())
}

#[test]
fn the_text_block_tool_and_the_reposition_text_handle_of_an_event_move_together() {
    for master in ["bpmn.start-event", "bpmn.intermediate-event", "bpmn.end-event"] {
        let mut s = page_at(1.0);
        let (event, label) = named(&mut s, master, "Go");
        assert_ne!(label, event, "{master}");
        let (words, grip) = (at(&mut s, label), handle(&mut s, event));

        run(&mut s, "text.block_move", json!({"id": event, "dx": 0.5, "dy": -0.25}));
        same(&at(&mut s, label), &by(&words, (0.5, -0.25)), master);
        same(&[handle(&mut s, event)], &by(&[grip], (0.5, -0.25)), "the handle goes with the words");

        // The handle is put elsewhere through its cells, as it is not shown to be dragged.
        let (words, grip) = (at(&mut s, label), handle(&mut s, event));
        for (cell, formula) in [("Controls.Row_1", "Width*0.25"), ("Controls.Row_1.Y", "Height*-0.75")] {
            run(&mut s, "sheet.set_cell", json!({"id": event, "cell": cell, "formula": formula}));
        }
        let to = handle(&mut s, event);
        let moved = (to.0 - grip.0, to.1 - grip.1);
        assert!(moved.0.abs() > 0.05 && moved.1.abs() > 0.05, "{master}: the handle moved: {grip:?} to {to:?}");
        same(&at(&mut s, label), &by(&words, moved), "and the words go with the handle, after the tool too");

        run(&mut s, "text.block_move", json!({"id": event, "dx": 0.1, "dy": 0.0}));
        same(&[handle(&mut s, event)], &by(&[to], (0.1, 0.0)), "and again");
    }
}

#[test]
fn a_guard_on_the_block_of_the_member_refuses_and_changes_nothing() {
    let mut s = page_at(1.0);
    let (task, label) = task(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": label, "cell": "TxtPinX", "formula": "GUARD(Width*0.5)"}));
    let before = at(&mut s, label);
    let revision = s.revision();
    let why = s.execute("text.block_move", &json!({"id": task, "dx": 0.5, "dy": 0.25})).unwrap_err().to_string();
    assert!(why.contains("GUARD"), "{why}");
    assert_eq!(s.revision(), revision);
    same(&at(&mut s, label), &before, "nothing moved");
}

#[test]
fn a_member_on_a_locked_layer_refuses_the_block_commands_and_the_words() {
    let mut s = page_at(1.0);
    let (task, label) = task(&mut s);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [label], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let revision = s.revision();
    for (command, params) in [
        ("text.block_move", json!({"id": task, "dx": 0.5, "dy": 0.0})),
        ("text.block_resize", json!({"id": task, "x": 1.0, "y": 1.0, "width": 2.0, "height": 1.0})),
        ("text.block_rotate", json!({"id": task, "by": 30.0})),
        ("shape.set_text", json!({"id": task, "text": "Other"})),
    ] {
        let why = s.execute(command, &params).unwrap_err().to_string();
        assert!(why.contains("locked") && why.contains("Frozen"), "{command}: {why}");
    }
    assert_eq!(s.revision(), revision);
    assert_eq!(own_words(&s, label), "Review");
}

#[test]
fn a_moved_block_of_a_task_is_there_again_after_each_format() {
    let mut s = page_at(1.0);
    let (task, _) = task(&mut s);
    run(&mut s, "text.block_move", json!({"id": task, "dx": 0.5, "dy": 0.25}));
    let moved = at(&mut s, task);
    let dir = Dir::new();
    for name in ["moved.vsdx", "moved.odg", "moved.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = blank_session();
        run(&mut back, "file.open", json!({ "path": path }));
        let page = doc(&back).pages.get(0).unwrap();
        let group = page.shapes.iter().next().unwrap().id;
        same(&at(&mut back, group), &moved, name);
    }
}

#[test]
fn the_block_of_a_containers_heading_is_the_one_its_block_commands_move() {
    let mut s = page_at(1.0);
    let page = doc(&s).pages.get(0).unwrap().id;
    let rect = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 4.0, "y": 5.0})));
    // A design container holds its heading on a member.
    let container = id_of(&run(&mut s, "container.add", json!({"ids": [rect], "page": page, "style": "marsh-header", "heading": "Stage"})));
    let title = typing_target(doc(&s), page, container);
    assert_ne!(title, container);
    let before = at(&mut s, title);
    same(&at(&mut s, container), &before, "the block shown");
    run(&mut s, "text.block_move", json!({"id": container, "dx": 0.25, "dy": 0.0}));
    same(&at(&mut s, title), &by(&before, (0.25, 0.0)), "the heading moved");
}

#[test]
fn a_draw_io_file_names_the_data_of_a_task_by_its_words_and_draws_them_once() {
    let mut s = page_at(1.0);
    let (_, label) = task(&mut s);
    assert_eq!(own_words(&s, label), "Review");
    let dir = Dir::new();
    let path = dir.path("task.drawio");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let xml = std::fs::read_to_string(&path).unwrap();
    let object = xml.split("<UserObject ").nth(1).expect("the Task has Shape Data, so it is a UserObject");
    let (attributes, cell) = object.split_once("<mxCell ").unwrap();
    assert!(attributes.contains("label=\"Review\""), "the data is named by the words: {attributes}");
    let style = cell.split("style=\"").nth(1).unwrap().split('"').next().unwrap();
    assert!(style.split(';').any(|key| key == "noLabel=1"), "and draws none of them itself: {style}");

    let mut back = blank_session();
    run(&mut back, "file.open", json!({ "path": path }));
    let group = doc(&back).pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    assert_eq!(own_words(&back, group), "", "the name is no second label of the group");
    let found = run(&mut back, "edit.find", json!({"what": "Review"}));
    assert_eq!(found["matches"].as_array().map(Vec::len), Some(1), "{found}");
}
