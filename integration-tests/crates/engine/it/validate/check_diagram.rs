//! Check Diagram on drawings, the ignore commands, the two rule sets, the rules a file brings, and the files a checked drawing is saved in.
//! The vectors are.

use std::sync::Arc;

use diacraft_calc::{Budget, Evaluation, Expression, Value as Calc};
use diacraft_doc::{Connect, Connects, Document, Owner, Rule, RuleSet, SheetRef, Validation};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{DIR, NS_2012, PageSpec, Pkg, VIS, VsdxBuilder};
use serde_json::{Value, json};

use crate::draw::container::container::add_container;
use crate::draw::container::lanes::swimlane::ids;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

// ------------------------------------------------------------------------------------------------------------------------------------ rules a file brings

const CT_VALIDATION: &str = "application/vnd.ms-visio.validation+xml"; // brand-ok: a content type the format defines

// ------------------------------------------------------------------------------------------------------------------------------- rules that cannot be read

/// The words of the first note while a drawing holds rules that DiaCraft cannot read.
const UNREAD: &str = "This drawing has rules that DiaCraft cannot read. They stay in the file, and this check did not use them.";

fn id_of(made: &Value) -> u32 {
    u32::try_from(made["id"].as_u64().expect("an id")).unwrap()
}

fn drop(s: &mut Session, page: u32, master: &str, x: f64, y: f64, text: &str) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": page, "x": x, "y": y})));
    run(s, "shape.set_text", json!({"id": id, "text": text}));
    id
}

/// "F": a drawing from DiaCraft's Basic Flowchart with a Start/End `S`, a Process `P`, a Start/End `E`, a connector glued from `S` to `P` and a second glued at its begin to `P` with its end free.
/// → the session, the page, and the ids of `S`, `P`, `E`, the first connector and the second.
pub(super) fn flowchart() -> (Session, u32, [u32; 5]) {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let page = s.document().unwrap().first_foreground_page().expect("a page").id;
    let start = drop(&mut s, page, "Start/End", 2.0, 6.0, "Start");
    let process = drop(&mut s, page, "Process", 2.0, 4.0, "Do it");
    let end = drop(&mut s, page, "Start/End", 7.0, 6.0, "End");
    let first = id_of(&run(&mut s, "connector.add", json!({"page": page, "from": {"id": start}, "to": {"id": process}, "context": "tool"})));
    let second = id_of(&run(&mut s, "connector.add", json!({"page": page, "from": {"id": process}, "to": {"x": 5.0, "y": 1.0}, "context": "tool"})));
    (s, page, [start, process, end, first, second])
}

pub(super) fn issues(s: &mut Session, with_ignored: bool) -> Vec<Value> {
    run(s, "process.issues", json!({"show_ignored": with_ignored}))["issues"].as_array().unwrap().clone()
}

fn named(list: &[Value], name_u: &str) -> Vec<Value> {
    list.iter().filter(|i| i["name_u"] == name_u).cloned().collect()
}

/// The `ID`s of the shapes a rule's set holds on shape `id` of page `page`, in the set's order.
fn set_of(doc: &Document, page: u32, id: u32, set: &str) -> Vec<u32> {
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let Calc::Set(found) = Evaluation::new(doc, Budget::default()).evaluate(&sheet, &Expression::parse(set)) else { panic!("{set} is no set") };
    found.iter().map(|sheet| if let SheetRef::Shape(at) = sheet { doc.shape(at).unwrap().id } else { panic!("{set} holds {sheet:?}") }).collect()
}

/// A record of a shape's cell glued to the first point of another shape.
fn glue(from: u32, cell: &str, to: u32) -> Connect {
    Connect { from_sheet: from, from_cell: Some(cell.into()), to_sheet: to, to_cell: Some("Connections.X1".into()), ..Connect::default() }
}

/// The issues a check of the drawing raises: each rule's name and the shape, or none for a page's.
fn raised(doc: &Document) -> Vec<(String, Option<u32>)> {
    let checked = diacraft_engine::validate::run(doc, None).validation;
    let name = |set: u32, rule: u32| {
        let set = checked.rule_sets.iter().find(|s| s.id == set).unwrap();
        set.rules.iter().find(|r| r.id == rule).unwrap().name_u.to_string()
    };
    checked.issues.iter().map(|issue| (name(issue.rule_set, issue.rule), issue.shape)).collect()
}

#[test]
fn a_flowchart_drawing_is_checked_against_the_flowchart_rule_set_it_starts_with() {
    let (mut s, page, [_start, _process, end, _first, second]) = flowchart();
    // The drawing holds the Flowchart Rule Set, active, with its 11 rules.
    let sets = run(&mut s, "process.rule_sets", json!({}));
    let sets = sets["rule_sets"].as_array().unwrap();
    assert_eq!(sets.len(), 1);
    assert_eq!((sets[0]["name_u"].as_str(), sets[0]["enabled"].as_bool()), (Some("Flowchart"), Some(true)));
    assert_eq!(sets[0]["rules"].as_array().unwrap().len(), 11);
    assert!(sets[0]["rules"].as_array().unwrap().iter().all(|r| r["runs"] == true), "DiaCraft runs every rule of its own set: {}", sets[0]);
    // Exactly 2 shape issues and 1 page issue.
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(answer["imported"], false, "the drawing had an active set already");
    let list = issues(&mut s, false);
    let on_shapes: Vec<&Value> = list.iter().filter(|i| i["shape"].is_u64()).collect();
    let on_pages: Vec<&Value> = list.iter().filter(|i| i["shape"].is_null()).collect();
    assert_eq!((on_shapes.len(), on_pages.len()), (2, 1), "{list:?}");
    let loose = named(&list, "UngluedConnector");
    assert_eq!(loose.len(), 1, "the connector with a free end");
    assert_eq!(loose[0]["shape"], second);
    assert_eq!(loose[0]["category"], "Connectivity");
    assert_eq!(loose[0]["fix"]["action"], "delete_connector");
    let alone = named(&list, "UnconnectedShape");
    assert_eq!((alone.len(), alone[0]["shape"].clone()), (1, json!(end)));
    let no_end = named(&list, "NoEndTerminator");
    assert_eq!((no_end.len(), no_end[0]["page"].clone(), no_end[0]["shape"].clone()), (1, json!(page), Value::Null));
    assert_eq!(answer["issues"], 3);
    assert!(answer["last_validated"].is_string());
}

