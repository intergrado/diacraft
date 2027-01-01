//! The drawings, there and back.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::journey::Journey;
use super::making::{add_rows, drop_in, middle, pool};
use crate::io::formats::bpmnfile::settings::opening::FILE;
use crate::io::formats::bpmnfile::write::elements::Drawing;
use crate::run;
use crate::support::native_common::Dir;

const VECTORS: [Vector; 29] = [
    ("V1", v1, Kept::Whole),
    ("V2", v2, Kept::Counted),
    ("V3", v3, Kept::Whole),
    ("V4", v4, Kept::Whole),
    ("V5", v5, Kept::Whole),
    ("V5, several triggers that are kept", v5_several, Kept::Whole),
    ("V5, what the standard has no word for", v5_counted, Kept::Counted),
    ("V6", v6, Kept::Whole),
    ("V7", v7, Kept::Whole),
    ("V8", v8, Kept::Whole),
    ("V9", v9, Kept::Whole),
    ("V10", v10, Kept::Whole),
    ("V10, a gateway at the end", v10_gateway, Kept::Whole),
    ("V11", v11, Kept::Whole),
    ("V12", v12, Kept::Whole),
    ("V13", v13, Kept::Counted),
    ("V14", v14, Kept::Counted),
    ("V15", v15, Kept::Counted),
    ("V16", v16, Kept::Whole),
    ("V18", v18, Kept::Counted),
    ("V19", v19, Kept::Counted),
    ("V20", v20, Kept::Whole),
    ("V21", v21, Kept::Whole),
    ("V22", v22, Kept::Whole),
    ("V23", v23, Kept::Whole),
    ("V24, left of the page", v24, Kept::Whole),
    ("V24, turned", v24_turned, Kept::Counted),
    ("V25", v25, Kept::Whole),
    ("V25, a curve", v25_curve, Kept::Counted),
];

/// The triggers of each place in the flow that are one definition or none, as the masters' lists have them, each place with the master that has it.
const TRIGGERS: [(&str, &str, &[&str]); 5] = [
    ("start-event", "Start", &["None", "Message", "Timer", "Conditional", "Signal", "Error", "Compensation", "Escalation"]),
    ("start-event", "Start (Non-Interrupting)", &["None", "Message", "Timer", "Conditional", "Signal", "Escalation"]),
    (
        "intermediate-event",
        "Intermediate",
        &["None", "Message", "Timer", "Conditional", "Signal", "Error", "Compensation", "Cancel", "Link", "Escalation"],
    ),
    ("intermediate-event", "Intermediate (Throwing)", &["None", "Message", "Signal", "Compensation", "Link", "Escalation"]),
    ("end-event", "End", &["None", "Message", "Signal", "Error", "Compensation", "Cancel", "Terminate", "Escalation"]),
];

/// What a vector's own rules leave of its drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kept {
    /// Everything: the summary counts nothing.
    Whole,
    /// Not everything, and the summary says so. The second file is the first all the same.
    Counted,
}

