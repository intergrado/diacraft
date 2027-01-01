//! What a run shows on the page: the badges under the elements, the tokens that move, and the pace at which they are watched.

use std::time::Duration;

use serde_json::{Value, json};

use super::{END, Process, START, TASK, act, drop_at, element, events, join, open_the_view, run as call, state, to_the_end};
use crate::edit::text::editing::edit_window_on;
use crate::panes::panes::click_on;
use crate::support::{Rest, TempDir, Window, elements_named, run_command};

/// The counts of the shape `id` in the window state.
fn counts(w: &Window, id: u32) -> Value {
    state(w)["counters"].as_array().unwrap().iter().find(|row| row["id"] == id).cloned().unwrap_or(Value::Null)
}

/// How many badges the last frame drew.
fn badges(w: &Window) -> usize {
    elements_named(w, "simulation.counter.").len()
}

/// A frame, and then time for the counts to be read again.
fn step_on(w: &mut Window) {
    w.advance(Duration::from_millis(100));
    w.step();
}

/// Lets the tokens that are on their way arrive, and draws the window as it then stands.
fn settle(w: &mut Window) {
    w.advance(Duration::from_secs(1));
    w.rest();
}

/// A parallel split whose branches meet in one end event without a join: ten tokens come in, and twenty end.
#[test]
fn a_join_that_is_missing_counts_twice_at_the_end() {
    let mut p = Process::drawn_without_flows();
    let split = drop_at(&mut p.s, "bpmn.gateway", TASK);
    call(&mut p.s, "shapedata.set", json!({"id": split, "page": 1, "row": "BpmnGatewayType", "value": "Parallel"}));
    let start = drop_at(&mut p.s, "bpmn.start-event", START);
    let end = drop_at(&mut p.s, "bpmn.end-event", END);
    join(&mut p.s, start, split);
    join(&mut p.s, split, end);
    join(&mut p.s, split, end);
    call(&mut p.s, "simulation.set", json!({"ids": [start], "arrivals": 10}));
    let mut w = p.in_the_view();
    act(&mut w, "start");
    to_the_end(&mut w);
    assert_eq!((counts(&w, start)["completed"].clone(), counts(&w, end)["completed"].clone()), (json!(10), json!(20)));
    assert_eq!(counts(&w, split)["completed"], json!(10));
    assert_eq!(w.state().simulation_badge_words(end).as_deref(), Some("Completed: 20"));
    assert_eq!(w.state().simulation_badge_words(start).as_deref(), Some("Completed: 10"));
    assert!(element(&w, &format!("simulation.counter.{end}")).is_some());
}

/// Stopped between the two ends of work: one is done, one is at work, and nobody waits. The badges stay after the run.
#[test]
fn a_run_stopped_between_two_ends_of_work_has_one_done_and_one_inside() {
    let p = Process::one_clerk();
    let (start, task) = (p.start, p.task);
    let mut w = p.in_the_view();
    w.state_mut().set_simulation_portion(1, 1);
    act(&mut w, "start");
    for _ in 0..200 {
        if counts(&w, task)["completed"] == 1 {
            break;
        }
        step_on(&mut w);
    }
    act(&mut w, "stop");
    w.rest();
    let told = counts(&w, task);
    assert_eq!((&told["completed"], &told["inside"], &told["waiting"]), (&json!(1), &json!(1), &json!(0)), "{told}");
    assert_eq!(counts(&w, start)["completed"], json!(2));
    assert_eq!(w.state().simulation_badge_words(task).as_deref(), Some("Completed: 1\nInside: 1\nWaiting: 0"));
    assert_eq!(w.state().simulation_badge_words(start).as_deref(), Some("Completed: 2"));
}

/// The level of the resources tells who waits; the level of the times only who is inside.
#[test]
fn an_activity_tells_who_waits_at_the_level_of_the_resources_alone() {
    for (level, words) in [(2, "Completed: 2\nInside: 0"), (3, "Completed: 2\nInside: 0\nWaiting: 0")] {
        let mut p = Process::one_clerk();
        p.level(level);
        let task = p.task;
        let mut w = p.in_the_view();
        act(&mut w, "start");
        to_the_end(&mut w);
        assert_eq!(w.state().simulation_badge_words(task).as_deref(), Some(words), "level {level}");
    }
}