#[test]
fn a_page_issue_of_a_checked_drawing_is_saved_with_no_shape_and_read_back_as_a_page_issue() {
    // The page issue, saved as a .vsdx and opened again.
    let (mut s, page, _ids) = flowchart();
    run(&mut s, "process.check_diagram", json!({}));
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("page-issue.vsdx")}));
    let pkg = diacraft_opc::Package::read(&dir.read("page-issue.vsdx"), &diacraft_opc::Limits::default()).unwrap();
    let xml = String::from_utf8(pkg.part("/visio/validation.xml").unwrap().to_vec()).unwrap();
    assert!(xml.contains(&format!(r#"<IssueTarget PageID="{page}" ShapeID="4294967295"/>"#)), "{xml}");
    let mut back = Session::isolated();
    back.execute("file.open", &json!({"path": dir.path("page-issue.vsdx")})).unwrap();
    let list = issues(&mut back, false);
    let no_end = named(&list, "NoEndTerminator");
    assert_eq!((no_end.len(), no_end[0]["page"].clone()), (1, json!(page)));
    assert!(no_end[0]["shape"].is_null(), "{}", no_end[0]);
    assert!(no_end[0]["note"].is_null(), "4294967295 is no shape id: {}", no_end[0]);
}

#[test]
fn an_issue_ignored_leaves_the_list_comes_back_shaded_and_a_stop_that_does_not_fit_is_refused() {
    let (mut s, _page, [_start, _process, _end, _first, second]) = flowchart();
    run(&mut s, "process.check_diagram", json!({}));
    let connector_issue = named(&issues(&mut s, false), "UngluedConnector")[0]["id"].as_u64().unwrap();
    run(&mut s, "process.ignore_issue", json!({"issue": connector_issue}));
    assert_eq!(issues(&mut s, false).len(), 2);
    let all = issues(&mut s, true);
    assert_eq!(all.len(), 3);
    let ignored = all.iter().find(|i| i["id"].as_u64() == Some(connector_issue)).unwrap();
    assert_eq!((ignored["ignored"].clone(), ignored["ignored_by"].clone()), (json!(true), json!("issue")));
    assert!(s.execute("process.stop_ignoring_rule", &json!({"issue": connector_issue})).is_err(), "the rule is not ignored");
    // A new check keeps it ignored, whichever way it is listed. A check that changes nothing (the same issues, in the same second) is no undo step.
    let steps = |s: &Session| s.history().map_or(0, |h| h.undo_len());
    let before = steps(&s);
    run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(issues(&mut s, false).len(), 2, "the ignore holds across a check");
    let check_steps = steps(&s) - before;
    assert!(check_steps <= 1);
    for _ in 0..=check_steps {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(issues(&mut s, false).len(), 3, "undo of the ignore brings the issue back");
    // Ignore Rule hides every issue of the rule, and Stop Ignoring Rule brings them back.
    run(&mut s, "process.ignore_rule", json!({"issue": connector_issue}));
    assert_eq!(issues(&mut s, false).len(), 2);
    let by_rule = issues(&mut s, true).into_iter().find(|i| i["id"].as_u64() == Some(connector_issue)).unwrap();
    assert_eq!(by_rule["ignored_by"], "rule");
    assert!(s.execute("process.stop_ignoring_issue", &json!({"issue": connector_issue})).is_err(), "it was not ignored on its own");
    run(&mut s, "process.stop_ignoring_rule", json!({"issue": connector_issue}));
    assert_eq!(issues(&mut s, false).len(), 3);
    // Show Ignored Issues is a setting of the drawing, one undo step.
    run(&mut s, "process.ignore_issue", json!({"issue": connector_issue}));
    run(&mut s, "process.show_ignored", json!({"on": true}));
    assert_eq!(run(&mut s, "process.issues", json!({}))["issues"].as_array().unwrap().len(), 3, "the setting shows them");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "process.issues", json!({}))["issues"].as_array().unwrap().len(), 2);
    assert_eq!(named(&issues(&mut s, true), "UngluedConnector")[0]["shape"], second);
}

#[test]
fn a_drawing_with_no_active_rule_set_is_given_the_diacraft_one_in_the_same_undo_step() {
    // A blank drawing with a rectangle: the check imports the set and raises no issue, and one undo takes both back.
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 3.0, 3.0);
    assert!(run(&mut s, "process.rule_sets", json!({}))["rule_sets"].as_array().unwrap().is_empty());
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(answer["imported"], true);
    assert!(answer["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("DiaCraft Rule Set")), "{answer}");
    assert_eq!(answer["issues"], 0);
    let sets = run(&mut s, "process.rule_sets", json!({}));
    let rules: Vec<&str> = sets["rule_sets"][0]["rules"].as_array().unwrap().iter().map(|r| r["name_u"].as_str().unwrap()).collect();
    assert_eq!(rules, ["LooseConnector", "OverlappingShapes"]);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert!(run(&mut s, "process.rule_sets", json!({}))["rule_sets"].as_array().unwrap().is_empty(), "the import and the check go together");
    // The accessibility check is a separate thing and still finds the rectangle without alt text.
    let accessibility = run(&mut s, "review.check_accessibility", json!({}));
    assert_eq!(accessibility["findings"].as_array().unwrap().iter().filter(|f| f["rule"] == "alt_text_missing_on_shape").count(), 1);
}

/// A rule sees every container round a shape, in the ties DiaCraft draws them with.
#[test]
fn a_rule_sees_every_container_round_a_shape_in_a_drawn_pool_and_on_a_drawn_containers_edge() {
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2}));
    let (lanes, list, frame) = (ids(&made["lanes"]), ids(&json!([made["lane_list"]])), ids(&json!([made["frame"]])));
    // The middle of the shape is in the second lane and well inside the second phase, off the line between the phases.
    let task = drop_shape(&mut s, "rectangle", 5.5, 5.75);
    let (phases, phase_list) = (ids(&made["phases"]), ids(&json!([made["phase_list"]])));
    let mut held_by = set_of(doc(&s), 1, task, "PARENTCONTAINERS()");
    held_by.sort_unstable();
    let mut wanted = vec![lanes[1], list[0], frame[0], phases[1], phase_list[0]];
    wanted.sort_unstable();
    assert_eq!(held_by, wanted, "the lane, the list of lanes, the frame, the phase and the list of phases");
    // On the edge of a container the shape names it twice, as its container and by the edge, and it is one container.
    let container = add_container(&mut s, json!({"x": 4.25, "y": 2.0, "width": 4.0, "height": 2.0}));
    let event = drop_shape(&mut s, "rectangle", 4.25, 2.0);
    run(&mut s, "container.attach_edge", json!({"id": event, "container": container, "edge": "left"}));
    assert_eq!(set_of(doc(&s), 1, event, "PARENTCONTAINERS()"), [container]);
    assert_eq!(set_of(doc(&s), 1, event, "ONBOUNDARYOF()"), [container]);
}

