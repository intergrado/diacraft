//! The simulation commands: what they refuse, what bounds they hold, and what Change Shape, Undo and saving do with the values.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use proptest::prelude::*;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::simulation::{cost, simulate, text};
use crate::support::simulation_drawing::{Process, process, refused, values_of};

/// One call that gives or takes a value, with what `simulation.values` answers for the shape afterwards.
#[derive(Debug, Clone)]
enum Edit {
    Cost(u32),
    Time(u32),
    NoTime,
    Arrivals(u32),
    Probability(u32),
    Needs { any: bool, clerk: u32, finance: u32 },
}

fn set(s: &mut Session, params: Json) -> Json {
    run(s, "simulation.set", params)
}

fn number(value: &Json) -> u32 {
    u32::try_from(value.as_u64().unwrap_or_else(|| panic!("not a number: {value}"))).unwrap()
}

fn need(resource: u32, quantity: u32) -> Json {
    json!({"resource": resource, "quantity": quantity})
}

/// A simulation that holds `scenarios`.
fn data(scenarios: &str) -> String {
    format!(r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">{scenarios}</bpsim:BPSimData>"#)
}

/// An entry that gives `element` a processing time of `minutes`.
fn time_entry(element: &str, minutes: u32) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="{minutes}" timeUnit="min"/></bpsim:ProcessingTime></bpsim:TimeParameters></bpsim:ElementParameters>"#
    )
}

#[test]
fn each_refusal_names_the_first_fault_and_changes_nothing() {
    let mut p = process();
    simulate(
        &mut p.s,
        &data(
            r#"<bpsim:Scenario id="S1" name="Today"/><bpsim:Scenario id="S2" name="Two clerks" inherits="S1"/><bpsim:Scenario id="S3" name="Results of Today" result="S1"/>"#,
        ),
    );
    let (start, task, end, out) = (p.start, p.task, p.end, p.out);
    let none = "The drawing has no scenario S4.";
    let results = "Results of Today holds the results of a run. Choose another scenario.";
    let arrivals = "Arrivals are a whole number from 0 to 1,000,000,000.";
    let cases = [
        ("simulation.set", json!({"scenario": "S4", "ids": [task], "cost": 1}), none),
        ("simulation.values", json!({"scenario": "S4"}), none),
        ("simulation.scenario", json!({"scenario": "S4"}), none),
        ("simulation.scenario_set", json!({"scenario": "S4", "level": 2}), none),
        ("simulation.scenario_delete", json!({"scenario": "S4"}), none),
        ("simulation.scenario_add", json!({"copy_of": "S4"}), none),
        ("simulation.set", json!({"scenario": "S3", "ids": [task], "cost": 1}), results),
        ("simulation.scenario_set", json!({"scenario": "S3", "level": 2}), results),
        ("simulation.scenario_add", json!({"copy_of": "S3"}), results),
        ("simulation.set", json!({"ids": [task, end], "time": 5}), "An end event takes no processing time."),
        ("simulation.set", json!({"ids": [out], "probability": 1.5}), "A probability is from 0 to 1."),
        ("simulation.set", json!({"ids": [start], "arrivals": 1_000_000_001_u64}), arrivals),
        ("simulation.set", json!({"ids": [start], "arrivals": 1.5}), arrivals),
        ("simulation.set", json!({"ids": [task], "needs": {"all": [need(9, 1)]}}), "The drawing has no resource 9."),
        ("simulation.set", json!({"resource": 9, "quantity": 1}), "The drawing has no resource 9."),
        ("simulation.values", json!({"resource": 9}), "The drawing has no resource 9."),
        ("simulation.set", json!({"ids": [task], "needs": {"any": [need(1, 1), need(1, 2)]}}), "Clerk is named twice."),
        ("simulation.set", json!({"ids": [task], "needs": {"all": [], "any": []}}), "`needs` must be"),
        ("simulation.scenario_add", json!({"name": "today"}), "Another scenario is named Today."),
        ("simulation.scenario_set", json!({"scenario": "S2", "name": "Today"}), "Another scenario is named Today."),
        ("simulation.scenario_delete", json!({"scenario": "S1"}), "Two clerks takes values from Today. Delete Two clerks first."),
        ("simulation.set", json!({"ids": [task], "time": 5, "colour": 1}), "unknown parameter `colour`"),
        ("simulation.set", json!({"ids": [task]}), "give at least one of"),
        ("simulation.set", json!({"ids": [task], "resource": 1, "cost": 1}), "one of the two"),
    ];
    for (command, params, words) in cases {
        let error = refused(&mut p.s, command, params);
        assert!(error.contains(words), "{command}: {error}");
    }
}

