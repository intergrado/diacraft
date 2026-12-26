//! The drawing's list of roles and entities and what an edit of it does to the activities, by the commands and through files.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::run;
use crate::support::activities::{drawing, drop_at, fields, one_step, refused, roles, said, steps, user};
use crate::support::native_common::{Dir, opened};
use crate::support::simulation::{named, scenario, simulate, values};

/// The list as `bpmn.resources` gives it, each resource as its number, name, kind and use.
fn listed(told: &Value) -> Vec<(u64, String, String, u64)> {
    let text = |value: &Value| value.as_str().unwrap().to_owned();
    let resources = told["resources"].as_array().unwrap().iter();
    resources.map(|one| (one["resource"].as_u64().unwrap(), text(&one["name"]), text(&one["kind"]), one["used"].as_u64().unwrap())).collect()
}

fn resource(number: u64, name: &str, used: u64) -> (u64, String, String, u64) {
    (number, name.to_owned(), "role".to_owned(), used)
}

/// A drawing with Clerk and Finance, whose task says that Clerk does the work and that Finance and Clerk are told.
fn told_task() -> (Session, u64) {
    let mut s = drawing(&["Clerk", "Finance"]);
    let task = drop_at(&mut s, "task", 3.0, 4.0);
    run(&mut s, "bpmn.raci_set", json!({"ids": [task], "responsible": ["Clerk"], "informed": ["Finance", "Clerk"]}));
    (s, task)
}