#[test]
fn a_new_run_and_the_view_closed_let_go_of_the_badges() {
    let p = Process::with_arrivals(3);
    let start = p.start;
    let mut w = p.in_the_view();
    assert_eq!((badges(&w), state(&w)["counters"].clone()), (0, json!([])));
    act(&mut w, "start");
    to_the_end(&mut w);
    assert_eq!(badges(&w), 3);
    run_command(&mut w, "window.simulation", json!({"on": false}));
    assert_eq!((badges(&w), state(&w)["counters"].clone()), (0, json!([])));
    open_the_view(&mut w);
    act(&mut w, "start");
    to_the_end(&mut w);
    assert_eq!(counts(&w, start)["completed"], json!(3));
}

#[test]
fn there_are_no_badges_on_a_page_that_is_too_small_for_them() {
    let mut w = Process::with_arrivals(3).in_the_view();
    act(&mut w, "start");
    to_the_end(&mut w);
    assert_eq!(badges(&w), 3);
    run_command(&mut w, "view.zoom", json!({"percent": 5}));
    w.rest();
    assert_eq!(badges(&w), 0);
    assert_eq!(state(&w)["counters"].as_array().unwrap().len(), 3, "the state tells them still");
    run_command(&mut w, "view.fitPage", json!({}));
    w.rest();
    assert_eq!(badges(&w), 3);
}

