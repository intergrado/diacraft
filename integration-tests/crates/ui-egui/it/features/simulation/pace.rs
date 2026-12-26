//! The pace of a run as a command: the controls of the pane send it, and a program sends the same.

use egui::vec2;
use serde_json::{Value, json};

use super::{Process, element, open_the_view, revision, state};
use crate::edit::text::editing::edit_window_on;
use crate::panes::panes::click_on;
use crate::support::{Rest, Window, click, run_command};

const PACE: &str = "window.simulationPace";

/// The three values, as a call that gives none answers them.
fn pace(w: &mut Window) -> Value {
    w.state_mut().execute(PACE, &json!({})).unwrap()
}

fn send(w: &mut Window, params: Value) -> Value {
    let told = w.state_mut().execute(PACE, &params).unwrap_or_else(|e| panic!("{params}: {e}"));
    w.rest();
    told
}

/// Why the command refuses `params`.
fn refused(w: &mut Window, params: &Value) -> String {
    w.state_mut().execute(PACE, params).unwrap_err().to_string()
}

/// The window that was pressed and the one that was told hold `want`, and the window state tells it too.
fn both_hold(pane: &mut Window, program: &mut Window, want: &Value) {
    for w in [pane, program] {
        assert_eq!(pace(w), *want);
        let told = state(w);
        assert_eq!((&told["watching"], &told["speed"], &told["dots"]), (&want["watch"], &want["speed"], &want["dots"]));
    }
}

#[test]
fn a_control_of_the_pane_and_the_command_do_the_same() {
    let [mut pane, mut program] = [Process::with_arrivals(3), Process::with_arrivals(3)].map(Process::in_the_view);
    let before = [revision(&pane), revision(&program)];
    both_hold(&mut pane, &mut program, &json!({"watch": false, "speed": 60, "dots": true}));

    click_on(&mut pane, "simulation.pace.watch");
    send(&mut program, json!({"watch": true}));
    both_hold(&mut pane, &mut program, &json!({"watch": true, "speed": 60, "dots": true}));

    // A press at the right end of the slider is the fastest of its speeds.
    let bar = element(&pane, "simulation.pace.slider").unwrap();
    click(&mut pane, bar.right_center() - vec2(1.0, 0.0));
    pane.rest();
    send(&mut program, json!({"speed": 31_536_000}));
    both_hold(&mut pane, &mut program, &json!({"watch": true, "speed": 31_536_000, "dots": true}));

    click_on(&mut pane, "simulation.pace.dots");
    send(&mut program, json!({"dots": false}));
    both_hold(&mut pane, &mut program, &json!({"watch": true, "speed": 31_536_000, "dots": false}));

    click_on(&mut pane, "simulation.pace.fast");
    let answer = send(&mut program, json!({"watch": false}));
    assert_eq!(answer, json!({"watch": false, "speed": 31_536_000, "dots": false}), "what is not given stays");
    both_hold(&mut pane, &mut program, &answer);

    assert_eq!([revision(&pane), revision(&program)], before, "no undo step");
}

#[test]
fn a_call_that_gives_all_three_sets_all_three() {
    let mut w = Process::with_arrivals(3).in_the_view();
    let want = json!({"watch": true, "speed": 3_600, "dots": false});
    assert_eq!(send(&mut w, want.clone()), want);
    assert_eq!(pace(&mut w), want);
    assert!(element(&w, "simulation.pace.slider").is_some(), "the pane shows that the run is watched");
}

#[test]
fn a_wrong_value_changes_nothing() {
    let mut w = Process::with_arrivals(3).in_the_view();
    w.state_mut().set_simulation_pace(true, 3, false);
    let held = json!({"watch": true, "speed": 60, "dots": false});
    let listed = "`speed` must be one of 1, 5, 15, 60, 300, 900, 3600, 14400, 86400, 604800, 2592000 or 31536000";
    for (params, words) in [
        (json!({"speed": 0}), listed),
        (json!({"speed": 2}), listed),
        (json!({"speed": 31_536_001}), listed),
        (json!({"speed": -1}), "`speed` must be a whole number"),
        (json!({"speed": 1.5}), "`speed` must be a whole number"),
        (json!({"speed": "fast"}), "`speed` must be a whole number"),
        (json!({"watch": "yes"}), "`watch` must be true or false"),
        (json!({"dots": 1}), "`dots` must be true or false"),
        (json!({"watch": false, "speed": 7}), listed),
        (json!({"watch": false, "dots": "no"}), "`dots` must be true or false"),
        (json!({"dots": true, "faster": true}), "unknown parameter `faster`"),
    ] {
        let why = refused(&mut w, &params);
        assert!(why.contains(words), "{params}: {why}");
        assert_eq!(pace(&mut w), held, "{params}");
    }
}

#[test]
fn the_pace_is_refused_while_the_view_is_off() {
    let mut w = edit_window_on(Process::with_arrivals(3).s, super::SIZE);
    for _ in 0..2 {
        let why = refused(&mut w, &json!({"watch": true}));
        assert!(why.contains("Open the simulation view first."), "{why}");
        open_the_view(&mut w);
        assert_eq!(pace(&mut w), json!({"watch": false, "speed": 60, "dots": true}), "nothing was set");
        run_command(&mut w, "window.simulation", json!({"on": false}));
    }
}
