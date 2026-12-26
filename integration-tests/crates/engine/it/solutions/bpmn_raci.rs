//! Who does an activity, answers for it, is asked and is told, by the commands and by Shape Data.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::run;
use crate::support::activities::{ROWS, drawing, drop_at, fields, one_step, refused, roles, said, steps, user};
use crate::support::native_common::{Dir, opened};

/// What a Shape Data row of an activity of a file holds.
const LIST_OF_ITS_OWN: &str = r#"<Cell N="Label" V="Responsible"/><Cell N="Type" V="4"/><Cell N="Format" V="Boss;Lawyer"/>"#;

/// The formula of the `Format` of the row `row` of shape `id`.
fn format_of(s: &mut Session, id: u64, row: &str) -> String {
    let told = run(s, "sheet.cell", json!({"page": 1, "id": id, "cell": format!("Prop.{row}.Format")}));
    told["formula"].as_str().unwrap_or_else(|| panic!("no formula: {told}")).trim_start_matches('=').to_owned()
}

/// The first activity of `told` as the four roles, each an array of names.
fn first(told: &Value) -> [&Value; 4] {
    ["responsible", "accountable", "consulted", "informed"].map(|role| &told["activities"][0][role])
}

/// A task that names Case Clerk alone, pasted into an empty drawing, from what a window put on the system clipboard: a new drawing clears the session's own. → the drawing and the
/// task.
fn pasted() -> (Session, u64) {
    let mut s = drawing(&["Case Clerk"]);
    let task = drop_at(&mut s, "task", 3.0, 4.0);
    run(&mut s, "bpmn.raci_set", json!({"ids": [task], "responsible": ["Case Clerk"]}));
    run(&mut s, "edit.copy", json!({"ids": [task]}));
    let copied = fragment_of(&s);
    run(&mut s, "file.new", json!({}));
    let told = paste_from(&mut s, &copied);
    let task = told["ids"][0].as_u64().unwrap();
    (s, task)
}

#[test]
fn bm_v42_the_first_role_set_makes_the_four_rows_after_the_others_and_each_offers_the_drawings_list() {
    let mut s = drawing(&["Clerk", "Finance"]);
    let task = drop_at(&mut s, "task", 3.0, 4.0);
    assert_eq!(fields(&mut s, 1, task).len(), 17);
    let told = one_step(&mut s, "Shape Data", "bpmn.raci_set", json!({"ids": [task], "responsible": ["Clerk"], "informed": ["Finance", "Clerk"]}));
    assert_eq!((&told["page"], &told["changed"], &told["activities"][0]["id"]), (&json!(1), &json!(1), &json!(task)));
    assert_eq!(first(&told), [&json!(["Clerk"]), &json!([]), &json!([]), &json!(["Finance", "Clerk"])]);
    assert_eq!(roles(&mut s, task), said(["Clerk", "", "", "Finance;Clerk"]));
    let fields = fields(&mut s, 1, task);
    assert_eq!(fields.len(), 21);
    for (field, (row, label)) in fields[17..].iter().zip(ROWS.into_iter().zip(["Responsible", "Accountable", "Consulted", "Informed"])) {
        assert_eq!((&field["row"], &field["label"], &field["type_code"]), (&json!(row), &json!(label), &json!(4)));
        assert_eq!((&field["format"], &field["items"]), (&json!("Clerk;Finance"), &json!(["Clerk", "Finance"])), "{row}");
        assert_eq!(format_of(&mut s, task, row), "GUARD(TheDoc!User.BpmnResources)");
    }
}

#[test]
fn bm_v45_shape_data_takes_names_of_the_list_and_no_other() {
    let mut s = drawing(&["Case Clerk", "Finance"]);
    let task = drop_at(&mut s, "task", 3.0, 4.0);
    run(&mut s, "bpmn.raci_set", json!({"ids": [task], "responsible": ["Finance"]}));
    let set = |value: &str| json!({"id": task, "row": "BpmnConsulted", "value": value});
    let words = refused(&mut s, "shapedata.set", set("Lawyer"));
    assert!(words.contains("The drawing has no resource named Lawyer. Add it under Process › Resources."), "{words}");
    one_step(&mut s, "Shape Data", "shapedata.set", set("finance; case clerk;FINANCE"));
    assert_eq!(roles(&mut s, task), said(["Finance", "", "Finance;Case Clerk", ""]));
    assert_eq!(format_of(&mut s, task, "BpmnConsulted"), "GUARD(TheDoc!User.BpmnResources)");
    assert_eq!(user(&s, "BpmnResources").unwrap(), "Case Clerk;Finance");
    run(&mut s, "shapedata.set", set(""));
    assert_eq!(roles(&mut s, task), said(["Finance", "", "", ""]), "a row emptied stays");
}

