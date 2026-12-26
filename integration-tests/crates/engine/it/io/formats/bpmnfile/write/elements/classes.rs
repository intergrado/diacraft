//! Each thing of a drawing that the file does not hold or changes, counted for one and for six, with the first five cases by their names.

use diacraft_bpmn::write::model::Text;

use super::*;

/// Makes a drawing with `count` cases of a class. → the pages to export, every one when there is none.
type Make = fn(&mut Drawing, usize) -> Vec<u32>;

/// Compares the count and the cases of `class` in drawings that `make` makes with one case and with six. `case` is how the case of a number is called.
fn assert_counted(class: &str, make: Make, case: fn(usize) -> String) {
    for count in [1, 6] {
        let mut d = Drawing::new();
        let pages = make(&mut d, count);
        let out = if pages.is_empty() { d.export() } else { d.export_pages(&pages) };
        let cases: Vec<String> = (1..=count.min(5)).map(case).collect();
        assert_eq!(out.noted(class), (u64::try_from(count).unwrap(), cases), "{class}: {}", out.answer["written"]);
    }
}

/// The numbers of `count` pools as they are made. A new pool goes to the back of the page, so the one made last is the first of the drawing.
fn pools_of(count: usize) -> impl Iterator<Item = usize> {
    (1..=count).rev()
}

/// Adds one task to the first page, so that the file holds an element.
fn one_task(d: &mut Drawing) {
    d.drop(1, "task", "T");
}

#[test]
fn pages_without_an_element() {
    let make: Make = |d, count| {
        one_task(d);
        for at in 1..=count {
            d.page(&format!("Blank {at}"));
        }
        Vec::new()
    };
    assert_counted("bpmn_write_pages_left_out", make, |at| format!("Blank {at}"));
}

#[test]
fn shapes_that_are_no_element() {
    let make: Make = |d, count| {
        one_task(d);
        for at in 1..=count {
            d.rectangle(1, &format!("Note {at}"));
        }
        Vec::new()
    };
    assert_counted("bpmn_write_shapes_left_out", make, |at| format!("Note {at}"));
}

#[test]
fn elements_on_a_hidden_layer() {
    let make: Make = |d, count| {
        one_task(d);
        let hidden: Vec<u32> = (1..=count).map(|at| d.drop(1, "task", &format!("Hidden {at}"))).collect();
        d.hide(1, &hidden);
        Vec::new()
    };
    assert_counted("bpmn_write_hidden_left_out", make, |at| format!("Hidden {at}"));
}

#[test]
fn background_pages() {
    let make: Make = |d, count| {
        for at in 1..=count {
            let page = d.page(&format!("Page {at}"));
            d.drop(page, "task", "T");
            let back = id_at(&run(&mut d.s, "page.add", json!({"name": format!("Back {at}"), "background": true})), "id");
            run(&mut d.s, "page.background", json!({"page": page, "background": back}));
        }
        Vec::new()
    };
    assert_counted("bpmn_write_background_left_out", make, |at| format!("Back {at}"));
}

#[test]
fn a_background_page_of_two_pages_is_counted_once() {
    let mut d = Drawing::new();
    one_task(&mut d);
    let second = d.page("Second");
    d.drop(second, "task", "T");
    let back = id_at(&run(&mut d.s, "page.add", json!({"name": "Back", "background": true})), "id");
    for page in [1, second] {
        run(&mut d.s, "page.background", json!({"page": page, "background": back}));
    }
    d.export().assert_noted("bpmn_write_background_left_out", 1, &["Back"]);
}

#[test]
fn pages_that_were_not_chosen() {
    let make: Make = |d, count| {
        for at in 1..=count {
            let id = d.drop(1, "sub-process", &format!("Do {at}"));
            let page = d.page(&format!("Page {at}"));
            d.drop(page, "task", "T");
            d.lead(1, id, &format!("Page {at}"));
        }
        vec![1]
    };
    assert_counted("bpmn_write_page_not_chosen", make, |at| format!("Page {at}"));
}

#[test]
fn ties_to_a_page_that_the_file_cannot_say() {
    let make: Make = |d, count| {
        let page = d.page("Page");
        d.drop(page, "task", "T");
        for at in 0..=count {
            let id = d.drop(1, "sub-process", &format!("Do {at}"));
            d.lead(1, id, "Page");
        }
        Vec::new()
    };
    assert_counted("bpmn_write_page_tie_lost", make, |at| format!("Do {at}"));
}

#[test]
fn pools_on_the_page_of_a_sub_process() {
    let make: Make = |d, count| {
        let id = d.drop(1, "sub-process", "Do");
        let page = d.page("Page");
        d.lead(1, id, "Page");
        for (at, y) in pools_of(count).zip((0..).map(|at| 10.0 * f64::from(at))) {
            let (_, lane) = d.pool(page, &format!("Pool {at}"), y);
            d.put(page, lane, "task", "T");
        }
        Vec::new()
    };
    assert_counted("bpmn_write_pool_in_subprocess", make, |at| format!("Pool {at}"));
}