/// A file whose own sheet has the User rows `rows`, each with its value.
fn file_with(rows: &[(&str, &str)]) -> Vec<u8> {
    let rows: String = rows.iter().map(|(row, value)| format!(r#"<Row N="{row}"><Cell N="Value" V="{value}" U="STR"/></Row>"#)).collect();
    VsdxBuilder::new().document_sheet(&format!(r#"<Section N="User">{rows}</Section>"#)).page(PageSpec::new(0, "Process")).build()
}

#[test]
fn bm_v40_a_resource_keeps_its_number_and_a_deleted_one_leaves_its_own_unused() {
    let mut s = drawing(&[]);
    assert_eq!(one_step(&mut s, "Resources", "bpmn.resource_add", json!({"name": "Clerk"}))["resource"], 1);
    assert_eq!(one_step(&mut s, "Resources", "bpmn.resource_add", json!({"name": " Finance ", "kind": "entity"}))["resource"], 2);
    let rows = ["BpmnResources", "BpmnResource_1", "BpmnResource_1_Kind", "BpmnResource_2", "BpmnResource_2_Kind"];
    let held = rows.map(|row| user(&s, row).unwrap());
    assert_eq!(held, ["Clerk;Finance", "Clerk", "Role", "Finance", "Entity"]);
    let told = one_step(&mut s, "Resources", "bpmn.resource_delete", json!({"resource": 1}));
    assert_eq!((&told["changed"], &told["entries"]), (&json!(0), &json!(0)));
    let told = run(&mut s, "bpmn.resource_add", json!({"name": "Auditor"}));
    assert_eq!(told["resource"], 3);
    assert_eq!(user(&s, "BpmnResources").unwrap(), "Finance;Auditor");
    assert_eq!(listed(&told), [(2, "Finance".to_owned(), "entity".to_owned(), 0), resource(3, "Auditor", 0)]);
    assert_eq!((user(&s, "BpmnResource_1"), user(&s, "BpmnResource_1_Kind")), (None, None));
}

#[test]
fn bm_v41_a_name_that_is_there_is_empty_or_holds_a_semicolon_is_refused_in_words() {
    let mut s = drawing(&["Clerk"]);
    run(&mut s, "bpmn.resource_add", json!({"name": "Finance"}));
    let long = "x".repeat(101);
    for (name, words) in [
        ("clerk", "The drawing already has a resource named Clerk."),
        (" ", "A resource needs a name."),
        ("A;B", "cannot hold a semicolon"),
        ("A\nB", "cannot hold a line end"),
        (long.as_str(), "at most 100 characters"),
    ] {
        for (command, params) in [("bpmn.resource_add", json!({"name": name})), ("bpmn.resource_set", json!({"resource": 2, "name": name}))] {
            let said = refused(&mut s, command, params);
            assert!(said.contains(words), "{command} {name:?}: {said}");
        }
    }
    assert!(refused(&mut s, "bpmn.resource_add", json!({"name": "Boss", "kind": "person"})).contains("a role or an entity"));
}

#[test]
fn bm_v43_a_rename_is_written_on_every_activity_in_one_step() {
    let (mut s, task) = told_task();
    let told = one_step(&mut s, "Resources", "bpmn.resource_set", json!({"resource": 1, "name": "Case Clerk"}));
    assert_eq!(told["changed"], 1);
    assert_eq!(listed(&told), [resource(1, "Case Clerk", 1), resource(2, "Finance", 1)]);
    assert_eq!(roles(&mut s, task), said(["Case Clerk", "", "", "Finance;Case Clerk"]));
    assert_eq!(user(&s, "BpmnResources").unwrap(), "Case Clerk;Finance");
    let steps = steps(&s);
    assert_eq!(run(&mut s, "bpmn.resource_set", json!({"resource": 1, "name": "Case Clerk", "kind": "role"}))["changed"], 0);
    assert_eq!(self::steps(&s), steps, "what is so already is no step");
}

#[test]
fn bm_v44_a_resource_in_use_is_deleted_when_it_is_to_be_taken_out_of_the_activities() {
    let (mut s, task) = told_task();
    let said_no = refused(&mut s, "bpmn.resource_delete", json!({"resource": 2}));
    assert!(said_no.contains("Finance is named by 1 activity. Remove it from that activity too?"), "{said_no}");
    let told = one_step(&mut s, "Resources", "bpmn.resource_delete", json!({"resource": 2, "clear": true}));
    assert_eq!(told["changed"], 1);
    assert_eq!(roles(&mut s, task), said(["Clerk", "", "", "Clerk"]));
}

#[test]
fn a_rename_joins_a_name_that_activities_hold_and_the_list_lacks() {
    // The way to such a name is a paste; here the row is written as a file writes it.
    let (mut s, task) = told_task();
    run(&mut s, "sheet.set_cell", json!({"id": task, "cell": "Prop.BpmnInformed", "formula": "\"Case Clerk;Finance;clerk\""}));
    let told = run(&mut s, "bpmn.resources", json!({}));
    assert_eq!(told["unlisted"], json!([{"name": "Case Clerk", "used": 1}]));
    let told = run(&mut s, "bpmn.resource_set", json!({"resource": 1, "name": "Case Clerk"}));
    assert_eq!((&told["changed"], &told["unlisted"]), (&json!(1), &json!([])));
    assert_eq!(roles(&mut s, task), said(["Case Clerk", "", "", "Case Clerk;Finance"]));
}

#[test]
fn a_rename_of_the_letter_case_alone_is_written_everywhere() {
    // E10.
    let (mut s, task) = told_task();
    assert_eq!(one_step(&mut s, "Resources", "bpmn.resource_set", json!({"resource": 1, "name": "CLERK"}))["changed"], 1);
    assert_eq!(roles(&mut s, task), said(["CLERK", "", "", "Finance;CLERK"]));
    assert_eq!(user(&s, "BpmnResource_1").unwrap(), "CLERK");
}

#[test]
fn a_rename_reaches_a_background_page_and_a_member_of_a_group() {
    let (mut s, task) = told_task();
    let other = drop_at(&mut s, "sub-process", 6.0, 4.0);
    run(&mut s, "bpmn.raci_set", json!({"ids": [other], "accountable": ["Clerk"]}));
    let plain = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6, "y": 7}))["id"].as_u64().unwrap();
    run(&mut s, "shape.group", json!({"ids": [other, plain]}));
    let copy = run(&mut s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap();
    run(&mut s, "page.type", json!({"page": copy, "type": "background"}));
    let told = one_step(&mut s, "Resources", "bpmn.resource_set", json!({"resource": 1, "name": "Case Clerk"}));
    assert_eq!(told["changed"], 4);
    for page in [1, copy] {
        for (id, row, value) in [(task, "BpmnInformed", "Finance;Case Clerk"), (other, "BpmnAccountable", "Case Clerk")] {
            let fields = fields(&mut s, page, id);
            assert_eq!(fields.iter().find(|field| field["row"] == row).unwrap()["value"], value, "page {page}, shape {id}");
        }
    }
}

#[test]
fn an_activity_that_may_not_change_refuses_the_whole_rename_in_words_that_name_it() {
    let (mut s, task) = told_task();
    let other = drop_at(&mut s, "task", 6.0, 4.0);
    run(&mut s, "bpmn.raci_set", json!({"ids": [other], "consulted": ["Clerk"]}));
    let name = |s: &Session, id: u64| {
        let shape = s.document().unwrap().page(1).unwrap().shapes.iter().find(|shape| u64::from(shape.id) == id).unwrap();
        shape.name.as_deref().or(shape.name_u.as_deref()).map_or_else(|| format!("Sheet.{id}"), str::to_owned)
    };
    run(&mut s, "sheet.set_cell", json!({"id": other, "cell": "LockCustProp", "formula": "1"}));
    let rename = json!({"resource": 1, "name": "Case Clerk"});
    let words = refused(&mut s, "bpmn.resource_set", rename.clone());
    assert!(words.contains(&format!("The Shape Data of {} is protected against changes", name(&s, other))), "{words}");
    run(&mut s, "sheet.set_cell", json!({"id": other, "cell": "LockCustProp", "formula": "0"}));
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [task], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    for (command, params) in [("bpmn.resource_set", rename.clone()), ("bpmn.resource_delete", json!({"resource": 1, "clear": true}))] {
        let words = refused(&mut s, command, params);
        assert!(words.contains(&format!("{} is on the locked layer Frozen", name(&s, task))), "{words}");
    }
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": false}));
    assert_eq!(run(&mut s, "bpmn.resource_set", rename)["changed"], 2);
}

#[test]
fn ten_resources_added_in_one_batch_are_one_step() {
    let mut s = drawing(&[]);
    let steps = steps(&s);
    let adds: Vec<Value> = (1..=10).map(|n| json!({"command": "bpmn.resource_add", "params": {"name": format!("Resource {n}")}})).collect();
    run(&mut s, "command.batch", json!({"commands": adds, "label": "Ten"}));
    assert_eq!((self::steps(&s), listed(&run(&mut s, "bpmn.resources", json!({}))).len()), (steps + 1, 10));
    run(&mut s, "edit.undo", json!({}));
    assert!(listed(&run(&mut s, "bpmn.resources", json!({}))).is_empty());
}

#[test]
fn the_lists_of_the_activities_follow_the_drawings() {
    let (mut s, task) = told_task();
    let items = |s: &mut Session| fields(s, 1, task).into_iter().find(|field| field["row"] == "BpmnConsulted").unwrap()["items"].clone();
    assert_eq!(items(&mut s), json!(["Clerk", "Finance"]));
    run(&mut s, "bpmn.resource_add", json!({"name": "Auditor"}));
    assert_eq!(items(&mut s), json!(["Clerk", "Finance", "Auditor"]));
    run(&mut s, "bpmn.resource_delete", json!({"resource": 1, "clear": true}));
    assert_eq!(items(&mut s), json!(["Finance", "Auditor"]));
}

#[test]
fn a_deleted_resource_takes_its_values_out_of_the_simulation_in_the_same_step() {
    let (mut s, task) = told_task();
    simulate(&mut s, &scenario(&values(1, u32::try_from(task).unwrap())));
    let told = one_step(&mut s, "Resources", "bpmn.resource_delete", json!({"resource": 1, "clear": true}));
    assert_eq!(told["entries"], 1);
    assert_eq!(named(s.document().unwrap()), [format!("p1.s{task}")]);
}

#[test]
fn bm_v60_a_row_that_is_no_resource_is_kept_and_counted_once_when_the_file_is_opened() {
    let dir = Dir::new();
    let rows = [("BpmnResources", "Clerk;Finance"), ("BpmnResource_1", "Clerk"), ("BpmnResource_2", "Finance"), ("BpmnResource_3", "A;B")];
    let path = dir.write("a.vsdx", &file_with(&rows));
    let mut s = Session::isolated();
    let told = run(&mut s, "file.open", json!({"path": path}));
    let notes = told["file"]["warnings"].as_array().unwrap();
    let of_the_list: Vec<&Value> = notes.iter().filter(|note| note.as_str().unwrap().contains("list of resources")).collect();
    assert_eq!(of_the_list, [&json!("1 row(s) of the drawing's list of resources cannot be shown in it and are kept as they are")]);
    assert_eq!(listed(&run(&mut s, "bpmn.resources", json!({}))), [resource(1, "Clerk", 0), resource(2, "Finance", 0)]);
    let told = run(&mut s, "bpmn.resource_add", json!({"name": "Auditor"}));
    assert_eq!(told["resource"], 4);
    let path = dir.path("b.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let s = opened(&path);
    assert_eq!((user(&s, "BpmnResource_3").as_deref(), user(&s, "BpmnResources").as_deref()), (Some("A;B"), Some("Clerk;Finance;Auditor")));
}

#[test]
fn bm_v63_the_number_of_a_deleted_resource_is_not_given_again_after_a_save_either() {
    let dir = Dir::new();
    let mut s = drawing(&["Clerk", "Finance"]);
    assert_eq!(user(&s, "BpmnResourceNext").unwrap(), "3");
    run(&mut s, "bpmn.resource_delete", json!({"resource": 2}));
    let path = dir.path("a.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    for mut s in [s, opened(&path)] {
        assert_eq!(run(&mut s, "bpmn.resource_add", json!({"name": "Auditor"}))["resource"], 3);
        assert_eq!(user(&s, "BpmnResourceNext").unwrap(), "4");
    }
    let clerk = ("BpmnResource_1", "Clerk");
    for (rows, next) in [
        (vec![clerk, ("BpmnResource_5", "Finance")], 6),
        (vec![clerk, ("BpmnResource_2", "Finance"), ("BpmnResource_3", "A;B")], 4),
        (vec![clerk, ("BpmnResource_2", "Finance"), ("BpmnResourceNext", "5000000")], 3),
    ] {
        let mut s = opened(&dir.write("b.vsdx", &file_with(&rows)));
        assert_eq!(run(&mut s, "bpmn.resource_add", json!({"name": "Auditor"}))["resource"], next, "{rows:?}");
    }
}

#[test]
fn the_list_its_numbers_and_the_roles_are_the_same_in_each_format() {
    let dir = Dir::new();
    let (mut s, task) = told_task();
    run(&mut s, "bpmn.resource_set", json!({"resource": 2, "kind": "entity"}));
    run(&mut s, "bpmn.resource_add", json!({"name": "Auditor"}));
    run(&mut s, "bpmn.resource_delete", json!({"resource": 3}));
    let (list, next, held) = (run(&mut s, "bpmn.resources", json!({})), user(&s, "BpmnResourceNext"), roles(&mut s, task));
    for name in ["a.vsdx", "a.odg", "a.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut read = opened(&path);
        assert_eq!(run(&mut read, "bpmn.resources", json!({})), list, "{name}");
        assert_eq!((user(&read, "BpmnResourceNext"), roles(&mut read, task)), (next.clone(), held.clone()), "{name}");
        // The rows still offer the drawing's list, and a rename still reaches them.
        run(&mut read, "bpmn.resource_add", json!({"name": "Boss"}));
        let consulted = fields(&mut read, 1, task).into_iter().find(|field| field["row"] == "BpmnConsulted").unwrap();
        assert_eq!(consulted["items"], json!(["Clerk", "Finance", "Boss"]), "{name}");
        assert_eq!(run(&mut read, "bpmn.resource_set", json!({"resource": 1, "name": "Case Clerk"}))["changed"], 1, "{name}");
    }
}

#[test]
fn a_full_list_takes_no_other_resource_and_adds_little_to_the_file() {
    let dir = Dir::new();
    let size = |s: &mut Session, name: &str| {
        run(s, "file.save_as", json!({"path": dir.path(name)}));
        dir.read(name).len()
    };
    let mut s = drawing(&[]);
    let empty = size(&mut s, "empty.diacraft");
    let adds: Vec<Value> = (1..=256).map(|n| json!({"command": "bpmn.resource_add", "params": {"name": format!("Resource {n}")}})).collect();
    run(&mut s, "command.batch", json!({"commands": adds}));
    let words = refused(&mut s, "bpmn.resource_add", json!({"name": "One more"}));
    assert!(words.contains("The drawing has 256 resources"), "{words}");
    let full = size(&mut s, "full.diacraft");
    assert!(full.saturating_sub(empty) < 256 * 256, "256 resources take {} bytes", full.saturating_sub(empty));
}

/// How long the edits of a list take in a drawing of 2,000 activities, each with the four rows. It prints the times and asserts none.
#[test]
#[ignore = "a measurement: run it by its name with --run-ignored=only --no-capture"]
fn the_time_of_an_edit_of_the_list_in_a_drawing_of_2000_activities() {
    let mut s = drawing(&["Clerk", "Finance"]);
    let mut ids = Vec::new();
    for n in 0..2_000_u32 {
        ids.push(drop_at(&mut s, "task", f64::from(n % 50) * 1.5, f64::from(n / 50) * 1.2));
    }
    let mut timed = |what: &str, command: &str, params: Value| {
        let start = std::time::Instant::now();
        let told = run(&mut s, command, params);
        println!("{what}: {:?}, changed {}", start.elapsed(), told["changed"]);
    };
    timed("roles set on 2,000", "bpmn.raci_set", json!({"ids": ids, "responsible": ["Clerk"], "informed": ["Finance"]}));
    timed("a resource added", "bpmn.resource_add", json!({"name": "Auditor"}));
    timed("a rename", "bpmn.resource_set", json!({"resource": 1, "name": "Case Clerk"}));
    timed("a delete", "bpmn.resource_delete", json!({"resource": 2, "clear": true}));
}