#[test]
fn bm_v46_a_shape_that_is_no_activity_refuses_the_whole_call() {
    let mut s = drawing(&["Clerk"]);
    let task = drop_at(&mut s, "task", 3.0, 4.0);
    let gateway = drop_at(&mut s, "gateway", 6.0, 4.0);
    let words = refused(&mut s, "bpmn.raci_set", json!({"ids": [task, gateway], "responsible": ["Clerk"]}));
    assert!(words.contains("is no activity. Only a Task and a Sub-Process say who does what."), "{words}");
    assert_eq!(roles(&mut s, task), [None, None, None, None]);
    assert!(refused(&mut s, "bpmn.raci", json!({"ids": [gateway]})).contains("is no activity"));
    for master in ["sub-process", "expanded-sub-process"] {
        let id = drop_at(&mut s, master, 3.0, 7.0);
        assert_eq!(run(&mut s, "bpmn.raci_set", json!({"ids": [id], "responsible": ["Clerk"]}))["changed"], 1, "{master}");
    }
}

#[test]
fn bm_v47_a_pasted_activity_keeps_a_name_that_the_drawing_lacks() {
    let (mut s, task) = pasted();
    assert_eq!(roles(&mut s, task), said(["Case Clerk", "", "", ""]));
    let told = run(&mut s, "bpmn.resources", json!({}));
    assert_eq!(told, json!({"resources": [], "unlisted": [{"name": "Case Clerk", "used": 1}]}));
    // Added to the list it is one of its names, and the row offers it.
    let told = run(&mut s, "bpmn.resource_add", json!({"name": "Case Clerk"}));
    assert_eq!((&told["resources"][0]["used"], &told["unlisted"]), (&json!(1), &json!([])));
    let row = fields(&mut s, 1, task).into_iter().find(|field| field["row"] == "BpmnResponsible").unwrap();
    assert_eq!(row["items"], json!(["Case Clerk"]));
}

#[test]
fn bm_v59_a_new_task_has_no_row_of_the_four_and_nothing_set_makes_none() {
    let mut s = drawing(&["Clerk", "Finance"]);
    let task = drop_at(&mut s, "task", 3.0, 4.0);
    let steps = steps(&s);
    for params in [json!({"ids": [task], "informed": []}), json!({"ids": [task], "remove": {"informed": ["Clerk"]}})] {
        let told = run(&mut s, "bpmn.raci_set", params);
        assert_eq!((&told["changed"], first(&told)), (&json!(0), [&json!([]); 4]));
    }
    assert_eq!((fields(&mut s, 1, task).len(), roles(&mut s, task)), (17, [None, None, None, None]));
    assert_eq!(self::steps(&s), steps, "nothing was set, so there is no step");
}

#[test]
fn bm_v64_add_and_remove_leave_each_activity_its_other_names() {
    let mut s = drawing(&["Clerk", "Finance", "Auditor"]);
    let (t, u) = (drop_at(&mut s, "task", 3.0, 4.0), drop_at(&mut s, "task", 6.0, 4.0));
    run(&mut s, "bpmn.raci_set", json!({"ids": [t], "responsible": ["Clerk"]}));
    run(&mut s, "bpmn.raci_set", json!({"ids": [u], "responsible": ["Finance"]}));
    let told = one_step(&mut s, "Shape Data", "bpmn.raci_set", json!({"ids": [t, u], "add": {"responsible": ["auditor"]}}));
    assert_eq!(told["changed"], 2);
    assert_eq!((roles(&mut s, t), roles(&mut s, u)), (said(["Clerk;Auditor", "", "", ""]), said(["Finance;Auditor", "", "", ""])));
    let told = one_step(&mut s, "Shape Data", "bpmn.raci_set", json!({"ids": [t, u], "remove": {"responsible": ["Clerk"]}}));
    assert_eq!(told["changed"], 1);
    assert_eq!((roles(&mut s, t), roles(&mut s, u)), (said(["Auditor", "", "", ""]), said(["Finance;Auditor", "", "", ""])));
    let twice = json!({"ids": [t], "responsible": ["Clerk"], "add": {"responsible": ["Finance"]}});
    assert!(refused(&mut s, "bpmn.raci_set", twice).contains("`responsible` is given twice"));
    let (mut s, task) = pasted();
    run(&mut s, "bpmn.raci_set", json!({"ids": [task], "remove": {"responsible": ["Case Clerk"]}}));
    assert_eq!(roles(&mut s, task), said(["", "", "", ""]));
}

