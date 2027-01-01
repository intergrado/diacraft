//! Drawings that no person makes: rings of pages and of ties, names with the marks of the file in them, glue to nothing, and a row of thousands of categories.

use std::collections::HashSet;

use diacraft_doc::RowKey;

use super::*;

/// Three pages, each with a sub-process that leads to the next: the ring is cut where it closes.
#[test]
fn a_ring_of_three_pages_is_cut_at_the_link_that_closes_it() {
    let mut d = Drawing::new();
    let pages = [1, d.page("Two"), d.page("Three")];
    let made = pages.into_iter().zip(["A", "B", "C"]).map(|(page, name)| (page, d.drop(page, "sub-process", name)));
    let made: Vec<(u32, u32)> = made.collect();
    for ((page, id), to) in made.into_iter().zip(["Two", "Three", "Page-1"]) {
        d.lead(page, id, to);
    }
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [subProcess A [subProcess B [subProcess C]]]"]);
    assert_eq!(out.planes().len(), 3, "each page is in the file once");
    out.assert_noted("bpmn_write_page_tie_lost", 1, &["C"]);
}

/// A link to the page that a shape stands on is no sub-process link, so that nothing is lost.
#[test]
fn a_sub_process_that_leads_to_its_own_page_holds_nothing() {
    let mut d = Drawing::new();
    let own = d.drop(1, "sub-process", "Own");
    d.drop(1, "task", "T");
    d.lead(1, own, "Page-1");
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [subProcess Own, task T]"]);
    assert_eq!(out.classes(), [""; 0]);
}

#[test]
fn a_call_that_leads_to_its_own_page_calls_nothing() {
    let mut d = Drawing::new();
    let call = d.drop(1, "call-activity", "Again");
    d.lead(1, call, "Page-1");
    let out = d.export();
    assert_eq!(out.node("Again").attr("calledElement"), None);
    assert_eq!(out.classes(), [""; 0]);
}

/// A lane that names itself as its list is in no pool, and what it holds is still written.
#[test]
fn v28_a_lane_that_is_its_own_list_loses_nothing() {
    let mut d = Drawing::new();
    let (_, lane) = d.pool(1, "Shop", 5.0);
    d.write(1, lane, "Desk");
    let task = d.put(1, lane, "task", "T");
    d.by_hand(|doc| tie(doc, [1, lane], &[(1, &[task]), (5, &[lane])]));
    let out = d.export();
    assert_eq!(out.all("task").len(), 1);
    assert_eq!(out.all("lane").len(), 1, "the lane is there once");
}

/// Two expanded sub-processes that each hold the other.
#[test]
fn sub_processes_that_hold_each_other_are_written_once_each() {
    let mut d = Drawing::new();
    let (one, other) = (d.drop(1, "expanded-sub-process", "One"), d.drop(1, "expanded-sub-process", "Other"));
    d.by_hand(|doc| {
        tie(doc, [1, one], &[(1, &[other]), (4, &[other])]);
        tie(doc, [1, other], &[(1, &[one]), (4, &[one])]);
    });
    let out = d.export();
    assert_eq!(out.all("subProcess").len(), 2);
}

/// The marks of the file in a name and in an id.
#[test]
fn v28_a_name_with_marks_comes_back_and_an_id_with_marks_is_replaced() {
    let mut d = Drawing::new();
    let name = "a<b>&\"\n]]>";
    let task = d.drop(1, "task", name);
    d.say(1, task, "BpmnId", "x' y='");
    let out = d.export();
    assert_eq!(out.all("task")[0].attr("name"), Some(name));
    assert_eq!(out.all("task")[0].attr("id"), Some(format!("activity_1_{task}").as_str()));
    out.assert_noted("bpmn_write_id_replaced", 1, &["x' y='"]);
    assert_eq!(out.opened().export().all("task")[0].attr("name"), Some(name), "and once more");
}

/// 10,000 categories in one row are 10,000 values of the one category, each once.
#[test]
fn a_row_of_ten_thousand_categories_is_as_many_values() {
    let mut d = Drawing::new();
    let tasks = ["T", "U"].map(|name| d.drop(1, "task", name));
    let said: String = (0..10_000).map(|at| format!("c{at};")).collect();
    d.by_hand(|doc| {
        for id in tasks {
            let addr = CellAddr::in_row("Property", None, RowKey::name("BpmnCategories"), "Value");
            Arc::make_mut(&mut shape_of(doc, 1, id).sheet).set_cell(&addr, Cell::text_constant(&said)).unwrap();
        }
    });
    let out = d.export();
    assert_eq!(out.all("category").len(), 1);
    let values: HashSet<&str> = out.all("categoryValue").into_iter().filter_map(|value| value.attr("id")).collect();
    assert_eq!((values.len(), out.all("categoryValue").len()), (10_000, 10_000));
    for name in ["T", "U"] {
        let named: HashSet<String> = out.node(name).children_named("categoryValueRef").map(|said| said.text().trim().to_owned()).collect();
        assert!(named.len() == 10_000 && named.iter().all(|id| values.contains(id.as_str())), "{name}: {}", named.len());
    }
}

/// A flow whose glue names a shape that is not there, or itself, has no such end.
#[test]
fn glue_to_a_shape_that_is_not_there_is_none() {
    let mut d = Drawing::new();
    let [task, next] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let [lost, own] = [("sequence-flow", "lost"), ("association", "own")].map(|(master, text)| {
        let from = if master == "association" { Value::Null } else { json!({"id": task}) };
        d.line(1, master, text, [from, Value::Null])
    });
    let message = d.line(1, "message-flow", "nowhere", [Value::Null, Value::Null]);
    let line = d.plain_line(1, task, next);
    d.by_hand(|doc| {
        glue(doc, 1, (lost, "EndX"), (9_999, "PinX"));
        for cell in ["BeginX", "EndX"] {
            glue(doc, 1, (own, cell), (own, "PinX"));
            glue(doc, 1, (message, cell), (4_294_967_295, "PinX"));
            // A second row of an end that has one says nothing.
            glue(doc, 1, (line, cell), (9_999, "PinX"));
        }
    });
    let out = d.export();
    assert_eq!(out.all("sequenceFlow").into_iter().map(ends).collect::<Vec<_>>(), [[task, next].map(|id| format!("activity_1_{id}"))]);
    assert!(out.all("messageFlow").is_empty() && out.all("association").is_empty());
    out.assert_noted("bpmn_write_flows_left_out", 3, &["lost", "own", "nowhere"]);
    out.assert_noted("bpmn_write_lines_as_flows", 1, &["T to U"]);
}
