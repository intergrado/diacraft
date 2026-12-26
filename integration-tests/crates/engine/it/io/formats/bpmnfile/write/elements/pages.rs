//! The pages of a drawing in the file: which is a process, and which is what a sub-process holds.

use super::*;

/// Its count of lost ties has D too, whose link is a way back to the page that leads down to it, which is no sub-process link: D is a sub-process without a page.
#[test]
fn v14_the_page_of_a_sub_process_is_in_the_first_that_leads_to_it() {
    let mut d = Drawing::new();
    let (a, b) = (d.drop(1, "sub-process", "A"), d.drop(1, "sub-process", "B"));
    let (pay, check) = (d.page("Pay"), d.page("Check"));
    let c = d.drop(pay, "sub-process", "C");
    let last = d.drop(check, "sub-process", "D");
    for (page, id, to) in [(1, a, "Pay"), (1, b, "Pay"), (pay, c, "Check"), (check, last, "Pay")] {
        d.lead(page, id, to);
    }
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [subProcess A [subProcess C [subProcess D]], subProcess B]"]);
    let id = |name: &str| out.node(name).attr("id").unwrap().to_owned();
    let shown = [("Page-1", "process_1".to_owned()), ("Pay", id("A")), ("Check", id("C"))];
    assert_eq!(out.planes(), shown.map(|(name, of)| (name.to_owned(), of)));
    assert_eq!(["A", "B", "C", "D"].map(|name| out.drawn(name).attr("isExpanded")), [Some("false"); 4]);
    assert_eq!(out.classes(), ["bpmn_write_page_tie_lost"]);
    out.assert_noted("bpmn_write_page_tie_lost", 1, &["B"]);

    let mut again = out.opened();
    let (pay, check) = (again.page_called("Pay"), again.page_called("Check"));
    let first = again.page_called("Page-1");
    assert_eq!((&again.told(first, "A")["subprocess"], &again.told(pay, "C")["subprocess"]), (&json!(pay), &json!(check)));
}

/// A task with a page is a sub-process in the file, and a task still in the drawing.
#[test]
fn v15_a_task_with_a_page_is_a_collapsed_sub_process() {
    let mut d = Drawing::new();
    let pay = d.drop(1, "task", "Pay");
    d.set(1, pay, "BpmnTaskType", "User");
    let page = d.page("Pay");
    d.drop(page, "task", "Look");
    d.lead(1, pay, "Pay");
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [subProcess Pay [task Look]]"]);
    assert_eq!(out.classes(), ["bpmn_write_kind_changed"]);
    out.assert_noted("bpmn_write_kind_changed", 1, &["Pay: Task, saved as a collapsed sub-process"]);
    assert_eq!(d.told(1, "Pay")["kind"], "task");

    let mut again = out.opened();
    let first = again.page_called("Page-1");
    let told = again.told(first, "Pay");
    assert_eq!((&told["kind"], &told["expanded"]), (&json!("sub_process"), &Value::Null), "it is collapsed: {told}");
}

/// The drawing: a call of the page `Sign` and a sub-process of the page `Pay`. → the pages.
fn v16() -> (Drawing, [u32; 2]) {
    let mut d = Drawing::new();
    let (call, sub_process) = (d.drop(1, "call-activity", "Call"), d.drop(1, "sub-process", "Do"));
    let pages = [d.page("Sign"), d.page("Pay")];
    for page in pages {
        d.drop(page, "task", "Work");
    }
    d.lead(1, call, "Sign");
    d.lead(1, sub_process, "Pay");
    (d, pages)
}

#[test]
fn v16_a_call_names_the_process_of_its_page() {
    let (mut d, [sign, _]) = v16();
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [callActivity Call, subProcess Do [task Work]]", "process Sign [task Work]"]);
    assert_eq!(out.node("Call").attr("calledElement"), Some(format!("process_{sign}").as_str()));
    assert_eq!(out.classes(), [""; 0]);
}

/// The pages chosen, in the order of the tabs.
#[test]
fn v16_a_page_that_is_not_chosen_is_neither_called_nor_in_its_sub_process() {
    let (mut d, [_, pay]) = v16();
    let first = d.export_pages(&[1]);
    assert_eq!(first.processes(), ["process Page-1 [callActivity Call, subProcess Do]"]);
    assert_eq!((first.planes().len(), first.node("Call").attr("calledElement")), (1, None));
    assert_eq!(first.classes(), ["bpmn_write_page_not_chosen"]);
    first.assert_noted("bpmn_write_page_not_chosen", 2, &["Sign", "Pay"]);

    let alone = d.export_pages(&[pay]);
    assert_eq!(alone.planes(), [("Pay".to_owned(), format!("process_{pay}"))], "without its sub-process the page is a process");
    assert_eq!(alone.processes(), ["process Pay [task Work]"]);
    assert_eq!(alone.classes(), [""; 0]);

    let both = d.export_pages(&[pay, 1]);
    assert_eq!(both.planes().into_iter().map(|plane| plane.0).collect::<Vec<_>>(), ["Page-1", "Pay"]);
    both.assert_noted("bpmn_write_page_not_chosen", 1, &["Sign"]);
}

/// A call of a page that holds one pool and nothing beside it calls the process of the pool.
#[test]
fn a_call_of_a_page_with_a_pool_calls_the_process_of_the_pool() {
    let mut d = Drawing::new();
    let call = d.drop(1, "call-activity", "Call");
    let page = d.page("Shop");
    d.lead(1, call, "Shop");
    let (shop, lane) = d.pool(page, "Shop", 5.0);
    d.put(page, lane, "task", "Sell");
    let out = d.export();
    assert_eq!(out.node("Call").attr("calledElement"), Some(format!("process_{page}_{shop}").as_str()));
    assert_eq!(out.all("process").len(), 2, "one of the first page and one of the pool");
}

/// A page without an element is left out and named.
#[test]
fn a_page_without_an_element_is_left_out() {
    let mut d = Drawing::new();
    d.drop(1, "task", "Pay");
    d.page("Blank");
    let out = d.export();
    assert_eq!(out.planes(), [("Page-1".to_owned(), "process_1".to_owned())]);
    out.assert_noted("bpmn_write_pages_left_out", 1, &["Blank"]);
}

/// The page of an expanded sub-process, whose content is drawn in it, is a process of its own.
#[test]
fn an_expanded_sub_process_does_not_take_a_page_in() {
    let mut d = Drawing::new();
    let wide = d.drop(1, "expanded-sub-process", "Wide");
    d.put(1, wide, "task", "Drawn");
    let page = d.page("Page");
    d.drop(page, "task", "Apart");
    d.lead(1, wide, "Page");
    let out = d.export();
    assert_eq!(out.processes(), ["process Page-1 [subProcess Wide [task Drawn]]", "process Page [task Apart]"]);
    out.assert_noted("bpmn_write_page_tie_lost", 1, &["Wide"]);
}
