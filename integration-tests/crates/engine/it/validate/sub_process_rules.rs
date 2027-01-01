//! The DiaCraft BPMN Rule Set's two checks of sub-process pages (vectors).

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::{blank_session, check_session, run};

const WITHOUT_PAGE: &str = "SubProcessWithoutPage";
const NOT_ALLOWED: &str = "ElementNotAllowedHere";

fn id_of(made: &Value) -> u32 {
    u32::try_from(made["id"].as_u64().expect("an id")).unwrap()
}

/// A drawing with one empty US Letter page, checked against the DiaCraft BPMN Rule Set alone.
fn bpmn() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11}));
    run(&mut s, "process.import_rules", json!({"from": "diacraft_bpmn"}));
    s
}

fn first_page(s: &Session) -> u32 {
    doc(s).first_foreground_page().unwrap().id
}

fn drop(s: &mut Session, page: u32, master: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": page, "x": x, "y": y})))
}

/// What Check Diagram raises: each rule's name, its page and its shape, after a check that changed the list only.
fn raised(s: &mut Session) -> Vec<(String, u32, u32)> {
    run(s, "process.check_diagram", json!({}));
    let list = run(s, "process.issues", json!({}))["issues"].as_array().unwrap().clone();
    let number = |issue: &Value, key: &str| u32::try_from(issue[key].as_u64().unwrap_or_else(|| panic!("{key} of {issue}"))).unwrap();
    list.iter().map(|issue| (issue["name_u"].as_str().unwrap().to_owned(), number(issue, "page"), number(issue, "shape"))).collect()
}

fn issue(name: &str, page: u32, shape: u32) -> (String, u32, u32) {
    (name.to_owned(), page, shape)
}

fn create_page(s: &mut Session, id: u32) -> u32 {
    u32::try_from(run(s, "process.create_subprocess", json!({"id": id}))["target"].as_u64().unwrap()).unwrap()
}

/// A collapsed sub-process with no link is raised, linked to a page it is not, and it is again when the page is deleted. The words and the category are the rule's, and its fix makes the page.
#[test]
fn v21_a_collapsed_sub_process_that_leads_to_no_page_is_raised() {
    let mut s = bpmn();
    let page = first_page(&s);
    let sub = drop(&mut s, page, "bpmn.sub-process", 3.0, 8.0);
    assert_eq!(raised(&mut s), [issue(WITHOUT_PAGE, page, sub)]);
    let list = run(&mut s, "process.issues", json!({}));
    let found = &list["issues"][0];
    assert_eq!((found["category"].as_str(), found["description"].as_str()), (Some("Sub-Process"), Some("This sub-process leads to no page.")));
    let make = json!({"action": "create_page", "command": "process.create_subprocess", "params": {"id": sub, "page": page}});
    assert_eq!(found["fix"], make, "{found}");
    let detail = create_page(&mut s, sub);
    assert!(raised(&mut s).is_empty(), "a page");
    run(&mut s, "page.delete", json!({"id": detail}));
    assert_eq!(raised(&mut s), [issue(WITHOUT_PAGE, page, sub)], "the page is gone");
    check_session(&s).unwrap();
}

/// A pool on the page of an embedded sub-process is raised on the pool's frame; after Boundary > Call on that sub-process, it is not.
#[test]
fn v21_a_pool_on_the_page_of_an_embedded_sub_process_is_raised_and_not_when_it_calls() {
    let mut s = bpmn();
    let page = first_page(&s);
    let sub = drop(&mut s, page, "bpmn.sub-process", 3.0, 8.0);
    let detail = create_page(&mut s, sub);
    let frame = drop(&mut s, detail, "bpmn.pool", 4.0, 5.0);
    assert_eq!(raised(&mut s), [issue(NOT_ALLOWED, detail, frame)]);
    let list = run(&mut s, "process.issues", json!({}));
    let found = &list["issues"][0];
    assert_eq!((found["category"].as_str(), found["description"].as_str()), (Some("Sub-Process"), Some("This element cannot stand here.")));
    run(&mut s, "shapedata.set", json!({"id": sub, "row": "BpmnBoundaryType", "value": "Call"}));
    assert!(raised(&mut s).is_empty(), "a page that only reusable activities lead to may hold pools");
}

/// A pool dropped on the page of an embedded sub-process lands with one undo step and no word; the check says it cannot stand there.
#[test]
fn v30_a_pool_dropped_on_a_sub_process_page_lands_and_only_the_check_reports_it() {
    let mut s = bpmn();
    let page = first_page(&s);
    let sub = drop(&mut s, page, "bpmn.sub-process", 3.0, 8.0);
    let detail = create_page(&mut s, sub);
    let before = s.history().unwrap().undo_len();
    let answer = run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "stencil": "bpmn", "page": detail, "x": 4.0, "y": 5.0}));
    assert_eq!(s.history().unwrap().undo_len(), before + 1);
    assert!(answer.get("notes").is_none() && answer.get("warnings").is_none(), "{answer}");
    assert_eq!(raised(&mut s), [issue(NOT_ALLOWED, detail, id_of(&answer))]);
}

