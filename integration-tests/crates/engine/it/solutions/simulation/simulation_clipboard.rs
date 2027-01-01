//! A cut or copied step keeps its values in a simulation: into the same drawing and into another, by scenario and resource name, with what was
//! left out said, in one undo step, and from a hostile clipboard without a fault.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Owner, RawNode, RowKey, Value};
use diacraft_engine::external::{self, Kind, Read};
use diacraft_engine::{ClipboardOffer, Session, native_fragment};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::simulation::{cost, element, named, simulate, text};
use crate::{blank_session, check_session, run};

/// The page of [`blank_session`].
const PAGE: u32 = 1;

fn bpsim(scenarios: &str) -> String {
    format!(r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">{scenarios}</bpsim:BPSimData>"#)
}

/// A scenario with the name `name` that counts in `unit`.
fn scenario(name: &str, unit: &str, entries: &str) -> String {
    format!(r#"<bpsim:Scenario id="S1" name="{name}"><bpsim:ScenarioParameters baseTimeUnit="{unit}"/>{entries}</bpsim:Scenario>"#)
}

/// The time 60 minutes and the fixed cost 3 of shape `id`, and its need of `quantity` of the resource `resource`.
fn values(id: u32, resource: u32, quantity: u32) -> String {
    let time = format!(
        r#"<bpsim:ElementParameters elementRef="p{PAGE}.s{id}"><bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="60" timeUnit="min"/></bpsim:ProcessingTime></bpsim:TimeParameters><bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="3"/></bpsim:FixedCost></bpsim:CostParameters></bpsim:ElementParameters>"#
    );
    time + &need(id, resource, &format!("bpsim:getResource('r{resource}',{quantity})"))
}

/// The entry of the role of `resource` on shape `id`.
fn need(id: u32, resource: u32, expression: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="p{PAGE}.s{id}.r{resource}"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{expression}"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
    )
}

/// Gives the drawing the resources `list`, each with its number.
fn resources(s: &mut Session, list: &[(u32, &str)]) {
    s.edit("test: resources", |doc| {
        let mut rows = vec![("BpmnResources".to_owned(), list.iter().map(|(_, name)| *name).collect::<Vec<_>>().join(";"))];
        for (number, name) in list {
            rows.push((format!("BpmnResource_{number}"), (*name).to_owned()));
            rows.push((format!("BpmnResource_{number}_Kind"), "Role".to_owned()));
        }
        for (row, value) in rows {
            let addr = CellAddr::in_row("User", None, RowKey::name(&row), "Value");
            Arc::make_mut(&mut doc.sheet).set_cell(&addr, Cell::constant(Value::from_text(&value)).with_unit("STR")).unwrap();
        }
        Ok(())
    })
    .unwrap();
}

/// A drawing with a task whose values are those of [`values`], in the scenario `Today` in minutes, and Clerk and Finance. → the session and the task.
fn source() -> (Session, u32) {
    let mut s = blank_session();
    resources(&mut s, &[(1, "Clerk"), (2, "Finance")]);
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 4.0);
    simulate(&mut s, &bpsim(&scenario("Today", "min", &values(task, 2, 3))));
    (s, task)
}

/// A drawing with a scenario `name` in `unit` that has no value, and the resources `list`.
fn other(name: &str, unit: &str, list: &[(u32, &str)]) -> Session {
    let mut s = blank_session();
    resources(&mut s, list);
    simulate(&mut s, &bpsim(&scenario(name, unit, "")));
    s
}