/// A vector: its name, its drawing, and what the file keeps of it.
type Vector = (&'static str, fn() -> Drawing, Kept);

/// The drawings of which the file keeps everything, by the names of their vectors.
pub(super) fn whole() -> impl Iterator<Item = (&'static str, Drawing)> {
    diacraft_engine::measure::use_bundled_fonts();
    whole_to_make().map(|(name, make)| (name, make()))
}

/// The vectors of [`whole`] before a drawing is made of one, so that a part of them makes its own only.
pub(super) fn whole_to_make() -> impl Iterator<Item = (&'static str, fn() -> Drawing)> {
    VECTORS.into_iter().filter(|(_, _, kept)| *kept == Kept::Whole).map(|(name, make, _)| (name, make))
}

/// Nothing is counted, the opened drawing is the one that was saved, and the second file is the first.
#[test]
fn v31_each_drawing_of_which_nothing_is_counted_goes_there_and_back() {
    let faults: Vec<_> = whole().map(|(name, mut d)| (name, Journey::of(&mut d).faults())).filter(|(_, faults)| !faults.is_empty()).collect();
    assert!(faults.is_empty(), "{faults:#?}");
}

/// The second file is the first also of a drawing that the file does not keep whole.
#[test]
fn v31_the_second_file_of_a_drawing_that_lost_something_is_the_first() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut faults = Vec::new();
    for (name, make, _) in VECTORS.into_iter().filter(|(_, _, kept)| *kept == Kept::Counted) {
        let journey = Journey::of(&mut make());
        assert_ne!(journey.lost, [""; 0], "{name} goes there whole");
        faults.extend(journey.other_file().map(|fault| (name, fault)));
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// The lanes on the page of a sub-process go in the file and no reader draws them, so that the second file has none. What was opened goes there and back.
#[test]
fn v17_what_was_opened_of_lanes_in_a_sub_process_goes_there_and_back() {
    let out = v17().export();
    assert_eq!(out.classes(), ["bpmn_write_pool_in_subprocess"]);
    Journey::of(&mut out.opened()).assert_whole("V17, opened");
}

/// A word that is no item, in a row that says what a shape is, gives the same file twice.
#[test]
fn v28_a_word_of_no_item_gives_the_same_file_twice() {
    let rows = [
        ("task", "BpmnTaskType"),
        ("task", "BpmnLoopType"),
        ("sub-process", "BpmnBoundaryType"),
        ("intermediate-event", "BpmnEventType"),
        ("intermediate-event", "BpmnTriggerOrResult"),
        ("intermediate-event", "BpmnTriggerOrResult_Intermediate"),
        ("gateway", "BpmnGatewayType"),
        ("gateway", "BpmnExclusiveType"),
    ];
    let mut faults = Vec::new();
    for (master, row) in rows {
        let mut d = Drawing::new();
        let id = d.drop(1, master, row);
        d.say(1, id, row, "a word of no item");
        faults.extend(Journey::of(&mut d).other_file().map(|fault| (row, fault)));
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

fn v1() -> Drawing {
    let mut d = Drawing::new();
    let start = d.drop_at(1, "start-event", "S", [1.0, 10.0]);
    let task = d.drop_at(1, "task", "T", [3.0, 10.0]);
    d.flow(1, "sequence-flow", "", [start, task]);
    d
}

fn v2() -> Drawing {
    let mut d = Drawing::new();
    let tasks = ["First", "Copy", "Third"].map(|name| d.drop(1, "task", name));
    for (id, kept) in tasks.into_iter().zip(["T1", "T1", "9 x"]) {
        d.say(1, id, "BpmnId", kept);
    }
    run(&mut d.s, "shape.order", json!({"page": 1, "ids": [tasks[1]], "to": "back"}));
    d
}

fn v3() -> Drawing {
    let mut d = Drawing::new();
    let (_, lanes) = pool(&mut d, 1, "P", 16.0, &["Sales", "Stock"]);
    d.set(1, lanes[1], "BpmnMultiInstance", true);
    let start = drop_in(&mut d, [1, lanes[0]], "start-event", "S", -1.0);
    let task = drop_in(&mut d, [1, lanes[0]], "task", "T", 1.0);
    d.flow(1, "sequence-flow", "", [start, task]);
    let (q, _) = d.pool(1, "Q", 6.0);
    d.drop(1, "task", "U");
    let data = d.drop(1, "data-object", "D");
    d.flow(1, "data-association", "", [data, task]);
    d.line(1, "message-flow", "asks", [json!({"id": task}), json!({"id": q, "point": 0})]);
    d
}

/// A shape for each item of `rows`: a master, and the rows of Shape Data that make the kind of it.
fn of_kinds(rows: &[(&str, &[(&str, &str)])]) -> Drawing {
    let mut d = Drawing::new();
    for (at, (master, words)) in rows.iter().enumerate() {
        let id = d.drop(1, master, &format!("{master} {at}"));
        for (row, word) in *words {
            d.say(1, id, row, word);
        }
    }
    d
}

fn v4() -> Drawing {
    const TYPE: &str = "BpmnTaskType";
    const BOUNDARY: &str = "BpmnBoundaryType";
    of_kinds(&[
        ("task", &[]),
        ("task", &[(TYPE, "Abstract")]),
        ("task", &[(TYPE, "Service")]),
        ("task", &[(TYPE, "Send")]),
        ("task", &[(TYPE, "User")]),
        ("task", &[(TYPE, "Manual")]),
        ("task", &[(TYPE, "Business Rule")]),
        ("task", &[(TYPE, "Receive")]),
        ("task", &[(TYPE, "Receive"), ("BpmnInstantiate", "TRUE")]),
        ("task", &[(TYPE, "Instantiating Receive")]),
        ("task", &[(TYPE, "Script"), ("BpmnScript", "x = 1")]),
        ("task", &[("BpmnScript", "x = 1")]),
        ("task", &[("BpmnLoopType", "Standard")]),
        ("task", &[("BpmnLoopType", "Parallel MultiInstance")]),
        ("task", &[("BpmnLoopType", "Sequential MultiInstance")]),
        ("task", &[("BpmnIsForCompensation", "TRUE")]),
        ("task", &[(BOUNDARY, "Call"), (TYPE, "User")]),
        ("call-activity", &[]),
        ("sub-process", &[]),
        ("sub-process", &[(BOUNDARY, "Transaction")]),
        ("sub-process", &[("BpmnIsATransaction", "TRUE")]),
        ("sub-process", &[("BpmnAdHoc", "TRUE")]),
        ("sub-process", &[("BpmnAdHoc", "TRUE"), ("BpmnAdHocOrdering", "Sequential")]),
        ("sub-process", &[(BOUNDARY, "Event")]),
        ("sub-process", &[(TYPE, "User")]),
        ("expanded-sub-process", &[]),
    ])
}

fn events(places: &[(&str, &str, &[&str])]) -> Drawing {
    let mut d = Drawing::new();
    for (master, place, triggers) in places {
        for trigger in *triggers {
            let id = d.drop(1, master, &format!("{place}, {trigger}"));
            d.say(1, id, "BpmnEventType", place);
            d.say(1, id, "BpmnTriggerOrResult", trigger);
        }
    }
    d
}

fn v5() -> Drawing {
    events(&TRIGGERS)
}

fn v5_several() -> Drawing {
    let mut d = Drawing::new();
    for (master, trigger) in [("start-event", "Multiple"), ("start-event", "Parallel Multiple"), ("end-event", "Multiple")] {
        let id = d.drop(1, master, trigger);
        d.say(1, id, "BpmnTriggerOrResult", trigger);
        d.keep(&json!({"page": 1, "id": id}), "bpmn_triggers", "Message;Signal");
    }
    d
}

/// An event of its own that does not interrupt, and events of several triggers that do not say which.
fn v5_counted() -> Drawing {
    let triggers = ["Message", "Multiple", "Parallel Multiple"];
    events(&[("intermediate-event", "Intermediate (Non-Interrupting)", &triggers), ("end-event", "End", &triggers)])
}

/// Drops an event in the container `container` and puts it on its edge `edge`.
fn on_edge(d: &mut Drawing, container: u32, (master, text): (&str, &str), edge: &str) -> u32 {
    let id = d.drop(1, master, text);
    run(&mut d.s, "container.attach_edge", json!({"page": 1, "id": id, "container": container, "edge": edge}));
    id
}

fn v6() -> Drawing {
    let mut d = Drawing::new();
    let (_, lanes) = pool(&mut d, 1, "Shop", 16.0, &["Desk"]);
    let task = drop_in(&mut d, [1, lanes[0]], "task", "T", 0.0);
    let late = on_edge(&mut d, task, ("intermediate-event", "Late"), "bottom");
    d.say(1, late, "BpmnTriggerOrResult", "Timer");
    let wide = d.drop_at(1, "expanded-sub-process", "X", [5.0, 5.0]);
    let beside = on_edge(&mut d, wide, ("intermediate-event", "Beside"), "bottom");
    d.say(1, beside, "BpmnTriggerOrResult", "Message");
    d.say(1, beside, "BpmnEventType", "Intermediate (Non-Interrupting)");
    let [x, y] = middle(&mut d, 1, wide);
    let lies = d.drop_at(1, "intermediate-event", "Lies", [x + 8.0, y]);
    d.say(1, lies, "BpmnTriggerOrResult", "Timer");
    d
}

fn v7() -> Drawing {
    let mut d = Drawing::new();
    let wide = d.drop_at(1, "expanded-sub-process", "X", [5.0, 5.0]);
    let start = on_edge(&mut d, wide, ("start-event", "In"), "left");
    let task = drop_in(&mut d, [1, wide], "task", "T", 0.0);
    let end = on_edge(&mut d, wide, ("end-event", "Out"), "right");
    let outside = d.drop_at(1, "task", "U", [12.0, 5.0]);
    for (text, ends) in [("a", [outside, start]), ("b", [start, task]), ("c", [task, end]), ("last", [end, outside])] {
        d.flow(1, "sequence-flow", text, ends);
    }
    d
}

fn v8() -> Drawing {
    const KIND: &str = "BpmnGatewayType";
    of_kinds(&[
        ("gateway", &[("BpmnMarkerVisible", "FALSE")]),
        ("gateway", &[("BpmnMarkerVisible", "TRUE")]),
        ("gateway", &[("BpmnExclusiveType", "Event")]),
        ("gateway", &[("BpmnExclusiveType", "Event"), ("BpmnMarkerVisible", "TRUE")]),
        ("gateway", &[(KIND, "Exclusive Event (Instantiate)")]),
        ("gateway", &[(KIND, "Parallel Event (Instantiate)")]),
        ("gateway", &[(KIND, "Inclusive"), ("BpmnExclusiveType", "Event")]),
        ("gateway", &[(KIND, "Parallel"), ("BpmnMarkerVisible", "TRUE")]),
        ("gateway", &[(KIND, "Complex")]),
    ])
}

fn v9() -> Drawing {
    let mut d = Drawing::new();
    let order = d.drop(1, "data-object", "Order\n[paid]");
    d.set(1, order, "BpmnCollection", true);
    let store = d.drop(1, "data-store", "CRM");
    let [task, next] = ["T", "U"].map(|name| d.drop(1, "task", name));
    for ends in [[order, task], [task, store]] {
        d.flow(1, "data-association", "", ends);
    }
    d.flow(1, "association", "", [order, next]);
    d.keep(&json!({"page": 1, "id": store}), "bpmn_object_id", "Customers");
    d
}

fn data_on_a_flow(last: &str) -> Drawing {
    let mut d = Drawing::new();
    let ends = [d.drop(1, "task", "T"), d.drop(1, last, "U")];
    let data = d.drop(1, "data-object", "D");
    let flow = d.flow(1, "sequence-flow", "", ends);
    d.line(1, "data-association", "paper", [json!({"id": data}), json!({"id": flow, "point": 0})]);
    d
}

fn v10() -> Drawing {
    data_on_a_flow("task")
}

fn v10_gateway() -> Drawing {
    data_on_a_flow("gateway")
}

fn v11() -> Drawing {
    let mut d = Drawing::new();
    let [t, u] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let [mind, tied] = ["Mind this", "Tied"].map(|text| d.drop(1, "text-annotation", text));
    d.flow(1, "association", "see", [mind, t]);
    run(&mut d.s, "callout.attach", json!({"page": 1, "id": tied, "target": u}));
    d.drop(1, "group", "Review.Q1");
    d
}

fn v12() -> Drawing {
    let mut d = Drawing::new();
    let tasks = [("Shop", 16.0, "T"), ("Bank", 6.0, "U")].map(|(name, y, task)| {
        let (_, lanes) = pool(&mut d, 1, name, y, &["Desk"]);
        drop_in(&mut d, [1, lanes[0]], "task", task, 0.0)
    });
    let flow = d.flow(1, "message-flow", "asks", tasks);
    let [on_flow, _] = ["Invoice", "Alone"].map(|text| d.drop(1, "message", text));
    d.pin(1, on_flow, flow);
    d.set(1, on_flow, "BpmnInitiating", false);
    d
}

fn v13() -> Drawing {
    let mut d = Drawing::new();
    let [task, next] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let start = d.drop(1, "start-event", "S");
    let decides = d.drop(1, "gateway", "G");
    for (text, from, condition) in
        [("first", task, "Default"), ("second", task, "Default"), ("asks", task, "Expression"), ("begins", start, "Default")]
    {
        let flow = d.flow(1, "sequence-flow", text, [from, next]);
        d.set(1, flow, "BpmnConditionType", condition);
    }
    let keeps = d.flow(1, "sequence-flow", "keeps", [decides, next]);
    d.keep(&json!({"page": 1, "id": keeps}), "bpmn_condition", "x > 1");
    d
}

fn v14() -> Drawing {
    let mut d = Drawing::new();
    let (a, b) = (d.drop(1, "sub-process", "A"), d.drop(1, "sub-process", "B"));
    let (pay, check) = (d.page("Pay"), d.page("Check"));
    let c = d.drop(pay, "sub-process", "C");
    let last = d.drop(check, "sub-process", "D");
    for (page, id, to) in [(1, a, "Pay"), (1, b, "Pay"), (pay, c, "Check"), (check, last, "Pay")] {
        d.lead(page, id, to);
    }
    d
}

fn v15() -> Drawing {
    let mut d = Drawing::new();
    let pay = d.drop(1, "task", "Pay");
    d.set(1, pay, "BpmnTaskType", "User");
    let page = d.page("Pay");
    d.drop(page, "task", "Look");
    d.lead(1, pay, "Pay");
    d
}

fn v16() -> Drawing {
    let mut d = Drawing::new();
    let (call, inside) = (d.drop(1, "call-activity", "Call"), d.drop(1, "sub-process", "Do"));
    for (id, name) in [(call, "Sign"), (inside, "Pay")] {
        let page = d.page(name);
        let steps = [d.drop(page, "task", "Work"), d.drop(page, "end-event", "Done")];
        d.flow(page, "sequence-flow", "", steps);
        d.lead(1, id, name);
    }
    d
}

fn v17() -> Drawing {
    let mut d = Drawing::new();
    let a = d.drop(1, "sub-process", "A");
    let page = d.page("Pay");
    d.lead(1, a, "Pay");
    let (_, lanes) = pool(&mut d, page, "Shop", 16.0, &["Desk"]);
    let task = drop_in(&mut d, [page, lanes[0]], "task", "T", 0.0);
    let (bank, _) = d.pool(page, "Bank", 6.0);
    d.line(page, "message-flow", "", [json!({"id": task}), json!({"id": bank, "point": 0})]);
    d
}

fn v18() -> Drawing {
    let mut d = Drawing::new();
    let (_, shop) = pool(&mut d, 1, "P", 16.0, &["Desk"]);
    let [t, v] = [("T", -1.5), ("V", 1.5)].map(|(name, right)| drop_in(&mut d, [1, shop[0]], "task", name, right));
    let (_, bank) = pool(&mut d, 1, "Q", 6.0, &["Till"]);
    let u = drop_in(&mut d, [1, bank[0]], "task", "U", 0.0);
    let data = d.drop(1, "data-object", "D");
    let decides = d.drop(1, "gateway", "G");
    d.line(1, "sequence-flow", "loose", [json!({"id": t}), Value::Null]);
    for (master, text, ends) in [
        ("sequence-flow", "", [t, data]),
        ("message-flow", "from a gateway", [decides, u]),
        ("sequence-flow", "over", [t, u]),
        ("message-flow", "within", [t, v]),
    ] {
        d.forbidden(1, master, text, ends);
    }
    d
}

fn v19() -> Drawing {
    let mut d = Drawing::new();
    let steps = [("start-event", "S"), ("task", "T"), ("end-event", "E")].map(|(master, name)| d.drop(1, master, name));
    for ends in steps.windows(2) {
        d.plain_line(1, ends[0], ends[1]);
    }
    let note = d.rectangle(1, "Note");
    d.plain_line(1, steps[1], note);
    let hidden = d.drop(1, "task", "Hidden");
    d.hide(1, &[hidden]);
    let second = d.page("Second");
    d.rectangle(second, "Alone");
    d
}

fn v20() -> Drawing {
    let mut d = v1();
    let task = d.drop(1, "task", "Own");
    let own = [
        json!({"label": "Cost", "name": "Cost", "type": "number", "value": "12.5"}),
        json!({"label": "Due", "name": "Due", "type": "date", "value": "2026-03-04"}),
        json!({"label": "Owner", "name": "Owner", "type": "fixed_list", "format": "A;B", "value": "B", "prompt": "Who has it"}),
        json!({"label": "Paid", "name": "Paid", "type": "boolean", "value": true, "ask": true}),
        json!({"label": "Said", "name": "Said", "value": "one <two> & \"three\"\n four", "sort_key": "9"}),
        json!({"label": "Blank", "name": "Blank"}),
    ];
    add_rows(&mut d, 1, task, &own);
    d.set(1, task, "BpmnDocumentation", "What the task does.\n\nTwice.");
    d.set(1, task, "BpmnCategories", "Pay; Late ;Pay");
    d
}

fn v21() -> Drawing {
    let mut d = Drawing::new();
    let document = json!({"document": true});
    let rows = [
        ("BpmnResources", "Clerk;Printer"),
        ("BpmnResource_1", "Clerk"),
        ("BpmnResource_1_Kind", "Role"),
        ("BpmnResource_3", "Printer"),
        ("BpmnResource_3_Kind", "Entity"),
        ("BpmnResourceNext", "4"),
    ];
    for (row, value) in rows {
        d.keep(&document, row, value);
    }
    let task = d.drop(1, "task", "T");
    let who = [("Responsible", "Clerk;Clerk"), ("Informed", "Printer;Boss")]
        .map(|(role, names)| json!({"label": role, "name": format!("Bpmn{role}"), "type": "variable_list", "value": names}));
    add_rows(&mut d, 1, task, &who);
    d
}

fn v22() -> Drawing {
    let mut d = Drawing::new();
    let inside = d.drop(1, "sub-process", "Do");
    let pay = d.page("Pay");
    d.drop(pay, "task", "Work");
    d.lead(1, inside, "Pay");
    for (page, words) in [(1, "What the whole is for.\nTwo lines."), (pay, "How it is paid.")] {
        run(&mut d.s, "bpmn.process_set", json!({"page": page, "description": words, "version": "1.2", "author": "Ada"}));
    }
    d
}

/// The drawing of `file`, opened.
fn opened(file: &str) -> Drawing {
    let (dir, mut s) = (Dir::new(), Session::isolated());
    run(&mut s, "file.open", json!({"path": dir.write("in.bpmn", file.as_bytes())}));
    Drawing::of(s)
}

fn v23() -> Drawing {
    let file = r#"<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI"
        xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" id="Defs" targetNamespace="http://example.com/a"><bpmn:process id="Proc"><bpmn:task id="Tk"/></bpmn:process>
        <bpmndi:BPMNDiagram id="Dia" resolution="72"><bpmndi:BPMNPlane id="Pla" bpmnElement="Proc"><bpmndi:BPMNShape id="Tk_di" bpmnElement="Tk">
        <dc:Bounds x="300" y="120" width="72" height="54"/></bpmndi:BPMNShape></bpmndi:BPMNPlane></bpmndi:BPMNDiagram></bpmn:definitions>"#;
    opened(file)
}

fn v24() -> Drawing {
    let mut d = v1();
    d.drop_at(1, "end-event", "E", [-1.0, 10.0]);
    d
}

fn v24_turned() -> Drawing {
    let mut d = v1();
    let turned = d.drop_at(1, "task", "Turned", [3.0, 7.0]);
    run(&mut d.s, "sheet.set_cell", json!({"page": 1, "id": turned, "cell": "Angle", "formula": "90 deg"}));
    d
}

fn v25() -> Drawing {
    let mut d = v1();
    let paid = d.drop_at(1, "task", "Paid", [3.0, 7.0]);
    let start = d.drop_at(1, "start-event", "Go", [1.0, 7.0]);
    let cells = [
        (paid, "FillForegnd", "RGB(255,204,0)"),
        (paid, "LineColor", "RGB(0,51,102)"),
        (start, "TxtPinX", "Width*0.5"),
        (start, "TxtPinY", "Height*0.5-0.4 in"),
        (start, "TxtWidth", "1 in"),
        (start, "TxtHeight", "0.25 in"),
    ];
    for (id, cell, formula) in cells {
        run(&mut d.s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": formula, "force": true}));
    }
    d
}

fn v25_curve() -> Drawing {
    let mut d = Drawing::new();
    let ends = [d.drop_at(1, "task", "T", [2.0, 9.0]), d.drop_at(1, "task", "U", [6.0, 4.0])];
    let flow = d.flow(1, "sequence-flow", "", ends);
    run(&mut d.s, "connector.style", json!({"ids": [flow], "style": "curved"}));
    d
}

/// The settings of other programs are the same, each with its shape, its page or the drawing.
#[test]
fn the_settings_of_other_programs_go_there_and_back() {
    let mut d = opened(FILE);
    let journey = Journey::of(&mut d);
    assert_eq!(journey.count, 5, "the drawing, a page, two steps and a flow");
    journey.assert_whole("settings");
}
