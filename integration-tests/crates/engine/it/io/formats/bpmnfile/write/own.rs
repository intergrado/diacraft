//! What a BPMN file holds of a drawing beyond its shapes and lines (section I): documentation, Shape Data, the rows of pages, resources and roles. The
//! plain values of the file are made by hand, as for the places; the rows are those of shapes dropped from the masters.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_bpmn::write::model::{
    Artifact, Called, Collaboration, Data, DataFlow, DataKind, Direction, File, Gateway, Key, Lane, LaneSet, MessageFlow, Node, NodeKind, Page,
    Participant, Plane, Position, Process, Repeats, Scope, SubProcess, Task, Work,
};
use diacraft_engine::Session;
use serde_json::{Value, json};

use super::places::{Written, common, diagram, event, export, holding, key, node, object, page_id, sequence, session, task, text};
use crate::run;

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawing

fn drop_master(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let page = page_id(s);
    let made = run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y, "snap": false}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// Defines the Shape Data of the shape `id`: the rows it has, the hidden ones too, each changed as `changed` says, and then `added`. A row that is not named goes away.
fn define(s: &mut Session, id: u32, changed: &[Value], added: &[Value]) {
    let rows = run(s, "shapedata.list", json!({"id": id, "hidden": true}))["fields"].as_array().unwrap().clone();
    let mut fields: Vec<Value> = rows
        .iter()
        .map(|row| {
            let row = row["row"].clone();
            changed.iter().find(|change| change["row"] == row).cloned().unwrap_or_else(|| json!({ "row": row }))
        })
        .collect();
    fields.extend_from_slice(added);
    run(s, "shapedata.define", json!({"id": id, "fields": fields}));
}

fn enter(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
}

/// Gives the sheet `at` (`{"document": true}` or `{"page": n}`) a row `name` of the section `section` with the text `value`.
fn sheet_row(s: &mut Session, at: &Value, section: &str, name: &str, value: &str) {
    let with = |mut params: Value| {
        for (key, held) in at.as_object().unwrap() {
            params[key] = held.clone();
        }
        params
    };
    // A section that is added holds one row of its own, which goes once the named row is in. A section that is there already is refused, and that is all right.
    let added = s.execute("sheet.add_section", &with(json!({"section": section})));
    run(s, "sheet.add_row", with(json!({"section": section, "name": name})));
    run(s, "sheet.set_cell", with(json!({"cell": format!("{section}.{name}.Value"), "formula": format!("\"{value}\"")})));
    for row in added.ok().iter().flat_map(|added| added["rows"].as_array().unwrap()) {
        run(s, "sheet.delete_row", with(json!({"section": section, "row": row})));
    }
}

/// The resources of the drawing's list, as the commands of a later step will write them: Clerk, a role, numbered 1, and Printer, an entity, numbered 3.
fn two_resources(s: &mut Session) {
    let at = json!({"document": true});
    for (row, value) in [
        ("BpmnResources", "Clerk;Printer"),
        ("BpmnResource_1", "Clerk"),
        ("BpmnResource_1_Kind", "Role"),
        ("BpmnResource_3", "Printer"),
        ("BpmnResource_3_Kind", "Entity"),
        ("BpmnResourceNext", "4"),
    ] {
        sheet_row(s, &at, "User", row, value);
    }
}

fn activity(work: Work) -> NodeKind {
    NodeKind::Activity { work, repeats: Repeats::No, is_compensation: false }
}

fn sub_process(at: Key, name: &str) -> Node {
    let work = Work::SubProcess { sort: SubProcess::Plain, is_triggered: false, content: Scope::default(), page_rows: Vec::new() };
    node(at, name, activity(work))
}