fn ids(answer: &Json) -> Vec<u32> {
    answer["ids"].as_array().unwrap_or_else(|| panic!("{answer}")).iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

fn notes(answer: &Json) -> Vec<String> {
    answer["notes"].as_array().map(|notes| notes.iter().map(|note| note.as_str().unwrap().to_owned()).collect()).unwrap_or_default()
}

/// Copies `copied` of `from` and pastes it into `to`, by the shapes format. → the answer of the paste.
fn over(from: &mut Session, copied: &[u32], to: &mut Session) -> Json {
    run(from, "edit.copy", json!({"ids": copied}));
    let bytes = from.clipboard_fragment().unwrap().unwrap().fragment;
    to.receive_clipboard(ClipboardOffer::Shapes(&bytes)).unwrap();
    run(to, "edit.paste", json!({}))
}

/// Puts the bytes of a copy of `copied` of `from`, changed by `edit`, on the clipboard of `to` and pastes them. → the answer.
fn changed(from: &mut Session, copied: &[u32], to: &mut Session, edit: impl FnOnce(&mut native_fragment::Fragment)) -> Json {
    run(from, "edit.copy", json!({"ids": copied}));
    let bytes = from.clipboard_fragment().unwrap().unwrap().fragment;
    let mut fragment = native_fragment::decode(&bytes, &native_fragment::limits()).unwrap();
    edit(&mut fragment);
    let bytes = native_fragment::encode(&fragment).unwrap();
    to.receive_clipboard(ClipboardOffer::Shapes(&bytes)).unwrap();
    run(to, "edit.paste", json!({}))
}

/// The data of a fragment whose `simulation` element holds `inside`.
fn hostile(fragment: &mut native_fragment::Fragment, inside: &str) {
    let mut holder = blank_session();
    simulate(&mut holder, inside);
    fragment.document.diacraft = doc(&holder).diacraft.clone();
}

/// The names of the entries of the pasted shape `id`, role entries included.
fn entries_of(s: &Session, id: u32) -> Vec<String> {
    let start = format!("p{PAGE}.s{id}");
    named(doc(s)).into_iter().filter(|name| *name == start || name.starts_with(&format!("{start}."))).collect()
}

#[test]
fn bpsim_v20_a_cut_and_paste_in_the_same_drawing_keeps_the_time_and_the_cost_on_the_new_number() {
    let (mut s, task) = source();
    run(&mut s, "edit.cut", json!({"ids": [task]}));
    assert_eq!(named(doc(&s)), Vec::<String>::new(), "a cut takes the entries out");
    let pasted = run(&mut s, "edit.paste", json!({}));
    let new = ids(&pasted)[0];
    assert_eq!(notes(&pasted), Vec::<String>::new());
    assert_eq!(entries_of(&s, new), [format!("p{PAGE}.s{new}"), format!("p{PAGE}.s{new}.r2")]);
    let out = text(doc(&s));
    assert!(out.contains(r#"value="60" timeUnit="min""#) && out.contains(r#"value="3""#) && out.contains("bpsim:getResource('r2',3)"), "{out}");
    check_session(&s).unwrap();
}

#[test]
fn bpsim_v20_another_drawing_gets_them_in_the_scenario_of_the_same_name_with_its_own_resource_numbers() {
    let (mut from, task) = source();
    let mut to = other("today", "min", &[(1, "Clerk"), (4, "Finance")]);
    let pasted = over(&mut from, &[task], &mut to);
    let new = ids(&pasted)[0];
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    assert_eq!(entries_of(&to, new), [format!("p{PAGE}.s{new}"), format!("p{PAGE}.s{new}.r4")]);
    let out = text(doc(&to));
    assert!(out.contains("bpsim:getResource('r4',3)") && out.contains(r#"value="60" timeUnit="min""#) && out.contains(r#"name="today""#), "{out}");
    check_session(&to).unwrap();
}

#[test]
fn bpsim_v20_a_drawing_with_no_scenario_gets_the_shape_alone_and_one_note() {
    let (mut from, task) = source();
    let mut to = blank_session();
    let pasted = over(&mut from, &[task], &mut to);
    assert_eq!(ids(&pasted).len(), 1);
    assert_eq!(notes(&pasted), ["The simulation values of 1 shape were left out: this drawing has no scenario named Today."]);
    assert!(element(doc(&to)).is_none(), "no scenario is made");
    check_session(&to).unwrap();
}

#[test]
fn bpsim_e12_a_scenario_renamed_between_the_cut_and_the_paste_leaves_the_values_out() {
    let (mut s, task) = source();
    run(&mut s, "edit.cut", json!({"ids": [task]}));
    simulate(&mut s, &bpsim(&scenario("Tomorrow", "min", "")));
    let pasted = run(&mut s, "edit.paste", json!({}));
    assert_eq!(notes(&pasted), ["The simulation values of 1 shape were left out: this drawing has no scenario named Today."]);
    assert_eq!(entries_of(&s, ids(&pasted)[0]), Vec::<String>::new());
}

#[test]
fn a_resource_the_drawing_lacks_loses_its_need_and_the_note_names_it() {
    let (mut from, task) = source();
    let mut to = other("Today", "min", &[(1, "Clerk")]);
    let pasted = over(&mut from, &[task], &mut to);
    assert_eq!(notes(&pasted), ["The need for Finance was left out: this drawing has no resource named Finance."]);
    assert_eq!(entries_of(&to, ids(&pasted)[0]), [format!("p{PAGE}.s{}", ids(&pasted)[0])], "the time and the cost stay");
}

#[test]
fn an_any_need_loses_only_the_alternative_that_is_not_there() {
    let (mut from, task) = source();
    let any = "bpsim:orResource([bpsim:getResource('r1',1),bpsim:getResource('r2',1)])";
    simulate(&mut from, &bpsim(&scenario("Today", "min", &need(task, 1, any))));
    let mut to = other("Today", "min", &[(7, "Clerk")]);
    let pasted = over(&mut from, &[task], &mut to);
    let new = ids(&pasted)[0];
    assert_eq!(entries_of(&to, new), [format!("p{PAGE}.s{new}.r7")]);
    assert!(text(doc(&to)).contains("bpsim:orResource([bpsim:getResource('r7',1)])"), "{}", text(doc(&to)));
    assert_eq!(notes(&pasted), ["The need for Finance was left out: this drawing has no resource named Finance."]);
}

#[test]
fn a_drawing_in_hours_keeps_60_minutes_as_60_minutes() {
    let (mut from, task) = source();
    let mut to = other("Today", "hour", &[(2, "Finance")]);
    over(&mut from, &[task], &mut to);
    let out = text(doc(&to));
    assert!(out.contains(r#"value="60" timeUnit="min""#) && out.contains(r#"baseTimeUnit="hour""#), "{out}");
}

#[test]
fn the_same_shapes_pasted_twice_have_the_values_twice_and_each_paste_is_one_step() {
    let (mut s, task) = source();
    run(&mut s, "edit.copy", json!({"ids": [task]}));
    let before = text(doc(&s));
    let first = run(&mut s, "edit.paste", json!({}));
    let after_first = text(doc(&s));
    let second = run(&mut s, "edit.paste", json!({}));
    for answer in [&first, &second] {
        assert_eq!(entries_of(&s, ids(answer)[0]).len(), 2, "{answer}");
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(text(doc(&s)), after_first, "Undo of the second paste");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(text(doc(&s)), before, "Undo of the first paste gives the data byte for byte");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(text(doc(&s)), after_first, "Redo gives the paste's");
    check_session(&s).unwrap();
}

/// The probability of one half of the flow `id`.
fn probability(id: u32) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="p{PAGE}.s{id}"><bpsim:ControlParameters><bpsim:Probability><bpsim:FloatingParameter value="0.5"/></bpsim:Probability></bpsim:ControlParameters></bpsim:ElementParameters>"#
    )
}

/// The shapes that the entries of `s` name, each once, in the order of their words.
fn shapes_named(s: &Session) -> Vec<String> {
    let mut shapes: Vec<String> = named(doc(s)).iter().filter_map(|name| name.split(".r").next().map(str::to_owned)).collect();
    shapes.sort_unstable();
    shapes.dedup();
    shapes
}

/// The shapes `ids` as an entry names them, in the order of their words.
fn as_named(ids: &[u32]) -> Vec<String> {
    let mut shapes: Vec<String> = ids.iter().map(|id| format!("p{PAGE}.s{id}")).collect();
    shapes.sort_unstable();
    shapes
}

#[test]
fn a_group_brings_the_values_of_its_members_and_a_flow_between_them() {
    let (mut s, task) = source();
    let second = drop_shape(&mut s, "bpmn.task", 6.0, 4.0);
    let added = run(&mut s, "connector.add", json!({"page": PAGE, "from": {"id": task}, "to": {"id": second}}));
    let flow = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    let entries = values(task, 2, 3) + &values(second, 2, 1) + &probability(flow);
    simulate(&mut s, &bpsim(&scenario("Today", "min", &entries)));
    let group = run(&mut s, "shape.group", json!({"page": PAGE, "ids": [task, second, flow]}));
    let group = u32::try_from(group["id"].as_u64().unwrap()).unwrap();
    let mut to = other("Today", "min", &[(2, "Finance")]);
    let pasted = over(&mut s, &[group], &mut to);
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    let copy = ids(&pasted)[0];
    let made = doc(&to).page(PAGE).unwrap().shapes.iter().find(|shape| shape.id == copy).unwrap();
    let members: Vec<u32> = made.children.iter().map(|shape| shape.id).collect();
    assert_eq!(named(doc(&to)).len(), 5, "a time and a need for each task and the probability of the flow: {:?}", named(doc(&to)));
    assert_eq!(shapes_named(&to), as_named(&members), "each entry names a member of the copy");
    assert!(text(doc(&to)).contains(r#"value="0.5""#), "{}", text(doc(&to)));
    check_session(&to).unwrap();
}

#[test]
fn a_pool_brings_its_own_values_and_those_of_its_members() {
    let mut s = blank_session();
    resources(&mut s, &[(2, "Finance")]);
    let pool = drop_shape(&mut s, "bpmn.pool", 5.0, 5.0);
    let task = drop_shape(&mut s, "bpmn.task", 5.5, 5.0);
    let entries = cost(&format!("p{PAGE}.s{pool}")) + &values(task, 2, 3);
    simulate(&mut s, &bpsim(&scenario("Today", "min", &entries)));
    let mut to = other("Today", "min", &[(2, "Finance")]);
    let pasted = over(&mut s, &[pool], &mut to);
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    assert_eq!(named(doc(&to)).len(), 3, "the cost of the pool, and the time and the need of its task: {:?}", named(doc(&to)));
    let held = shapes_named(&to);
    assert_eq!(held.len(), 2, "{held:?}");
    let made = as_named(&ids(&pasted));
    assert!(held.iter().all(|shape| made.contains(shape)), "{held:?} of {made:?}");
    check_session(&to).unwrap();
}

#[test]
fn a_paste_into_a_master_s_window_takes_no_value_and_says_nothing() {
    let (mut s, task) = source();
    let master = doc(&s).page(PAGE).unwrap().shapes.iter().find(|shape| shape.id == task).unwrap().master.unwrap();
    let before = text(doc(&s));
    run(&mut s, "edit.copy", json!({"ids": [task]}));
    run(&mut s, "master.edit", json!({"master": master}));
    assert!(element(doc(&s)).is_none(), "a master's window has no simulation");
    let pasted = run(&mut s, "edit.paste", json!({}));
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    assert!(element(doc(&s)).is_none(), "{}", text(doc(&s)));
    run(&mut s, "master.close", json!({"update": false}));
    assert_eq!(text(doc(&s)), before, "the drawing keeps what it had");
}

#[test]
fn a_copy_of_shapes_with_no_value_holds_no_simulation() {
    let (mut s, _) = source();
    let plain = drop_shape(&mut s, "bpmn.task", 6.0, 4.0);
    run(&mut s, "edit.copy", json!({"ids": [plain]}));
    let bytes = s.clipboard_fragment().unwrap().unwrap().fragment;
    let fragment = native_fragment::decode(&bytes, &native_fragment::limits()).unwrap();
    assert!(fragment.document.diacraft.is_none());
}

#[test]
fn a_fragment_holds_the_values_of_the_copied_shapes_and_the_resources_they_name() {
    let (mut s, task) = source();
    run(&mut s, "edit.copy", json!({"ids": [task]}));
    let bytes = s.clipboard_fragment().unwrap().unwrap().fragment;
    let fragment = native_fragment::decode(&bytes, &native_fragment::limits()).unwrap();
    let simulation = fragment.document.diacraft_child("simulation").unwrap();
    let local = |node: &RawNode| match node {
        RawNode::Element(el) => Some((diacraft_doc::local_name(&el.name).to_owned(), el.attrs.get("name").map(str::to_owned))),
        _ => None,
    };
    let children: Vec<_> = simulation.children.iter().filter_map(local).collect();
    assert_eq!(children, [("BPSimData".to_owned(), None), ("resource".to_owned(), Some("Finance".to_owned()))]);
}

#[test]
fn what_another_program_copied_carries_none_and_says_nothing() {
    let mut s = other("Today", "min", &[]);
    let svg = b"<svg xmlns='http://www.w3.org/2000/svg' width='96' height='96'><rect width='96' height='48'/></svg>";
    let Ok(Read::Content(content)) = external::read(Kind::Svg, svg) else { panic!("the picture is read") };
    s.receive_clipboard(ClipboardOffer::External(&Arc::from(content))).unwrap();
    let before = text(doc(&s));
    let pasted = run(&mut s, "edit.paste_external", json!({}));
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    assert_eq!(text(doc(&s)), before);
}

#[test]
fn a_hostile_fragment_leaves_out_what_it_cannot_say_and_pastes_the_shapes() {
    let (mut from, task) = source();

    // Sixty-five scenarios are past the limit of the read: one note, and the shape comes.
    let many: String = (0..65).map(|n| format!(r#"<bpsim:Scenario id="S{n}" name="Today">{}</bpsim:Scenario>"#, values(task, 2, 1))).collect();
    let mut to = other("Today", "min", &[(2, "Finance")]);
    let pasted = changed(&mut from, &[task], &mut to, |fragment| hostile(fragment, &bpsim(&many)));
    assert_eq!(ids(&pasted).len(), 1);
    assert_eq!(notes(&pasted), ["The simulation values of the copied shapes were left out: they cannot be read."]);
    assert_eq!(named(doc(&to)), Vec::<String>::new());

    // A key past every number, and one of a shape this drawing has and the fragment has not: a Task takes a run of numbers for its parts, so the second one here is past those of the copy.
    let mut to = other("Today", "min", &[(2, "Finance")]);
    let held = [2.0, 5.0].map(|x| drop_shape(&mut to, "bpmn.task", x, 2.0))[1];
    let keys = values(999, 2, 1) + &values(task, 2, 1) + &values(held, 2, 1);
    let inside = bpsim(&scenario("Today", "min", &keys)) + r#"<dc:resource n="2" name="Finance" kind="role"/>"#;
    let pasted = changed(&mut from, &[task], &mut to, |fragment| {
        let pages = fragment.document.pages.iter().map(|page| page.id);
        assert!(pages.into_iter().all(|page| fragment.document.find_shape(Owner::Page(page), held).is_none()), "the fragment has no shape {held}");
        hostile(fragment, &inside);
    });
    let new = ids(&pasted)[0];
    assert_ne!(new, held);
    assert_eq!(named(doc(&to)), [format!("p{PAGE}.s{new}"), format!("p{PAGE}.s{new}.r2")], "no entry reaches another shape");

    // A selection that does not end, and two resources of one number: no fault, and the first number counts.
    let selection = need(task, 2, &"bpsim:orResource([bpsim:getResource('r2',1),".repeat(200));
    let resources = r#"<dc:resource n="2" name="Finance" kind="role"/><dc:resource n="2" name="Nobody" kind="role"/>"#;
    let inside = bpsim(&scenario("Today", "min", &selection)) + resources;
    let mut to = other("Today", "min", &[(2, "Finance")]);
    let pasted = changed(&mut from, &[task], &mut to, |fragment| hostile(fragment, &inside));
    assert_eq!(ids(&pasted).len(), 1);
    check_session(&to).unwrap();
}
