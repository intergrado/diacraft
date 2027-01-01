//! Drawings that nobody planned: a walk of commands from a fixed seed. One whose summary counts nothing goes there and back, and one that counts something gives a file that opens and is
//! written again.
//!
//! What stands in a lane or in a sub-process stands there by its place too, and what stands in none is far from every pool: a file says where a step is by its bounds, and a reader has no
//! other word for a lane.
//!
//! Some walks go on from a file with technical details, whose entries lead to root elements, so that each step may take a detail its place or give it back.

use std::collections::HashSet;

use diacraft_testkit_base::parts::Part;
use diacraft_testkit_base::rng::SplitMix;
use serde_json::{Value, json};

use super::journey::Journey;
use super::making::{add_rows, middle};
use crate::io::formats::bpmnfile::details::{V1, shape_of};
use crate::io::formats::bpmnfile::write::elements::{Drawing, id_at};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The tests take 10 walks each, so that they run beside each other.
macro_rules! walks {
    ($($name:ident $test:literal)*) => {
        $(
            #[test]
            fn $name() {
                walks($test);
            }
        )*
    };
}

walks! {
    walks_0_to_9 0
    walks_10_to_19 1
    walks_20_to_29 2
    walks_30_to_39 3
    walks_40_to_49 4
    walks_50_to_59 5
    walks_60_to_69 6
    walks_70_to_79 7
    walks_80_to_89 8
    walks_90_to_99 9
    walks_100_to_109 10
    walks_110_to_119 11
    walks_120_to_129 12
    walks_130_to_139 13
    walks_140_to_149 14
    walks_150_to_159 15
    walks_160_to_169 16
    walks_170_to_179 17
    walks_180_to_189 18
    walks_190_to_199 19
    walks_from_a_file_with_details_200_to_209 20
    walks_from_a_file_with_details_210_to_219 21
    walks_from_a_file_with_details_220_to_229 22
    walks_from_a_file_with_details_230_to_239 23
    walks_from_a_file_with_details_240_to_249 24
}

/// The most steps of a walk, and how many of them make a drawing before anything is changed or deleted.
const STEPS: usize = 32;
const FIRST: usize = 10;

/// How many walks one test takes. nextest ends a test at two minutes.
const WALKS: u64 = 10;
/// How many seeds the walks above take together, and how many of them in a row have at least one whose drawing goes there whole.
const SEEDS: u64 = 250;
const RUN: u64 = 25;
/// The first seed of the walks that begin with the file. Those before it begin with a new drawing.
const FROM_A_FILE: u64 = 200;

/// The masters of the steps of a process, and of what stands beside them.
const NODES: [&str; 6] = ["start-event", "intermediate-event", "end-event", "task", "sub-process", "gateway"];
const BESIDE: [&str; 5] = ["data-object", "data-store", "text-annotation", "group", "call-activity"];
/// The flows that are drawn now and then whether BPMN allows them or not.
const FLOWS: [&str; 4] = ["sequence-flow", "message-flow", "association", "data-association"];

const WORDS: [&str; 6] = ["Pay", "Check the order\ntwice", "a<b> & \"c\"", "Größe 数量", "x; y", ""];

/// Rows of the masters, each with words that a person may choose.
const KINDS: [(&str, &str, &[&str]); 9] = [
    ("task", "BpmnTaskType", &["None", "Abstract", "Service", "User", "Script", "Receive"]),
    ("task", "BpmnLoopType", &["None", "Standard", "Parallel MultiInstance"]),
    ("sub-process", "BpmnBoundaryType", &["Default", "Event", "Transaction"]),
    ("sub-process", "BpmnLoopType", &["None", "Sequential MultiInstance"]),
    ("start-event", "BpmnTriggerOrResult", &["None", "Message", "Timer", "Signal"]),
    ("intermediate-event", "BpmnTriggerOrResult", &["Message", "Timer", "Link"]),
    ("end-event", "BpmnTriggerOrResult", &["None", "Error", "Terminate"]),
    ("gateway", "BpmnGatewayType", &["Exclusive", "Inclusive", "Parallel", "Complex"]),
    ("gateway", "BpmnExclusiveType", &["Data", "Event"]),
];