/// The Flowchart Rule Set asks for connectors and for swimlanes, so shapes glued to shapes and containers that are no lanes change none of its issues.
#[test]
fn the_flowchart_rule_set_raises_the_same_issues_with_shapes_glued_to_shapes_and_in_a_container() {
    let (mut s, page, [start, process, end, _first, second]) = flowchart();
    let before = raised(doc(&s));
    let mut expected =
        [("UngluedConnector".to_owned(), Some(second)), ("NoEndTerminator".to_owned(), None), ("UnconnectedShape".to_owned(), Some(end))];
    expected.sort();
    let mut sorted = before.clone();
    sorted.sort();
    assert_eq!(sorted, expected, "CHK");
    // The end shape is glued to the process by its pin, and the start shape by a handle; no connector joins them.
    let mut glued = doc(&s).clone();
    let at = glued.pages.iter().position(|p| p.id == page).unwrap();
    let connects = &mut std::sync::Arc::make_mut(glued.pages.get_mut(at).unwrap()).connects;
    connects.push(glue(end, "PinX", process));
    connects.push(glue(start, "Controls.Row_1", process));
    assert_eq!(set_of(&glued, page, process, "GLUEDSHAPES(4)"), [end, start], "the check sees the glue");
    assert_eq!(raised(&glued), before);
    // The end shape on the edge of a container.
    let container = add_container(&mut s, json!({"page": page, "x": 7.0, "y": 6.0, "width": 3.0, "height": 2.0}));
    run(&mut s, "container.attach_edge", json!({"id": end, "container": container, "edge": "left"}));
    assert_eq!(set_of(doc(&s), page, end, "PARENTCONTAINERS()"), [container]);
    assert_eq!(raised(doc(&s)), before);
}

/// A page's records are indexed once for a rule, however many shapes ask: 20,000 records and 2,000 shapes that each ask would be 40 million steps, twice what a rule may spend.
#[test]
fn a_page_of_twenty_thousand_records_is_indexed_once_for_a_rule() {
    let mut doc = crate::snap::snap_reads::rects(2_000);
    // Each shape is glued to the next by ten handles, the last one to the first.
    let records = (1..=2_000_u32).flat_map(|id| (1..=10).map(move |row| glue(id, &format!("Controls.Row_{row}"), id % 2_000 + 1)));
    std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap()).connects = Connects::from_vec(records.collect());
    let sheet = |id: u32| SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    let ask = Expression::parse("AND(AGGCOUNT(GLUEDSHAPES(3))=2,AGGCOUNT(GLUEDSHAPES(4))=1,AGGCOUNT(GLUEDSHAPES(5))=1)");
    let mut evaluation = Evaluation::new(&doc, Budget::default());
    let mut spent = |id: u32| {
        let before = evaluation.steps_left();
        assert_eq!(evaluation.evaluate(&sheet(id), &ask), Calc::Bool(true), "shape {id}");
        before - evaluation.steps_left()
    };
    let first = spent(1);
    assert!((22_000..23_000).contains(&first), "the first shape pays for the index, a step for each record and shape: {first}");
    for id in 2..=2_000 {
        let next = spent(id);
        assert!(next < 100, "shape {id} reads the index that is there: {next}");
    }
}

/// A square of `side` inches with its lower left corner at (`x`, `y`) on page 1.
pub(super) fn square(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x + 0.5, y + 0.5);
    let cells =
        [("Width", "1 in".to_owned()), ("Height", "1 in".to_owned()), ("PinX", format!("{} in", x + 0.5)), ("PinY", format!("{} in", y + 0.5))];
    for (cell, value) in cells {
        run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": value}));
    }
    id
}

fn overlaps(s: &mut Session) -> Vec<Value> {
    run(s, "process.check_diagram", json!({}));
    named(&issues(s, false), "OverlappingShapes")
}