fn with_nodes(page: u32, nodes: Vec<Node>) -> File {
    holding(page, Scope { nodes, ..Scope::default() })
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the written file

/// The element whose id is `id` up to its first child that has an id of its own: its attributes, its documentation and its extension.
fn head<'a>(xml: &'a str, id: &str) -> &'a str {
    let at = xml.find(&format!("<bpmn:{id}")).unwrap_or_else(|| panic!("no element {id} in\n{xml}"));
    let body = &xml[at..];
    let past_tag = body.find('>').unwrap();
    let end = body[past_tag..].find(" id=\"").map_or(body.len(), |end| end + past_tag);
    &body[..end]
}

/// The head of the element of the shape `shape` on page 1, whose tag is `tag`.
fn of_shape<'a>(written: &'a Written, tag: &str, noun: &str, shape: u32) -> &'a str {
    head(&written.xml, &format!("{tag} id=\"{noun}_1_{shape}\""))
}

/// Every `diacraft:row` of `head`, each as its attributes.
fn rows(head: &str) -> Vec<BTreeMap<String, String>> {
    head.split("<diacraft:row ")
        .skip(1)
        .map(|tag| {
            let tag = &tag[..tag.find("/>").unwrap()];
            let mut attributes = BTreeMap::new();
            let mut rest = tag;
            while let Some((name, after)) = rest.split_once("=\"") {
                let (value, more) = after.split_once('"').unwrap();
                attributes.insert(name.trim().to_owned(), value.to_owned());
                rest = more;
            }
            attributes
        })
        .collect()
}

fn row<'a>(rows: &'a [BTreeMap<String, String>], name: &str) -> &'a BTreeMap<String, String> {
    rows.iter().find(|row| row["name"] == name).unwrap_or_else(|| panic!("no row {name} in {rows:?}"))
}

fn said<'a>(row: &'a BTreeMap<String, String>, name: &str) -> &'a str {
    row.get(name).map_or("", String::as_str)
}

/// The text of the documentation of `head`, empty when it has none.
fn documentation(head: &str) -> &str {
    head.split_once("<bpmn:documentation>").map_or("", |(_, rest)| rest.split_once("</bpmn:documentation>").map_or(rest, |(text, _)| text))
}

