//! Processes that are more than one row of steps: two pools, events on an edge, sub-processes on pages of their own and calls.

use serde_json::{Value as Json, json};

use super::{Drawn, assert_cells, cell, minutes, number, rows, words};
use crate::run;

/// What a run of the first page at the level 2 answers.
fn timed(d: &mut Drawn) -> Json {
    run(&mut d.s, "simulation.run", json!({"page": 1, "level": 2}))
}

/// Drops two pools, one above the other. → the lane of each.
fn two_lanes(d: &mut Drawn) -> [u32; 2] {
    let frames = [8.0, 3.0].map(|y| d.step("pool", "", 5.0, y));
    let told = run(&mut d.s, "swimlane.info", json!({"page": 1}));
    frames.map(|frame| {
        let structure = told["structures"].as_array().unwrap().iter().find(|structure| structure["frame"] == frame).unwrap();
        number(&structure["lanes"][0]["id"])
    })
}

fn put_in(d: &mut Drawn, id: u32, container: u32) {
    let page = d.page;
    run(&mut d.s, "container.add_member", json!({"ids": [id], "container": container, "page": page}));
}

/// V29 without its clerk: a question goes to the other pool, and the answer comes back.
#[test]
fn a_message_starts_the_process_of_another_pool_and_its_answer_lets_the_first_go_on() {
    let mut d = Drawn::new();
    let [sales, depot] = two_lanes(&mut d);
    let steps = [
        ("start-event", "Start", sales),
        ("intermediate-event", "Ask", sales),
        ("intermediate-event", "Answer", sales),
        ("end-event", "E1", sales),
        ("start-event", "S2", depot),
        ("task", "W", depot),
        ("end-event", "E2", depot),
    ];
    let [start, ask, reply, first_end, second_start, work, second_end] = steps.map(|(master, name, lane)| {
        let id = d.step(master, name, 5.0, if lane == sales { 8.0 } else { 3.0 });
        put_in(&mut d, id, lane);
        id
    });
    d.say(ask, "BpmnEventType", "Intermediate (Throwing)");
    for event in [ask, reply, second_start, second_end] {
        d.say(event, "BpmnTriggerOrResult", "Message");
    }
    d.row(&[start, ask, reply, first_end]);
    d.row(&[second_start, work, second_end]);
    d.join_by("message-flow", ask, second_start);
    d.join_by("message-flow", second_end, reply);
    d.set(&[start], json!({"arrivals": 2, "interval": minutes(1.0)}));
    d.set(&[work], json!({"time": minutes(30.0)}));

    let told = timed(&mut d);
    let processes = rows(&told, "Processes");
    assert_eq!(processes.iter().map(|row| (&row[1], &row[2])).collect::<Vec<_>>(), [(&json!(2), &json!(2)); 2], "created and completed: {told}");
    assert_cells(&told, "Elements", &[("Answer", "Shortest time", 30.0), ("Answer", "Longest time", 30.0), ("W", "Tokens completed", 2.0)]);
    assert_eq!((&told["length"]["value"], &told["notes"]), (&json!(31.0), &json!([])));
}

/// V28 without its clerks: a deadline on a sub-process leads out of it.
#[test]
fn a_timer_on_the_edge_of_a_sub_process_ends_its_work_and_leads_out_of_it() {
    let mut d = Drawn::new();
    let [start, sub_process, end] = [("start-event", "Start", 1.0), ("expanded-sub-process", "Sub", 5.0), ("end-event", "End", 9.0)]
        .map(|(master, name, x)| d.step(master, name, x, 5.0));
    let inside = [("start-event", "In"), ("task", "A"), ("end-event", "Out")].map(|(master, name)| {
        let id = d.step(master, name, 5.0, 5.0);
        put_in(&mut d, id, sub_process);
        id
    });
    let (late, tell) = (d.step("intermediate-event", "Late", 5.0, 5.0), d.step("end-event", "T", 9.0, 1.0));
    d.say(late, "BpmnTriggerOrResult", "Timer");
    run(&mut d.s, "container.attach_edge", json!({"id": late, "container": sub_process, "edge": "bottom"}));
    d.row(&[start, sub_process, end]);
    d.row(&inside);
    d.join(late, tell);
    d.set(&[start], json!({"arrivals": 1}));
    d.set(&[inside[1]], json!({"time": minutes(30.0)}));

    d.set(&[late], json!({"interval": minutes(20.0)}));
    let told = timed(&mut d);
    assert_eq!((&told["length"]["value"], &told["notes"]), (&json!(20.0), &json!([])));
    assert_cells(&told, "Elements", &[("T", "Tokens completed", 1.0), ("End", "Tokens completed", 0.0), ("Sub", "Tokens completed", 0.0)]);
    assert_eq!(cell(&told, "Elements", "A", "Sub-process"), "Sub");
    assert_eq!((cell(&told, "Elements", "Late", "Sub-process"), cell(&told, "Elements", "Late", "Kind")), (&Json::Null, &json!("Event on an edge")));

    d.set(&[late], json!({"interval": minutes(40.0)}));
    let told = timed(&mut d);
    assert_eq!(told["length"]["value"], json!(30.0));
    assert_cells(&told, "Elements", &[("T", "Tokens completed", 0.0), ("End", "Tokens completed", 1.0), ("Sub", "Tokens completed", 1.0)]);
}

/// Adds the page `name` and goes on with it. → its `ID`.
fn add_page(d: &mut Drawn, name: &str) -> u32 {
    let before: Vec<u32> = page_ids(d);
    run(&mut d.s, "page.add", json!({"name": name}));
    d.page = page_ids(d).into_iter().find(|id| !before.contains(id)).unwrap();
    d.page
}