#[test]
fn two_squares_that_share_an_area_raise_one_overlap_issue_each_and_an_edge_alone_raises_none() {
    let mut s = blank_session();
    let a = square(&mut s, 1.0, 1.0);
    let b = square(&mut s, 1.5, 1.5);
    let found = overlaps(&mut s);
    let mut shapes: Vec<u64> = found.iter().map(|i| i["shape"].as_u64().unwrap()).collect();
    shapes.sort_unstable();
    assert_eq!(shapes, [u64::from(a), u64::from(b)], "{found:?}");
    assert_eq!(found[0]["fix"]["action"], "select_both");
    let both = run(&mut s, "process.issue_shapes", json!({"issue": found[0]["id"]}));
    assert_eq!(both["shapes"].as_array().unwrap().len(), 2, "{both}");
    // The second square moved to (2,1)-(3,2): an edge shared, no area.
    run(&mut s, "sheet.set_cell", json!({"id": b, "cell": "PinX", "formula": "2.5 in"}));
    run(&mut s, "sheet.set_cell", json!({"id": b, "cell": "PinY", "formula": "1.5 in"}));
    assert!(overlaps(&mut s).is_empty(), "squares that touch along an edge share no area");
    // A connector across a square is no overlap.
    run(&mut s, "connector.add", json!({"from": {"x": 0.0, "y": 1.5}, "to": {"x": 4.0, "y": 1.5}}));
    assert!(overlaps(&mut s).is_empty(), "a connector is never paired");
}

#[test]
fn the_same_import_twice_leaves_one_flowchart_rule_set() {
    let mut s = blank_session();
    run(&mut s, "process.import_rules", json!({"from": "flowchart"}));
    run(&mut s, "process.import_rules", json!({"from": "flowchart"}));
    let sets = run(&mut s, "process.rule_sets", json!({}));
    assert_eq!(sets["rule_sets"].as_array().unwrap().len(), 1);
    assert!(s.execute("process.import_rules", &json!({"from": "/no/such/drawing.vsdx"})).is_err());
}

/// A session without a window has no open drawings, so a `from` that names one is refused in words.
#[test]
fn a_from_that_names_an_open_drawing_is_refused_in_words_where_there_is_no_window() {
    let mut s = blank_session();
    let steps = s.history().unwrap().undo_len();
    let error = s.execute("process.import_rules", &json!({"from": "drawing:2"})).unwrap_err().to_string();
    assert!(error.contains("only a window has open drawings"), "{error}");
    assert_eq!(s.history().unwrap().undo_len(), steps, "no step");
    assert!(run(&mut s, "process.rule_sets", json!({}))["rule_sets"].as_array().unwrap().is_empty());
}

/// The sets of another session are taken as one step, one of the same universal name is replaced, and the other session is untouched.
#[test]
fn the_sets_of_another_session_are_taken_as_one_step_and_replace_those_of_the_same_universal_name() {
    let mut other = blank_session();
    run(&mut other, "process.import_rules", json!({"from": "flowchart"}));
    run(&mut other, "process.import_rules", json!({"from": "diacraft"}));
    let others_steps = other.history().unwrap().undo_len();
    let mut s = blank_session();
    let made = run(&mut s, "process.import_rules", json!({"from": "flowchart"}));
    let id = made["imported"][0]["id"].clone();
    run(&mut s, "process.rule_set_enable", json!({"rule_set": id, "enabled": false}));
    let steps = s.history().unwrap().undo_len();
    let answer = s.import_rule_sets(other.rule_sets_offered().unwrap()).unwrap();
    assert_eq!(answer["imported"].as_array().map(Vec::len), Some(2), "{answer}");
    let sets = answer["rule_sets"].as_array().unwrap();
    assert_eq!(sets.len(), 2, "{answer}");
    assert_eq!((&sets[0]["id"], &sets[0]["enabled"]), (&id, &json!(true)), "the set of the other drawing is in the place of the one there was");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(other.history().unwrap().undo_len(), others_steps, "none in the other");
    run(&mut s, "edit.undo", json!({}));
    let sets = run(&mut s, "process.rule_sets", json!({}))["rule_sets"].clone();
    assert_eq!(sets.as_array().map(Vec::len), Some(1), "{sets}");
    assert_eq!(sets[0]["enabled"], json!(false), "Undo gives back the set that was replaced");
}

/// A drawing with no rule set offers none, in words.
#[test]
fn a_session_with_no_rule_set_offers_none() {
    let s = blank_session();
    let error = s.rule_sets_offered().unwrap_err().to_string();
    assert!(error.contains("that drawing holds no rule set"), "{error}");
}

/// A package with one shape (no `Prop.Cost`) and a validation part holding a set of rules the tests use: a filter that cannot be worked out, a test that cannot, a call that acts, a rule that
/// calls a function DiaCraft lacks (with an issue the file holds for it) and a rule that is ignored with an issue ignored on its own.
fn package() -> Vec<u8> {
    package_with(|xml| xml)
}