fn export_without_details(s: &mut Session, file: File) -> String {
    use std::cell::RefCell;

    use diacraft_engine::bpmnfile::write::seams::with_elements;

    use crate::support::native_common::Dir;

    thread_local! {
        static FILE: RefCell<File> = RefCell::new(File::default());
    }
    let dir = Dir::new();
    FILE.with(|held| *held.borrow_mut() = file);
    let made = |_: &diacraft_doc::Document, _: &[u32], _: &mut diacraft_engine::bpmnfile::written::Told| FILE.with(|file| file.borrow().clone());
    with_elements(made, || run(s, "file.export", json!({"path": dir.path("a.bpmn"), "details": false})));
    String::from_utf8(dir.read("a.bpmn")).unwrap()
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the tests

#[test]
fn v15_a_task_type_that_a_sub_process_cannot_say_goes_in_its_shape_data() {
    let mut s = session();
    let pay = drop_master(&mut s, "bpmn.task", 3.0, 8.0);
    enter(&mut s, pay, "BpmnTaskType", "User");
    let page = page_id(&s);
    let written = export(&mut s, with_nodes(page, vec![sub_process(key(page, pay), "Pay")]));
    let rows = rows(of_shape(&written, "subProcess", "activity", pay));
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!((said(&rows[0], "name"), said(&rows[0], "value")), ("BpmnTaskType", "User"));
}

#[test]
fn v20_the_rows_of_a_persons_own_go_in_and_a_blank_one_does_not() {
    let mut s = session();
    let t = drop_master(&mut s, "bpmn.task", 3.0, 8.0);
    define(
        &mut s,
        t,
        &[],
        &[
            json!({"label": "Cost", "name": "Cost", "type": "number", "value": "12.5"}),
            json!({"label": "Due", "name": "Due", "type": "date", "value": "2026-03-04"}),
            json!({"label": "Owner", "name": "Owner", "type": "fixed_list", "format": "A;B", "value": "B"}),
            json!({"label": "Blank", "name": "Blank", "value": ""}),
        ],
    );
    let page = page_id(&s);
    let file = || with_nodes(page, vec![task(key(page, t), "")]);
    let written = export(&mut s, file());
    let found = rows(of_shape(&written, "task", "activity", t));
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!((said(row(&found, "Cost"), "type"), said(row(&found, "Cost"), "value")), ("number", "12.5"));
    assert_eq!(said(row(&found, "Due"), "value"), "2026-03-04T00:00:00");
    assert_eq!((said(row(&found, "Owner"), "value"), said(row(&found, "Owner"), "format")), ("B", "A;B"));
    let plain = export_without_details(&mut s, file());
    assert!(!plain.contains("<diacraft:") && !plain.contains("diacraft:kind") && !plain.contains("diacraft:name"), "{plain}");
    assert_eq!(plain.matches(" diacraft:").count(), 4, "only the place of the page: {plain}");
}

#[test]
fn every_type_goes_in_as_a_plain_value_with_what_the_field_says() {
    let mut s = session();
    let t = drop_master(&mut s, "bpmn.task", 3.0, 8.0);
    define(
        &mut s,
        t,
        &[],
        &[
            json!({"label": "Note", "name": "Note", "value": "x", "format": "@+", "prompt": "Say", "sort_key": "b", "invisible": true, "ask": true,
                   "lang_id": "en-GB"}),
            json!({"label": "Tags", "name": "Tags", "type": "variable_list", "format": "a;b", "value": "a"}),
            json!({"label": "Length", "name": "Length", "type": "number", "value": "12.5 mm"}),
            json!({"label": "Done", "name": "Done", "type": "boolean", "value": "true"}),
            json!({"label": "When", "name": "When", "type": "date", "value": "2026-03-04 14:30", "calendar": 1}),
            json!({"label": "Took", "name": "Took", "type": "duration", "value": "36 hours"}),
            json!({"label": "Price", "name": "Price", "type": "currency", "value": "12.50 EUR"}),
            json!({"label": "Six", "name": "Six", "type": "number"}),
        ],
    );
    run(&mut s, "sheet.set_cell", json!({"id": t, "cell": "Prop.Six.Value", "formula": "6*7"}));
    let page = page_id(&s);
    let written = export(&mut s, with_nodes(page, vec![task(key(page, t), "")]));
    let found = rows(of_shape(&written, "task", "activity", t));
    let note = row(&found, "Note");
    for (attribute, value) in [
        ("type", "string"),
        ("label", "Note"),
        ("value", "x"),
        ("format", "@+"),
        ("prompt", "Say"),
        ("sort", "b"),
        ("hidden", "true"),
        ("ask", "true"),
        ("language", "en-GB"),
    ] {
        assert_eq!(said(note, attribute), value, "{attribute}: {note:?}");
    }
    assert_eq!((said(row(&found, "Tags"), "type"), said(row(&found, "Tags"), "format")), ("variable_list", "a;b"));
    let length = row(&found, "Length");
    assert_eq!((said(length, "value"), said(length, "unit")), ("12.5", "MM"), "{length:?}");
    assert_eq!(said(row(&found, "Done"), "value"), "true");
    let when = row(&found, "When");
    assert_eq!((said(when, "value"), said(when, "calendar")), ("2026-03-04T14:30:00", "1"), "{when:?}");
    let took = row(&found, "Took");
    assert_eq!((said(took, "value"), said(took, "unit")), ("1.5", "EH"), "{took:?}");
    let price = row(&found, "Price");
    assert_eq!((said(price, "value"), said(price, "unit")), ("12.5", "EUR"), "{price:?}");
    assert_eq!(said(row(&found, "Six"), "value"), "42", "a formula goes out as its result");
}

#[test]
fn a_row_of_another_kind_goes_in_and_a_masters_row_says_what_differs() {
    let mut s = session();
    let t = drop_master(&mut s, "bpmn.task", 3.0, 8.0);
    define(&mut s, t, &[json!({"row": "BpmnSubProcessType", "prompt": "Which"})], &[json!({"name": "BpmnState", "value": "open"})]);
    let page = page_id(&s);
    let written = export(&mut s, with_nodes(page, vec![task(key(page, t), "")]));
    let found = rows(of_shape(&written, "task", "activity", t));
    assert_eq!(said(row(&found, "BpmnState"), "value"), "open", "{found:?}");
    let prompted = row(&found, "BpmnSubProcessType");
    assert_eq!(prompted.keys().collect::<Vec<_>>(), ["name", "prompt"], "{prompted:?}");
    assert_eq!(found.len(), 2, "{found:?}");
}

#[test]
fn the_documentation_goes_to_its_element_as_typed_and_a_long_one_is_cut() {
    let mut s = session();
    let (a, b) = (drop_master(&mut s, "bpmn.task", 2.0, 8.0), drop_master(&mut s, "bpmn.task", 5.0, 8.0));
    enter(&mut s, a, "BpmnDocumentation", "# Title\n**bold**");
    let long = "a".repeat(40_000);
    run(&mut s, "sheet.set_cell", json!({"id": b, "cell": "Prop.BpmnDocumentation.Value", "formula": format!("\"{long}\"")}));
    let page = page_id(&s);
    let file = || with_nodes(page, vec![task(key(page, a), ""), task(key(page, b), "")]);
    let written = export(&mut s, file());
    let first = of_shape(&written, "task", "activity", a);
    assert_eq!(documentation(first), "# Title\n**bold**", "{first}");
    assert!(rows(first).is_empty(), "the documentation is no row: {first}");
    assert_eq!(documentation(of_shape(&written, "task", "activity", b)).len(), 32_768);
    assert_eq!(written.count("bpmn_write_text_cut"), 1);
    let plain = export_without_details(&mut s, file());
    assert_eq!(documentation(head(&plain, &format!("task id=\"activity_1_{a}\""))), "# Title\n**bold**", "documentation is part of the process");
}

#[test]
fn v21_the_resources_of_the_list_and_those_it_lacks_and_the_roles_of_an_activity() {
    let mut s = session();
    two_resources(&mut s);
    let t = drop_master(&mut s, "bpmn.task", 3.0, 8.0);
    define(
        &mut s,
        t,
        &[],
        &[
            json!({"label": "Responsible", "name": "BpmnResponsible", "type": "variable_list", "value": "Clerk;Clerk"}),
            json!({"label": "Informed", "name": "BpmnInformed", "type": "variable_list", "value": "Printer; Boss"}),
        ],
    );
    let page = page_id(&s);
    let file = || with_nodes(page, vec![task(key(page, t), "")]);
    let written = export(&mut s, file());
    let resources: Vec<&str> = written.xml.lines().map(str::trim).filter(|line| line.starts_with("<bpmn:resource ")).collect();
    assert_eq!(resources.len(), 3, "{resources:?}");
    for (at, expected) in [
        (0, ["id=\"resource_1\"", "name=\"Clerk\""]),
        (1, ["id=\"resource_3\"", "name=\"Printer\""]),
        (2, ["id=\"resource_other_1\"", "name=\"Boss\""]),
    ] {
        for attribute in expected {
            assert!(resources[at].contains(attribute), "{attribute}: {resources:?}");
        }
    }
    assert!(!resources[0].contains("diacraft:kind") && resources[1].contains("diacraft:kind=\"Entity\""), "{resources:?}");
    let body = of_shape(&written, "task", "activity", t);
    assert!(rows(body).is_empty(), "who works on it is said as roles: {body}");
    let element = &written.xml[written.xml.find(&format!("<bpmn:task id=\"activity_1_{t}\"")).unwrap()..];
    let element = &element[..element.find("</bpmn:task>").unwrap()];
    assert_eq!(element.matches("<bpmn:performer ").count(), 1, "{element}");
    assert_eq!(element.matches("name=\"Informed\"").count(), 2, "{element}");
    assert!(
        element.contains("<bpmn:resourceRef>resource_1</bpmn:resourceRef>") && element.contains("resource_other_1</bpmn:resourceRef>"),
        "{element}"
    );
    let plain = export_without_details(&mut s, file());
    assert!(!plain.contains("diacraft:kind") && plain.contains("name=\"Printer\""), "{plain}");
}

#[test]
fn a_resource_whose_name_is_no_name_is_not_in_the_file() {
    let mut s = session();
    let at = json!({"document": true});
    for (row, value) in [("BpmnResources", "Good"), ("BpmnResource_1", "A;B"), ("BpmnResource_2", "Good")] {
        sheet_row(&mut s, &at, "User", row, value);
    }
    let t = drop_master(&mut s, "bpmn.task", 3.0, 8.0);
    let page = page_id(&s);
    let written = export(&mut s, with_nodes(page, vec![task(key(page, t), "")]));
    assert!(written.xml.contains("<bpmn:resource id=\"resource_2\" name=\"Good\""), "{}", written.xml);
    assert!(!written.xml.contains("name=\"A;B\""), "{}", written.xml);
}

#[test]
fn v22_the_page_says_what_its_process_is_and_a_sub_processs_page_says_it_of_its_diagram() {
    let mut s = session();
    let sub = drop_master(&mut s, "bpmn.sub-process", 3.0, 8.0);
    let first = page_id(&s);
    let second = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
    for (page, description) in [(first, "What it is"), (second, "Inside")] {
        let at = json!({"page": page});
        for (row, value) in [("BpmnDocumentation", description), ("BpmnVersion", "1.2"), ("BpmnAuthor", "Ada")] {
            sheet_row(&mut s, &at, "Prop", row, value);
        }
    }
    let outer = Page {
        page: first,
        plane: Plane::Process,
        collaboration: None,
        processes: vec![Process {
            common: common(Key::PageProcess(first), "Page-1"),
            is_public: None,
            content: Scope { nodes: vec![sub_process(key(first, sub), "Sub")], ..Scope::default() },
            page_rows: Vec::new(),
        }],
        diagram: diagram("Page-1"),
        settings: Arc::default(),
    };
    let inner = Page {
        page: second,
        plane: Plane::Activity(key(first, sub)),
        collaboration: None,
        processes: Vec::new(),
        diagram: diagram("Page-2"),
        settings: Arc::default(),
    };
    let file = File { version: text("0.3.1"), pages: vec![outer, inner], ..File::default() };
    let written = export(&mut s, file);
    let process = head(&written.xml, "process id=\"process_1\"");
    assert_eq!(documentation(process), "What it is", "{process}");
    assert_eq!(said(row(&rows(process), "BpmnVersion"), "value"), "1.2", "{process}");
    assert_eq!(rows(process).len(), 2, "{process}");
    let subprocess = of_shape(&written, "subProcess", "activity", sub);
    assert!(subprocess.contains("<diacraft:pageData>"), "{subprocess}");
    assert_eq!(said(row(&rows(subprocess), "BpmnAuthor"), "value"), "Ada");
    let diagrams: Vec<&str> = written.xml.lines().map(str::trim).filter(|line| line.starts_with("<bpmndi:BPMNDiagram ")).collect();
    assert!(diagrams[1].contains("documentation=\"Inside\""), "{diagrams:?}");
}

#[test]
fn rows_past_512_are_left_out_and_counted() {
    let mut s = session();
    let t = drop_master(&mut s, "bpmn.task", 3.0, 8.0);
    let box_shape = super::places::drawn(&mut s, "rectangle", [5.0, 5.0], [6.0, 6.0]);
    let fields: Vec<Value> = (1..=512).map(|n| json!({"name": format!("R{n}"), "value": "v"})).collect();
    run(&mut s, "shapedata.define", json!({"id": box_shape, "fields": fields}));
    sheet_row(&mut s, &json!({"id": box_shape}), "Prop", "R513", "v");
    let page = page_id(&s);
    let written = export(&mut s, with_nodes(page, vec![task(key(page, box_shape), ""), task(key(page, t), "")]));
    assert_eq!(rows(of_shape(&written, "task", "activity", box_shape)).len(), 512);
    assert_eq!(written.count("bpmn_write_rows_left_out"), 1);
}

/// What the file of one stock shape of each master looks like: the plain values that a reading of the drawing would give it.
fn stock_file(s: &mut Session, master: &str) -> File {
    let page = page_id(s);
    let anchor = drop_master(s, "bpmn.task", 1.0, 9.0);
    let mut file = with_nodes(page, vec![task(key(page, anchor), "")]);
    let shape = drop_master(s, master, 4.0, 6.0);
    let at = key(page, shape);
    let other = drop_master(s, "bpmn.task", 7.0, 6.0);
    let content = &mut file.pages[0].processes[0].content;
    content.nodes.push(task(key(page, other), ""));
    let event_of = |position: Position| event(at, "", position);
    match master {
        "bpmn.task" => content.nodes.push(task(at, "")),
        "bpmn.gateway" => content.nodes.push(node(at, "", NodeKind::Gateway(Gateway::Exclusive))),
        "bpmn.start-event" => content.nodes.push(event_of(Position::Start)),
        "bpmn.intermediate-event" => content.nodes.push(event_of(Position::Intermediate)),
        "bpmn.end-event" => content.nodes.push(event_of(Position::End)),
        "bpmn.sub-process" | "bpmn.expanded-sub-process" => content.nodes.push(sub_process(at, "")),
        "bpmn.call-activity" => content.nodes.push(node(at, "", activity(Work::Call(Called::Nothing)))),
        "bpmn.data-object" => content.data.push(object(at)),
        "bpmn.data-store" => content.data.push(Data { common: common(at, ""), kind: DataKind::Store { shared: None } }),
        "bpmn.message" => file.messages.push(common(at, "")),
        "bpmn.group" => content.artifacts.push(Artifact::Group { common: common(at, ""), value: text("") }),
        "bpmn.text-annotation" => content.artifacts.push(Artifact::Annotation { common: common(at, ""), text: text("") }),
        "bpmn.sequence-flow" => content.flows.push(sequence(at, key(page, anchor), key(page, other))),
        "bpmn.association" => content.artifacts.push(Artifact::Association {
            common: common(at, ""),
            source: key(page, anchor),
            target: key(page, other),
            direction: Direction::None,
        }),
        "bpmn.data-association" => {
            let data = drop_master(s, "bpmn.data-object", 4.0, 4.0);
            content.data.push(object(key(page, data)));
            content.nodes[1].inputs.push(DataFlow { common: common(at, ""), data: key(page, data), is_half: false });
        }
        other => panic!("no file for {other}"),
    }
    file
}

#[test]
fn a_stock_shape_of_each_master_has_no_row_in_the_file() {
    for master in [
        "bpmn.task",
        "bpmn.gateway",
        "bpmn.start-event",
        "bpmn.intermediate-event",
        "bpmn.end-event",
        "bpmn.sub-process",
        "bpmn.expanded-sub-process",
        "bpmn.data-object",
        "bpmn.data-store",
        "bpmn.message",
        "bpmn.group",
        "bpmn.text-annotation",
        "bpmn.sequence-flow",
        "bpmn.association",
        "bpmn.data-association",
    ] {
        let mut s = session();
        let file = stock_file(&mut s, master);
        let written = export(&mut s, file);
        assert!(!written.xml.contains("<diacraft:shapeData>") && !written.xml.contains("<diacraft:pageData>"), "{master}: {}", written.xml);
    }
}

/// A call that names nothing it calls leaves open whether it stands for a task or a sub-process, so that the file says which a stock one is, and nothing else of its rows.
#[test]
fn a_stock_call_activity_has_the_one_row_that_its_element_leaves_open() {
    let mut s = session();
    let file = stock_file(&mut s, "bpmn.call-activity");
    let written = export(&mut s, file);
    let rows: Vec<&str> = written.xml.lines().map(str::trim).filter(|line| line.starts_with("<diacraft:row ")).collect();
    assert_eq!(rows, [r#"<diacraft:row name="BpmnActivityType" value="Sub-Process"/>"#], "{}", written.xml);
}

/// The rows of a sub-process are hidden on a call of a task by the formulas of its master. A reader's call hides them again, so that the file says
/// nothing of it. What a person hides goes in.
#[test]
fn a_row_that_the_formula_of_its_master_hides_has_no_word_of_that_and_one_that_a_person_hides_has() {
    let mut s = session();
    let shape = drop_master(&mut s, "bpmn.call-activity", 3.0, 8.0);
    let hidden = |s: &mut Session| {
        let all = run(s, "shapedata.list", json!({"id": shape, "hidden": true}))["fields"].as_array().unwrap().len();
        all - run(s, "shapedata.list", json!({"id": shape}))["fields"].as_array().unwrap().len()
    };
    let before = hidden(&mut s);
    enter(&mut s, shape, "BpmnActivityType", "Task");
    assert!(hidden(&mut s) > before, "the rows of a sub-process are hidden");
    let page = page_id(&s);
    let file = || with_nodes(page, vec![node(key(page, shape), "", activity(Work::Call(Called::GlobalTask(Task::User))))]);
    let written = export(&mut s, file());
    assert!(!written.xml.contains("hidden="), "{}", written.xml);
    run(&mut s, "sheet.set_cell", json!({"id": shape, "cell": "Prop.BpmnSubProcessType.Invisible", "formula": "TRUE", "force": true}));
    let written = export(&mut s, file());
    let found = rows(of_shape(&written, "callActivity", "activity", shape));
    assert_eq!(said(row(&found, "BpmnSubProcessType"), "hidden"), "true", "{found:?}");
}

#[test]
fn a_dropped_pool_and_its_lanes_have_no_row_in_the_file_and_a_changed_one_has() {
    let mut s = session();
    let page = page_id(&s);
    let frame = drop_master(&mut s, "bpmn.pool", 5.0, 5.0);
    let lane = run(&mut s, "swimlane.info", json!({}))["structures"][0]["lanes"][0]["id"].as_u64().unwrap();
    let lane = u32::try_from(lane).unwrap();
    let file = || {
        let pool = Key::PoolProcess { page, shape: frame };
        let lanes = vec![LaneSet { lanes: vec![Lane { common: common(key(page, lane), "Function"), members: Vec::new() }], ..LaneSet::default() }];
        let collaboration = Collaboration {
            common: common(Key::Collaboration(page), ""),
            participants: vec![Participant { common: common(key(page, frame), "Title"), process: Some(pool), is_many: false }],
            flows: Vec::<MessageFlow>::new(),
            artifacts: Vec::new(),
            page_rows: Vec::new(),
        };
        let process = Process { common: common(pool, ""), is_public: None, content: Scope { lanes, ..Scope::default() }, page_rows: Vec::new() };
        let one = Page {
            page,
            plane: Plane::Collaboration,
            collaboration: Some(collaboration),
            processes: vec![process],
            diagram: diagram("Page-1"),
            settings: Arc::default(),
        };
        File { version: text("0.3.1"), pages: vec![one], ..File::default() }
    };
    let written = export(&mut s, file());
    assert!(!written.xml.contains("<diacraft:shapeData>"), "{}", written.xml);
    enter(&mut s, frame, "BpmnProcessRef", "Shown");
    let written = export(&mut s, file());
    let participant = head(&written.xml, &format!("participant id=\"pool_1_{frame}\""));
    let found = rows(participant);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((said(&found[0], "name"), said(&found[0], "value")), ("BpmnProcessRef", "Shown"));
}
