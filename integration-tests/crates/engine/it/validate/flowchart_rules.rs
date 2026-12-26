//! The vectors of the Flowchart Rule Set, the names it reads and the drawings DiaCraft starts with.

use std::sync::Arc;

use diacraft_doc::{Connect, Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::validate::rule_sets;
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::{blank_session, run};

/// A drawing from DiaCraft's Basic Flowchart template, which holds the Flowchart Rule Set, and its page.
fn drawing() -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let page = s.document().unwrap().first_foreground_page().expect("a page").id;
    (s, page)
}

fn id_of(made: &Value) -> u32 {
    u32::try_from(made["id"].as_u64().expect("an id")).unwrap()
}

/// A master of `stencil` dropped with no text.
fn bare(s: &mut Session, page: u32, master: &str, stencil: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": page, "x": x, "y": y})))
}

/// A flowchart master dropped with a text.
fn step(s: &mut Session, page: u32, master: &str, x: f64, y: f64) -> u32 {
    let id = bare(s, page, master, "flowchart", x, y);
    run(s, "shape.set_text", json!({"page": page, "id": id, "text": "Step"}));
    id
}

fn onto(id: u32) -> Value {
    json!({"id": id})
}

fn point(x: f64, y: f64) -> Value {
    json!({"x": x, "y": y})
}

/// A connector drawn with the Connector tool, from one end to the other: a shape or a point.
fn join(s: &mut Session, page: u32, from: Value, to: Value) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": page, "from": from, "to": to, "context": "tool"})))
}

fn layers(s: &mut Session, page: u32, id: u32, layers: &[&str]) {
    run(s, "layer.assign", json!({"page": page, "ids": [id], "layers": layers}));
}

/// The shapes the rule `name_u` raises an issue on, in ascending order; `None` is the issue of a page.
fn on(doc: &Document, name_u: &str) -> Vec<Option<u32>> {
    let checked = diacraft_engine::validate::run(doc, None).validation;
    let rule_of = |set: u32, rule: u32| {
        let set = checked.rule_sets.iter().find(|s| s.id == set).expect("the set of an issue");
        set.rules.iter().find(|r| r.id == rule).expect("the rule of an issue").name_u.clone()
    };
    let mut found: Vec<Option<u32>> = checked.issues.iter().filter(|i| &*rule_of(i.rule_set, i.rule) == name_u).map(|i| i.shape).collect();
    found.sort_unstable();
    found
}

/// The drawing with the master of the shape `id` given other names.
fn renamed(doc: &Document, page: u32, id: u32, name: &str, name_u: &str) -> Document {
    let mut changed = doc.clone();
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let master = doc.shape(&at).and_then(|shape| shape.master).expect("its master");
    let place = changed.masters.iter().position(|m| m.id == master).expect("the master");
    let held = Arc::make_mut(changed.masters.get_mut(place).expect("the master"));
    held.name = Some(name.into());
    held.name_u = Some(name_u.into());
    changed
}

#[test]
fn fr01_only_a_connector_glued_at_one_end_raises_unglued_connector() {
    let (mut s, page) = drawing();
    let (a, b) = (step(&mut s, page, "process", 2.0, 8.0), step(&mut s, page, "process", 2.0, 5.0));
    join(&mut s, page, onto(a), onto(b));
    assert_eq!(on(doc(&s), "UngluedConnector"), [], "glued at both ends");
    let loose = join(&mut s, page, onto(b), point(6.0, 5.0));
    assert_eq!(on(doc(&s), "UngluedConnector"), [Some(loose)]);
}

#[test]
fn fr02_a_shape_with_no_incoming_connector_raises_unless_it_is_a_start_or_end_shape() {
    let (mut s, page) = drawing();
    let process = step(&mut s, page, "process", 2.0, 8.0);
    step(&mut s, page, "terminator", 2.0, 5.0);
    assert_eq!(on(doc(&s), "StartWithoutTerminator"), [Some(process)]);
}

