//! The window (vectors in the window): the Process tab's Diagram
//! Validation group, the Issues pane, the fixes and the box that says no issue was found. The pointer is given to egui as a person's would be, and what is checked is the document the commands
//! changed and what the window drew.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_testkit::package::{DIR, NS_2012, PageSpec, Pkg, VIS, VsdxBuilder};
use diacraft_ui_egui::theme::Tokens;
use diacraft_ui_egui::{FilePicker, Pane};
use egui::accesskit::{Role, Toggled};
use egui::epaint::Shape;
use egui::{Color32, Event, Key, Modifiers, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::dialogs::enter_key::focus_on;
use crate::edit::text::editing::{edit_window, edit_window_on, edit_window_with, key};
use crate::support::{Rest, TempDir, Window, click, colour_at, elements_named, move_to, press, run_command};

const CHECK: &str = "ribbon.Process.DiagramCheckMenu";
const IGNORE: &str = "ribbon.Process.IgnoreThisIssueMenu";
const WINDOW: &str = "ribbon.Process.IssuesWindow";

// ------------------------------------------------------------------------------------------------- Import Rules From, From a Drawing...

/// The sentence for rules that DiaCraft cannot read.
const UNREAD: &str = "This drawing has rules that DiaCraft cannot read. They stay in the file, and this check did not use them.";
const IMPORT: &str = "menu.RulesImportFrom";
const RULES: &str = "menu.RulesToCheck";
const FROM_DRAWING: &str = "menu.RulesImportFrom.drawing";

fn id_of(made: &Value) -> u32 {
    u32::try_from(made["id"].as_u64().expect("an id")).unwrap()
}

fn exec(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

/// The drawing in a window: DiaCraft's Basic Flowchart with a Start/End `S`, a Process `P`, a Start/End `E`, a connector glued from `S` to `P`, and a second glued at its begin to `P` with its end
/// free. → the window, the page, and the ids of `S`, `P`, `E`, the first connector and the second.
fn flowchart_window() -> (Window, u32, [u32; 5]) {
    let mut w = edit_window([1280.0, 900.0]);
    exec(&mut w, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let page = w.state().session().document().unwrap().first_foreground_page().expect("a page").id;
    let drop = |w: &mut Window, master: &str, x: f64, y: f64, text: &str| {
        let id = id_of(&exec(w, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": page, "x": x, "y": y})));
        exec(w, "shape.set_text", json!({"id": id, "text": text}));
        id
    };
    let start = drop(&mut w, "Start/End", 2.0, 6.0, "Start");
    let process = drop(&mut w, "Process", 2.0, 4.0, "Do it");
    let end = drop(&mut w, "Start/End", 7.0, 6.0, "End");
    let first = id_of(&exec(&mut w, "connector.add", json!({"page": page, "from": {"id": start}, "to": {"id": process}, "context": "tool"})));
    let second = id_of(&exec(&mut w, "connector.add", json!({"page": page, "from": {"id": process}, "to": {"x": 5.0, "y": 1.0}, "context": "tool"})));
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    (w, page, [start, process, end, first, second])
}

/// A new BPMN drawing in a window, on the Process tab, with a sequence flow on its empty paper that is glued to no shape. → the window and the flow.
fn bpmn_window() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    exec(&mut w, "file.new", json!({"template": "bpmn_diagram", "units": "us"}));
    let ends = json!({"page": 1, "from": {"x": 2.0, "y": 2.0}, "to": {"x": 5.0, "y": 2.0}, "context": "tool"});
    let flow = id_of(&exec(&mut w, "connector.add", ends));
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    (w, flow)
}

fn issues_state(w: &Window) -> Value {
    w.state().window_state()["issues"].clone()
}

fn rows(w: &Window) -> Vec<Value> {
    issues_state(w)["issues"].as_array().cloned().unwrap_or_default()
}

fn row_named(w: &Window, name_u: &str) -> Value {
    rows(w)
        .into_iter()
        .find(|r| r["rule"].as_str().is_some_and(|s| s.contains(name_u)))
        .unwrap_or_else(|| panic!("no row says {name_u}: {:?}", rows(w)))
}

fn panes(w: &Window) -> Value {
    w.state().window_state()["panes"].clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// A press on the icon of a large split button (its main part, which runs its command), and not on the caption under it that opens its menu.
fn press_main(w: &mut Window, name: &str) {
    let rect = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    click(w, Pos2::new(rect.center().x, rect.top() + 14.0));
    w.rest();
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// The pane has a word, a title and a place among the panes; the View's Issues Window check box names it.
#[test]
fn the_issues_pane_is_a_pane_of_the_window_with_a_word_and_a_title() {
    assert_eq!(Pane::Issues.word(), "issues");
    assert_eq!(Pane::Issues.title(), "Issues");
    assert_eq!(Pane::from_name("issues"), Some(Pane::Issues));
    assert_eq!(Pane::from_name("Issues"), Some(Pane::Issues));
    assert!(Pane::ALL.contains(&Pane::Issues));
}

/// Check Diagram and Issues Window wait for a drawing only; the ignore menu waits for the drawing to hold an issue, and each ignore row for an issue selected in the
/// pane and for the state it leads to. An issue ignored leaves the list and the selection with it, until the ignored issues are shown again.
#[test]
fn the_controls_are_enabled_as_chk_r2_says() {
    let (mut w, _page, [_s, _p, _e, _first, second]) = flowchart_window();
    assert!(enabled(&w, CHECK), "a drawing is all Check Diagram needs");
    assert!(enabled(&w, WINDOW), "and Issues Window");
    assert!(!enabled(&w, IGNORE), "no issue is selected");
    exec(&mut w, "window.checkDiagram", json!({}));
    assert!(enabled(&w, IGNORE), "the drawing holds issues: the menu's Show Ignored Issues has something to do");
    assert!(w.state_mut().execute("window.ignoreIssue", &json!({"rule": false, "on": true})).is_err(), "no issue is selected yet");
    let connector_issue = row_named(&w, "not glued")["id"].as_u64().unwrap();
    exec(&mut w, "window.showIssue", json!({"issue": connector_issue}));
    assert_eq!(w.state().window_state()["selection"], json!([second]), "the connector is selected");
    assert!(enabled(&w, IGNORE), "an issue is selected");
    // Each row of the menu leads to a state: Stop Ignoring has nothing to do before an ignore, Ignore has nothing to do after it.
    let verdict = |w: &mut Window, rule: bool, on: bool| w.state_mut().execute("window.ignoreIssue", &json!({"rule": rule, "on": on}));
    assert!(verdict(&mut w, false, false).is_err(), "the issue is not ignored");
    assert!(verdict(&mut w, true, false).is_err(), "nor its rule");
    verdict(&mut w, false, true).expect("Ignore This Issue");
    w.rest();
    assert_eq!(issues_state(&w)["selected"], Value::Null, "the issue left the list, and the selection with it");
    exec(&mut w, "window.showIgnoredIssues", json!({"on": true}));
    exec(&mut w, "window.showIssue", json!({"issue": connector_issue}));
    assert_eq!(issues_state(&w)["selected"], json!(connector_issue));
    assert!(verdict(&mut w, false, true).is_err(), "the issue is ignored already");
    assert!(verdict(&mut w, false, false).is_ok(), "and Stop Ignoring This Issue has something to do");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Check Diagram on the drawing opens the Issues pane with three rows; the status line says how many.
#[test]
fn check_diagram_on_the_flowchart_drawing_opens_the_pane_with_three_rows() {
    let (mut w, _page, [_s, _p, end, _first, second]) = flowchart_window();
    assert_eq!(panes(&w), json!([]), "no pane is open");
    press_main(&mut w, CHECK);
    assert_eq!(panes(&w), json!([["issues"]]), "the check opened the pane");
    let state = issues_state(&w);
    assert_eq!(state["issues"].as_array().unwrap().len(), 3, "{state}");
    assert_eq!(state["checks"], 1);
    assert!(state["status"].as_str().unwrap().starts_with("Last checked "), "{state}");
    assert!(state["status"].as_str().unwrap().ends_with("3 issues"), "{state}");
    let loose = row_named(&w, "not glued");
    assert_eq!(
        (loose["shape"].clone(), loose["fix"].clone(), loose["category"].clone()),
        (json!(second), json!("delete_connector"), json!("Connectivity"))
    );
    assert_eq!(row_named(&w, "connected to no other shape")["shape"], json!(end));
    assert_eq!(row_named(&w, "no end shape")["shape"], Value::Null, "an issue of the page selects no shape");
    assert!(w.state().element("issues.status").is_some());
    assert!(w.state().element("issues.check").is_some_and(|e| e.enabled), "the pane has a button to check again");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A new BPMN drawing is checked by the BPMN rules, whose words the pane shows.
#[test]
fn check_diagram_on_a_new_bpmn_drawing_lists_the_flow_that_is_loose() {
    let (mut w, flow) = bpmn_window();
    press_main(&mut w, CHECK);
    assert_eq!(panes(&w), json!([["issues"]]), "the check opened the pane");
    let loose = row_named(&w, "An end of this flow is not glued to a shape.");
    assert_eq!((&loose["shape"], &loose["category"]), (&json!(flow), &json!("Sequence Flow, Message Flow")));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Rules to Check has both sets of a new BPMN drawing, neither with a word about rules that are not run. With the first turned off the second alone is checked, which says nothing of a
/// loose flow.
#[test]
fn rules_to_check_turns_one_bpmn_set_off_and_leaves_the_other() {
    let (mut w, _flow) = bpmn_window();
    open_check_row(&mut w, RULES);
    for name in ["BPMN 2.0", "DiaCraft BPMN Rule Set"] {
        assert!(w.query_all_by_label(name).next().is_some(), "{name} is listed");
    }
    assert!(w.query_all_by_label_contains("some rules are not run").next().is_none());
    press(&mut w, &format!("{RULES}.1"));
    w.rest();
    let answer = exec(&mut w, "process.rule_sets", json!({}));
    let sets: Vec<(&str, bool)> =
        answer["rule_sets"].as_array().unwrap().iter().map(|set| (set["name"].as_str().unwrap(), set["enabled"] == true)).collect();
    assert_eq!(sets, [("BPMN 2.0", false), ("DiaCraft BPMN Rule Set", true)]);
    press_main(&mut w, CHECK);
    assert!(w.state().element("issues.none.ok").is_some(), "{:?}", rows(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Import Rules From lists the four sets DiaCraft ships and then From a Drawing..., and its BPMN row brings the BPMN 2.0 set into any drawing as one undo step.
#[test]
fn import_rules_from_lists_four_sets_and_brings_the_bpmn_one_into_a_drawing_with_none() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    open_check_row(&mut w, IMPORT);
    let listed: Vec<String> = elements_named(&w, &format!("{IMPORT}.")).into_iter().map(|(name, ..)| name).collect();
    assert_eq!(listed, ["flowchart", "diacraft", "bpmn", "diacraft_bpmn", "drawing"].map(|word| format!("{IMPORT}.{word}")));
    for caption in ["Flowchart Rule Set", "DiaCraft Rule Set", "BPMN 2.0 Rule Set", "DiaCraft BPMN Rule Set"] {
        assert!(w.query_all_by_label(caption).next().is_some(), "{caption} is listed");
    }
    let steps = undo_steps(&w);
    press(&mut w, &format!("{IMPORT}.bpmn"));
    w.rest();
    assert_eq!(set_names(&mut w), ["BPMN 2.0"]);
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A click on a row goes to the issue's page and selects its shape, and the one row selected has its fix button.
#[test]
fn a_row_goes_to_its_page_and_selects_its_shape_and_shows_its_fix() {
    let (mut w, page, [_s, _p, end, _first, second]) = flowchart_window();
    exec(&mut w, "window.checkDiagram", json!({}));
    let loose = row_named(&w, "not glued")["id"].as_u64().unwrap();
    assert!(w.state().element("issues.fix").is_none(), "no row is selected, so no fix is offered");
    press(&mut w, &format!("issues.row.{loose}"));
    w.rest();
    assert_eq!(w.state().window_state()["selection"], json!([second]));
    assert_eq!(w.state_mut().current_page(), Some(page));
    assert_eq!(issues_state(&w)["selected"], json!(loose));
    assert!(w.state().element("issues.fix").is_some_and(|e| e.enabled), "Delete Connector");
    // The shape that is alone: its row has no fix.
    let alone = row_named(&w, "connected to no other shape")["id"].as_u64().unwrap();
    press(&mut w, &format!("issues.row.{alone}"));
    w.rest();
    assert_eq!(w.state().window_state()["selection"], json!([end]));
    assert!(w.state().element("issues.fix").is_none(), "an unconnected shape has nothing to fix");
    // An issue the drawing does not list is refused in words.
    let words = w.state_mut().execute("window.showIssue", &json!({"issue": 999_999})).unwrap_err().to_string();
    assert!(words.contains("no issue"), "{words}");
}

/// Ignore This Issue hides one row, Show Ignored Issues lists it again, shaded and marked Yes, and Stop Ignoring brings it back; each is one undo step.
#[test]
fn ignore_this_issue_hides_one_row_and_show_ignored_issues_shows_it_shaded() {
    let (mut w, _page, _ids) = flowchart_window();
    exec(&mut w, "window.checkDiagram", json!({}));
    let loose = row_named(&w, "not glued")["id"].as_u64().unwrap();
    exec(&mut w, "window.showIssue", json!({"issue": loose}));
    let before = undo_steps(&w);
    exec(&mut w, "window.ignoreIssue", json!({"rule": false, "on": true}));
    assert_eq!(undo_steps(&w), before + 1, "one undo step");
    assert_eq!(rows(&w).len(), 2, "the row is hidden");
    assert!(issues_state(&w)["status"].as_str().unwrap().ends_with("2 issues, 1 ignored"), "{}", issues_state(&w));
    exec(&mut w, "window.showIgnoredIssues", json!({}));
    // The issue left the list when it was ignored, and the selection with it: shown again, it is selected again.
    exec(&mut w, "window.showIssue", json!({"issue": loose}));
    let listed = rows(&w);
    assert_eq!(listed.len(), 3, "the ignored issue is listed");
    let shaded = listed.iter().find(|r| r["id"].as_u64() == Some(loose)).unwrap();
    assert_eq!((shaded["ignored"].clone(), shaded["ignored_by"].clone()), (json!(true), json!("issue")));
    assert!(w.state().element(&format!("issues.row.{loose}")).is_some(), "the row is drawn");
    exec(&mut w, "window.ignoreIssue", json!({"rule": false, "on": false}));
    assert_eq!(rows(&w).iter().filter(|r| r["ignored"] == true).count(), 0, "Stop Ignoring brings it back");
    // Ignore Rule hides every issue of the rule.
    exec(&mut w, "window.ignoreIssue", json!({"rule": true, "on": true}));
    exec(&mut w, "window.showIgnoredIssues", json!({"on": false}));
    assert_eq!(rows(&w).len(), 2);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The pane's right-click menu has the ignore choices, Show Ignored Issues and Arrange By.
#[test]
fn the_right_click_menu_of_a_row_ignores_and_arranges() {
    let (mut w, _page, _ids) = flowchart_window();
    exec(&mut w, "window.checkDiagram", json!({}));
    let loose = row_named(&w, "not glued")["id"].as_u64().unwrap();
    let at = w.state().element(&format!("issues.row.{loose}")).unwrap().rect.center();
    right_click(&mut w, at);
    for name in ["IgnoreThisIssue", "IgnoreRule", "StopIgnoringThisIssue", "StopIgnoringRule", "ShowIgnoredIssues"] {
        assert!(w.state().element(&format!("issues.menu.{name}")).is_some(), "the menu has {name}");
    }
    assert!(w.state().element("issues.menu.arrange.category").is_some(), "and Arrange By");
    assert!(!enabled(&w, "issues.menu.StopIgnoringThisIssue"), "the issue is not ignored yet");
    press(&mut w, "issues.menu.arrange.category");
    w.rest();
    assert_eq!(issues_state(&w)["arrange"], json!("category"));
    let categories: Vec<String> = rows(&w).iter().map(|r| r["category"].as_str().unwrap_or("").to_owned()).collect();
    let mut sorted = categories.clone();
    sorted.sort();
    assert_eq!(categories, sorted, "the rows are in the order of their categories");
}

/// Delete Connector deletes the connector as Delete does, in one undo step, and the list does not change until the next check.
#[test]
fn delete_connector_deletes_the_connector_in_one_undo_step() {
    let (mut w, page, [_s, _p, _e, first, second]) = flowchart_window();
    exec(&mut w, "window.checkDiagram", json!({}));
    let loose = row_named(&w, "not glued")["id"].as_u64().unwrap();
    press(&mut w, &format!("issues.row.{loose}"));
    w.rest();
    let before = undo_steps(&w);
    press(&mut w, "issues.fix");
    w.rest();
    assert_eq!(undo_steps(&w), before + 1, "one undo step");
    let doc = w.state().session().document().unwrap();
    let ids: Vec<u32> = doc.page(page).unwrap().shapes.iter().map(|s| s.id).collect();
    assert!(!ids.contains(&second), "the connector is gone");
    assert!(ids.contains(&first), "the other connector stays");
    // The list is the check's until the next one: the row stays, and the engine's answer says its shape is gone.
    let row = row_named(&w, "not glued");
    assert_eq!(row["note"], json!("shape not found"), "{row}");
    assert!(w.state().element("issues.fix").is_some_and(|e| !e.enabled), "an issue whose shape is gone has nothing to fix");
    exec(&mut w, "window.checkDiagram", json!({}));
    assert!(rows(&w).iter().all(|r| !r["rule"].as_str().unwrap_or("").contains("not glued")), "the next check no longer has it");
}

/// The colour of each line of text the last frame painted that says exactly `words`.
fn colours_of(w: &Window, words: &str) -> Vec<Color32> {
    fn walk(shape: &Shape, words: &str, out: &mut Vec<Color32>) {
        match shape {
            Shape::Text(t) if t.galley.job.text == words => out.extend(t.galley.job.sections.first().map(|s| s.format.color)),
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, words, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, words, &mut out));
    out
}

/// A row whose shape was deleted after the check reads as before, with no words and no dim colour for it. An ignored row stays dim. A click on the row selects nothing, and its fix
/// button stays greyed.
#[test]
fn a_row_whose_shape_was_deleted_reads_as_before() {
    let (mut w, page, [start, _p, _e, _first, second]) = flowchart_window();
    exec(&mut w, "window.checkDiagram", json!({}));
    let row = row_named(&w, "not glued");
    let (id, words) = (row["id"].as_u64().unwrap(), row["rule"].as_str().unwrap().to_owned());
    let before = colours_of(&w, &words);
    assert_eq!(before.len(), 1, "the row says its rule: {words}");
    exec(&mut w, "shape.delete", json!({"ids": [second], "page": page}));
    assert_eq!(colours_of(&w, &words), before, "the row reads as before, in the same colour and with no note");
    assert_eq!(row_named(&w, "not glued")["note"], json!("shape not found"), "the note stays for programs");
    exec(&mut w, "edit.select", json!({"ids": [start]}));
    press(&mut w, &format!("issues.row.{id}"));
    w.rest();
    assert_eq!(w.state().window_state()["selection"], json!([]), "a click on it selects nothing");
    assert!(w.state().element("issues.fix").is_some_and(|e| !e.enabled), "its fix button is greyed");
    exec(&mut w, "window.ignoreIssue", json!({"rule": false, "on": true}));
    exec(&mut w, "window.showIgnoredIssues", json!({"on": true}));
    assert_eq!(colours_of(&w, &words), [Tokens::get(&w.ctx).text_dim], "an ignored row stays dim");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Select Both selects the shape and the shapes it overlaps, on a drawing that holds the DiaCraft Rule Set.
#[test]
fn select_both_selects_the_two_shapes_that_overlap() {
    let mut w = edit_window([1280.0, 900.0]);
    exec(&mut w, "process.import_rules", json!({"from": "diacraft"}));
    let page = w.state().session().document().unwrap().first_foreground_page().unwrap().id;
    let a = id_of(&exec(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 6.0})));
    let b = id_of(&exec(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.2, "y": 6.2})));
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    exec(&mut w, "window.checkDiagram", json!({}));
    let overlaps: Vec<Value> = rows(&w).into_iter().filter(|r| r["fix"] == json!("select_both")).collect();
    assert_eq!(overlaps.len(), 2, "one issue for each shape: {:?}", rows(&w));
    let first = overlaps[0]["id"].as_u64().unwrap();
    press(&mut w, &format!("issues.row.{first}"));
    w.rest();
    press(&mut w, "issues.fix");
    w.rest();
    let mut selected: Vec<u64> = w.state().window_state()["selection"].as_array().unwrap().iter().filter_map(Value::as_u64).collect();
    selected.sort_unstable();
    assert_eq!(selected, [u64::from(a.min(b)), u64::from(a.max(b))], "both shapes are selected");
}

// ------------------------------------------------------------------------------------------------- the fixes of a BPMN drawing

/// A new BPMN drawing in a window, on the Process tab.
fn bpmn_drawing() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    exec(&mut w, "file.new", json!({"template": "bpmn_diagram", "units": "us"}));
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    w
}

fn bpmn_shape(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    id_of(&exec(w, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y})))
}

/// A flow of the kind `kind` from the shape `from` to the shape `to`. It is drawn as an association and then given its kind: an association may join any two shapes.
fn bpmn_flow(w: &mut Window, kind: &str, from: u32, to: u32) -> u32 {
    let flow = bpmn_shape(w, "bpmn.association", 10.2, 0.2);
    for (end, shape) in [("begin", from), ("end", to)] {
        exec(w, "connector.reconnect", json!({"id": flow, "end": end, "target": {"id": shape}}));
    }
    exec(w, "shapedata.set", json!({"id": flow, "row": "BpmnConnectingObjectType", "value": kind}));
    flow
}

/// Two pools with a task in each and a sequence flow between them. → the window and the flow.
fn flow_between_pools_window() -> (Window, u32) {
    let mut w = bpmn_drawing();
    bpmn_shape(&mut w, "bpmn.pool", 5.5, 6.5);
    bpmn_shape(&mut w, "bpmn.pool", 5.5, 3.0);
    let (one, two) = (bpmn_shape(&mut w, "bpmn.task", 3.5, 6.5), bpmn_shape(&mut w, "bpmn.task", 6.5, 3.0));
    let flow = bpmn_flow(&mut w, "Sequence Flow", one, two);
    (w, flow)
}

/// Checks the drawing and selects the row of the first issue whose words hold `words`.
fn select_issue(w: &mut Window, words: &str) {
    exec(w, "window.checkDiagram", json!({}));
    let id = row_named(w, words)["id"].as_u64().unwrap();
    press(w, &format!("issues.row.{id}"));
    w.rest();
}

/// The value of the Shape Data row `row` of the shape `id`.
fn value_of(w: &mut Window, id: u32, row: &str) -> String {
    let answer = exec(w, "shapedata.list", json!({"id": id}));
    let field = answer["fields"].as_array().unwrap().iter().find(|field| field["row"] == row).unwrap_or_else(|| panic!("no row {row}: {answer}"));
    field["value"].as_str().unwrap().to_owned()
}

/// Whether the drawing of the window holds the shape `id` on its first page.
fn holds(w: &Window, id: u32) -> bool {
    let doc = w.state().session().document().unwrap();
    doc.pages.iter().any(|page| page.shapes.iter().any(|shape| shape.id == id && !shape.del))
}

/// The button's words are the name a screen reader reads, and a press changes a sequence flow between pools to a message flow in one undo step.
#[test]
fn change_to_message_flow_changes_the_flow_in_one_undo_step() {
    let (mut w, flow) = flow_between_pools_window();
    select_issue(&mut w, "different pools");
    assert!(w.query_by_role_and_label(Role::Button, "Change to Message Flow").is_some(), "the name a screen reader reads");
    let before = undo_steps(&w);
    press(&mut w, "issues.fix");
    w.rest();
    assert_eq!((undo_steps(&w), w.state().session().history().unwrap().next_undo_label()), (before + 1, Some("Shape Data")));
    assert_eq!(value_of(&mut w, flow, "BpmnConnectingObjectType"), "Message Flow");
    // The list is the check's: the row stays, and it offers nothing now.
    let row = row_named(&w, "different pools");
    assert!(row["fix"].is_null(), "{row}");
    assert!(w.state().element("issues.fix").is_none(), "no button is left");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A message flow in one pool: Change to Sequence Flow.
#[test]
fn change_to_sequence_flow_changes_a_message_flow_in_one_pool() {
    let mut w = bpmn_drawing();
    bpmn_shape(&mut w, "bpmn.pool", 5.5, 6.5);
    let (one, two) = (bpmn_shape(&mut w, "bpmn.task", 3.5, 6.5), bpmn_shape(&mut w, "bpmn.task", 6.5, 6.5));
    let flow = bpmn_flow(&mut w, "Message Flow", one, two);
    select_issue(&mut w, "are in one pool");
    assert!(w.query_by_role_and_label(Role::Button, "Change to Sequence Flow").is_some());
    press(&mut w, "issues.fix");
    w.rest();
    assert_eq!(value_of(&mut w, flow, "BpmnConnectingObjectType"), "Sequence Flow");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two tasks of one name: the button selects both.
#[test]
fn select_all_of_them_selects_the_doubled_elements() {
    let mut w = bpmn_drawing();
    let tasks = [bpmn_shape(&mut w, "bpmn.task", 3.0, 5.0), bpmn_shape(&mut w, "bpmn.task", 7.0, 5.0)];
    for task in tasks {
        exec(&mut w, "shape.set_text", json!({"id": task, "text": "Check"}));
    }
    select_issue(&mut w, "Another element of this process has the same name.");
    assert!(w.query_by_role_and_label(Role::Button, "Select All of Them").is_some());
    let before = undo_steps(&w);
    press(&mut w, "issues.fix");
    w.rest();
    let mut selected: Vec<u64> = w.state().window_state()["selection"].as_array().unwrap().iter().filter_map(Value::as_u64).collect();
    selected.sort_unstable();
    assert_eq!(selected, [u64::from(tasks[0]), u64::from(tasks[1])]);
    assert_eq!(undo_steps(&w), before, "a selection is no edit");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A link event without a name: the button selects it and opens its text.
#[test]
fn edit_text_opens_the_text_of_the_link_event_without_a_name() {
    let mut w = bpmn_drawing();
    let event = bpmn_shape(&mut w, "bpmn.intermediate-event", 5.0, 5.0);
    exec(&mut w, "shapedata.set", json!({"id": event, "row": "BpmnTriggerOrResult", "value": "Link"}));
    select_issue(&mut w, "This link event has no name.");
    assert!(w.query_by_role_and_label(Role::Button, "Edit Text").is_some());
    exec(&mut w, "edit.select", json!({"ids": []}));
    press(&mut w, "issues.fix");
    w.rest();
    assert_eq!(w.state().window_state()["selection"], json!([event]));
    assert_eq!(w.state().window_state()["editingText"], json!(true), "the text is open");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A collapsed sub-process with no page: the button makes its page, once.
#[test]
fn create_its_page_makes_the_page_of_a_sub_process() {
    let mut w = bpmn_drawing();
    bpmn_shape(&mut w, "bpmn.sub-process", 5.0, 5.0);
    select_issue(&mut w, "This sub-process leads to no page.");
    assert!(w.query_by_role_and_label(Role::Button, "Create Its Page").is_some());
    let pages = |w: &Window| w.state().session().document().unwrap().pages.len();
    let (before, made) = (undo_steps(&w), pages(&w));
    press(&mut w, "issues.fix");
    w.rest();
    assert_eq!((undo_steps(&w), pages(&w)), (before + 1, made + 1), "one step, one page");
    assert!(w.state().element("issues.fix").is_none(), "a second press would make a second page");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The keyboard presses the button as a pointer does, and a screen reader reads its words.
#[test]
fn the_fix_button_is_pressed_with_the_keyboard() {
    let (mut w, flow) = bpmn_window();
    select_issue(&mut w, "An end of this flow is not glued");
    focus_on(&mut w, "issues.fix", "Delete Connector");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!holds(&w, flow), "the connector is deleted");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A locked layer refuses the fix in the command's words, which the window shows as a notice, and nothing changes.
#[test]
fn a_fix_on_a_locked_layer_is_refused_with_a_notice() {
    let (mut w, flow) = bpmn_window();
    exec(&mut w, "layer.add", json!({"page": 1, "name": "Held"}));
    exec(&mut w, "layer.assign", json!({"page": 1, "ids": [flow], "layers": ["Held"]}));
    exec(&mut w, "layer.set", json!({"page": 1, "layer": "Held", "lock": true}));
    select_issue(&mut w, "An end of this flow is not glued");
    let before = undo_steps(&w);
    press(&mut w, "issues.fix");
    w.rest();
    assert!(w.state().notice().is_some_and(|words| words.contains("locked")), "{:?}", w.state().notice());
    assert!(holds(&w, flow) && undo_steps(&w) == before, "nothing changed");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A check that finds nothing opens no pane and shows a box with OK.
#[test]
fn a_drawing_with_no_issue_opens_no_pane_and_a_box_says_so() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    exec(&mut w, "window.checkDiagram", json!({}));
    assert_eq!(panes(&w), json!([]), "no pane opened");
    assert!(w.state().element("issues.none.ok").is_some(), "the box has OK");
    assert!(w.state().is_modal_open(), "the box is a modal until it is answered");
    press(&mut w, "issues.none.ok");
    w.rest();
    assert!(w.state().element("issues.none.ok").is_none(), "OK closes the box");
    assert_eq!(panes(&w), json!([]));
    // The check imported the DiaCraft Rule Set into the drawing that had none.
    let sets = exec(&mut w, "process.rule_sets", json!({}));
    assert_eq!(sets["rule_sets"].as_array().unwrap().len(), 1);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Issues Window shows and hides the pane without a check; the pane lists what the drawing holds.
#[test]
fn issues_window_shows_the_pane_and_it_lists_what_the_drawing_holds_without_checking() {
    let (mut w, _page, _ids) = flowchart_window();
    exec(&mut w, "process.check_diagram", json!({}));
    assert_eq!(w.state().window_state()["issues"], Value::Null, "the pane is not drawn");
    press(&mut w, WINDOW);
    w.rest();
    assert_eq!(panes(&w), json!([["issues"]]));
    assert_eq!(rows(&w).len(), 3, "the issues the check made are listed");
    assert_eq!(issues_state(&w)["checks"], 0, "showing the pane checks nothing");
    press(&mut w, WINDOW);
    w.rest();
    assert_eq!(panes(&w), json!([]));
}

#[test]
fn issues_window_button_shows_whether_the_pane_is_open() {
    let (mut w, _page, _ids) = flowchart_window();
    let button = w.state().element(WINDOW).unwrap_or_else(|| panic!("{WINDOW} is not drawn")).rect;
    let probe = button.left_top() + egui::vec2(6.0, 6.0);
    let away = egui::pos2(button.center().x, button.bottom() + 200.0);
    let toggled = |w: &Window| w.get_by_role_and_label(Role::Button, "Issues Window").accesskit_node().toggled();
    move_to(&mut w, away);
    w.rest();
    let accent = Tokens::get(&w.ctx).accent_soft.to_array().map(|n| f32::from(n) / 255.0);
    let off = colour_at(&w, probe);
    assert_ne!(toggled(&w), Some(Toggled::True), "Issues Window reads off before the press");
    press(&mut w, WINDOW);
    w.rest();
    assert_eq!(panes(&w), json!([["issues"]]), "the press opens the pane");
    move_to(&mut w, away);
    w.rest();
    assert_eq!(toggled(&w), Some(Toggled::True), "Issues Window reads on while the pane is open");
    let on = colour_at(&w, probe);
    for k in 0..3 {
        assert!((on[k] - accent[k]).abs() < 0.05, "the open button is drawn pressed: {on:?} against {accent:?}");
    }
    assert!((0..3).any(|k| (on[k] - off[k]).abs() > 0.02), "the pressed background differs from the resting one: {off:?} against {on:?}");
    press(&mut w, WINDOW);
    w.rest();
    assert_eq!(panes(&w), json!([]), "the second press closes the pane");
    move_to(&mut w, away);
    w.rest();
    assert_ne!(toggled(&w), Some(Toggled::True), "Issues Window reads off after the second press");
    let after = colour_at(&w, probe);
    for k in 0..3 {
        assert!((after[k] - off[k]).abs() < 0.02, "the background returns when the pane closes: {off:?} against {after:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A rule set turned off leaves the drawing with no active set, so the next check imports the DiaCraft one.
#[test]
fn a_rule_set_turned_off_leaves_no_active_set_so_the_check_imports_the_diacraft_one() {
    let (mut w, _page, _ids) = flowchart_window();
    let sets = exec(&mut w, "process.rule_sets", json!({}));
    let id = sets["rule_sets"][0]["id"].as_u64().unwrap();
    exec(&mut w, "process.rule_set_enable", json!({"rule_set": id, "enabled": false}));
    let none = exec(&mut w, "process.check_diagram", json!({}));
    // A drawing whose only set is off is given the DiaCraft Rule Set, as one with no set is.
    assert_eq!(none["imported"], json!(true));
}

/// Pictures of the window with the Issues pane open, in each theme, written to the folder `CHECK_DIAGRAM_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Issues pane to CHECK_DIAGRAM_DUMP, for a person to look at"]
fn a_look_at_the_issues_pane() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("CHECK_DIAGRAM_DUMP").expect("CHECK_DIAGRAM_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({"template": "basic_flowchart", "units": "us"})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.tab", json!({"tab": "Process"}));
        let page = w.state().session().document().unwrap().first_foreground_page().unwrap().id;
        let drop = |w: &mut Window, master: &str, x: f64, y: f64, text: &str| {
            let id = id_of(&exec(w, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": page, "x": x, "y": y})));
            exec(w, "shape.set_text", json!({"id": id, "text": text}));
            id
        };
        let start = drop(&mut w, "Start/End", 2.0, 6.0, "Start");
        let process = drop(&mut w, "Process", 2.0, 4.0, "Do it");
        let _end = drop(&mut w, "Start/End", 7.0, 6.0, "End");
        exec(&mut w, "connector.add", json!({"page": page, "from": {"id": start}, "to": {"id": process}, "context": "tool"}));
        exec(&mut w, "connector.add", json!({"page": page, "from": {"id": process}, "to": {"x": 5.0, "y": 1.0}, "context": "tool"}));
        save_png(&dir.join(format!("{theme}-before.png")), paint(&w, &textures));
        exec(&mut w, "window.checkDiagram", json!({}));
        let loose = row_named(&w, "not glued")["id"].as_u64().unwrap();
        exec(&mut w, "window.showIssue", json!({"issue": loose}));
        save_png(&dir.join(format!("{theme}-checked.png")), paint(&w, &textures));
        exec(&mut w, "window.ignoreIssue", json!({"rule": false, "on": true}));
        exec(&mut w, "window.showIgnoredIssues", json!({"on": true}));
        save_png(&dir.join(format!("{theme}-ignored-shown.png")), paint(&w, &textures));
    }
}

/// Pictures of the pane with a BPMN issue chosen, in each theme, written to the folder `CHECK_DIAGRAM_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Issues pane to CHECK_DIAGRAM_DUMP, for a person to look at"]
fn a_look_at_a_bpmn_issue_and_its_fix() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("CHECK_DIAGRAM_DUMP").expect("CHECK_DIAGRAM_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({"template": "bpmn_diagram", "units": "us"})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.tab", json!({"tab": "Process"}));
        bpmn_shape(&mut w, "bpmn.pool", 5.5, 6.5);
        bpmn_shape(&mut w, "bpmn.pool", 5.5, 3.0);
        let (one, two) = (bpmn_shape(&mut w, "bpmn.task", 3.5, 6.5), bpmn_shape(&mut w, "bpmn.task", 6.5, 3.0));
        bpmn_flow(&mut w, "Sequence Flow", one, two);
        select_issue(&mut w, "different pools");
        save_png(&dir.join(format!("{theme}-bpmn-fix.png")), paint(&w, &textures));
    }
}

/// A drawing file named `name` that holds the rule sets `from` imports.
fn drawing_with_rules(dir: &TempDir, name: &str, from: &[&str]) -> PathBuf {
    let path = dir.file(name);
    let mut session = Session::isolated();
    session.execute("file.new", &json!({})).unwrap();
    for set in from {
        session.execute("process.import_rules", &json!({ "from": set })).unwrap();
    }
    session.execute("file.save_as", &json!({ "path": path })).unwrap();
    path
}

/// A package whose validation part holds a rule set with no `ID`, which the model cannot hold, on a page with no shape: a check finds nothing.
pub(crate) fn unread_rules_package() -> Vec<u8> {
    let validation = format!(r#"<Validation xmlns="{NS_2012}"><RuleSets><RuleSet NameU="Custom"/></RuleSets><Issues/></Validation>"#);
    let part = format!("{DIR}/validation.xml");
    let content_type = "application/vnd.ms-visio.validation+xml"; // brand-ok: a content type the format defines
    let extra =
        Pkg::new().part(&part, content_type, validation).rel(&format!("{DIR}/document.xml"), "rId94", &format!("{VIS}validation"), "validation.xml");
    VsdxBuilder::new().page(PageSpec::new(1, "P")).with(extra).build()
}

/// The drawing of [`unread_rules_package`] in a window on the Process tab.
fn window_with_unread_rules(dir: &TempDir) -> Window {
    let path = dir.file("unread.vsdx");
    std::fs::write(&path, unread_rules_package()).unwrap();
    let mut session = Session::isolated();
    session.execute("file.open", &json!({ "path": path })).unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    w
}

/// A chooser that answers `path`, and the count of how often it was asked.
fn answering(path: PathBuf) -> (FilePicker, Arc<AtomicUsize>) {
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let picker: FilePicker = Arc::new(move || {
        count.fetch_add(1, Ordering::SeqCst);
        Some(path.clone())
    });
    (picker, asked)
}

/// A chooser that answers nothing until the test says, at most 20 s after it was shown.
fn holding() -> (FilePicker, Sender<()>, Arc<AtomicUsize>) {
    let (release, wait) = channel::<()>();
    let wait = Mutex::new(wait);
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let picker: FilePicker = Arc::new(move || {
        count.fetch_add(1, Ordering::SeqCst);
        let _ = wait.lock().unwrap().recv_timeout(Duration::from_secs(20));
        None
    });
    (picker, release, asked)
}

fn set_names(w: &mut Window) -> Vec<String> {
    let sets = exec(w, "process.rule_sets", json!({}));
    sets["rule_sets"].as_array().unwrap().iter().filter_map(|set| set["name"].as_str()).map(str::to_owned).collect()
}

/// A window on a drawing with no rule set, on the Process tab, with `picker` as the chooser of From a Drawing...
fn window_with_chooser(picker: FilePicker) -> Window {
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_rules_picker(picker));
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    w
}

/// Opens the menu under Check Diagram, and then the list of its row `row`.
fn open_check_row(w: &mut Window, row: &str) {
    press(w, &format!("{CHECK}.menu"));
    w.rest();
    press(w, row);
    w.rest();
}

/// Closes the menu and its list.
fn close_menus(w: &mut Window) {
    for _ in 0..3 {
        key(w, Key::Escape, Modifiers::NONE);
    }
    assert!(w.state().element(RULES).is_none(), "the menu is closed");
}

fn choose_from_drawing(w: &mut Window) {
    open_check_row(w, IMPORT);
    press(w, FROM_DRAWING);
    w.rest();
}

/// From a Drawing... imports every rule set of the chosen drawing as one undo step, and does not open that drawing in the window.
#[test]
fn from_a_drawing_imports_every_rule_set_of_the_chosen_file_as_one_undo_step() {
    let dir = TempDir::new("rules-from");
    let other = drawing_with_rules(&dir, "Plan.vsdx", &["flowchart", "diacraft"]);
    let (picker, asked) = answering(other);
    let mut w = window_with_chooser(picker);
    assert!(set_names(&mut w).is_empty(), "the drawing starts with no rule set");
    let steps = undo_steps(&w);
    let open = |w: &Window| w.state().window_state()["drawings"]["list"].as_array().map(Vec::len);
    let drawings = open(&w);
    choose_from_drawing(&mut w);
    assert_eq!(asked.load(Ordering::SeqCst), 1, "the chooser was shown once");
    assert_eq!(set_names(&mut w), ["Flowchart", "DiaCraft Rule Set"]);
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(w.state().notice(), Some("Imported 2 rule sets from Plan.vsdx."));
    assert!(w.state().element(FROM_DRAWING).is_none(), "the menu stays closed after the choice");
    assert!(w.state().window_state()["fileDialog"].is_null());
    assert_eq!(open(&w), drawings, "the chosen drawing is not opened in the window");
    exec(&mut w, "edit.undo", json!({}));
    assert!(set_names(&mut w).is_empty(), "Undo takes both sets out");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn from_a_drawing_with_one_set_says_one_and_with_none_says_so_and_changes_nothing() {
    let dir = TempDir::new("rules-from-one");
    let one = drawing_with_rules(&dir, "One.vsdx", &["flowchart"]);
    let mut w = window_with_chooser(answering(one).0);
    choose_from_drawing(&mut w);
    assert_eq!(w.state().notice(), Some("Imported 1 rule set from One.vsdx."));
    let none = drawing_with_rules(&dir, "None.vsdx", &[]);
    let mut w = window_with_chooser(answering(none).0);
    let steps = undo_steps(&w);
    choose_from_drawing(&mut w);
    assert_eq!(w.state().notice(), Some("That drawing holds no rule set."));
    assert_eq!(undo_steps(&w), steps, "no step");
    let unread = dir.file("Unread.vsdx");
    std::fs::write(&unread, unread_rules_package()).unwrap();
    let mut w = window_with_chooser(answering(unread).0);
    let steps = undo_steps(&w);
    choose_from_drawing(&mut w);
    assert_eq!(w.state().notice(), Some("The rules of that drawing cannot be read."));
    assert_eq!(undo_steps(&w), steps, "no step");
    assert_eq!(w.state().ui_panics(), 0);
}

/// One file dialog at a time: the chooser names itself while it is up, and is refused while another dialog is open.
#[test]
fn the_chooser_of_a_drawing_with_rules_is_one_file_dialog_with_the_others() {
    let (picker, release, asked) = holding();
    let mut w = window_with_chooser(picker);
    w.state_mut().execute("window.importRules", &json!({})).unwrap();
    w.rest_holding();
    assert_eq!(w.state().window_state()["fileDialog"], "rulesDrawing");
    let error = w.state_mut().execute("window.importRules", &json!({})).unwrap_err().to_string();
    assert!(error.contains("The dialog that chooses a drawing with rules is open"), "{error}");
    let error = w.state().command_enabled("file.export").unwrap_err();
    assert!(error.contains("The dialog that chooses a drawing with rules is open"), "{error}");
    release.send(()).unwrap();
    w.rest();
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    assert!(w.state().window_state()["fileDialog"].is_null());
    let (open, let_open, _) = holding();
    let (rules, _keep, rules_asked) = holding();
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_picker(open).with_rules_picker(rules));
    run_command(&mut w, "window.backstage", json!({"page": "Open"}));
    press(&mut w, "open.place.Browse");
    w.rest_holding();
    assert_eq!(w.state().window_state()["fileDialog"], "open");
    let error = w.state_mut().execute("window.importRules", &json!({})).unwrap_err().to_string();
    assert!(error.contains("The Open dialog is open"), "{error}");
    let_open.send(()).unwrap();
    w.rest();
    assert_eq!(rules_asked.load(Ordering::SeqCst), 0, "no second dialog was shown");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The box after a check with no issue, the pane's status line and Rules to Check show the sentence.
#[test]
fn rules_that_cannot_be_read_are_said_by_the_box_the_status_line_and_rules_to_check() {
    let dir = TempDir::new("rules-unread");
    let mut w = window_with_unread_rules(&dir);
    open_check_row(&mut w, RULES);
    assert!(w.query_by_label_contains(UNREAD).is_some(), "the menu says it before a check");
    assert!(w.query_by_label_contains("The drawing holds no rule set.").is_none(), "and does not say there is none");
    close_menus(&mut w);
    press_main(&mut w, CHECK);
    assert!(w.state().element("issues.none.ok").is_some(), "no shape, so no issue");
    assert!(w.query_by_label_contains(UNREAD).is_some(), "the box says it");
    press(&mut w, "issues.none.ok");
    w.rest();
    press(&mut w, WINDOW);
    w.rest();
    assert!(issues_state(&w)["status"].as_str().unwrap().ends_with(UNREAD), "{}", issues_state(&w));
    open_check_row(&mut w, RULES);
    assert_eq!(w.query_all_by_label_contains(UNREAD).count(), 2, "Rules to Check says it as its last line, and the pane's status line says it too");
    assert!(w.state().element("menu.RulesToCheck.1").is_some(), "after the set that the check imported");
    assert_eq!(w.state().ui_panics(), 0);
}
