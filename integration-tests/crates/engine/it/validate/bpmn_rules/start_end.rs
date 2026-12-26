//! The vectors of the rules about start events and end events.

use std::collections::BTreeSet;

use diacraft_engine::validate::MAX_CHECK_STEPS;
use diacraft_engine::validate::rule_sets::bpmn::bpmn;
use diacraft_engine::validate::rule_sets::bpmn::words::{depth, event_sub_process, members, start};
use diacraft_testkit_base::id;
use serde_json::json;

use super::bench::{ASSOCIATION, Bench, MESSAGE, PAGE, SEQUENCE, Vector, hold};
use super::words::nested;
use crate::draw::shapes::edit::id_of;

pub(super) const VECTORS: &[Vector] = &[
    Vector {
        rule: id!("BR", "05"),
        page: "T -> S",
        draw: |b| {
            let (t, s) = (b.task((2.0, 6.0)), b.start((5.0, 6.0)));
            b.flow(SEQUENCE, t, s);
            vec![s]
        },
    },
    Vector {
        rule: id!("BR", "05"),
        page: "S -> T",
        draw: |b| {
            let (s, t) = (b.start((2.0, 6.0)), b.task((5.0, 6.0)));
            b.flow(SEQUENCE, s, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "05"),
        page: "S on the edge of X, T -> S",
        draw: |b| {
            let x = sub_process(b);
            let (s, t) = (b.start((4.0, 2.0)), b.task((2.0, 7.5)));
            b.on_edge(s, x, "bottom");
            b.flow(SEQUENCE, t, s);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "05"),
        page: "T -> a non-interrupting start event inside X, and a message flow and an association into S",
        draw: |b| {
            sub_process(b);
            let (t, inside, s) = (b.task((3.0, 4.0)), b.event("Start (Non-Interrupting)", "Timer", (6.0, 4.0)), b.start((5.0, 7.5)));
            b.flow(SEQUENCE, t, inside);
            b.flow(MESSAGE, t, s);
            b.flow(ASSOCIATION, t, s);
            vec![inside]
        },
    },
    Vector {
        rule: id!("BR", "06"),
        page: "S -> T, no E",
        draw: |b| {
            let (s, t) = (b.start((2.0, 6.0)), b.task((5.0, 6.0)));
            b.flow(SEQUENCE, s, t);
            vec![PAGE]
        },
    },
    Vector {
        rule: id!("BR", "06"),
        page: "S -> T -> E",
        draw: |b| {
            s_t_e(b, 6.0);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "06"),
        page: "S -> T, and E only inside X",
        draw: |b| {
            sub_process(b);
            let (s, t) = (b.start((2.0, 7.5)), b.task((5.0, 7.5)));
            b.flow(SEQUENCE, s, t);
            b.end((5.5, 4.0));
            vec![PAGE]
        },
    },
    Vector {
        rule: id!("BR", "06"),
        page: "a non-interrupting start event in a pool, and E on the edge of X",
        draw: |b| {
            b.pool((5.5, 7.5));
            b.event("Start (Non-Interrupting)", "Timer", (3.5, 7.5));
            on_the_edge(b, Bench::end);
            vec![PAGE]
        },
    },
    Vector {
        rule: id!("BR", "06"),
        page: "S only inside X",
        draw: |b| {
            sub_process(b);
            b.start((5.5, 4.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "06"),
        page: "two pools, S -> T in the one and T -> E in the other",
        draw: |b| {
            one_event_in_each_pool(b);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "07"),
        page: "X holding S -> T",
        draw: |b| {
            let x = sub_process(b);
            let (s, t) = (b.start((3.0, 4.0)), b.task((5.5, 4.0)));
            b.flow(SEQUENCE, s, t);
            vec![x]
        },
    },
    Vector {
        rule: id!("BR", "07"),
        page: "X holding S -> T -> E",
        draw: |b| {
            sub_process(b);
            s_t_e(b, 4.0);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "07"),
        page: "S inside X, and E on its edge",
        draw: |b| {
            let x = on_the_edge(b, Bench::end);
            b.start((5.5, 4.0));
            vec![x]
        },
    },
    Vector {
        rule: id!("BR", "07"),
        page: "S on the edge of X alone",
        draw: |b| {
            on_the_edge(b, Bench::start);
            vec![]
        },
    },
    Vector { rule: id!("BR", "07"), page: "X1 holding S and X2, and X2 holding E", draw: |b| vec![start_round_end(b)[0]] },
    Vector { rule: id!("BR", "08"), page: "S on the edge of X alone", draw: |b| vec![on_the_edge(b, Bench::start)] },
    Vector {
        rule: id!("BR", "08"),
        page: "S and E on the edge of X",
        draw: |b| {
            both_on_the_edge(b);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "08"),
        page: "S on the edge of X, and E inside",
        draw: |b| {
            let x = on_the_edge(b, Bench::start);
            b.end((5.5, 4.0));
            vec![x]
        },
    },
    Vector {
        rule: id!("BR", "08"),
        page: "S inside X, on no edge",
        draw: |b| {
            sub_process(b);
            b.start((5.5, 4.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "09"),
        page: "T -> E, no S",
        draw: |b| {
            let (t, e) = (b.task((2.0, 6.0)), b.end((5.0, 6.0)));
            b.flow(SEQUENCE, t, e);
            vec![PAGE]
        },
    },
    Vector {
        rule: id!("BR", "09"),
        page: "an Instantiating Receive task -> E, no S",
        draw: |b| {
            let (t, e) = (b.task((2.0, 6.0)), b.end((5.0, 6.0)));
            b.set(t, "BpmnTaskType", "Instantiating Receive");
            b.flow(SEQUENCE, t, e);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "09"),
        page: "S -> T -> E",
        draw: |b| {
            s_t_e(b, 6.0);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "09"),
        page: "a non-interrupting start event and E",
        draw: |b| {
            b.event("Start (Non-Interrupting)", "Timer", (2.0, 6.0));
            b.end((5.0, 6.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "09"),
        page: "E, and S only inside X",
        draw: |b| {
            sub_process(b);
            b.start((5.5, 4.0));
            b.end((5.5, 7.5));
            vec![PAGE]
        },
    },
    Vector {
        rule: id!("BR", "09"),
        page: "two pools, S -> T in the one and T -> E in the other",
        draw: |b| {
            one_event_in_each_pool(b);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "10"),
        page: "X holding T -> E",
        draw: |b| {
            let x = sub_process(b);
            let (t, e) = (b.task((3.0, 4.0)), b.end((5.5, 4.0)));
            b.flow(SEQUENCE, t, e);
            vec![x]
        },
    },
    Vector {
        rule: id!("BR", "10"),
        page: "X holding S -> T -> E",
        draw: |b| {
            sub_process(b);
            s_t_e(b, 4.0);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "10"),
        page: "E inside X, and S on its edge",
        draw: |b| {
            let x = on_the_edge(b, Bench::start);
            b.end((5.5, 4.0));
            vec![x]
        },
    },
    Vector { rule: id!("BR", "10"), page: "X1 holding S and X2, and X2 holding E", draw: |b| vec![start_round_end(b)[1]] },
    Vector { rule: id!("BR", "11"), page: "E on the edge of X alone", draw: |b| vec![on_the_edge(b, Bench::end)] },
    Vector {
        rule: id!("BR", "11"),
        page: "S and E on the edge of X",
        draw: |b| {
            both_on_the_edge(b);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "11"),
        page: "E on the edge of X, and S inside",
        draw: |b| {
            let x = on_the_edge(b, Bench::end);
            b.start((5.5, 4.0));
            vec![x]
        },
    },
    Vector { rule: id!("BR", "18"), page: "a start event alone", draw: |b| vec![b.start((2.0, 6.0))] },
    Vector {
        rule: id!("BR", "18"),
        page: "a non-interrupting start event alone",
        draw: |b| vec![b.event("Start (Non-Interrupting)", "Timer", (2.0, 6.0))],
    },
    Vector {
        rule: id!("BR", "18"),
        page: "a sequence flow into a start event, an association out of it",
        draw: |b| {
            let (s, t) = (b.start((2.0, 6.0)), b.task((5.0, 6.0)));
            b.flow(SEQUENCE, t, s);
            b.flow(ASSOCIATION, s, t);
            vec![s]
        },
    },
    Vector {
        rule: id!("BR", "18"),
        page: "S -> T",
        draw: |b| {
            let (s, t) = (b.start((2.0, 6.0)), b.task((5.0, 6.0)));
            b.flow(SEQUENCE, s, t);
            vec![]
        },
    },
    Vector { rule: id!("BR", "22"), page: "E alone", draw: |b| vec![b.end((2.0, 6.0))] },
    Vector {
        rule: id!("BR", "22"),
        page: "T -> E",
        draw: |b| {
            let (t, e) = (b.task((2.0, 6.0)), b.end((5.0, 6.0)));
            b.flow(SEQUENCE, t, e);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "22"),
        page: "E -> T, and a message flow and an association into E",
        draw: |b| {
            let (e, t) = (b.end((2.0, 6.0)), b.task((5.0, 6.0)));
            b.flow(SEQUENCE, e, t);
            b.flow(MESSAGE, t, e);
            b.flow(ASSOCIATION, t, e);
            vec![e]
        },
    },
    Vector {
        rule: id!("BR", "29"),
        page: "an end Cancel event inside X, which is a transaction",
        draw: |b| {
            transaction(b);
            b.event("End", "Cancel", (5.5, 4.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "29"),
        page: "an end Cancel event on the page, outside X, which is a transaction",
        draw: |b| {
            transaction(b);
            vec![b.event("End", "Cancel", (5.5, 7.5))]
        },
    },
    Vector {
        rule: id!("BR", "29"),
        page: "an end Cancel event on the edge of X, which is a transaction",
        draw: |b| {
            let x = transaction(b);
            let e = b.event("End", "Cancel", (5.5, 2.0));
            b.on_edge(e, x, "bottom");
            vec![e]
        },
    },
    Vector {
        rule: id!("BR", "29"),
        page: "an end Cancel event inside X, whose boundary says Transaction and whose transaction row says no",
        draw: |b| {
            let x = sub_process(b);
            b.set(x, "BpmnBoundaryType", "Transaction");
            vec![b.event("End", "Cancel", (5.5, 4.0))]
        },
    },
    Vector {
        rule: id!("BR", "29"),
        page: "X1, a transaction, holding X2, which is none: an end Cancel event inside X2 and one on its edge",
        draw: |b| {
            let boxes = nested(b, 2);
            b.set(boxes[0], "BpmnIsATransaction", "true");
            b.event("End", "Cancel", (4.0, 4.4));
            let e = b.event("End", "Cancel", (6.0, 1.2));
            b.on_edge(e, boxes[1], "bottom");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "29"),
        page: "an end Error event and a catching Cancel event on the page",
        draw: |b| {
            b.event("End", "Error", (2.0, 6.0));
            b.event("Intermediate", "Cancel", (5.0, 6.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "30"),
        page: "E -> T",
        draw: |b| {
            let (e, t) = (b.end((2.0, 6.0)), b.task((5.0, 6.0)));
            b.flow(SEQUENCE, e, t);
            vec![e]
        },
    },
    Vector {
        rule: id!("BR", "30"),
        page: "E on the edge of X, E -> T",
        draw: |b| {
            let x = sub_process(b);
            let (e, t) = (b.end((4.0, 2.0)), b.task((2.0, 7.5)));
            b.on_edge(e, x, "bottom");
            b.flow(SEQUENCE, e, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "30"),
        page: "one end event glued to X and one glued to T1, a flow from each to T2",
        draw: |b| {
            let x = sub_process(b);
            let (one, two) = (b.task((2.0, 7.5)), b.task((8.0, 7.5)));
            let (on_x, on_task) = (b.end((10.2, 4.0)), b.end((3.5, 7.5)));
            b.attach(on_x, x);
            b.attach(on_task, one);
            b.flow(SEQUENCE, on_x, two);
            b.flow(SEQUENCE, on_task, two);
            vec![on_task]
        },
    },
    Vector {
        rule: id!("BR", "30"),
        page: "T -> E, and a message flow out of E",
        draw: |b| {
            let (t, e) = (b.task((2.0, 6.0)), b.end((5.0, 6.0)));
            b.flow(SEQUENCE, t, e);
            b.flow(MESSAGE, e, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "49"),
        page: "Q:T => P:S",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let s = b.start((5.5, 6.5));
            b.flow(MESSAGE, t, s);
            vec![s]
        },
    },
    Vector {
        rule: id!("BR", "49"),
        page: "Q:T => a Message start event of P, and => a Multiple one that does not interrupt",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let (one, two) = (b.event("Start", "Message", (3.5, 6.5)), b.event("Start (Non-Interrupting)", "Multiple", (7.5, 6.5)));
            b.flow(MESSAGE, t, one);
            b.flow(MESSAGE, t, two);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "49"),
        page: "Q:T => a Parallel Multiple start event of P, a message flow out of a Timer one and a sequence flow into a Signal one",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let made = [("Parallel Multiple", 3.5), ("Timer", 5.5), ("Signal", 7.5)].map(|(trigger, x)| b.event("Start", trigger, (x, 6.5)));
            b.flow(MESSAGE, t, made[0]);
            b.flow(MESSAGE, made[1], t);
            b.flow(SEQUENCE, t, made[2]);
            vec![made[0]]
        },
    },
    Vector {
        rule: id!("BR", "50"),
        page: "a Message start event of P => Q:T",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let s = b.event("Start", "Message", (5.5, 6.5));
            b.flow(MESSAGE, s, t);
            vec![s]
        },
    },
    Vector {
        rule: id!("BR", "50"),
        page: "Q:T => a Message start event of P, and a sequence flow out of it",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let s = b.event("Start", "Message", (5.5, 6.5));
            b.flow(MESSAGE, t, s);
            b.flow(SEQUENCE, s, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "55"),
        page: "Q:T => an end Message event of P",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let e = b.event("End", "Message", (5.5, 6.5));
            b.flow(MESSAGE, t, e);
            vec![e]
        },
    },
    Vector {
        rule: id!("BR", "55"),
        page: "an end Message event of P => Q:T, and a sequence flow into it",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let e = b.event("End", "Message", (5.5, 6.5));
            b.flow(MESSAGE, e, t);
            b.flow(SEQUENCE, t, e);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "56"),
        page: "P:E => Q:T",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let e = b.end((5.5, 6.5));
            b.flow(MESSAGE, e, t);
            vec![e]
        },
    },
    Vector {
        rule: id!("BR", "56"),
        page: "an end Message event and an end Multiple event of P, each => Q:T",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let made = [("Message", 3.5), ("Multiple", 7.5)].map(|(result, x)| b.event("End", result, (x, 6.5)));
            for e in made {
                b.flow(MESSAGE, e, t);
            }
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "56"),
        page: "an end Signal event of P => Q:T, and Q:T => P:E",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let (signal, e) = (b.event("End", "Signal", (3.5, 6.5)), b.end((7.5, 6.5)));
            b.flow(MESSAGE, signal, t);
            b.flow(MESSAGE, t, e);
            vec![signal]
        },
    },
    Vector {
        rule: id!("BR", "57"),
        page: "two message flows into a Message start event",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let s = b.event("Start", "Message", (5.5, 6.5));
            b.flow(MESSAGE, t, s);
            b.flow(MESSAGE, t, s);
            vec![s]
        },
    },
    Vector {
        rule: id!("BR", "57"),
        page: "two message flows into a Multiple start event",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let s = b.event("Start", "Multiple", (5.5, 6.5));
            b.flow(MESSAGE, t, s);
            b.flow(MESSAGE, t, s);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "57"),
        page: "one message flow and a sequence flow into a Message start event, and a message flow out of it",
        draw: |b| {
            let t = task_in_the_other_pool(b);
            let s = b.event("Start", "Message", (5.5, 6.5));
            b.flow(MESSAGE, t, s);
            b.flow(SEQUENCE, t, s);
            b.flow(MESSAGE, s, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "64"),
        page: "an event sub-process holding a Message start event",
        draw: |b| {
            event_sub_process_with(b, &[("Start", "Message")]);
            vec![]
        },
    },
    Vector { rule: id!("BR", "64"), page: "an event sub-process holding S", draw: |b| vec![event_sub_process_with(b, &[("Start", "None")])] },
    Vector {
        rule: id!("BR", "64"),
        page: "an event sub-process holding a Message start event and a catching Message event",
        draw: |b| vec![event_sub_process_with(b, &[("Start", "Message"), ("Intermediate", "Message")])],
    },
    Vector {
        rule: id!("BR", "64"),
        page: "an event sub-process holding a Timer start event",
        draw: |b| vec![event_sub_process_with(b, &[("Start", "Timer")])],
    },
    Vector {
        rule: id!("BR", "64"),
        page: "an event sub-process holding a Parallel Multiple start event",
        draw: |b| vec![event_sub_process_with(b, &[("Start", "Parallel Multiple")])],
    },
    Vector {
        rule: id!("BR", "64"),
        page: "an event sub-process holding S and an end Error event, which counts as an event of any type does",
        draw: |b| {
            event_sub_process_with(b, &[("Start", "None"), ("End", "Error")]);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "64"),
        page: "an event sub-process holding a Message start event and X, and X holding a throwing Signal event",
        draw: |b| {
            let boxes = nested(b, 2);
            b.set(boxes[0], "BpmnBoundaryType", "Event");
            b.event("Start", "Message", (0.75, 4.4));
            b.event("Intermediate (Throwing)", "Signal", (5.5, 4.4));
            vec![boxes[0]]
        },
    },
    Vector {
        rule: id!("BR", "64"),
        page: "X holding S, and a collapsed event sub-process",
        draw: |b| {
            sub_process(b);
            b.start((5.5, 4.0));
            let c = b.collapsed((5.5, 7.5));
            b.set(c, "BpmnBoundaryType", "Event");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "65"),
        page: "an event sub-process holding two start events",
        draw: |b| vec![event_sub_process_with(b, &[("Start", "Message"), ("Start", "Signal")])],
    },
    Vector {
        rule: id!("BR", "65"),
        page: "an event sub-process holding a start event",
        draw: |b| {
            event_sub_process_with(b, &[("Start", "None")]);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "65"),
        page: "an event sub-process holding a non-interrupting start event, a catching Message event and E",
        draw: |b| {
            event_sub_process_with(b, &[("Start (Non-Interrupting)", "Timer"), ("Intermediate", "Message"), ("End", "None")]);
            vec![]
        },
    },
    Vector { rule: id!("BR", "65"), page: "an event sub-process holding E alone", draw: |b| vec![event_sub_process_with(b, &[("End", "None")])] },
    Vector {
        rule: id!("BR", "65"),
        page: "an event sub-process holding S and X, and X holding S",
        draw: |b| {
            let boxes = nested(b, 2);
            b.set(boxes[0], "BpmnBoundaryType", "Event");
            b.start((0.75, 4.4));
            b.start((5.5, 4.4));
            vec![boxes[0]]
        },
    },
    Vector { rule: id!("BR", "66"), page: "a Compensation start event on the page", draw: |b| vec![b.event("Start", "Compensation", (5.5, 6.5))] },
    Vector {
        rule: id!("BR", "66"),
        page: "a Compensation start event inside X, and one on its edge",
        draw: |b| {
            let x = sub_process(b);
            b.event("Start", "Compensation", (5.5, 4.0));
            let s = b.event("Start", "Compensation", (4.0, 2.0));
            b.on_edge(s, x, "bottom");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "66"),
        page: "a Compensation start event in a pool, which is no sub-process",
        draw: |b| {
            b.pool((5.5, 6.5));
            vec![b.event("Start", "Compensation", (5.5, 6.5))]
        },
    },
    Vector {
        rule: id!("BR", "66"),
        page: "on the page, a non-interrupting start, a catching and an end Compensation event, and a Message start event",
        draw: |b| {
            let made =
                [("Start (Non-Interrupting)", "Compensation"), ("Intermediate", "Compensation"), ("End", "Compensation"), ("Start", "Message")];
            for ((kind, trigger), x) in made.into_iter().zip([2.0, 4.0, 6.0, 8.0]) {
                b.event(kind, trigger, (x, 6.0));
            }
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "76"),
        page: "a non-interrupting start event on the page",
        draw: |b| vec![b.event("Start (Non-Interrupting)", "Timer", (5.5, 6.5))],
    },
    Vector {
        rule: id!("BR", "76"),
        page: "a non-interrupting start event inside an event sub-process, and one on its edge",
        draw: |b| {
            let x = event_sub_process_with(b, &[("Start (Non-Interrupting)", "Timer")]);
            let s = b.event("Start (Non-Interrupting)", "Message", (4.0, 2.0));
            b.on_edge(s, x, "bottom");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "76"),
        page: "a non-interrupting start event inside X, and S on the page",
        draw: |b| {
            sub_process(b);
            b.start((5.5, 7.5));
            vec![b.event("Start (Non-Interrupting)", "Timer", (5.5, 4.0))]
        },
    },
    Vector {
        rule: id!("BR", "76"),
        page: "an event sub-process holding X, and X holding a non-interrupting start event",
        draw: |b| {
            let boxes = nested(b, 2);
            b.set(boxes[0], "BpmnBoundaryType", "Event");
            b.event("Start (Non-Interrupting)", "Timer", (5.5, 4.4));
            vec![]
        },
    },
];

/// A rule about the events of a sub-process, what draws the one event that makes it raise an issue, and whether that stands on the edge.
type Lonely = (&'static str, fn(&mut Bench, (f64, f64)) -> u32, bool);

#[test]
fn the_rules_about_start_and_end_events_hold_on_their_vectors() {
    hold(VECTORS);
}

/// The rules count how deep a sub-process is, and look at none that is in three others.
#[test]
fn a_sub_process_in_two_others_is_asked_for_its_events_and_one_in_three_others_is_not() {
    let rules: [Lonely; 4] = [
        (id!("BR", "07"), Bench::start, false),
        (id!("BR", "08"), Bench::start, true),
        (id!("BR", "10"), Bench::end, false),
        (id!("BR", "11"), Bench::end, true),
    ];
    for (rule, draw, is_on_edge) in rules {
        for (levels, is_asked) in [(1, true), (2, true), (3, true), (4, false)] {
            let mut b = Bench::new();
            let innermost = nested(&mut b, levels)[levels - 1];
            let event = draw(&mut b, (5.5, 4.4));
            if is_on_edge {
                b.on_edge(event, innermost, "bottom");
            }
            let want = if is_asked { vec![innermost] } else { vec![] };
            assert_eq!(b.raises(rule), want, "{rule}, {levels} sub-processes one inside the other");
        }
    }
}

/// An event that a file both glues to a task and puts on the edge of a sub-process is on the edge. One that is glued to a task alone is not.
#[test]
fn an_event_glued_to_a_task_is_on_an_edge_only_where_it_stands_on_one() {
    let mut b = Bench::new();
    let x = sub_process(&mut b);
    let (t, other) = (b.task((2.0, 7.5)), b.task((8.0, 7.5)));
    let (s, e, glued_s, glued_e) = (b.start((3.0, 2.0)), b.end((7.0, 2.0)), b.start((4.0, 7.5)), b.end((6.0, 7.5)));
    b.on_edge(s, x, "bottom");
    b.on_edge(e, x, "bottom");
    for event in [s, e, glued_s, glued_e] {
        b.attach(event, t);
    }
    for (from, to) in [(other, s), (other, glued_s), (e, other), (glued_e, other)] {
        b.flow(SEQUENCE, from, to);
    }
    assert_eq!((b.raises(id!("BR", "05")), b.raises(id!("BR", "30"))), (vec![glued_s], vec![glued_e]));
}

/// A rectangle, an event that has lost the row of its type and a container that is no sub-process are the target of no rule, whatever is glued to them or stands in them.
#[test]
fn a_shape_without_the_rows_raises_nothing() {
    let mut b = Bench::new();
    b.run("container.add", json!({"x": 5.5, "y": 3.5, "width": 6.0, "height": 3.0}));
    let (bare, t) = (b.start((5.5, 3.5)), b.task((8.0, 7.0)));
    let plain = id_of(&b.run("shape.drop", json!({"master": "rectangle", "x": 2.0, "y": 7.0})));
    b.run("sheet.delete_row", json!({"id": bare, "section": "Prop", "row": "BpmnEventType"}));
    for id in [bare, plain] {
        for kind in [SEQUENCE, MESSAGE, MESSAGE] {
            b.flow(kind, t, id);
            b.flow(kind, id, t);
        }
    }
    let raised: Vec<(&str, Vec<u32>)> = rules().into_iter().map(|rule| (rule, b.raises(rule))).filter(|(_, on)| !on.is_empty()).collect();
    assert!(raised.is_empty(), "{raised:?}");
}

#[test]
fn an_event_sub_process_is_an_expanded_one_whose_boundary_is_event() {
    let mut b = Bench::new();
    let (x, c) = (sub_process(&mut b), b.collapsed((5.5, 7.5)));
    assert!(!b.is(x, &event_sub_process()));
    b.set(x, "BpmnBoundaryType", "Event");
    b.set(c, "BpmnBoundaryType", "Event");
    assert!(b.is(x, &event_sub_process()) && !b.is(c, &event_sub_process()), "a collapsed one is none");
}

/// 512 events in the innermost of three event sub-processes, which hold them all, and what each rule takes there.
#[test]
fn the_rules_on_five_hundred_events_in_three_sub_processes_stay_within_their_share_of_a_check() {
    let mut b = Bench::new();
    let boxes = nested(&mut b, 3);
    for x in &boxes {
        b.set(*x, "BpmnBoundaryType", "Event");
    }
    let kinds = [("Start", "Compensation"), ("Start (Non-Interrupting)", "Message"), ("End", "Cancel"), ("End", "None")];
    let mut events: Vec<u32> = kinds.into_iter().zip([3.0, 4.0, 5.0, 6.0]).map(|((kind, trigger), x)| b.event(kind, trigger, (x, 4.0))).collect();
    while events.len() < 512 {
        let made = b.run("shape.duplicate", json!({"ids": events, "dx": 0.1, "dy": 0.1}));
        events.extend(made["ids"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()));
    }
    assert_eq!((b.found(boxes[0], &members(&start())).len(), b.number(events[511], &depth())), (256, 3.0));
    let (drawing, tried) = (b.drawing(), rules());
    let set = bpmn();
    let held = set.rules.iter().filter(|rule| tried.contains(format!("BR-{:02}", rule.id).as_str()));
    let each: Vec<(u32, u64)> = held.map(|rule| (rule.id, super::steps(&drawing, rule.target, &rule.filter, &rule.test))).collect();
    let (together, share) = (each.iter().map(|(_, taken)| taken).sum::<u64>(), MAX_CHECK_STEPS / 76 * u64::try_from(tried.len()).unwrap());
    println!("steps by rule: {each:?}; together {together} of a share of {share}");
    assert_eq!(each.len(), tried.len());
    assert!(together <= share, "{together} of {share}");
}

/// The rules that the vectors are of.
fn rules() -> BTreeSet<&'static str> {
    VECTORS.iter().map(|vector| vector.rule).collect()
}

/// X, an expanded sub-process 8 inches wide and 4 high, its middle at (5.5, 4).
fn sub_process(b: &mut Bench) -> u32 {
    b.sub_process((5.5, 4.0), (8.0, 4.0), None)
}

/// X, a transaction by its row.
fn transaction(b: &mut Bench) -> u32 {
    let x = sub_process(b);
    b.set(x, "BpmnIsATransaction", "true");
    x
}

/// X, an event sub-process, with events of these types and triggers side by side in it.
fn event_sub_process_with(b: &mut Bench, events: &[(&str, &str)]) -> u32 {
    let x = sub_process(b);
    b.set(x, "BpmnBoundaryType", "Event");
    for ((kind, trigger), at) in events.iter().zip([3.0, 5.0, 7.0]) {
        b.event(kind, trigger, (at, 4.0));
    }
    x
}

/// X with the event that `draw` draws on its edge.
fn on_the_edge(b: &mut Bench, draw: fn(&mut Bench, (f64, f64)) -> u32) -> u32 {
    let x = sub_process(b);
    let event = draw(b, (4.0, 2.0));
    b.on_edge(event, x, "bottom");
    x
}

/// X with a start and an end event on its edge.
fn both_on_the_edge(b: &mut Bench) {
    let x = on_the_edge(b, Bench::start);
    let e = b.end((7.0, 2.0));
    b.on_edge(e, x, "bottom");
}

/// S -> T -> E, side by side at a height of `y` inches.
fn s_t_e(b: &mut Bench, y: f64) {
    let (s, t, e) = (b.start((3.0, y)), b.task((5.5, y)), b.end((8.0, y)));
    b.flow(SEQUENCE, s, t);
    b.flow(SEQUENCE, t, e);
}

/// X1 holding S and X2, and X2 holding E.
fn start_round_end(b: &mut Bench) -> Vec<u32> {
    let boxes = nested(b, 2);
    b.start((0.75, 4.4));
    b.end((5.5, 4.4));
    boxes
}

/// S -> T in the pool P, and T -> E in the pool Q.
fn one_event_in_each_pool(b: &mut Bench) {
    b.pool((5.5, 6.5));
    b.pool((5.5, 3.0));
    let (s, before) = (b.start((3.5, 6.5)), b.task((6.0, 6.5)));
    let (after, e) = (b.task((3.5, 3.0)), b.end((6.0, 3.0)));
    b.flow(SEQUENCE, s, before);
    b.flow(SEQUENCE, after, e);
}

/// Two pools, P with its middle at (5.5, 6.5) and Q below it, and T in Q.
fn task_in_the_other_pool(b: &mut Bench) -> u32 {
    b.pool((5.5, 6.5));
    b.pool((5.5, 3.0));
    b.task((5.5, 3.0))
}