#[test]
fn fr03_a_shape_with_no_outgoing_connector_raises_unless_it_is_a_start_or_end_shape() {
    let (mut s, page) = drawing();
    let process = step(&mut s, page, "process", 2.0, 8.0);
    step(&mut s, page, "terminator", 2.0, 5.0);
    assert_eq!(on(doc(&s), "EndWithoutTerminator"), [Some(process)]);
}

#[test]
fn a_connector_on_the_layer_flowchart_is_a_flowchart_shape() {
    let (mut s, page) = drawing();
    // A flowchart master makes the layer.
    let process = step(&mut s, page, "process", 2.0, 8.0);
    let loose = join(&mut s, page, point(5.0, 5.0), point(7.0, 5.0));
    let not_on_layer = on(doc(&s), "StartWithoutTerminator");
    assert_eq!(not_on_layer, [Some(process)], "off the layer a connector is no flowchart shape");
    layers(&mut s, page, loose, &["Flowchart"]);
    let both = [Some(process), Some(loose)];
    assert_eq!(on(doc(&s), "StartWithoutTerminator"), both, "FR");
    assert_eq!(on(doc(&s), "EndWithoutTerminator"), both, "FR");
    assert_eq!(on(doc(&s), "UnconnectedShape"), both, "FR");
    assert_eq!(on(doc(&s), "NoShapeText"), [Some(loose)], "FR");
}

#[test]
fn fr04_a_start_shape_whose_only_connector_out_has_a_loose_end_starts_nothing() {
    let (mut s, page) = drawing();
    let process = step(&mut s, page, "process", 2.0, 5.0);
    let start = step(&mut s, page, "terminator", 2.0, 8.0);
    join(&mut s, page, onto(start), point(6.0, 8.0));
    assert_eq!(on(doc(&s), "NoStartTerminator"), [None]);
    join(&mut s, page, onto(start), onto(process));
    assert_eq!(on(doc(&s), "NoStartTerminator"), []);
}

#[test]
fn fr05_an_end_shape_whose_only_connector_in_has_a_loose_begin_ends_nothing() {
    let (mut s, page) = drawing();
    let process = step(&mut s, page, "process", 2.0, 8.0);
    let end = step(&mut s, page, "terminator", 2.0, 5.0);
    join(&mut s, page, point(6.0, 5.0), onto(end));
    assert_eq!(on(doc(&s), "NoEndTerminator"), [None]);
    join(&mut s, page, onto(process), onto(end));
    assert_eq!(on(doc(&s), "NoEndTerminator"), []);
}

#[test]
fn fr06_a_shape_connected_to_no_other_raises_unconnected_shape() {
    let (mut s, page) = drawing();
    let alone = step(&mut s, page, "process", 2.0, 8.0);
    assert_eq!(on(doc(&s), "UnconnectedShape"), [Some(alone)]);
    let other = step(&mut s, page, "process", 2.0, 5.0);
    join(&mut s, page, onto(alone), onto(other));
    assert_eq!(on(doc(&s), "UnconnectedShape"), []);
}

/// A Start/End shape `middle` with a Process before it and after it, all connected.
fn through_a_terminator() -> (Session, u32, u32) {
    let (mut s, page) = drawing();
    let before = step(&mut s, page, "process", 2.0, 9.0);
    let middle = step(&mut s, page, "terminator", 2.0, 6.0);
    let after = step(&mut s, page, "process", 2.0, 3.0);
    join(&mut s, page, onto(before), onto(middle));
    join(&mut s, page, onto(middle), onto(after));
    (s, page, middle)
}

#[test]
fn fr07_a_start_or_end_shape_connected_in_and_out_raises_on_the_layer_and_off_it() {
    let (mut s, page, middle) = through_a_terminator();
    assert_eq!(on(doc(&s), "TerminatorInMiddle"), [Some(middle)]);
    layers(&mut s, page, middle, &[]);
    assert_eq!(on(doc(&s), "TerminatorInMiddle"), [Some(middle)], "off the layer too");
}

