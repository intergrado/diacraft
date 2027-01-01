//! The rule sets of a BPMN drawing: what a new drawing from a template holds and what a check of it raises,
//! what its files keep, a BPMN drawing that holds no set, and a file's own set `BPMN 2.0`.

use diacraft_doc::RuleSet;
use diacraft_engine::Session;
use diacraft_engine::validate::rule_sets;
use diacraft_testkit::package::NS_2012;
use serde_json::{Value, json};

use super::check_diagram::{open, package_with};
use crate::draw::shapes::edit::doc;
use crate::support::native_common::Dir;
use crate::template::bpmn_pool::{ids_in_order, started, text_of, undo_steps};
use crate::{blank_session, run};

/// BPMN Diagram and the five finished processes.
const TEMPLATES: [&str; 6] =
    ["bpmn_diagram", "bpmn_purchase_request", "bpmn_employee_onboarding", "bpmn_help_desk_ticket", "bpmn_leave_request", "bpmn_customer_complaint"];

const UNITS: [&str; 2] = ["us", "metric"];

/// A test of the rule about messages that DiaCraft does not work out as a file writes it.
const MESSAGE_TEST: &str = "AGGCOUNT(ENDPOINTSHAPES(0))=0";

/// The universal names of the drawing's sets, in its order.
fn held(s: &Session) -> Vec<String> {
    doc(s).validation.rule_sets.iter().map(|set| set.name_u.to_string()).collect()
}

/// The issues of a check of the drawing: each rule's name and the shape. The check runs to its end with every rule of the drawing's own sets.
fn raised(s: &mut Session) -> Vec<(String, Option<u64>)> {
    let answer = run(s, "process.check_diagram", json!({}));
    assert_eq!((&answer["imported"], &answer["cut"], &answer["notes"]), (&json!(false), &json!(false), &json!([])));
    let told = run(s, "process.issues", json!({}));
    told["issues"].as_array().unwrap().iter().map(|issue| (issue["name_u"].as_str().unwrap().to_owned(), issue["shape"].as_u64())).collect()
}

/// The first shape of page 1 with the text `text`.
fn with_text(s: &Session, text: &str) -> u32 {
    let d = doc(s);
    ids_in_order(d).into_iter().find(|id| text_of(d, *id) == text).unwrap_or_else(|| panic!("no shape says {text}"))
}

/// A file whose own set `BPMN 2.0` has three rules: one with a test of its own, the rule about messages that calls the function no page documents, and one about the page. Two issues are in it, the
/// first ignored.
fn file_with_its_own_set() -> String {
    format!(
        r#"<Validation xmlns="{NS_2012}" xml:space="preserve"><ValidationProperties ShowIgnored="1"/><RuleSets><RuleSet ID="3" NameU="BPMN 2.0" Description="Theirs"><RuleSetFlags/>
<Rule ID="45" NameU="NoTargetOrSource" Category="Theirs" Description="Too narrow"><RuleFilter>TRUE</RuleFilter><RuleTest>Width&gt;2</RuleTest></Rule>
<Rule ID="72" NameU="FlowToFromMessages" Category="Theirs" Description="A message"><RuleFilter>TRUE</RuleFilter><RuleTest>{MESSAGE_TEST}</RuleTest></Rule>
<Rule ID="74" NameU="ThePage" Category="Theirs" Description="Any page" RuleTarget="1"><RuleFilter>TRUE</RuleFilter><RuleTest>FALSE</RuleTest></Rule>
</RuleSet></RuleSets><Issues>
<Issue ID="9" Ignored="1"><IssueTarget PageID="1" ShapeID="1"/><RuleInfo RuleSetID="3" RuleID="45"/></Issue>
<Issue ID="4"><IssueTarget PageID="1" ShapeID="4294967295"/><RuleInfo RuleSetID="3" RuleID="74"/></Issue>
</Issues></Validation>"#
    )
}

/// The bytes of `s` saved as each kind of file, under the name `name`.
fn file_sizes(s: &mut Session, dir: &Dir, name: &str) -> [usize; 3] {
    ["vsdx", "odg", "diacraft"].map(|kind| {
        let file = format!("{name}.{kind}");
        run(s, "file.save_as", json!({"path": dir.path(&file)}));
        dir.read(&file).len()
    })
}

/// Both sets, active, each with the rules DiaCraft ships and their numbers, and a drawing that is clean.
#[test]
fn a_new_drawing_from_each_bpmn_template_holds_the_two_bpmn_sets() {
    let shipped = [RuleSet { id: 1, ..rule_sets::bpmn::bpmn() }, RuleSet { id: 2, ..rule_sets::diacraft_bpmn() }];
    for template in TEMPLATES {
        for units in UNITS {
            let s = started(template, units);
            let sets: Vec<&RuleSet> = doc(&s).validation.rule_sets.iter().map(|set| &**set).collect();
            assert!(sets == shipped.each_ref(), "{template} ({units}): {:?}", held(&s));
            assert!(sets.iter().all(|set| set.enabled && !set.hidden()), "{template} ({units})");
            assert!(!s.is_dirty() && undo_steps(&s) == 0, "{template} ({units})");
        }
    }
}

#[test]
fn a_new_drawing_holds_the_rule_sets_of_its_template_and_of_no_other() {
    let cases: [(&str, &[&str]); 3] = [("basic_flowchart", &["Flowchart"]), ("cross_functional_flowchart", &["Flowchart"]), ("uml_class", &[])];
    for (template, sets) in cases {
        assert_eq!(held(&started(template, "us")), sets, "{template}");
    }
    let mut blank = Session::isolated();
    run(&mut blank, "file.new", json!({}));
    assert!(held(&blank).is_empty());
}