#[test]
fn lanes_of_pools_that_hold_nothing() {
    let make: Make = |d, count| {
        for (at, y) in pools_of(count).zip((0..).map(|at| 10.0 * f64::from(at))) {
            let (_, lane) = d.pool(1, "Bank", y);
            d.write(1, lane, &format!("Desk {at}"));
        }
        Vec::new()
    };
    assert_counted("bpmn_write_lane_left_out", make, |at| format!("Desk {at}"));
}

#[test]
fn pools_with_phases() {
    let make: Make = |d, count| {
        for (at, y) in pools_of(count).zip((1..).map(|at| 10.0 * f64::from(at))) {
            let made = run(&mut d.s, "swimlane.create", json!({"page": 1, "x": 1.0, "y": y, "length": 6.0, "lanes": 1, "phases": 2}));
            d.write(1, id_at(&made, "frame"), &format!("Pool {at}"));
            d.put(1, u32::try_from(made["lanes"][0].as_u64().unwrap()).unwrap(), "task", "T");
        }
        Vec::new()
    };
    assert_counted("bpmn_write_phases_left_out", make, |at| format!("Pool {at}"));
}

#[test]
fn shapes_saved_as_another_kind() {
    let make: Make = |d, count| {
        for at in 1..=count {
            let id = d.drop(1, "intermediate-event", &format!("Late {at}"));
            d.say(1, id, "BpmnEventType", "Intermediate (Non-Interrupting)");
        }
        Vec::new()
    };
    assert_counted("bpmn_write_kind_changed", make, |at| format!("Late {at}: non-interrupting event, saved as an intermediate event"));
}

#[test]
fn events_that_do_not_say_their_triggers() {
    let make: Make = |d, count| {
        for at in 1..=count {
            let id = d.drop(1, "start-event", &format!("Go {at}"));
            d.say(1, id, "BpmnTriggerOrResult", "Multiple");
        }
        Vec::new()
    };
    assert_counted("bpmn_write_multiple_filled", make, |at| format!("Go {at}"));
}

#[test]
fn ids_that_cannot_stand_in_the_file() {
    let make: Make = |d, count| {
        for at in 1..=count {
            let id = d.drop(1, "task", "T");
            d.say(1, id, "BpmnId", &format!("{at} x"));
        }
        Vec::new()
    };
    assert_counted("bpmn_write_id_replaced", make, |at| format!("{at} x"));
}

#[test]
fn flows_with_a_loose_end() {
    let make: Make = |d, count| {
        let task = d.drop(1, "task", "T");
        for at in 1..=count {
            d.line(1, "sequence-flow", &format!("Loose {at}"), [json!({"id": task}), Value::Null]);
        }
        Vec::new()
    };
    assert_counted("bpmn_write_flows_left_out", make, |at| format!("Loose {at}"));
}

#[test]
fn plain_lines_between_two_steps() {
    let make: Make = |d, count| {
        let task = d.drop(1, "task", "T");
        for at in 1..=count {
            let next = d.drop(1, "task", &format!("U{at}"));
            d.plain_line(1, task, next);
        }
        Vec::new()
    };
    assert_counted("bpmn_write_lines_as_flows", make, |at| format!("T to U{at}"));
}

#[test]
fn flows_that_the_standard_forbids() {
    let make: Make = |d, count| {
        let task = d.drop(1, "task", "T");
        for at in 1..=count {
            let start = d.drop(1, "start-event", &format!("S{at}"));
            d.forbidden(1, "sequence-flow", "", [task, start]);
        }
        Vec::new()
    };
    assert_counted("bpmn_write_flows_forbidden", make, |at| format!("T to S{at}"));
}

#[test]
fn default_flows_beside_the_first() {
    let make: Make = |d, count| {
        let ends = ["T", "U"].map(|name| d.drop(1, "task", name));
        for at in 0..=count {
            let flow = d.flow(1, "sequence-flow", &format!("Else {at}"), ends);
            d.set(1, flow, "BpmnConditionType", "Default");
        }
        Vec::new()
    };
    assert_counted("bpmn_write_default_dropped", make, |at| format!("Else {at}"));
}

/// A name that is too long is cut where a reader would refuse it.
#[test]
fn names_that_are_too_long() {
    let make: Make = |d, count| {
        for at in 1..=count {
            d.drop(1, "task", &format!("{at}{}", "x".repeat(32_768)));
        }
        Vec::new()
    };
    assert_counted("bpmn_write_text_cut", make, |at| diacraft_engine::shown(&format!("{at}{}", "x".repeat(32_768)), 120));
    let mut d = Drawing::new();
    d.drop(1, "task", &"x".repeat(32_769));
    let name: Text = d.export().all("task")[0].attr("name").unwrap().into();
    assert_eq!(name.chars().count(), 32_768);
}

/// The case of a shape without a text is the name of its master, and of a long text its first 120 characters on one line.
#[test]
fn a_shape_is_called_by_its_text_or_its_master() {
    let mut d = Drawing::new();
    one_task(&mut d);
    d.rectangle(1, "");
    d.rectangle(1, "Mind\nthis");
    let out = d.export();
    out.assert_noted("bpmn_write_shapes_left_out", 2, &["Rectangle", "Mind this"]);
}
