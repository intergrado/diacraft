//! What of a drawing is no element of the process, and what of it keeps the drawing unsaved.

use super::*;

/// The drawing. → what a person deletes from it, and its second page.
fn v19() -> (Drawing, Vec<u32>, u32) {
    let mut d = Drawing::new();
    let [start, task, end] = [("start-event", "S"), ("task", "T"), ("end-event", "E")].map(|(master, name)| d.drop(1, master, name));
    d.plain_line(1, start, task);
    d.plain_line(1, task, end);
    let note = d.rectangle(1, "Note");
    let line = d.plain_line(1, task, note);
    let hidden = d.drop(1, "task", "Later");
    d.hide(1, &[hidden]);
    let second = d.page("Second");
    d.rectangle(second, "Circle");
    (d, vec![note, line, hidden], second)
}

/// What a person drew and the file lacks keeps the drawing unsaved.
#[test]
fn v19_a_drawing_with_other_shapes_stays_unsaved_until_they_are_gone() {
    let (mut d, others, second) = v19();
    let dir = Dir::new();
    let saved = run(&mut d.s, "file.save_as", json!({"path": dir.path("a.bpmn")}));
    let out = Out { root: xml::parse(&dir.read("a.bpmn")).unwrap(), answer: saved, dir };
    assert_eq!(out.processes(), ["process Page-1 [startEvent S, task T, endEvent E]"]);
    let flows: Vec<_> = out.all("sequenceFlow").into_iter().map(|flow| ends(flow).map(|end| name(out.with_id(&end)))).collect();
    assert_eq!(flows, [["S", "T"], ["T", "E"]]);
    out.assert_noted("bpmn_write_lines_as_flows", 2, &["S to T", "T to E"]);
    assert_eq!(out.noted("bpmn_write_shapes_left_out").0, 2, "the rectangle and the line to it, and not the shape of the second page");
    assert_eq!(out.noted("bpmn_write_shapes_left_out").1[0], "Note");
    out.assert_noted("bpmn_write_hidden_left_out", 1, &["Later"]);
    out.assert_noted("bpmn_write_pages_left_out", 1, &["Second"]);
    assert_eq!(out.classes().len(), 4);
    assert_eq!((&out.answer["dirty"], d.s.is_dirty()), (&json!(true), true));

    run(&mut d.s, "shape.delete", json!({"page": 1, "ids": others}));
    let saved = run(&mut d.s, "file.save", json!({}));
    assert_eq!(saved["dirty"], true, "the second page still holds a shape");
    run(&mut d.s, "page.delete", json!({"id": second}));
    let saved = run(&mut d.s, "file.save", json!({}));
    let classes = |saved: &Value| -> Vec<Value> { saved["written"]["notes"].as_array().unwrap().iter().map(|note| note["class"].clone()).collect() };
    assert_eq!((&saved["dirty"], classes(&saved)), (&json!(false), vec![json!("bpmn_write_lines_as_flows")]));
    d.page("Blank");
    let saved = run(&mut d.s, "file.save", json!({}));
    assert_eq!((&saved["dirty"], &saved["written"]["notes"][0]["cases"]), (&json!(false), &json!(["Blank"])), "a blank page is named");
}

/// A drawing whose elements are all hidden has none for the file.
#[test]
fn a_drawing_of_hidden_elements_is_refused() {
    let mut d = Drawing::new();
    let task = d.drop(1, "task", "T");
    d.hide(1, &[task]);
    let words = d.refusal();
    assert!(words.contains("this drawing holds no BPMN shape"), "{words}");
}

/// A shape is hidden when every layer that it is on is.
#[test]
fn a_shape_on_a_shown_layer_too_is_written() {
    let mut d = Drawing::new();
    let task = d.drop(1, "task", "T");
    d.hide(1, &[task]);
    run(&mut d.s, "layer.add", json!({"page": 1, "name": "Shown"}));
    run(&mut d.s, "layer.assign", json!({"page": 1, "ids": [task], "layers": ["Shown"], "mode": "add"}));
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [task T]"]);
    assert_eq!(out.classes(), [""; 0]);
}

/// What stands in a hidden sub-process and is shown itself is written where the sub-process would be.
#[test]
fn a_step_in_a_hidden_sub_process_stands_outside_it() {
    let mut d = Drawing::new();
    let wide = d.drop(1, "expanded-sub-process", "X");
    d.put(1, wide, "task", "T");
    d.hide(1, &[wide]);
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [task T]"]);
    out.assert_noted("bpmn_write_hidden_left_out", 1, &["X"]);
}

/// A group is counted once, and not at all when an element is in it, whose other members are counted each.
#[test]
fn a_group_is_one_shape_unless_it_holds_an_element() {
    let mut d = Drawing::new();
    d.drop(1, "task", "T");
    let plain = [d.rectangle(1, "One"), d.rectangle(1, "Two")];
    let group = id_at(&run(&mut d.s, "shape.group", json!({"page": 1, "ids": plain})), "id");
    d.write(1, group, "Pair");
    let mixed = [d.drop(1, "task", "Member"), d.rectangle(1, "Beside")];
    run(&mut d.s, "shape.group", json!({"page": 1, "ids": mixed}));
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [task T, task Member]"]);
    out.assert_noted("bpmn_write_shapes_left_out", 2, &["Pair", "Beside"]);
}

/// The frame, the lists and the headings of a pool are no shapes beside it.
#[test]
fn a_pool_is_counted_as_nothing() {
    let mut d = Drawing::new();
    let (_, lane) = d.pool(1, "Shop", 5.0);
    d.put(1, lane, "task", "T");
    assert_eq!(d.export().classes(), [""; 0]);
}