#[test]
fn fr07_a_start_or_end_shape_counts_connected_shapes_not_glued_connectors() {
    let (mut s, page) = drawing();
    let before = step(&mut s, page, "process", 2.0, 9.0);
    let middle = step(&mut s, page, "terminator", 2.0, 6.0);
    join(&mut s, page, onto(before), onto(middle));
    assert_eq!(on(doc(&s), "TerminatorInMiddle"), [], "connected in only");
    join(&mut s, page, onto(middle), point(6.0, 6.0));
    assert_eq!(on(doc(&s), "TerminatorInMiddle"), [], "a connector with a loose end connects nothing");
}

#[test]
fn fr08_a_decision_with_fewer_than_two_ways_out_raises_on_the_layer_and_off_it() {
    let (mut s, page) = drawing();
    let decision = step(&mut s, page, "decision", 4.0, 7.0);
    let yes = step(&mut s, page, "process", 4.0, 4.0);
    join(&mut s, page, onto(decision), onto(yes));
    assert_eq!(on(doc(&s), "TooFewOutConns"), [Some(decision)]);
    layers(&mut s, page, decision, &[]);
    assert_eq!(on(doc(&s), "TooFewOutConns"), [Some(decision)], "off the layer too");
    join(&mut s, page, onto(decision), point(7.0, 7.0));
    assert_eq!(on(doc(&s), "TooFewOutConns"), [], "two connectors out");
}

#[test]
fn fr09_a_shape_that_is_no_flowchart_shape_with_a_connector_glued_to_it_raises() {
    let (mut s, page) = drawing();
    let process = step(&mut s, page, "process", 2.0, 8.0);
    let other = bare(&mut s, page, "rectangle", "basic", 2.0, 5.0);
    assert_eq!(on(doc(&s), "NonFlowchartShape"), [], "nothing is glued");
    join(&mut s, page, onto(process), onto(other));
    assert_eq!(on(doc(&s), "NonFlowchartShape"), [Some(other)]);
}

#[test]
fn fr09_a_connector_that_is_no_flowchart_shape_and_has_one_glued_to_it_raises() {
    let (mut s, page) = drawing();
    let held = join(&mut s, page, point(1.0, 5.0), point(5.0, 5.0));
    let holding = join(&mut s, page, point(3.0, 2.0), point(3.0, 4.0));
    let mut glued = doc(&s).clone();
    let at = glued.pages.iter().position(|p| p.id == page).unwrap();
    let records = &mut Arc::make_mut(glued.pages.get_mut(at).unwrap()).connects;
    records.push(Connect { from_sheet: holding, from_cell: Some("EndX".into()), to_sheet: held, to_cell: Some("PinX".into()), ..Connect::default() });
    assert_eq!(on(&glued, "NonFlowchartShape"), [Some(held)]);
}

#[test]
fn fr10_a_flowchart_shape_with_no_text_raises() {
    let (mut s, page) = drawing();
    let empty = bare(&mut s, page, "process", "flowchart", 2.0, 8.0);
    step(&mut s, page, "process", 2.0, 5.0);
    assert_eq!(on(doc(&s), "NoShapeText"), [Some(empty)]);
}

#[test]
fn fr10_a_field_beside_words_leaves_the_text_not_empty() {
    let (mut s, page) = drawing();
    let words = step(&mut s, page, "process", 2.0, 5.0);
    run(&mut s, "text.insert_field", json!({"page": page, "id": words, "category": "page", "field": "name"}));
    assert_eq!(on(doc(&s), "NoShapeText"), []);
}

#[test]
fn fr10_a_text_that_is_only_a_field_is_a_text() {
    let (mut s, page) = drawing();
    let field = bare(&mut s, page, "process", "flowchart", 2.0, 8.0);
    run(&mut s, "text.insert_field", json!({"page": page, "id": field, "category": "page", "field": "name"}));
    assert_eq!(on(doc(&s), "NoShapeText"), []);
}