/// [`package`] with its validation part's text changed by `edit`.
pub(super) fn package_with(edit: impl Fn(String) -> String) -> Vec<u8> {
    let shape = r#"<Shape ID="1" Type="Shape"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/></Shape>"#;
    let validation = format!(
        r#"<Validation xmlns="{NS_2012}" xml:space="preserve"><ValidationProperties ShowIgnored="0"/><RuleSets><RuleSet ID="1" Name="Custom" NameU="Custom" Description="d" Enabled="1">
<Rule ID="1" NameU="NoCost" Category="Cost" Description="Never applies" RuleTarget="0" Ignored="0"><RuleFilter>Prop.Cost&gt;0</RuleFilter><RuleTest>FALSE</RuleTest></Rule>
<Rule ID="2" NameU="NeedsCost" Category="Cost" Description="Needs a cost" RuleTarget="0" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>Prop.Cost&gt;0</RuleTest></Rule>
<Rule ID="3" NameU="Acts" Category="Misc" Description="Calls an action" RuleTarget="0" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>AND(DOCMD(1234),TRUE)</RuleTest></Rule>
<Rule ID="4" NameU="Foreign" Category="Misc" Description="Calls another program's function" RuleTarget="0" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>FOREIGNFUNCTION(1)</RuleTest></Rule>
<Rule ID="5" NameU="Page" Category="Misc" Description="A page rule" RuleTarget="1" Ignored="0"><RuleFilter>TRUE</RuleFilter><RuleTest>FALSE</RuleTest></Rule>
</RuleSet></RuleSets><Issues>
<Issue ID="1" Ignored="1"><IssueTarget PageID="1" ShapeID="1"/><RuleInfo RuleSetID="1" RuleID="2"/></Issue>
<Issue ID="7" Ignored="0"><IssueTarget PageID="1" ShapeID="1"/><RuleInfo RuleSetID="1" RuleID="4"/></Issue>
</Issues></Validation>"#
    );
    let extra = Pkg::new().part(&format!("{DIR}/validation.xml"), CT_VALIDATION, edit(validation)).rel(
        &format!("{DIR}/document.xml"),
        "rId94",
        &format!("{VIS}validation"),
        "validation.xml",
    );
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(shape)).with(extra).build()
}

pub(super) fn open(dir: &Dir, name: &str, bytes: &[u8]) -> Session {
    let path = dir.write(name, bytes);
    let mut s = Session::isolated();
    s.execute("file.open", &json!({ "path": path })).unwrap_or_else(|e| panic!("{name} did not open: {e}"));
    s
}

#[test]
fn a_rule_that_cannot_be_worked_out_follows_the_reference_and_one_that_cannot_be_run_keeps_its_issues() {
    let dir = Dir::new();
    let mut s = open(&dir, "rules.vsdx", &package());
    let sets = run(&mut s, "process.rule_sets", json!({}));
    let rules = sets["rule_sets"][0]["rules"].as_array().unwrap().clone();
    let runs: Vec<(&str, bool)> = rules.iter().map(|r| (r["name_u"].as_str().unwrap(), r["runs"].as_bool().unwrap())).collect();
    assert_eq!(runs, [("NoCost", true), ("NeedsCost", true), ("Acts", true), ("Foreign", false), ("Page", true)]);
    assert!(rules[3]["why"].as_str().unwrap().contains("FOREIGNFUNCTION"), "{}", rules[3]);
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(answer["imported"], false);
    assert!(answer["notes"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("Foreign")), "{answer}");
    let all = issues(&mut s, true);
    let by = |rule: &str| named(&all, rule);
    // A filter that cannot be worked out does not apply the rule, and a test that cannot raises the issue (which keeps its `Ignored`).
    assert!(by("NoCost").is_empty());
    let needs = by("NeedsCost");
    assert_eq!(
        (needs.len(), needs[0]["id"].clone(), needs[0]["ignored"].clone()),
        (1, json!(1), json!(true)),
        "the issue the file held stays ignored"
    );
    // A call that acts does nothing and is TRUE.
    assert!(by("Acts").is_empty());
    // A rule DiaCraft cannot run keeps the issue the file held, and says so.
    let foreign = by("Foreign");
    assert_eq!((foreign.len(), foreign[0]["id"].clone()), (1, json!(7)));
    // The page rule raises a page issue.
    let page = by("Page");
    assert_eq!((page.len(), page[0]["shape"].clone()), (1, Value::Null));
    // The rules are unchanged, and the part is saved with what it held.
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.vsdx")}));
    let mut back = Session::isolated();
    back.execute("file.open", &json!({"path": dir.path("saved.vsdx")})).unwrap();
    let again = run(&mut back, "process.rule_sets", json!({}));
    let shape_of = |rules: &Value| -> Vec<(u64, String, String, String, bool, bool)> {
        rules[0]["rules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["id"].as_u64().unwrap(),
                    r["name_u"].as_str().unwrap().to_owned(),
                    r["filter"].as_str().unwrap().to_owned(),
                    r["test"].as_str().unwrap().to_owned(),
                    r["ignored"].as_bool().unwrap(),
                    r["runs"].as_bool().unwrap(),
                )
            })
            .collect()
    };
    assert_eq!(shape_of(&again["rule_sets"]), shape_of(&sets["rule_sets"]), "the rules and their expressions are the file's");
    assert!(run(&mut back, "process.issues", json!({}))["last_validated"].is_string(), "LastValidated is written");
    assert_eq!(issues(&mut back, true).len(), all.len(), "the issues are the same after the save");
}

