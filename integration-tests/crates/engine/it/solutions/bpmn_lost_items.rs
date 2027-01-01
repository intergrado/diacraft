//! A row of an activity that picks a resource by its place in the drawing's list, as a file of another program writes it, and a place that the list does not have:
//! nobody stands there, no error and no formula is shown, and the row keeps what it says until a person edits it.

use diacraft_doc::{Shape, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::run;
use crate::support::activities::{drawing, drop_at, fields, one_step, roles, said};
use crate::support::native_common::{Dir, opened};
use crate::support::simulation_drawing::process;

/// A formula that picks the name at the place `place` of the list of the row `row`.
fn at(row: &str, place: &str) -> String {
    format!("=INDEX({place},Prop.{row}.Format)")
}

/// Writes `formula` into the `Value` of the row `row` of the shape `id`.
fn write(s: &mut Session, id: u64, row: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": format!("Prop.{row}.Value"), "formula": formula}));
}

/// A task whose four rows are there, with nobody in the Responsible one.
fn task(s: &mut Session, x: f64) -> u64 {
    let id = drop_at(s, "task", x, 4.0);
    run(s, "bpmn.raci_set", json!({"ids": [id], "informed": ["Finance"]}));
    id
}

/// Who `bpmn.raci` says does the activity `id`.
fn responsible(s: &mut Session, id: u64) -> Value {
    run(s, "bpmn.raci", json!({"ids": [id]}))["activities"][0]["responsible"].clone()
}

/// Every text that a shape of the first page shows, the members of groups included.
fn shown_texts(s: &Session) -> Vec<String> {
    fn walk(shape: &Shape, into: &mut Vec<String>) {
        if let Some(text) = &shape.text {
            let parts = text.parts.iter().filter_map(|part| match part {
                TextPart::Chars(chars) => Some(chars.to_string()),
                TextPart::Fld { text, .. } => Some(text.to_string()),
                _ => None,
            });
            into.push(parts.collect());
        }
        shape.children.iter().filter(|child| !child.del).for_each(|child| walk(child, into));
    }
    let mut texts = Vec::new();
    s.document().unwrap().page(1).unwrap().shapes.iter().filter(|shape| !shape.del).for_each(|shape| walk(shape, &mut texts));
    texts
}

/// Three tasks: the first names a place past the end of the list, the second a text that is no number, the third one place that exists and one that does not.
fn three() -> (Session, [u64; 3]) {
    let mut s = drawing(&["Clerk", "Finance"]);
    let ids = [1.0, 3.5, 6.0].map(|x| task(&mut s, x));
    let both = format!("{}&\";\"&INDEX(9,Prop.BpmnResponsible.Format)", at("BpmnResponsible", "0"));
    for (id, formula) in ids.into_iter().zip([at("BpmnResponsible", "9"), at("BpmnResponsible", "\"x\""), both]) {
        write(&mut s, id, "BpmnResponsible", &formula);
    }
    (s, ids)
}

#[test]
fn an_item_that_the_list_lacks_is_shown_by_nobody_anywhere() {
    let (mut s, [past, word, two]) = three();
    // The command of the card, and of a program.
    assert_eq!(responsible(&mut s, past), json!([]));
    assert_eq!(responsible(&mut s, word), json!([]));
    assert_eq!(responsible(&mut s, two), json!(["Clerk"]), "of two the one that exists counts");
    let list = run(&mut s, "bpmn.resources", json!({}));
    assert_eq!((&list["resources"][0]["used"], &list["resources"][1]["used"], &list["unlisted"]), (&json!(1), &json!(3), &json!([])), "{list}");
    // The Shape Data window.
    for id in [past, word] {
        let row = fields(&mut s, 1, id).into_iter().find(|field| field["row"] == "BpmnResponsible").unwrap();
        assert_eq!((&row["value"], &row["shown"]), (&json!(""), &json!("")), "{row}");
    }
    // The badges on the steps.
    run(&mut s, "data_graphic.define", json!({"name": "Who", "items": [{"type": "text", "field": "{Responsible}"}]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Who", "ids": [past, word, two]}));
    let texts = shown_texts(&s);
    assert!(texts.iter().any(|text| text.contains("Clerk")), "{texts:?}");
    assert!(!texts.iter().any(|text| text.contains('#') || text.contains("INDEX") || text.contains('9')), "{texts:?}");
    // The process document.
    let dir = Dir::new();
    run(&mut s, "process.document", json!({"path": dir.path("process.html")}));
    let page = String::from_utf8(dir.read("process.html")).unwrap();
    for wrong in ["#REF", "#VALUE", "INDEX("] {
        assert!(!page.contains(wrong), "{wrong}: {page}");
    }
}

#[test]
fn a_resource_added_later_is_not_put_into_a_step_whose_item_was_missing() {
    let mut s = drawing(&["Clerk", "Finance"]);
    let id = task(&mut s, 1.0);
    write(&mut s, id, "BpmnResponsible", &at("BpmnResponsible", "2"));
    assert_eq!(responsible(&mut s, id), json!([]));
    // A lock keeps the row as it is, and does not refuse the list its new name.
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "LockCustProp", "formula": "1"}));
    one_step(&mut s, "Resources", "bpmn.resource_add", json!({"name": "Auditor"}));
    assert_eq!(responsible(&mut s, id), json!([]), "the row says what it said");
    assert_eq!(roles(&mut s, id), said(["", "", "", "Finance"]));
}

#[test]
fn deleting_a_resource_leaves_each_step_the_names_it_had() {
    let mut s = drawing(&["Clerk", "Finance", "Auditor"]);
    let id = task(&mut s, 1.0);
    write(&mut s, id, "BpmnResponsible", &at("BpmnResponsible", "1"));
    assert_eq!(responsible(&mut s, id), json!(["Finance"]));
    one_step(&mut s, "Resources", "bpmn.resource_delete", json!({"resource": 1}));
    assert_eq!(responsible(&mut s, id), json!(["Finance"]), "Finance moved to the first place of the list");
}

#[test]
fn the_check_names_the_step_whose_item_is_missing() {
    let mut p = process();
    run(&mut p.s, "bpmn.raci_set", json!({"ids": [p.task], "informed": ["Finance"]}));
    let id = u64::from(p.task);
    let notes_of = |s: &mut Session| {
        let checked = run(s, "simulation.check", json!({"level": 3}));
        checked["notes"].as_array().unwrap().iter().filter(|note| note["id"] == id).cloned().collect::<Vec<_>>()
    };
    write(&mut p.s, id, "BpmnResponsible", &at("BpmnResponsible", "9"));
    let notes = notes_of(&mut p.s);
    assert!(
        matches!(notes.as_slice(), [note] if note["kind"] == "not_read" && note["words"].as_str().unwrap().contains("names no resource")),
        "{notes:?}"
    );
    let values = run(&mut p.s, "simulation.values", json!({"ids": [p.task], "level": 3}));
    assert_eq!(values["values"][0]["needs"], json!({"value": {"all": []}, "from": "default"}), "nobody does it");
    // Of two items the one that exists counts, and nothing is said of the other.
    let both = format!("{}&\";\"&INDEX(9,Prop.BpmnResponsible.Format)", at("BpmnResponsible", "0"));
    write(&mut p.s, id, "BpmnResponsible", &both);
    assert_eq!(notes_of(&mut p.s), Vec::<Value>::new());
}

#[test]
fn a_file_that_names_an_item_it_lacks_keeps_it_through_open_save_and_open() {
    let dir = Dir::new();
    let row = |name: &str, value: &str| format!(r#"<Row N="{name}"><Cell N="Value" V="{value}" U="STR"/></Row>"#);
    let who = r#"<Row N="BpmnResponsible"><Cell N="Label" V="Responsible"/><Cell N="Type" V="4"/><Cell N="Format" V="Clerk" F="GUARD(TheDoc!User.BpmnResources)"/><Cell N="Value" V="" U="STR" F="INDEX(9,Prop.BpmnResponsible.Format)"/></Row>"#;
    let sheet = [row("BpmnElementType", "Sub-Process"), row("BpmnActivityType", "Task"), row("BpmnName", "Check"), who.to_owned()];
    let categories = r#"<Section N="User"><Row N="msvShapeCategories"><Cell N="Value" V="Task" U="STR"/></Row></Section>"#;
    let place = r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="4"/><Cell N="Width" V="1"/><Cell N="Height" V="0.75"/>"#;
    let cells = format!(r#"{place}{categories}<Section N="Property">{}</Section>"#, sheet.concat());
    let list = r#"<Section N="User"><Row N="BpmnResources"><Cell N="Value" V="Clerk" U="STR"/></Row><Row N="BpmnResource_1"><Cell N="Value" V="Clerk" U="STR"/></Row></Section>"#;
    let file = VsdxBuilder::new().document_sheet(list).page(PageSpec::new(1, "Process").shapes(&shape(5, &cells))).build();
    // What the row holds, and what the window and the list say of it.
    let looked = |s: &mut Session| {
        let cell = run(s, "sheet.cell", json!({"page": 1, "id": 5, "cell": "Prop.BpmnResponsible.Value"}));
        let shown = fields(s, 1, 5).into_iter().find(|field| field["row"] == "BpmnResponsible").unwrap()["shown"].clone();
        (cell["formula"].clone(), cell["value"].clone(), shown, responsible(s, 5), run(s, "bpmn.resources", json!({}))["unlisted"].clone())
    };
    let mut s = opened(&dir.write("a.vsdx", &file));
    let first = looked(&mut s);
    assert!(first.0.as_str().unwrap().contains("INDEX(9"), "{first:?}");
    assert_eq!((&first.2, &first.3, &first.4), (&json!(""), &json!([]), &json!([])), "{first:?}");
    let path = dir.path("b.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    assert_eq!(looked(&mut opened(&path)), first);
}