#[test]
fn fr11_a_shape_outside_every_lane_raises_on_the_page() {
    let (mut s, page) = drawing();
    run(&mut s, "swimlane.create", json!({"page": page, "x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 1}));
    step(&mut s, page, "process", 4.0, 5.75);
    assert_eq!(on(doc(&s), "OutsideCFF"), [], "all inside a lane");
    let loose = join(&mut s, page, point(1.0, 1.0), point(2.0, 1.0));
    assert_eq!(on(doc(&s), "OutsideCFF"), [], "a connector off the layer is no flowchart shape");
    layers(&mut s, page, loose, &["Flowchart"]);
    assert_eq!(on(doc(&s), "OutsideCFF"), [None], "a connector on the layer, in no lane");
    let (mut s, page) = drawing();
    run(&mut s, "swimlane.create", json!({"page": page, "x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 1}));
    step(&mut s, page, "process", 4.0, 1.0);
    assert_eq!(on(doc(&s), "OutsideCFF"), [None]);
}

#[test]
fn a_master_is_read_by_its_universal_name_and_the_case_of_it() {
    let (mut s, page) = drawing();
    let shape = step(&mut s, page, "decision", 4.0, 7.0);
    let as_named = |name: &str, name_u: &str| on(&renamed(doc(&s), page, shape, name, name_u), "TooFewOutConns");
    assert_eq!(as_named("Entscheidung", "Decision"), [Some(shape)], "the local name is translated");
    assert_eq!(as_named("Decision", "Entscheidung"), [], "the local name is not read");
    assert_eq!(as_named("decision", "decision"), [], "the case is kept");
    assert_eq!(as_named("Decision 2", "Decision.17"), [Some(shape)], "the name begins with Decision");
    let start = step(&mut s, page, "terminator", 4.0, 4.0);
    let as_named = |name_u: &str| on(&renamed(doc(&s), page, start, "Fin", name_u), "StartWithoutTerminator");
    assert_eq!(as_named("Start/End"), [Some(shape)], "a Start/End shape by its universal name");
    assert_eq!(as_named("Terminator"), [Some(shape)]);
}

#[test]
fn a_master_name_shorter_than_the_words_a_rule_takes_from_it_is_no_error() {
    let (mut s, page) = drawing();
    let shape = step(&mut s, page, "process", 4.0, 7.0);
    // A rule whose filter cannot be worked out leaves the shape out, so an issue shows that the filter worked.
    assert_eq!(on(&renamed(doc(&s), page, shape, "A", "A"), "StartWithoutTerminator"), [Some(shape)]);
}

#[test]
fn no_rule_of_a_shipped_set_calls_len() {
    for set in [rule_sets::flowchart(), rule_sets::diacraft()] {
        for rule in &set.rules {
            for expression in [&rule.filter, &rule.test] {
                assert!(!expression.contains("LEN("), "{}: {expression}", rule.name_u);
            }
        }
    }
}

#[test]
fn the_starter_flowcharts_raise_nothing() {
    let drawings = [
        ("basic_flowchart", None),
        ("cross_functional_flowchart", None),
        ("cross_functional_flowchart", Some("horizontal")),
        ("cross_functional_flowchart", Some("shared_process")),
        ("cross_functional_flowchart", Some("vertical")),
    ];
    for (template, variant) in drawings {
        for units in ["us", "metric"] {
            let mut s = blank_session();
            let mut params = json!({"template": template, "units": units});
            if let Some(variant) = variant {
                params["variant"] = json!(variant);
            }
            run(&mut s, "file.new", params);
            let checked = diacraft_engine::validate::run(doc(&s), None).validation;
            let raised: Vec<(u32, Option<u32>)> = checked.issues.iter().map(|i| (i.rule, i.shape)).collect();
            assert_eq!(raised, [], "{template} {variant:?} {units}");
        }
    }
}