/// A name of a scenario may hold a tab or a line end, and a call may name anything: what a refusal says of it has no control character and is short.
#[test]
fn a_refusal_shows_the_names_and_ids_it_holds_escaped_and_cut() {
    let mut p = process();
    run(&mut p.s, "simulation.scenario_add", json!({"name": "two\nlines"}));
    run(&mut p.s, "simulation.scenario_add", json!({"name": "a\ttab"}));
    let long = "S".repeat(5_000);
    let cases = [
        ("simulation.scenario_add", json!({"name": "TWO\nlines"}), r"Another scenario is named two\nlines."),
        ("simulation.scenario_set", json!({"scenario": "S1", "name": "a\ttab"}), r"Another scenario is named a\ttab."),
        ("simulation.scenario", json!({"scenario": "S\u{0}4"}), "The drawing has no scenario S"),
        ("simulation.scenario_delete", json!({"scenario": "S\n4"}), r"The drawing has no scenario S\n4."),
        ("simulation.set", json!({"scenario": long, "ids": [p.task], "cost": 1}), "…."),
    ];
    for (command, params, words) in cases {
        let error = refused(&mut p.s, command, params);
        assert!(error.contains(words) && !error.chars().any(char::is_control) && error.chars().count() < 200, "{command}: {error:?}");
    }
}

#[test]
fn a_drawing_holds_64_scenarios_and_no_65th() {
    let mut p = process();
    for at in 1..=64 {
        let answer = run(&mut p.s, "simulation.scenario_add", json!({}));
        assert_eq!(answer, json!({"scenario": format!("S{at}"), "name": format!("Scenario {at}")}));
    }
    let error = refused(&mut p.s, "simulation.scenario_add", json!({}));
    assert!(error.contains("A drawing holds at most 64 scenarios."), "{error}");
}

#[test]
fn ids_are_1_to_4096_numbers_of_shapes_of_one_page() {
    let mut p = process();
    let task = p.task;
    let many = |count: usize| vec![task; count];
    assert_eq!(set(&mut p.s, json!({"ids": many(4096), "cost": 1}))["changed"], json!(true));
    let words = "`ids` must hold between 1 and 4096 shape ids";
    for (command, params) in [
        ("simulation.set", json!({"ids": many(4097), "cost": 2})),
        ("simulation.values", json!({"ids": many(4097)})),
        ("simulation.rows_add", json!({"ids": many(4097)})),
    ] {
        let error = refused(&mut p.s, command, params);
        assert!(error.contains(words), "{command}: {error}");
    }
    let page = number(&run(&mut p.s, "page.add", json!({}))["id"]);
    let drop = |s: &mut Session| number(&run(s, "shape.drop", json!({"master": "bpmn.task", "page": page, "x": 2, "y": 2}))["id"]);
    // Each page numbers its shapes from 1, members of groups included, so the first number that page 1 lacks is past all of its own.
    let mut far = drop(&mut p.s);
    while doc(&p.s).find_shape(Owner::Page(1), far).is_some() {
        far = drop(&mut p.s);
    }
    let error = refused(&mut p.s, "simulation.set", json!({"ids": [task, far], "page": 1, "cost": 2}));
    assert!(error.contains("has no shape"), "{error}");
}

#[test]
fn values_of_5_000_elements_answers_4_096_of_them_and_says_that_there_are_more() {
    let dir = Dir::new();
    let rows = r#"<Section N="User"><Row N="msvShapeCategories"><Cell N="Value" V="Task" U="STR"/></Row></Section><Section N="Property"><Row N="BpmnElementType"><Cell N="Value" V="Sub-Process" U="STR"/></Row></Section>"#;
    let shapes: String = (1..=5_000).map(|id| shape(id, rows)).collect();
    let file = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shapes)).build();
    let mut s = opened(&dir.write("tasks.vsdx", &file));
    let answer = run(&mut s, "simulation.values", json!({}));
    assert_eq!((answer["values"].as_array().map(Vec::len), &answer["more"]), (Some(4096), &json!(true)));
}

#[test]
fn change_shape_keeps_what_the_new_kind_takes_and_undo_brings_all_back() {
    let mut p = process();
    set(&mut p.s, json!({"ids": [p.task], "time": 5, "cost": 2, "needs": {"all": [need(2, 1)]}}));
    let before = text(doc(&p.s));
    for (master, kept) in [("bpmn.gateway", false), ("bpmn.sub-process", true)] {
        let answer = run(&mut p.s, "shape.change", json!({"ids": [p.task], "master": master}));
        let new = number(&answer["changed"][0]);
        let held = text(doc(&p.s));
        assert_eq!(held.contains(&format!("\"p1.s{new}\"")), kept, "{master}: {held}");
        assert_eq!(held.contains(&format!("\"p1.s{new}.r2\"")), kept, "{master}: {held}");
        assert!(!held.contains(&format!("\"p1.s{}\"", p.task)), "{master}: {held}");
        run(&mut p.s, "edit.undo", json!({}));
        assert_eq!(text(doc(&p.s)), before, "{master}");
    }
}