/// A Call Activity with no page is raised as a collapsed sub-process is; a task is not, and a sub-process that leads to another document is not.
#[test]
fn a_call_activity_with_no_page_is_raised_and_a_task_and_a_link_to_another_document_are_not() {
    let mut s = bpmn();
    let page = first_page(&s);
    let call = drop(&mut s, page, "bpmn.call-activity", 2.0, 8.0);
    drop(&mut s, page, "bpmn.task", 4.0, 8.0);
    let elsewhere = drop(&mut s, page, "bpmn.sub-process", 6.0, 8.0);
    let web = drop(&mut s, page, "bpmn.sub-process", 2.0, 4.0);
    run(&mut s, "hyperlink.add", json!({"ids": [elsewhere], "links": [{"address": "other.vsdx"}]}));
    run(&mut s, "hyperlink.add", json!({"ids": [web], "links": [{"address": "https://example.com/"}]}));
    assert_eq!(raised(&mut s), [issue(WITHOUT_PAGE, page, call), issue(WITHOUT_PAGE, page, web)]);
}

/// A task with a link to a page leads there as an embedded activity does; a plain shape with the same link does not, and a page that links to itself is no sub-process page.
#[test]
fn only_an_activity_makes_a_page_a_sub_process_page() {
    let mut s = bpmn();
    let page = first_page(&s);
    let target = id_of(&run(&mut s, "page.add", json!({"name": "Detail"})));
    let frame = drop(&mut s, target, "bpmn.pool", 4.0, 5.0);
    let plain = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 2.0, "y": 8.0})));
    run(&mut s, "hyperlink.add", json!({"ids": [plain], "links": [{"sub_address": "Detail"}]}));
    assert!(raised(&mut s).is_empty(), "a plain shape is no activity");
    let task = drop(&mut s, page, "bpmn.task", 4.0, 8.0);
    run(&mut s, "hyperlink.add", json!({"ids": [task], "links": [{"sub_address": "Detail"}]}));
    assert_eq!(raised(&mut s), [issue(NOT_ALLOWED, target, frame)]);
}

/// The second set of a new drawing from a BPMN template is DiaCraft's BPMN Rule Set, active, and its twenty-two rules run.
/// The set is DiaCraft's BPMN Rule Set, its twenty-two rules run, and a new drawing from a BPMN template holds it, active.
#[test]
fn a_new_bpmn_drawing_holds_the_diacraft_bpmn_rule_set() {
    for template in ["bpmn_diagram", "bpmn_leave_request"] {
        let mut s = blank_session();
        run(&mut s, "file.new", json!({"template": template, "units": "us"}));
        let sets = run(&mut s, "process.rule_sets", json!({}));
        let sets = sets["rule_sets"].as_array().unwrap();
        assert_eq!(sets.iter().map(|set| set["name_u"].as_str().unwrap()).collect::<Vec<_>>(), ["BPMN 2.0", "DiaCraftBPMN"]);
        assert_eq!(
            (sets[1]["name_u"].as_str(), sets[1]["name"].as_str(), sets[1]["enabled"].as_bool()),
            (Some("DiaCraftBPMN"), Some("DiaCraft BPMN Rule Set"), Some(true))
        );
        let rules = sets[1]["rules"].as_array().unwrap();
        let names = [
            "BoundaryEventNotAllowed",
            "CompensationWithoutAssociation",
            "PageWithoutName",
            "DuplicatePageName",
            "DuplicateFlow",
            "DuplicateLaneName",
            "DuplicatePhaseName",
            "LinkEventWithoutName",
            "ExpandedEventSubProcessFlow",
            "LinkCatchWithIncomingFlow",
            "LinkThrowWithOutgoingFlow",
            "DuplicateLinkCatch",
            "LinkCatchWithoutThrow",
            "LinkThrowWithoutCatch",
            "MixedGateway",
            "SeveralNoneStartEvents",
            "DuplicatePoolName",
            "DuplicateElementName",
            NOT_ALLOWED,
            WITHOUT_PAGE,
            "EventGatewayTarget",
            "CompensationStartOutsideEventSubProcess",
        ];
        assert_eq!(
            rules.iter().map(|rule| (rule["name_u"].as_str().unwrap(), rule["runs"].as_bool())).collect::<Vec<_>>(),
            names.map(|name| (name, Some(true)))
        );
        let answer = run(&mut s, "process.check_diagram", json!({}));
        assert_eq!(answer["imported"], false, "the drawing has an active set");
    }
}