/// A rule asked of a drawing's own set, on a shape with a `Cost` row (the first) and one without. A row that the shape lacks makes its expression not true, wherever it stands: a
/// test raises the issue, a filter leaves the shape out, and a `FILTERSET` too. `SHAPESONPAGE()` finds shapes where the page is asked, and a shape names its page for it.
#[test]
fn a_rule_that_names_a_row_only_some_shapes_have_or_the_shapes_of_the_page_is_worked_out_as_the_reference_does() {
    let mut s = blank_session();
    let [with, without] = [2.0, 6.0].map(|x| drop_shape(&mut s, "rectangle", x, 4.0));
    run(&mut s, "shapedata.define", json!({"id": with, "fields": [{"label": "Cost", "name": "Cost", "type": "number", "value": "5"}]}));
    let (both, neither) = (vec![Some(with), Some(without)], Vec::new());
    let on_page = |shapes: &str, inner: &str| format!("AGGCOUNT(FILTERSET({shapes},\"{inner}\"))");
    let cases: [(u32, String, String, Vec<Option<u32>>); 9] = [
        // The test names the row behind a branch that is not taken, or beside what is true.
        (0, "TRUE".into(), "IF(TRUE,TRUE,Prop.Cost)".into(), vec![Some(without)]),
        (0, "TRUE".into(), "OR(TRUE,STRSAME(Prop.Cost,\"9\"))".into(), vec![Some(without)]),
        // The filter does.
        (0, "NOT(STRSAME(Prop.Cost,\"9\"))".into(), "FALSE".into(), vec![Some(with)]),
        // A cell that is no Shape Data row is read where it is reached and nowhere else.
        (0, "TRUE".into(), "IF(TRUE,TRUE,User.Cost)".into(), neither.clone()),
        // A shape that lacks the row is left out of the set, in a rule about pages and in one about shapes.
        (1, "TRUE".into(), format!("{}=1", on_page("SHAPESONPAGE()", "OR(TRUE,Prop.Cost)")), neither.clone()),
        (0, "TRUE".into(), format!("{}=1", on_page("ThePage!SHAPESONPAGE()", "OR(TRUE,Prop.Cost)")), neither.clone()),
        // The shapes of the page.
        (1, "TRUE".into(), format!("{}=2", on_page("SHAPESONPAGE()", "TRUE")), neither.clone()),
        (0, "TRUE".into(), format!("{}=2", on_page("ThePage!SHAPESONPAGE()", "TRUE")), neither),
        (0, "TRUE".into(), format!("{}>0", on_page("SHAPESONPAGE()", "TRUE")), both),
    ];
    for (target, filter, test, want) in cases {
        let rule = Rule { id: 1, name_u: "Asked".into(), target, filter: filter.as_str().into(), test: test.as_str().into(), ..Rule::default() };
        let set = RuleSet { id: 1, name_u: "Own".into(), enabled: true, rules: vec![rule], ..RuleSet::default() };
        let mut drawing = doc(&s).clone();
        drawing.validation = Arc::new(Validation { rule_sets: vec![Arc::new(set)], ..Validation::default() });
        let on: Vec<Option<u32>> = raised(&drawing).into_iter().map(|(_, shape)| shape).collect();
        assert_eq!(on, want, "a rule about {}, {filter} then {test}", if target == 1 { "pages" } else { "shapes" });
    }
}