/// A shape of the walk.
#[derive(Clone, Copy, Debug)]
struct Held {
    page: u32,
    id: u32,
    master: &'static str,
    /// How far it may be moved in inches and still stands where it is.
    room: f64,
}

struct Walk {
    d: Drawing,
    random: SplitMix,
    pages: Vec<u32>,
    held: Vec<Held>,
    lines: Vec<(u32, u32)>,
    /// The shapes that a flow was drawn to, and the activities that have an event on their edge.
    joined: HashSet<(u32, u32)>,
    with_events: HashSet<(u32, u32)>,
    /// The lanes and the expanded sub-processes, each with its page and how many shapes it has got.
    holders: Vec<(u32, u32, u32)>,
    /// How many shapes stand in nothing.
    outside: u32,
    /// What was done, for the words of a failure.
    done: Vec<String>,
}

impl Walk {
    /// The drawing of the first `steps` steps of the walk of `seed`.
    fn new(seed: u64, steps: usize) -> Walk {
        let is_opened = seed >= FROM_A_FILE;
        let mut walk = Walk {
            d: if is_opened { opened_with_details() } else { Drawing::new() },
            random: SplitMix(seed),
            pages: vec![1],
            held: Vec::new(),
            lines: Vec::new(),
            joined: HashSet::new(),
            with_events: HashSet::new(),
            holders: Vec::new(),
            outside: 0,
            done: Vec::new(),
        };
        if is_opened {
            walk.take_in_the_file();
        } else if walk.random.below(2) == 0 {
            walk.add_pools();
        }
        // It is never deleted, so that every drawing has a process.
        let at = walk.place_outside();
        walk.drop(1, "start-event", "Begin", at);
        for step in 0..steps {
            let choice = walk.random.below(if step < FIRST { 6 } else { 14 });
            match choice {
                0..=2 => walk.add_shape(),
                3..=5 => walk.join(),
                6 | 7 => walk.set_kind(),
                8 => walk.set_words(),
                9 => walk.add_own_rows(),
                10 => walk.attach(),
                11 => walk.lead_to_a_page(),
                12 => walk.shift(),
                _ => walk.delete(),
            }
        }
        walk
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> Option<T> {
        let at = self.random.below(from.len());
        from.get(at).copied()
    }

    /// Runs a command that may refuse. → its answer.
    fn execute(&mut self, command: &str, params: Value) -> Option<Value> {
        let answer = self.d.s.execute(command, &params);
        self.done.push(format!("{command} {params}{}", if answer.is_ok() { "" } else { ", refused" }));
        answer.ok()
    }

    /// Lets the walk change the steps and the flows of the opened file as it does its own.
    fn take_in_the_file(&mut self) {
        self.done.push("the file".to_owned());
        for (element, master) in [("S", "start-event"), ("G", "gateway"), ("W", "intermediate-event"), ("T", "task")] {
            self.held.push(Held { page: 1, id: shape_of(self.d.doc(), 1, element), master, room: 0.05 });
        }
        self.lines.extend(["F1", "F2", "F3", "F4"].map(|flow| (1, shape_of(self.d.doc(), 1, flow))));
        self.joined.extend(self.held.iter().map(|held| (held.page, held.id)));
    }

    /// Two pools of two lanes each, one above the other.
    fn add_pools(&mut self) {
        for (name, y) in [("Shop", 16.0), ("Bank", 6.0)] {
            let (_, lanes) = super::making::pool(&mut self.d, 1, name, y, &["Front", "Back"]);
            self.done.push(format!("the pool {name} with the lanes {lanes:?}"));
            self.holders.extend(lanes.into_iter().map(|lane| (1, lane, 0)));
        }
    }

    /// Drops a shape in a lane or a sub-process that has room, or beside everything.
    fn add_shape(&mut self) {
        let masters = if self.random.below(4) == 0 { &BESIDE[..] } else { &NODES[..] };
        let Some(master) = self.pick(masters) else { return };
        let open: Vec<(usize, u32, u32, u32)> =
            self.holders.iter().enumerate().filter(|(_, (_, _, count))| *count < 3).map(|(at, (page, id, count))| (at, *page, *id, *count)).collect();
        let text = self.pick(&WORDS).unwrap_or_default();
        if let (Some((at, page, holder, count)), true) = (self.pick(&open), self.random.below(3) > 0) {
            let [x, y] = middle(&mut self.d, page, holder);
            let place = [x + 1.4 * (f64::from(count) - 1.0), y];
            if let Some(id) = self.drop(page, master, text, place) {
                self.put_at(page, id, place);
                self.execute("container.add_member", json!({"page": page, "ids": [id], "container": holder}));
                self.holders[at].2 += 1;
                self.held.push(Held { page, id, master, room: 0.05 });
            }
            return;
        }
        let Some(page) = self.pick(&self.pages.clone()) else { return };
        let master = if self.random.below(8) == 0 { "expanded-sub-process" } else { master };
        let at = self.place_outside();
        if let Some(id) = self.drop(page, master, text, at) {
            self.held.push(Held { page, id, master, room: 0.5 });
            if master == "expanded-sub-process" {
                self.holders.push((page, id, 0));
            }
        }
    }

    fn drop(&mut self, page: u32, master: &str, text: &str, [x, y]: [f64; 2]) -> Option<u32> {
        let dropped = self.execute("shape.drop", json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": page, "x": x, "y": y}))?;
        let id = id_at(&dropped, "id");
        if !text.is_empty() {
            self.execute("shape.set_text", json!({"page": page, "id": id, "text": text}));
        }
        Some(id)
    }

    /// Moves the shape `id` to `place` when a flow that it was dropped on took it to its line, which may be in another lane than the place. A file says the lane that a shape stands in.
    fn put_at(&mut self, page: u32, id: u32, place: [f64; 2]) {
        let told = run(&mut self.d.s, "shape.placement", json!({"page": page, "ids": [id]}));
        let [dx, dy] = [("x", place[0]), ("y", place[1])].map(|(axis, wanted)| wanted - told["shapes"][0][axis].as_f64().unwrap());
        if dx.hypot(dy) > 1e-6 {
            self.execute("shape.move", json!({"page": page, "ids": [id], "dx": dx, "dy": dy}));
        }
    }

    /// A place of its own, away from the pools and from every other shape that stands in nothing.
    fn place_outside(&mut self) -> [f64; 2] {
        let at = self.outside;
        self.outside += 1;
        [24.0 + 8.0 * f64::from(at % 5), 2.0 + 8.0 * f64::from(at / 5)]
    }

    /// Joins two shapes of one page with a flow: most often one that BPMN allows between them. A flow that one of its ends refuses is taken away.
    fn join(&mut self) {
        let Some(from) = self.pick(&self.held.clone()) else { return };
        let others: Vec<Held> = self.held.iter().filter(|held| held.page == from.page && held.id != from.id).copied().collect();
        let Some(to) = self.pick(&others) else { return };
        // What stands in no process goes in that of the step it is joined to, and with two of them the drawing order says which, that a file does not keep of every pair.
        if [from, to].iter().any(|held| BESIDE.contains(&held.master) && self.joined.contains(&(held.page, held.id))) {
            return;
        }
        let master = if self.random.below(12) == 0 { self.pick(&FLOWS).unwrap_or_default() } else { self.allowed(from, to) };
        if master.is_empty() {
            return;
        }
        let text = self.pick(&["", "", "yes", "a & b"]).unwrap_or_default();
        let place = [80.0, -f64::from(u32::try_from(self.lines.len()).unwrap()) - 1.0];
        let Some(line) = self.drop(from.page, master, "", place) else { return };
        for (end, held) in [("begin", from), ("end", to)] {
            let params = json!({"page": from.page, "id": line, "end": end, "target": {"id": held.id}});
            if self.execute("connector.reconnect", params).is_none() {
                self.execute("shape.delete", json!({"page": from.page, "ids": [line]}));
                return;
            }
        }
        if !text.is_empty() {
            self.execute("shape.set_text", json!({"page": from.page, "id": line, "text": text}));
        }
        self.lines.push((from.page, line));
        self.joined.extend([from, to].map(|held| (held.page, held.id)));
    }

    /// The master of the flow that BPMN allows from one shape to the other, empty when it allows none.
    fn allowed(&mut self, from: Held, to: Held) -> &'static str {
        let told = self.d.s.execute("bpmn.may_join", &json!({"page": from.page, "from": from.id, "to": to.id})).unwrap();
        let has_data = [from, to].iter().any(|held| held.master.starts_with("data-"));
        match told["flow"].as_str().filter(|_| told["allowed"] == true).unwrap_or_default() {
            "sequence" => "sequence-flow",
            "message" => "message-flow",
            "association" if has_data => "data-association",
            "association" => "association",
            _ => "",
        }
    }

    fn set_kind(&mut self) {
        let Some(held) = self.pick(&self.held.clone()) else { return };
        let rows: Vec<_> = KINDS.into_iter().filter(|(master, _, _)| *master == held.master).collect();
        let Some((_, row, words)) = self.pick(&rows) else { return };
        let word = self.pick(words).unwrap_or_default();
        self.execute("shapedata.set", json!({"page": held.page, "id": held.id, "row": row, "value": word}));
    }

    fn set_words(&mut self) {
        let Some(held) = self.pick(&self.held.clone()) else { return };
        let (row, word) = (self.pick(&["BpmnDocumentation", "BpmnCategories"]).unwrap_or_default(), self.pick(&WORDS).unwrap_or_default());
        self.execute("shapedata.set", json!({"page": held.page, "id": held.id, "row": row, "value": word}));
    }

    /// Adds two rows of a person's own to a shape that has none.
    fn add_own_rows(&mut self) {
        let Some(held) = self.pick(&self.held.clone()) else { return };
        let (cost, said) = (self.random.below(1_000), self.pick(&WORDS).unwrap_or_default());
        let own = [
            json!({"label": "Cost", "name": "Cost", "type": "number", "value": format!("{cost}.5")}),
            json!({"label": "Said", "name": "Said", "value": said}),
        ];
        let fields = self.execute("shapedata.list", json!({"page": held.page, "id": held.id, "hidden": true})).unwrap();
        if fields["fields"].as_array().unwrap().iter().all(|field| field["row"] != "Cost") {
            self.done.push(format!("the rows {own:?} added to the shape {} of page {}", held.id, held.page));
            add_rows(&mut self.d, held.page, held.id, &own);
        }
    }

    /// Drops an event and puts it on the edge of an activity.
    fn attach(&mut self) {
        let activities: Vec<Held> = self.held.iter().filter(|held| ["task", "sub-process"].contains(&held.master)).copied().collect();
        let Some(activity) = self.pick(&activities) else { return };
        let at = self.place_outside();
        let Some(id) = self.drop(activity.page, "intermediate-event", "late", at) else { return };
        let edge = self.pick(&["bottom", "top"]).unwrap_or_default();
        self.execute("shapedata.set", json!({"page": activity.page, "id": id, "row": "BpmnTriggerOrResult", "value": "Timer"}));
        self.execute("container.attach_edge", json!({"page": activity.page, "id": id, "container": activity.id, "edge": edge}));
        self.with_events.insert((activity.page, activity.id));
        self.held.push(Held { page: activity.page, id, master: "intermediate-event", room: 0.0 });
    }

    /// Links a sub-process or a call to a page: a new one with a step in it, or one that is there.
    fn lead_to_a_page(&mut self) {
        let from: Vec<Held> = self.held.iter().filter(|held| ["sub-process", "call-activity"].contains(&held.master)).copied().collect();
        let Some(from) = self.pick(&from) else { return };
        let to = if self.pages.len() < 4 && self.random.below(3) > 0 {
            let page = self.d.page(&format!("Page {}", self.pages.len() + 1));
            self.done.push(format!("the page {page}"));
            self.pages.push(page);
            let at = self.place_outside();
            if let Some(id) = self.drop(page, "task", "Work", at) {
                self.held.push(Held { page, id, master: "task", room: 0.5 });
            }
            page
        } else {
            self.pick(&self.pages.clone()).unwrap_or(1)
        };
        let name = self.d.doc().page(to).unwrap().name.to_string();
        self.execute("hyperlink.add", json!({"page": from.page, "ids": [from.id], "links": [{"sub_address": name}]}));
    }

    fn shift(&mut self) {
        let Some(held) = self.pick(&self.held.clone()) else { return };
        let mut by = || (f64::from(u32::try_from(self.random.below(2_001)).unwrap()) / 1_000.0 - 1.0) * held.room;
        let (dx, dy) = (by(), by());
        self.execute("shape.move", json!({"page": held.page, "ids": [held.id], "dx": dx, "dy": dy}));
    }

    /// Deletes a flow, or a shape that holds nothing and has no event on its edge.
    fn delete(&mut self) {
        if self.random.below(2) == 0 && !self.lines.is_empty() {
            let (page, id) = self.lines.swap_remove(self.random.below(self.lines.len()));
            self.execute("shape.delete", json!({"page": page, "ids": [id]}));
            return;
        }
        let at = self.random.below(self.held.len());
        let stays = |held: &Held| held.master == "expanded-sub-process" || self.with_events.contains(&(held.page, held.id));
        if self.held.get(at).is_some_and(|held| !stays(held)) {
            let held = self.held.swap_remove(at);
            self.execute("shape.delete", json!({"page": held.page, "ids": [held.id]}));
        }
    }
}

fn opened_with_details() -> Drawing {
    let dir = Dir::new();
    Drawing::of(opened(&dir.write("a.bpmn", V1.as_bytes())))
}

/// What speaks against the first `steps` steps of the walk of `seed`, with what was done in them, and whether the summary counted nothing.
fn faults(seed: u64, steps: usize) -> (Vec<String>, Vec<String>, bool) {
    let mut walk = Walk::new(seed, steps);
    // It is opened and written once more, whatever was counted.
    let journey = Journey::of(&mut walk.d);
    let is_whole = journey.lost.is_empty();
    (if is_whole { journey.faults() } else { Vec::new() }, walk.done, is_whole)
}

/// Takes the walks of a test. The first that fails is told with the fewest of its steps that do.
fn walks(test: u64) {
    diacraft_engine::measure::use_bundled_fonts();
    for seed in test * WALKS..(test + 1) * WALKS {
        let (found, _, _) = faults(seed, STEPS);
        if !found.is_empty() {
            let (steps, (found, done, _)) =
                (0..=STEPS).map(|steps| (steps, faults(seed, steps))).find(|(_, (found, _, _))| !found.is_empty()).unwrap();
            panic!("seed {seed}, {steps} steps\n{}\n{found:#?}", done.join("\n"));
        }
    }
}

/// Each run of [`RUN`] walks of those above has a drawing that goes there whole, so that the walks try the whole rule.
fn each_run_of_walks_has_a_drawing_that_goes_whole(part: Part) {
    diacraft_engine::measure::use_bundled_fonts();
    for first in part.of((0..SEEDS).step_by(usize::try_from(RUN).unwrap())) {
        let is_met = (first..first + RUN).any(|seed| faults(seed, STEPS).2);
        assert!(is_met, "no drawing of the walks of the seeds from {first} on goes there whole");
    }
}
diacraft_testkit_base::in_parts!(
    each_run_of_walks_has_a_drawing_that_goes_whole: part_1, part_2, part_3, part_4, part_5, part_6, part_7, part_8, part_9, part_10
);