/// Without the flow "No", the gateway has one flow in and one out, and no flow comes into the end event.
#[test]
fn a_flow_taken_out_of_a_new_purchase_request_raises_two_issues() {
    for units in UNITS {
        let mut s = started("bpmn_purchase_request", units);
        assert!(raised(&mut s).is_empty(), "{units}: a new drawing raises nothing");
        let [no, gateway, declined] = ["No", "Approved?", "Request declined"].map(|text| with_text(&s, text));
        run(&mut s, "shape.delete", json!({"page": 1, "ids": [no]}));
        let want = [("NoSequenceFlowToEndEvent", declined), ("TooFewGates", gateway)].map(|(rule, id)| (rule.to_owned(), Some(u64::from(id))));
        assert_eq!(raised(&mut s), want, "{units}");
    }
}

/// The sets come back as they were from every kind of file, with the numbers of their rules.
#[test]
fn every_file_of_a_new_bpmn_drawing_keeps_both_sets_as_they_are() {
    let mut s = started("bpmn_diagram", "us");
    let dir = Dir::new();
    for name in ["new.vsdx", "new.odg", "new.diacraft"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": dir.path(name)}));
        assert_eq!(held(&back), ["BPMN 2.0", "DiaCraftBPMN"], "{name}");
        assert!(doc(&back).validation.rule_sets == doc(&s).validation.rule_sets, "{name}: a rule or a number differs");
        assert!(raised(&mut back).is_empty(), "{name}");
    }
}

/// What the two sets add to a file. The numbers are printed, and are a small part of the 32 KiB that the test allows.
#[test]
fn the_two_sets_add_little_to_a_file() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.5, "y": 5.0}));
    let before = file_sizes(&mut s, &dir, "without");
    for set in ["bpmn", "diacraft_bpmn"] {
        run(&mut s, "process.import_rules", json!({"from": set}));
    }
    let after = file_sizes(&mut s, &dir, "with");
    let added = [0, 1, 2].map(|at| after[at].saturating_sub(before[at]));
    println!("bytes of a drawing with one pool as .vsdx, .odg and .diacraft: {before:?}; with both BPMN rule sets: {after:?}; added: {added:?}");
    assert!(added.iter().all(|bytes| (1..32 * 1024).contains(bytes)), "{added:?}");
}

/// A BPMN drawing made from no BPMN template: an open adds no set to it, and Import Rules From adds each as one step.
#[test]
fn a_bpmn_drawing_without_the_sets_stays_as_it_is_until_they_are_imported() {
    let dir = Dir::new();
    let mut made = blank_session();
    run(&mut made, "shape.drop", json!({"master": "bpmn.end-event", "stencil": "bpmn", "page": 1, "x": 3.0, "y": 4.0}));
    run(&mut made, "file.save_as", json!({"path": dir.path("plain.vsdx")}));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("plain.vsdx")}));
    assert!(held(&s).is_empty() && !s.is_dirty() && undo_steps(&s) == 0);
    run(&mut s, "process.import_rules", json!({"from": "bpmn"}));
    assert_eq!((held(&s), undo_steps(&s)), (vec!["BPMN 2.0".to_owned()], 1));
    run(&mut s, "process.import_rules", json!({"from": "diacraft_bpmn"}));
    assert_eq!((held(&s), undo_steps(&s)), (vec!["BPMN 2.0".to_owned(), "DiaCraftBPMN".to_owned()], 2));
    let found = raised(&mut s);
    assert!(found.iter().any(|(rule, _)| rule == "NoSequenceFlowToEndEvent"), "the end event stands alone: {found:?}");
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert!(held(&s).is_empty() && !s.is_dirty() && undo_steps(&s) == 0);
}

/// A file's own set is run by its own expressions, but for the rule about messages, whose text the drawing keeps. An issue of the file keeps its number, its place and its state.
#[test]
fn a_files_own_bpmn_set_is_run_as_the_file_writes_it_and_its_issues_stay_in_their_places() {
    let dir = Dir::new();
    let mut s = open(&dir, "theirs.vsdx", &package_with(|_| file_with_its_own_set()));
    let listed = |s: &mut Session| -> Vec<(u64, bool, String)> {
        let told = run(s, "process.issues", json!({"show_ignored": true}));
        let issue = |issue: &Value| (issue["id"].as_u64().unwrap(), issue["ignored"] == true, issue["name_u"].as_str().unwrap().to_owned());
        told["issues"].as_array().unwrap().iter().map(issue).collect()
    };
    let before = listed(&mut s);
    assert_eq!(before, [(9, true, "NoTargetOrSource".to_owned()), (4, false, "ThePage".to_owned())]);
    // The shape is 1 inch wide, and is no flow: DiaCraft's own rule of that name says nothing of it.
    assert_eq!(raised(&mut s).len(), 2, "every rule is run, and nothing is imported");
    assert_eq!(listed(&mut s), before);
    let sets = run(&mut s, "process.rule_sets", json!({}));
    let rules = sets["rule_sets"][0]["rules"].as_array().unwrap();
    assert!(rules.iter().all(|rule| rule["runs"] == true && rule["why"].is_null()), "{sets}");
    assert_eq!((held(&s), rules[1]["test"].as_str()), (vec!["BPMN 2.0".to_owned()], Some(MESSAGE_TEST)));
}