fn page_ids(d: &Drawn) -> Vec<u32> {
    d.s.document().unwrap().numbered_pages().map(|page| page.id).collect()
}

fn link(d: &mut Drawn, page: u32, id: u32, to: u32) {
    run(&mut d.s, "process.link_subprocess", json!({"ids": [id], "page": page, "to": to}));
}

/// Page 1: a start event, `masters` and an end event, one after the other. The page `Pack` has a start event, a task `Wrap` of 10 minutes and an end event.
/// → the steps between start and end, the task and the page it is on.
fn with_a_page(d: &mut Drawn, masters: &[(&str, &str)]) -> (Vec<u32>, u32, u32) {
    let start = d.step("start-event", "Start", 1.0, 5.0);
    let steps: Vec<u32> = masters.iter().zip([3.0, 6.0]).map(|((master, name), x)| d.step(master, name, x, 5.0)).collect();
    let end = d.step("end-event", "End", 9.0, 5.0);
    d.row(&[&[start][..], &steps, &[end]].concat());
    d.set(&[start], json!({"arrivals": 1}));
    let page = add_page(d, "Pack");
    let inside = [("start-event", "In", 1.0), ("task", "Wrap", 3.0), ("end-event", "Out", 6.0)].map(|(master, name, x)| d.step(master, name, x, 5.0));
    d.row(&inside);
    d.set(&[inside[1]], json!({"time": minutes(10.0)}));
    (steps, inside[1], page)
}

#[test]
fn a_page_that_two_sub_processes_use_runs_for_each_and_has_its_rows_twice() {
    let mut d = Drawn::new();
    let (steps, wrap, page) = with_a_page(&mut d, &[("sub-process", "First"), ("sub-process", "Second")]);
    for step in steps {
        link(&mut d, 1, step, page);
    }
    let told = timed(&mut d);
    assert_eq!((&told["length"]["value"], &told["notes"]), (&json!(20.0), &json!([])));
    let of_wrap: Vec<&Vec<Json>> = rows(&told, "Elements").iter().filter_map(Json::as_array).filter(|row| row[0] == "Wrap").collect();
    assert_eq!(of_wrap.iter().map(|row| &row[3]).collect::<Vec<_>>(), [&json!("First"), &json!("Second")]);
    for row in of_wrap {
        assert_eq!(row[row.len() - 2..], [json!(page), json!(wrap)], "both rows lead to the one shape");
    }
    assert_cells(&told, "Elements", &[("First", "Total time", 10.0), ("Second", "Total time", 10.0)]);
}

#[test]
fn a_call_activity_is_one_piece_of_work_whatever_page_it_leads_to() {
    let mut d = Drawn::new();
    let (steps, _, page) = with_a_page(&mut d, &[("call-activity", "Bill")]);
    link(&mut d, 1, steps[0], page);
    d.page = 1;
    d.set(&steps, json!({"time": minutes(7.0)}));
    let told = timed(&mut d);
    assert_eq!(told["length"]["value"], json!(7.0));
    assert_eq!(rows(&told, "Elements").iter().map(|row| &row[0]).collect::<Vec<_>>(), [&json!("Start"), &json!("Bill"), &json!("End")]);
}

#[test]
fn pages_that_lead_to_each_other_are_refused_by_their_names() {
    let mut d = Drawn::new();
    let first = d.step("start-event", "Start", 1.0, 5.0);
    let mut step = d.step("sub-process", "To the next", 4.0, 5.0);
    d.join(first, step);
    let mut page = 1;
    let mut names = Vec::new();
    for name in ["Check", "Pay", "Ship"] {
        let next = add_page(&mut d, name);
        link(&mut d, page, step, next);
        step = d.step("sub-process", "To the next", 4.0, 5.0);
        page = next;
        names.push(next);
    }
    link(&mut d, page, step, names[0]);
    for command in ["simulation.check", "simulation.run"] {
        let refused = d.s.execute(command, &json!({"page": 1})).unwrap_err().to_string();
        assert!(refused.contains("Check, Pay and Ship lead to each other."), "{command}: {refused}");
    }
}

#[test]
fn a_page_that_uses_a_page_more_often_than_a_simulation_takes_is_refused_before_it_is_built() {
    let mut d = Drawn::new();
    d.step("start-event", "Start", 1.0, 5.0);
    let mut users = [d.step("sub-process", "A", 3.0, 5.0), d.step("sub-process", "B", 6.0, 5.0)];
    let mut page = 1;
    // Each page has two sub-processes that both use the next: 2, 4, 8 and so on of them.
    for level in 0..14 {
        let next = add_page(&mut d, &format!("Level {level}"));
        for user in users {
            link(&mut d, page, user, next);
        }
        users = [d.step("sub-process", "A", 3.0, 5.0), d.step("sub-process", "B", 6.0, 5.0)];
        page = next;
    }
    let refused = d.s.execute("simulation.check", &json!({"page": 1})).unwrap_err().to_string();
    assert!(refused.contains("This process has more than 5,000 elements"), "{refused}");
}

/// A run starts from the page asked, so the page of a sub-process can be tried alone.
#[test]
fn the_page_of_a_sub_process_runs_alone_when_it_is_named() {
    let mut d = Drawn::new();
    let (steps, _, page) = with_a_page(&mut d, &[("sub-process", "First")]);
    link(&mut d, 1, steps[0], page);
    let start = number(cell(&timed(&mut d), "Elements", "In", "id"));
    d.set(&[start], json!({"arrivals": 3}));
    let told = run(&mut d.s, "simulation.run", json!({"page": page, "level": 2}));
    assert_eq!((&told["page"], &told["created"]), (&json!(page), &json!(3)));
    assert_eq!(words(&told["notes"]), Vec::<&str>::new());
}