#[test]
fn a_time_of_a_sub_process_that_has_content_is_not_read_and_counts_again_without_it() {
    let mut p = process();
    let sub = drop_shape(&mut p.s, "bpmn.expanded-sub-process", 5.0, 2.0);
    set(&mut p.s, json!({"ids": [sub], "time": 5}));
    let held = text(doc(&p.s));
    let inside = drop_shape(&mut p.s, "bpmn.task", 5.0, 2.0);
    run(&mut p.s, "container.add_member", json!({"ids": [inside], "container": sub}));
    let answer = run(&mut p.s, "simulation.values", json!({"scenario": "S1", "ids": [sub]}));
    assert_eq!(answer["values"][0].get("time"), None, "{answer}");
    let left = &answer["unread"][0];
    assert_eq!((&left["id"], &left["parameter"]), (&json!(sub), &json!("ProcessingTime")), "{answer}");
    assert_eq!(text(doc(&p.s)), held, "the value stays in the drawing");
    run(&mut p.s, "shape.delete", json!({"ids": [inside]}));
    assert_eq!(values_of(&mut p.s, "S1", sub)["time"], json!({"value": {"constant": 5.0, "unit": "min"}, "from": "scenario"}));
}

#[test]
fn needs_are_all_or_any_of_resources_and_a_mix_of_a_file_is_not_read_until_a_call_replaces_it() {
    let mut p = process();
    let task = p.task;
    for (given, answered) in [
        (json!({"all": [need(1, 2), need(2, 1)]}), json!({"all": [need(1, 2), need(2, 1)]})),
        (json!({"any": [need(1, 1), need(2, 2)]}), json!({"any": [need(1, 1), need(2, 2)]})),
        (json!({"all": []}), json!({"all": []})),
        (json!({"all": [need(1, 0)]}), json!({"all": []})),
    ] {
        set(&mut p.s, json!({"ids": [task], "needs": given}));
        assert_eq!(values_of(&mut p.s, "S1", task)["needs"], json!({"value": answered, "from": "scenario"}), "{given}");
    }
    let selection = |resource: u32, expression: &str| {
        format!(
            r#"<bpsim:ElementParameters elementRef="p1.s{task}.r{resource}"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{expression}"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
        )
    };
    let entries =
        selection(1, "bpsim:getResource('r1',1)") + &selection(2, "bpsim:orResource([bpsim:getResource('r2',1),bpsim:getResource('r1',2)])");
    simulate(&mut p.s, &data(&format!(r#"<bpsim:Scenario id="S1" name="Today">{entries}</bpsim:Scenario>"#)));
    let answer = run(&mut p.s, "simulation.values", json!({"scenario": "S1", "ids": [task]}));
    assert_eq!(answer["values"][0]["needs"], json!({"value": {"all": [need(1, 1)]}, "from": "shape"}), "{answer}");
    assert_eq!(answer["unread"][0]["id"], json!(task), "{answer}");
    set(&mut p.s, json!({"ids": [task], "needs": {"all": [need(2, 1)]}}));
    let answer = run(&mut p.s, "simulation.values", json!({"scenario": "S1", "ids": [task]}));
    assert_eq!(answer["values"][0]["needs"], json!({"value": {"all": [need(2, 1)]}, "from": "scenario"}), "{answer}");
    assert_eq!(answer["unread"], json!([]), "{answer}");
}

#[test]
fn a_copy_of_a_scenario_that_inherits_has_the_same_values_as_its_own() {
    let mut p = process();
    let element = format!("p1.s{}", p.task);
    let scenarios = format!(
        r#"<bpsim:Scenario id="S1" name="Today">{}</bpsim:Scenario><bpsim:Scenario id="S2" name="Tomorrow" inherits="S1">{}</bpsim:Scenario>"#,
        time_entry(&element, 5),
        cost(&element)
    );
    simulate(&mut p.s, &data(&scenarios));
    assert_eq!(run(&mut p.s, "simulation.scenario_add", json!({"copy_of": "S2"}))["scenario"], json!("S3"));
    let (source, copied) = (values_of(&mut p.s, "S2", p.task), values_of(&mut p.s, "S3", p.task));
    assert_eq!(source["time"]["from"], json!("inherited"), "{source}");
    for name in ["time", "cost"] {
        assert_eq!(copied[name], json!({"value": source[name]["value"], "from": "scenario"}), "{name}");
    }
    assert_eq!(run(&mut p.s, "simulation.scenarios", json!({}))["scenarios"][2]["inherits"], Json::Null);
}

#[test]
fn another_time_unit_keeps_every_time_and_cost_and_one_undo_gives_the_old_bytes() {
    let mut p = process();
    set(&mut p.s, json!({"ids": [p.start], "interval": 2}));
    set(&mut p.s, json!({"ids": [p.task], "time": 90, "cost": 2}));
    set(&mut p.s, json!({"resource": 1, "quantity": 2, "unit_cost": 1.5}));
    let before = text(doc(&p.s));
    let (start, task) = (values_of(&mut p.s, "S1", p.start), values_of(&mut p.s, "S1", p.task));
    run(&mut p.s, "simulation.scenario_set", json!({"scenario": "S1", "time_unit": "s"}));
    assert_eq!((values_of(&mut p.s, "S1", p.start), values_of(&mut p.s, "S1", p.task)), (start, task));
    let resource = run(&mut p.s, "simulation.values", json!({"scenario": "S1", "resource": 1}));
    let each = resource["values"][0]["unit_cost"]["value"].as_f64().unwrap();
    assert!((each * 60.0 - 1.5).abs() < 1e-12, "{resource}");
    run(&mut p.s, "edit.undo", json!({}));
    assert_eq!(text(doc(&p.s)), before);
}

#[test]
fn every_format_that_keeps_the_values_answers_them_the_same_after_saving_and_opening() {
    let dir = Dir::new();
    let mut p = process();
    set(&mut p.s, json!({"ids": [p.start], "arrivals": 7, "interval": {"distribution": "negative_exponential", "mean": 4, "unit": "min"}}));
    set(&mut p.s, json!({"ids": [p.task], "time": 30, "cost": 2, "needs": {"any": [need(1, 1), need(2, 1)]}}));
    set(&mut p.s, json!({"ids": [p.out], "probability": 0.25}));
    set(&mut p.s, json!({"resource": 2, "quantity": 3, "unit_cost": 0.5}));
    let before = run(&mut p.s, "simulation.values", json!({}));
    for extension in ["vsdx", "odg", "diacraft"] {
        let path = dir.path(&format!("process.{extension}"));
        run(&mut p.s, "file.save_as", json!({"path": path}));
        let mut again = opened(&path);
        assert_eq!(run(&mut again, "simulation.values", json!({})), before, "{extension}");
    }
}

fn edits() -> impl Strategy<Value = Vec<Edit>> {
    let one = prop_oneof![
        (0_u32..1000).prop_map(Edit::Cost),
        (0_u32..1000).prop_map(Edit::Time),
        Just(Edit::NoTime),
        (0_u32..100).prop_map(Edit::Arrivals),
        (0_u32..=100).prop_map(Edit::Probability),
        (any::<bool>(), 0_u32..3, 0_u32..3).prop_map(|(any, clerk, finance)| Edit::Needs { any, clerk, finance }),
    ];
    proptest::collection::vec(one, 1..8)
}

/// Makes the call of `edit` and checks that what was given is what is answered.
fn made(p: &mut Process, edit: &Edit) {
    let (start, task, out) = (p.start, p.task, p.out);
    let (id, name, given, value) = match edit {
        Edit::Cost(cost) => (task, "cost", json!(cost), json!(f64::from(*cost))),
        Edit::Time(minutes) => (task, "time", json!(minutes), json!({"constant": f64::from(*minutes), "unit": "min"})),
        Edit::NoTime => (task, "time", Json::Null, json!({"constant": 0.0, "unit": "min"})),
        Edit::Arrivals(count) => (start, "arrivals", json!(count), json!(count)),
        Edit::Probability(percent) => (out, "probability", json!(f64::from(*percent) / 100.0), json!(f64::from(*percent) / 100.0)),
        Edit::Needs { any, clerk, finance } => {
            let listed = [need(1, *clerk), need(2, *finance)];
            let needed: Vec<Json> = listed.iter().filter(|need| need["quantity"] != json!(0)).cloned().collect();
            let how = if *any && needed.len() > 1 { "any" } else { "all" };
            let form = if *any { "any" } else { "all" };
            (task, "needs", json!({(form): listed}), json!({(how): needed}))
        }
    };
    let mut params = json!({"scenario": "S1", "ids": [id]});
    params[name] = given;
    set(&mut p.s, params);
    assert_eq!(values_of(&mut p.s, "S1", id)[name]["value"], value, "{edit:?}");
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..ProptestConfig::default() })]

    #[test]
    fn what_set_takes_values_answers_and_as_many_undos_give_the_old_data_back(edits in edits()) {
        let mut p = process();
        run(&mut p.s, "simulation.scenario_add", json!({"name": "Today"}));
        let before = p.s.document().unwrap().diacraft.clone();
        let steps = p.s.history().unwrap().undo_len();
        for edit in &edits {
            made(&mut p, edit);
        }
        for _ in steps..p.s.history().unwrap().undo_len() {
            run(&mut p.s, "edit.undo", json!({}));
        }
        prop_assert_eq!(&p.s.document().unwrap().diacraft, &before);
    }
}