#[test]
fn a_call_that_cannot_be_done_whole_changes_nothing() {
    let names: Vec<String> = (1..=33).map(|n| format!("Resource {n}")).collect();
    let mut s = drawing(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let (t, u) = (drop_at(&mut s, "task", 3.0, 4.0), drop_at(&mut s, "task", 6.0, 4.0));
    run(&mut s, "bpmn.raci_set", json!({"ids": [u], "responsible": names[..32]}));
    for (params, words) in [
        (json!({"ids": [t], "responsible": ["Resource 1", "Lawyer"]}), "no resource named Lawyer"),
        (json!({"ids": [t], "responsible": names}), "at most 32 names"),
        (json!({"ids": [t, u], "add": {"responsible": ["Resource 33"]}}), "at most 32 names"),
        (json!({"ids": [t]}), "give at least one role"),
        (json!({"ids": [t], "add": {"performer": ["Resource 1"]}}), "performer"),
        (json!({"ids": [t], "informed": "Resource 1"}), "`informed` must be an array of names"),
        (json!({"ids": [], "informed": []}), "ids"),
    ] {
        let said = refused(&mut s, "bpmn.raci_set", params.clone());
        assert!(said.contains(words), "{params}: {said}");
    }
    run(&mut s, "sheet.set_cell", json!({"id": u, "cell": "LockCustProp", "formula": "1"}));
    let words = refused(&mut s, "bpmn.raci_set", json!({"ids": [t, u], "informed": ["Resource 1"]}));
    assert!(words.contains("is protected against changes, so nothing was changed"), "{words}");
    // What it says already is no change, so the lock is no matter.
    assert_eq!(run(&mut s, "bpmn.raci_set", json!({"ids": [u], "add": {"responsible": ["Resource 7"]}}))["changed"], 0);
}

#[test]
fn a_row_of_a_file_with_a_list_of_its_own_is_read_and_offers_the_drawings_after_the_first_edit() {
    // The rows are written as another program writes them, on the task of a drawing of ours.
    let dir = Dir::new();
    let row = |name: &str, value: &str, more: &str| format!(r#"<Row N="{name}">{more}<Cell N="Value" V="{value}" U="STR"/></Row>"#);
    let sheet = [
        row("BpmnElementType", "Sub-Process", r#"<Cell N="Type" V="1"/>"#),
        row("BpmnActivityType", "Task", r#"<Cell N="Type" V="1"/>"#),
        row("BpmnName", "Check", ""),
        row("BpmnResponsible", "Boss", LIST_OF_ITS_OWN),
    ];
    let categories = r#"<Section N="User"><Row N="msvShapeCategories"><Cell N="Value" V="Task" U="STR"/></Row></Section>"#;
    let place = r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="4"/><Cell N="Width" V="1"/><Cell N="Height" V="0.75"/>"#;
    let cells = format!(r#"{place}{categories}<Section N="Property">{}</Section>"#, sheet.concat());
    let list = r#"<Section N="User"><Row N="BpmnResource_1"><Cell N="Value" V="Clerk" U="STR"/></Row></Section>"#;
    let file = VsdxBuilder::new().document_sheet(list).page(PageSpec::new(1, "Process").shapes(&shape(5, &cells))).build();
    let mut s = opened(&dir.write("a.vsdx", &file));
    let told = run(&mut s, "bpmn.resources", json!({}));
    assert_eq!((&told["resources"][0]["name"], &told["unlisted"]), (&json!("Clerk"), &json!([{"name": "Boss", "used": 1}])));
    assert_eq!(first(&run(&mut s, "bpmn.raci", json!({"ids": [5]}))), [&json!(["Boss"]), &json!([]), &json!([]), &json!([])]);
    one_step(&mut s, "Shape Data", "bpmn.raci_set", json!({"ids": [5], "add": {"responsible": ["Clerk"]}}));
    assert_eq!(roles(&mut s, 5), said(["Boss;Clerk", "", "", ""]));
    let row = fields(&mut s, 1, 5).into_iter().find(|field| field["row"] == "BpmnResponsible").unwrap();
    assert_eq!((&row["label"], format_of(&mut s, 5, "BpmnResponsible").as_str()), (&json!("Responsible"), "GUARD(TheDoc!User.BpmnResources)"));
}
