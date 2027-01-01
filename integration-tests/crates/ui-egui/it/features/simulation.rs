//! The simulation view: a drawn process is checked and run beside the drawing, which stays as it is meanwhile.

mod counters;
mod lock;
mod look;
mod pace;
mod results;
mod run;
mod scenario;
mod values;
mod view;

use diacraft_engine::Session;
use diacraft_testkit::fixtures::landscape_session;
use egui::Rect;
use serde_json::{Value, json};

use crate::edit::text::editing::edit_window_on;
use crate::support::{Rest, Window, run_command};

const SIZE: [f32; 2] = [1400.0, 900.0];

/// Where the middles of the start event, the task and the end event are, in inches.
const START: (f64, f64) = (2.0, 6.0);
const TASK: (f64, f64) = (4.5, 6.0);
const END: (f64, f64) = (7.0, 6.0);

/// A drawing of a small process on its page 1: a start event, a task and an end event in a row.
struct Process {
    s: Session,
    start: u32,
    task: u32,
}

impl Process {
    /// A drawing with nothing on it yet, for a process that is not the row of three.
    fn drawn_without_flows() -> Process {
        Process { s: landscape_session(), start: 0, task: 0 }
    }

    fn drawn() -> Process {
        let mut s = landscape_session();
        let [start, task, end] =
            [("bpmn.start-event", START), ("bpmn.task", TASK), ("bpmn.end-event", END)].map(|(master, at)| drop_at(&mut s, master, at));
        join(&mut s, start, task);
        join(&mut s, task, end);
        Process { s, start, task }
    }

    /// The process with `arrivals` tokens a minute apart, whose task has no time, at the level 1.
    fn with_arrivals(arrivals: u32) -> Process {
        let mut p = Process::drawn();
        let start = p.start;
        p.set(json!({"ids": [start], "arrivals": arrivals, "interval": {"constant": 1.0, "unit": "min"}}));
        p.level(1);
        p
    }

    /// Two tokens a minute apart, an hour of work, and one clerk who does it, at the level 3.
    fn one_clerk() -> Process {
        let mut p = Process::with_arrivals(2);
        let task = p.task;
        let clerk = run(&mut p.s, "bpmn.resource_add", json!({"name": "Clerk"}))["resource"].clone();
        p.set(json!({"resource": clerk, "quantity": 1}));
        p.set(json!({"ids": [task], "time": {"constant": 60.0, "unit": "min"}, "needs": {"all": [{"resource": clerk, "quantity": 1}]}}));
        p.level(3);
        p
    }

    fn set(&mut self, values: Value) {
        run(&mut self.s, "simulation.set", values);
    }

    /// Writes the level to the first scenario.
    fn level(&mut self, level: u8) {
        run(&mut self.s, "simulation.scenario_set", json!({"scenario": "S1", "level": level}));
    }

    /// A window on the drawing with the view on, and the whole page in sight.
    fn in_the_view(self) -> Window {
        let mut w = edit_window_on(self.s, SIZE);
        open_the_view(&mut w);
        w
    }
}

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"))
}

fn drop_at(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    let told = run(s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y}));
    told["id"].as_u64().and_then(|id| u32::try_from(id).ok()).unwrap_or_else(|| panic!("no shape was dropped: {told}"))
}

/// A sequence flow glued from `from` to `to`.
fn join(s: &mut Session, from: u32, to: u32) {
    let flow = drop_at(s, "bpmn.sequence-flow", (1.0, 1.0));
    for (end, id) in [("begin", from), ("end", to)] {
        run(s, "connector.reconnect", json!({"id": flow, "page": 1, "end": end, "target": {"id": id}}));
    }
}

fn open_the_view(w: &mut Window) {
    run_command(w, "window.simulation", json!({"on": true}));
    run_command(w, "view.fitPage", json!({}));
}

/// The part `simulation` of the window state.
fn state(w: &Window) -> Value {
    w.state().window_state()["simulation"].clone()
}

fn events(w: &Window) -> u64 {
    state(w)["events"].as_u64().unwrap()
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

fn element(w: &Window, name: &str) -> Option<Rect> {
    w.state().element(name).map(|element| element.rect)
}

/// Whether the control `name` is drawn and can be used.
fn is_live(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

/// Begins a run, or holds or stops it, and draws no frame: a run that goes on asks for one frame after another, and a window with one does not come to rest.
fn act(w: &mut Window, action: &str) {
    w.state_mut().execute("window.simulationRun", &json!({"action": action})).unwrap_or_else(|e| panic!("{action}: {e}"));
}

/// Runs what is under way to its end.
fn to_the_end(w: &mut Window) {
    for _ in 0..10_000 {
        w.step();
        if state(w)["running"] == false {
            w.rest();
            return;
        }
    }
    panic!("the run does not end: {}", state(w));
}