/// A page of a sub-process has the badges of its elements, and none of the page before it.
#[test]
fn another_page_has_the_badges_of_its_own_elements() {
    let mut p = Process::drawn_without_flows();
    let start = drop_at(&mut p.s, "bpmn.start-event", START);
    let sub = drop_at(&mut p.s, "bpmn.sub-process", TASK);
    let end = drop_at(&mut p.s, "bpmn.end-event", END);
    join(&mut p.s, start, sub);
    join(&mut p.s, sub, end);
    call(&mut p.s, "simulation.set", json!({"ids": [start], "arrivals": 1}));
    let pages = |p: &Process| p.s.document().unwrap().numbered_pages().map(|page| page.id).collect::<Vec<_>>();
    let before = pages(&p);
    call(&mut p.s, "page.add", json!({"name": "Pack"}));
    let pack = pages(&p).into_iter().find(|id| !before.contains(id)).unwrap();
    let inner = [("bpmn.start-event", START), ("bpmn.task", TASK), ("bpmn.end-event", END)].map(|(master, (x, y))| {
        let told = call(&mut p.s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": pack, "x": x, "y": y}));
        u32::try_from(told["id"].as_u64().unwrap()).unwrap()
    });
    for (from, to) in [(inner[0], inner[1]), (inner[1], inner[2])] {
        let told = call(&mut p.s, "shape.drop", json!({"master": "bpmn.sequence-flow", "stencil": "bpmn", "page": pack, "x": 1.0, "y": 1.0}));
        for (side, id) in [("begin", from), ("end", to)] {
            call(&mut p.s, "connector.reconnect", json!({"id": told["id"], "page": pack, "end": side, "target": {"id": id}}));
        }
    }
    call(&mut p.s, "process.link_subprocess", json!({"ids": [sub], "page": 1, "to": pack}));
    p.level(1);
    let mut w = p.in_the_view();
    act(&mut w, "start");
    to_the_end(&mut w);
    let ids = |w: &Window| {
        let mut ids = state(w)["counters"].as_array().unwrap().iter().map(|row| row["id"].as_u64().unwrap()).collect::<Vec<_>>();
        ids.sort_unstable();
        ids
    };
    assert_eq!(ids(&w), [start, sub, end].map(u64::from));
    run_command(&mut w, "page.select", json!({"id": pack}));
    run_command(&mut w, "view.fitPage", json!({}));
    assert_eq!(ids(&w), inner.map(u64::from), "none of the first page's");
    assert_eq!(badges(&w), 3);
    assert_eq!(w.state().simulation_badge_words(inner[1]).as_deref(), Some("Completed: 1\nInside: 0"));
}

/// The pointer on a badge tells its whole numbers: the seam of the words is the tip's too.
#[test]
fn a_count_from_ten_thousand_is_shortened_on_the_page_and_whole_in_the_state() {
    let p = Process::with_arrivals(12_404);
    let start = p.start;
    let mut w = p.in_the_view();
    act(&mut w, "start");
    to_the_end(&mut w);
    assert_eq!(counts(&w, start)["completed"], json!(12_404));
    assert_eq!(w.state().simulation_badge_words(start).as_deref(), Some("Completed: 12,404"));
}

/// The drawing's picture and an export of it do not hold what the run shows.
#[test]
fn a_run_adds_nothing_to_an_export() {
    let dir = TempDir::new("counters-export");
    let mut w = Process::one_clerk().in_the_view();
    let export = |w: &mut Window, name: &str| {
        let path = dir.file(name);
        w.state_mut().execute("file.export", &json!({"path": path.to_str().unwrap(), "page": 1})).unwrap();
        std::fs::read(path).unwrap()
    };
    let before = ["before.svg", "before.png"].map(|name| export(&mut w, name));
    w.state_mut().set_simulation_pace(true, 0, true);
    act(&mut w, "start");
    w.step();
    w.advance(Duration::from_millis(200));
    w.step();
    assert!(badges(&w) > 0 && w.state().simulation_dot_count() > 0, "the run is seen");
    let during = ["during.svg", "during.png"].map(|name| export(&mut w, name));
    assert!(before == during, "the same bytes");
    act(&mut w, "stop");
    settle(&mut w);
}

/// How far the point is from the line, the nearest of its pieces.
fn off_the_line(line: &[(f64, f64)], (x, y): (f64, f64)) -> f64 {
    let pieces = line.iter().zip(line.iter().skip(1));
    pieces
        .map(|(a, b)| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let squared = dx * dx + dy * dy;
            let t = if squared > 0.0 { (((x - a.0) * dx + (y - a.1) * dy) / squared).clamp(0.0, 1.0) } else { 0.0 };
            (a.0 + dx * t - x).hypot(a.1 + dy * t - y)
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn a_dot_goes_along_its_flow_as_it_is_drawn() {
    // A straight flow, and one that the end event a level lower makes bend.
    for end_y in [END.1, 3.0] {
        let mut p = Process::drawn_without_flows();
        let start = drop_at(&mut p.s, "bpmn.start-event", START);
        let task = drop_at(&mut p.s, "bpmn.task", TASK);
        let end = drop_at(&mut p.s, "bpmn.end-event", (END.0, end_y));
        let flows = [(start, task), (task, end)].map(|(from, to)| {
            let flow = drop_at(&mut p.s, "bpmn.sequence-flow", (1.0, 1.0));
            for (side, id) in [("begin", from), ("end", to)] {
                call(&mut p.s, "connector.reconnect", json!({"id": flow, "page": 1, "end": side, "target": {"id": id}}));
            }
            flow
        });
        call(&mut p.s, "simulation.set", json!({"ids": [start], "arrivals": 1}));
        let mut w = p.in_the_view();
        w.state_mut().set_simulation_pace(true, 0, true);
        act(&mut w, "start");
        let mut seen: [Vec<(f64, f64)>; 2] = [Vec::new(), Vec::new()];
        for _ in 0..20 {
            w.step();
            for (flow, (x, y), line) in w.state().simulation_dots() {
                let at = flows.iter().position(|one| *one == flow).unwrap();
                let off = off_the_line(&line, (x, y));
                assert!(off < 1e-6, "end at {end_y}: flow {flow} at ({x}, {y}) is {off} from its line {line:?}");
                seen[at].push((x, y));
            }
            w.advance(Duration::from_millis(100));
        }
        for places in &seen {
            assert!(!places.is_empty(), "end at {end_y}: a dot went along each flow");
        }
        // It goes from the begin of its flow towards its end.
        assert!(seen[0].first().unwrap().0 < seen[0].last().unwrap().0, "{:?}", seen[0]);
        settle(&mut w);
    }
}

#[test]
fn a_flow_that_draws_no_line_has_no_dot() {
    let mut p = Process::drawn_without_flows();
    let start = drop_at(&mut p.s, "bpmn.start-event", START);
    let end = drop_at(&mut p.s, "bpmn.end-event", END);
    let flow = drop_at(&mut p.s, "bpmn.sequence-flow", (1.0, 1.0));
    for (side, id) in [("begin", start), ("end", end)] {
        call(&mut p.s, "connector.reconnect", json!({"id": flow, "page": 1, "end": side, "target": {"id": id}}));
    }
    call(&mut p.s, "sheet.set_cell", json!({"id": flow, "page": 1, "cell": "Geometry1.NoShow", "formula": "1", "force": true}));
    call(&mut p.s, "simulation.set", json!({"ids": [start], "arrivals": 1}));
    let mut w = p.in_the_view();
    w.state_mut().set_simulation_pace(true, 0, true);
    act(&mut w, "start");
    w.step();
    assert!(w.state().simulation_dot_count() > 0, "the token went");
    assert!(w.state().simulation_dots().is_empty(), "and there is nothing to see it on");
    assert_eq!(w.state().ui_panics(), 0);
    settle(&mut w);
}

/// A run that comes to a hundred thousand tokens at the fastest pace takes a bounded number of events in a pass, and keeps a bounded number of dots.
#[test]
fn a_large_run_that_is_watched_stays_under_its_limits() {
    let mut w = Process::with_arrivals(100_000).in_the_view();
    w.state_mut().set_simulation_pace(true, 11, true);
    let most = w.state().simulation_pass_limit();
    act(&mut w, "start");
    let (mut before, mut passes, mut most_dots) = (0, 0, 0);
    while state(&w)["running"] == true {
        w.step();
        let after = events(&w);
        assert!(after - before <= most, "{before} and then {after}");
        most_dots = most_dots.max(w.state().simulation_dot_count());
        assert!(w.state().simulation_dot_count() <= 300);
        w.advance(Duration::from_millis(100));
        (before, passes) = (after, passes + 1);
        assert!(passes < 100_000, "the run does not end: {}", state(&w));
    }
    assert!(most_dots > 0);
    assert_eq!(state(&w)["completed"], json!(100_000));
    settle(&mut w);
}

/// The pace and the dots are the window's: they are chosen in the pane and kept while the window runs.
#[test]
fn the_pane_chooses_the_pace_and_the_window_keeps_it() {
    // A process with work that takes time, so that a watched run is still under way after the first pass.
    let mut w = edit_window_on(Process::one_clerk().s, super::SIZE);
    open_the_view(&mut w);
    assert_eq!(state(&w)["watching"], json!(false), "fast is the first");
    assert!(element(&w, "simulation.pace.slider").is_none());
    click_on(&mut w, "simulation.pace.watch");
    assert_eq!(state(&w)["watching"], json!(true));
    assert!(element(&w, "simulation.pace.slider").is_some() && element(&w, "simulation.pace.dots").is_some());
    run_command(&mut w, "window.simulation", json!({"on": false}));
    open_the_view(&mut w);
    assert_eq!(state(&w)["watching"], json!(true), "kept after the view was closed");
    click_on(&mut w, "simulation.pace.dots");
    act(&mut w, "start");
    w.step();
    w.advance(Duration::from_millis(200));
    w.step();
    assert_eq!(w.state().simulation_dot_count(), 0, "no tokens are seen to move");
    assert!(badges(&w) > 0, "the counters stay");
    act(&mut w, "stop");
    settle(&mut w);
    click_on(&mut w, "simulation.pace.fast");
    assert_eq!(state(&w)["watching"], json!(false));
}

/// A change of the pace in the middle of a run changes no result.
#[test]
fn a_change_of_the_pace_in_the_middle_changes_no_result() {
    let results = |paces: &[(bool, usize)]| {
        let mut p = Process::one_clerk();
        let start = p.start;
        p.set(json!({"ids": [start], "arrivals": 20}));
        let mut w = p.in_the_view();
        w.state_mut().set_simulation_portion(2, 1);
        act(&mut w, "start");
        for pass in 0..10_000 {
            if state(&w)["running"] == false {
                break;
            }
            let (watching, at) = paces[pass / 5 % paces.len()];
            w.state_mut().set_simulation_pace(watching, at, true);
            w.step();
            w.advance(Duration::from_millis(250));
        }
        settle(&mut w);
        w.state().simulation_results_words().expect("the run ends")
    };
    let fast = results(&[(false, 0)]);
    for paces in [&[(true, 0)][..], &[(true, 11)], &[(false, 0), (true, 0), (true, 11), (true, 5)]] {
        assert_eq!(results(paces), fast, "{paces:?}");
    }
}