/// A file whose issues hold the last number there is: the check raises no new issue, says why, and ends (a number is never sought past the last).
#[test]
fn a_file_whose_issue_numbers_are_spent_is_checked_and_raises_no_new_issue() {
    let dir = Dir::new();
    let bytes = package_with(|xml| xml.replace(r#"<Issue ID="7""#, r#"<Issue ID="4294967295""#));
    let mut s = open(&dir, "spent.vsdx", &bytes);
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(answer["cut"], true, "{answer}");
    assert!(answer["cut_reason"].as_str().unwrap().contains("no issue number"), "{answer}");
    let all = issues(&mut s, true);
    assert!(named(&all, "Page").is_empty(), "the page rule's new issue has no number to take");
    assert_eq!(named(&all, "NeedsCost")[0]["id"], json!(1), "an issue raised again keeps its number");
    assert_eq!(named(&all, "Foreign")[0]["id"], json!(4_294_967_295_u64), "the file's issue stays");
}

#[test]
fn a_checked_drawing_keeps_its_rule_sets_and_issues_in_every_file_it_is_saved_in() {
    let (mut s, _page, _ids) = flowchart();
    run(&mut s, "process.check_diagram", json!({}));
    let first = named(&issues(&mut s, false), "UngluedConnector")[0]["id"].as_u64().unwrap();
    run(&mut s, "process.ignore_issue", json!({"issue": first}));
    let before = issues(&mut s, true);
    let dir = Dir::new();
    for name in ["checked.vsdx", "checked.odg", "checked.diacraft"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut back = Session::isolated();
        back.execute("file.open", &json!({"path": dir.path(name)})).unwrap_or_else(|e| panic!("{name}: {e}"));
        let after = issues(&mut back, true);
        assert_eq!(after.len(), before.len(), "{name}");
        let brought = after.iter().find(|i| i["id"].as_u64() == Some(first)).unwrap_or_else(|| panic!("{name}: the ignored issue is there"));
        assert_eq!(brought["ignored"], true, "{name}: it is still ignored");
        let sets = run(&mut back, "process.rule_sets", json!({}));
        assert_eq!(sets["rule_sets"][0]["rules"].as_array().unwrap().len(), 11, "{name}");
        assert!(run(&mut back, "process.issues", json!({}))["last_validated"].is_string(), "{name}");
    }
}

/// The bytes of every part that holds validation rules as they came: what the reader could not hold.
fn held_rules(s: &Session) -> Vec<Vec<u8>> {
    let doc = s.document().unwrap();
    doc.parts.iter().filter(|part| part.media_type.eq_ignore_ascii_case(CT_VALIDATION)).map(|part| part.bytes.to_vec()).collect()
}

/// Both readings of a drawing whose rules are unread: the check's first note, and `unread_rules` of the two queries.
fn says_the_rules_are_unread(s: &mut Session, name: &str) {
    let answer = run(s, "process.check_diagram", json!({}));
    assert_eq!(answer["notes"][0], UNREAD, "{name}: {answer}");
    assert_eq!(run(s, "process.rule_sets", json!({}))["unread_rules"], true, "{name}");
    assert_eq!(run(s, "process.issues", json!({}))["unread_rules"], true, "{name}");
}

/// A rule set with no `ID` is a part that the model cannot hold, and so the drawing keeps it as bytes.
#[test]
fn rules_that_cannot_be_read_are_said_at_every_check_and_their_bytes_are_kept_in_every_file() {
    let dir = Dir::new();
    let mut s = open(&dir, "unread.vsdx", &package_with(|xml| xml.replace(r#"<RuleSet ID="1" "#, "<RuleSet ")));
    let original = held_rules(&s);
    assert_eq!(original.len(), 1, "the file's rules are held as bytes");
    assert_eq!(run(&mut s, "process.rule_sets", json!({}))["rule_sets"], json!([]), "and the model has no set");
    says_the_rules_are_unread(&mut s, "the first check");
    says_the_rules_are_unread(&mut s, "the second check");
    for name in ["kept.vsdx", "kept.odg", "kept.diacraft"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut back = Session::isolated();
        back.execute("file.open", &json!({"path": dir.path(name)})).unwrap_or_else(|e| panic!("{name}: {e}"));
        says_the_rules_are_unread(&mut back, name);
        assert_eq!(held_rules(&back), original, "{name}: the bytes are the same");
        // The set that the first check imported is read back: it went into a part of its own, beside the bytes.
        let sets = run(&mut back, "process.rule_sets", json!({}));
        assert_eq!(sets["rule_sets"][0]["name_u"], "DiaCraft", "{name}: {sets}");
    }
}

/// A drawing whose rules are all read says nothing of unread rules.
#[test]
fn a_drawing_whose_rules_are_read_has_no_unread_rules() {
    let dir = Dir::new();
    let mut s = open(&dir, "read.vsdx", &package());
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert!(answer["notes"].as_array().unwrap().iter().all(|n| n != UNREAD), "{answer}");
    assert_eq!(run(&mut s, "process.rule_sets", json!({}))["unread_rules"], false);
    assert_eq!(run(&mut s, "process.issues", json!({}))["unread_rules"], false);
}

/// Import Rules From a drawing that holds its rules as bytes is refused in words, and a drawing with none keeps its own words.
#[test]
fn importing_from_a_drawing_whose_rules_cannot_be_read_is_refused_in_words() {
    let dir = Dir::new();
    let unread = dir.write("unread.vsdx", &package_with(|xml| xml.replace(r#"<RuleSet ID="1" "#, "<RuleSet ")));
    let none = dir.write("none.vsdx", &VsdxBuilder::new().page(PageSpec::new(1, "P")).build());
    let (mut s, _page, _ids) = flowchart();
    let refused = |s: &mut Session, path: &str| s.execute("process.import_rules", &json!({ "from": path })).unwrap_err().to_string();
    assert!(refused(&mut s, &unread).ends_with("The rules of that drawing cannot be read."), "{}", refused(&mut s, &unread));
    assert!(refused(&mut s, &none).ends_with("that drawing holds no rule set"), "{}", refused(&mut s, &none));
}

#[test]
fn the_commands_refuse_what_they_cannot_do_in_words() {
    let (mut s, _page, _ids) = flowchart();
    // No issue yet: each command that acts on one is not enabled.
    for (id, params) in [("process.ignore_issue", json!({"issue": 1})), ("process.ignore_rule", json!({"issue": 1}))] {
        assert!(matches!(s.execute(id, &params), Err(EngineError::Disabled { .. })), "{id}");
    }
    run(&mut s, "process.check_diagram", json!({}));
    assert!(matches!(s.execute("process.ignore_issue", &json!({"issue": 999})), Err(EngineError::BadParams { .. })));
    assert!(matches!(s.execute("process.rule_set_enable", &json!({"rule_set": 999, "enabled": false})), Err(EngineError::BadParams { .. })));
    assert!(matches!(s.execute("process.show_ignored", &json!({})), Err(EngineError::BadParams { .. })));
    // A set switched off is not checked and its issues are not listed.
    let sets = run(&mut s, "process.rule_sets", json!({}));
    let id = sets["rule_sets"][0]["id"].as_u64().unwrap();
    run(&mut s, "process.rule_set_enable", json!({"rule_set": id, "enabled": false}));
    assert!(issues(&mut s, true).is_empty());
}

/// A check that stops at 10,000 issues says so, whichever rule it stops in: the last one too, which leaves no rule after it to be stopped before. A drawing whose shapes raise
/// 10,000 issues and no more was looked at whole.
#[test]
fn a_check_that_stops_in_its_last_rule_says_so() {
    use diacraft_engine::validate::{self, Cut};
    use std::sync::Arc;
    let dir = Dir::new();
    let s = open(&dir, "rules.vsdx", &package());
    let checked = |shapes: u32| {
        let mut doc = crate::snap::snap_reads::rects(shapes);
        let mut rules = (*s.document().unwrap().validation).clone();
        Arc::make_mut(&mut rules.rule_sets[0]).rules.retain(|r| &*r.name_u == "NeedsCost");
        rules.issues.clear();
        doc.validation = Arc::new(rules);
        validate::run(&doc, None)
    };
    let whole = checked(10_000);
    assert_eq!((whole.raised, whole.cut), (10_000, None));
    let stopped = checked(10_001);
    assert_eq!((stopped.raised, stopped.cut), (10_000, Some(Cut::Issues)));
}

/// What was said of a target the check stopped before stands, an issue the person ignored among it.
#[test]
fn an_issue_ignored_on_a_target_past_the_stop_is_kept() {
    use diacraft_doc::Issue;
    use diacraft_engine::validate;
    use std::sync::Arc;
    let dir = Dir::new();
    let s = open(&dir, "rules.vsdx", &package());
    let mut doc = crate::snap::snap_reads::rects(10_001);
    let mut rules = (*s.document().unwrap().validation).clone();
    Arc::make_mut(&mut rules.rule_sets[0]).rules.retain(|r| &*r.name_u == "NeedsCost");
    let (set, rule) = (rules.rule_sets[0].id, rules.rule_sets[0].rules[0].id);
    rules.issues = vec![Arc::new(Issue { id: 7, ignored: true, page: Some(1), shape: Some(10_001), rule_set: set, rule, ..Issue::default() })];
    doc.validation = Arc::new(rules);
    let after = validate::run(&doc, None).validation;
    let kept: Vec<_> = after.issues.iter().filter(|issue| issue.shape == Some(10_001)).map(|issue| (issue.id, issue.ignored)).collect();
    assert_eq!(kept, [(7, true)]);
    assert_eq!(after.issues.len(), 10_001);
}

/// Whether `text` is a date and time to the second with no zone and no fraction, as the reference writes `LastValidated`.
fn is_a_time_to_the_second(text: &str) -> bool {
    text.len() == 19 && text.bytes().zip(*b"0000-00-00T00:00:00").all(|(c, p)| if p == b'0' { c.is_ascii_digit() } else { c == p })
}

#[test]
fn a_checked_flowchart_is_saved_with_an_active_unnamed_set_and_a_utc_time_with_no_zone() {
    let (mut s, _page, _ids) = flowchart();
    s.pin_clock(Some(1_900_000_000));
    run(&mut s, "process.check_diagram", json!({}));
    let dir = Dir::new();
    for name in ["checked.vsdx", "checked.odg", "checked.diacraft"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut back = Session::isolated();
        back.execute("file.open", &json!({"path": dir.path(name)})).unwrap_or_else(|e| panic!("{name}: {e}"));
        let validation = &back.document().unwrap().validation;
        let set = &validation.rule_sets[0];
        assert!(set.enabled, "{name}: the set is active");
        assert_eq!((&*set.name, &*set.name_u), ("", "Flowchart"), "{name}: the set has no name of its own");
        let when = validation.last_validated().unwrap_or_else(|| panic!("{name}: no time"));
        assert!(is_a_time_to_the_second(when), "{name}: {when}");
        assert_eq!(when, "2030-03-17T17:46:40", "{name}: the time is UTC");
        assert_eq!(run(&mut back, "process.rule_sets", json!({}))["rule_sets"][0]["name"], "Flowchart", "{name}");
    }
}

#[test]
fn the_part_of_a_checked_flowchart_holds_nothing_the_reference_leaves_out() {
    let (mut s, _page, _ids) = flowchart();
    run(&mut s, "process.check_diagram", json!({}));
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("checked.vsdx")}));
    let pkg = diacraft_opc::Package::read(&dir.read("checked.vsdx"), &diacraft_opc::Limits::default()).unwrap();
    let xml = String::from_utf8(pkg.part("/visio/validation.xml").unwrap().to_vec()).unwrap();
    assert!(xml.contains(r#"<RuleSet ID="1" NameU="Flowchart" Description="#), "{xml}");
    assert!(xml.contains("<RuleSetFlags/>"), "{xml}");
    for left_out in [" Name=", "Enabled=", r#"RuleTarget="0""#, " Ignored=", "Hidden="] {
        assert!(!xml.contains(left_out), "{left_out} is not written: {xml}");
    }
    assert_eq!(xml.matches(r#"RuleTarget="1""#).count(), 3, "the three rules of the page say so");
}

#[test]
fn a_check_with_no_clock_stamps_the_start_of_time_with_no_zone() {
    use diacraft_engine::validate;
    let dir = Dir::new();
    let s = open(&dir, "rules.vsdx", &package());
    let checked = validate::run(s.document().unwrap(), None);
    assert_eq!(checked.validation.last_validated(), Some("1970-01-01T00:00:00"));
}

#[test]
fn the_flowchart_rules_have_the_references_names_and_the_set_is_listed_as_flowchart() {
    let (mut s, _page, _ids) = flowchart();
    let sets = run(&mut s, "process.rule_sets", json!({}));
    assert_eq!(sets["rule_sets"][0]["name"], "Flowchart", "a set with no name is listed under its universal name");
    let names: Vec<&str> = sets["rule_sets"][0]["rules"].as_array().unwrap().iter().map(|r| r["name_u"].as_str().unwrap()).collect();
    assert_eq!((names[0], names[6]), ("UngluedConnector", "TerminatorInMiddle"));
    assert!(names.iter().all(|n| !n.contains(' ')), "{names:?}");
    let imported = run(&mut s, "process.import_rules", json!({"from": "flowchart"}));
    assert_eq!(imported["imported"][0]["name"], "Flowchart");
    let imported = run(&mut s, "process.import_rules", json!({"from": "diacraft"}));
    assert_eq!(imported["imported"][0]["name"], "DiaCraft Rule Set");
}

#[test]
fn a_file_whose_set_has_no_enabled_is_checked_against_that_set_and_is_given_no_other() {
    let dir = Dir::new();
    let bytes = package_with(|xml| xml.replace(r#" Enabled="1""#, ""));
    let mut s = open(&dir, "template.vsdx", &bytes);
    let answer = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!(answer["imported"], false, "{answer}");
    assert_eq!(run(&mut s, "process.rule_sets", json!({}))["rule_sets"].as_array().unwrap().len(), 1);
}

#[test]
fn an_issue_ignored_is_undone_as_ignore_issue_and_a_rule_set_chosen_as_choose_rules() {
    let (mut s, _page, _ids) = flowchart();
    run(&mut s, "process.check_diagram", json!({}));
    let first = issues(&mut s, false)[0]["id"].clone();
    let label = |s: &Session| s.history().and_then(|h| h.next_undo_label()).map(str::to_owned);
    run(&mut s, "process.ignore_issue", json!({"issue": first}));
    assert_eq!(label(&s).as_deref(), Some("Ignore Issue"));
    let id = run(&mut s, "process.rule_sets", json!({}))["rule_sets"][0]["id"].clone();
    run(&mut s, "process.rule_set_enable", json!({"rule_set": id, "enabled": false}));
    assert_eq!(label(&s).as_deref(), Some("Choose Rules"));
}
