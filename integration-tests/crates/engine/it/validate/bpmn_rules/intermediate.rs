//! The vectors of the rules about intermediate events, and what an attached event is in a file.
//!
//! `T` is a task, `X` an expanded sub-process, `I` a catching event with no trigger, `S` a start and `E` an end event, `P` and `Q` are pools. `->` is a sequence flow and `=>` a message flow.

use std::collections::BTreeSet;

use diacraft_doc::Document;
use diacraft_engine::validate::rule_sets::bpmn::words::{asked_where, attached_to_transaction, is_a, transaction};
use diacraft_testkit_base::id;
use serde_json::json;

use super::bench::{Bench, MESSAGE, SEQUENCE, Vector, hold, raised_on};
use super::words::nested;
use crate::draw::alt_text::alt_text_files::reopened;
use crate::draw::connect::attached_events::files::{free_the_handle, glue_the_handle, take_the_records_out};
use crate::draw::shapes::edit::doc;
use crate::support::odg_build::Dir;

/// The types of intermediate event, as their Shape Data row holds them.
const CATCHING: &str = "Intermediate";
const THROWING: &str = "Intermediate (Throwing)";
const NON_INTERRUPTING: &str = "Intermediate (Non-Interrupting)";

pub(super) const VECTORS: &[Vector] = &[
    Vector {
        rule: id!("BR", "16"),
        page: "S -> I with nothing out of I",
        draw: |b| {
            let (s, i) = (b.start((2.0, 6.0)), b.event(CATCHING, "None", (5.0, 6.0)));
            b.flow(SEQUENCE, s, i);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "16"),
        page: "S -> I -> E",
        draw: |b| {
            let (s, i, e) = (b.start((2.0, 6.0)), b.event(CATCHING, "None", (5.0, 6.0)), b.end((8.0, 6.0)));
            b.flow(SEQUENCE, s, i);
            b.flow(SEQUENCE, i, e);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "16"),
        page: "I with two flows out",
        draw: |b| {
            let (i, one, two) = (b.event(CATCHING, "None", (2.0, 6.0)), b.task((5.0, 7.0)), b.task((5.0, 5.0)));
            b.flow(SEQUENCE, i, one);
            b.flow(SEQUENCE, i, two);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "16"),
        page: "a catching Error event attached to T, with nothing out",
        draw: |b| {
            let (t, i) = (b.task((4.0, 6.0)), b.event(CATCHING, "Error", (4.0, 5.6)));
            b.attach(i, t);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "16"),
        page: "a catching Compensation event, a throwing and a non-interrupting event, all alone",
        draw: |b| {
            b.event(CATCHING, "Compensation", (2.0, 6.0));
            b.event(THROWING, "Message", (4.0, 6.0));
            b.event(NON_INTERRUPTING, "Timer", (6.0, 6.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "16"),
        page: "a catching Error event attached to T by its record and its handle, with nothing out, and a Timer event with one flow out",
        draw: |b| {
            let (i, free) = (on_task(b, CATCHING, "Error"), b.event(CATCHING, "Timer", (5.0, 2.0)));
            out_of(b, free, 1);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "16"),
        page: "a catching Error event with its middle on T's edge and no record, with nothing out",
        draw: |b| vec![let_go_on_a_task(b)],
    },
    Vector {
        rule: id!("BR", "16"),
        page: "a catching Error event attached to T, with one flow out",
        draw: |b| {
            let i = on_task(b, CATCHING, "Error");
            out_of(b, i, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "16"),
        page: "a catching Timer event on X's bottom edge, with nothing out",
        draw: |b| vec![on_sub_process(b, CATCHING, "Timer").1],
    },
    Vector {
        rule: id!("BR", "17"),
        page: "a throwing Message event with two flows out, and one with none",
        draw: |b| {
            let (two, none) = (b.event(THROWING, "Message", (5.0, 6.0)), b.event(THROWING, "None", (5.0, 2.0)));
            out_of(b, two, 2);
            vec![two, none]
        },
    },
    Vector {
        rule: id!("BR", "17"),
        page: "a throwing Message event with one flow out",
        draw: |b| {
            let i = b.event(THROWING, "Message", (5.0, 6.0));
            out_of(b, i, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "17"),
        page: "a throwing Link event and a catching Message event, with nothing out",
        draw: |b| {
            b.event(THROWING, "Link", (5.0, 6.0));
            b.event(CATCHING, "Message", (5.0, 2.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "26"),
        page: "a non-interrupting event with no flow out, and one attached to T with two",
        draw: |b| {
            let (none, two) = (b.event(NON_INTERRUPTING, "Timer", (5.0, 2.0)), on_task(b, NON_INTERRUPTING, "Message"));
            out_of(b, two, 2);
            vec![none, two]
        },
    },
    Vector {
        rule: id!("BR", "26"),
        page: "a non-interrupting event with one flow out, and a catching event with none",
        draw: |b| {
            let i = b.event(NON_INTERRUPTING, "Timer", (5.0, 6.0));
            out_of(b, i, 1);
            b.event(CATCHING, "Timer", (5.0, 2.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "27"),
        page: "a catching Compensation event attached to T, with a flow out",
        draw: |b| {
            let i = on_task(b, CATCHING, "Compensation");
            out_of(b, i, 1);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "27"),
        page: "a catching Compensation event on X's bottom edge, with a flow out",
        draw: |b| {
            let i = on_sub_process(b, CATCHING, "Compensation").1;
            out_of(b, i, 1);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "27"),
        page: "a catching Compensation event attached to T, with a flow in and none out",
        draw: |b| {
            let i = on_task(b, CATCHING, "Compensation");
            into(b, i, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "27"),
        page: "a free catching Compensation event and an attached Timer event, each with a flow out",
        draw: |b| {
            let (free, timer) = (b.event(CATCHING, "Compensation", (5.0, 2.0)), on_task(b, CATCHING, "Timer"));
            out_of(b, free, 1);
            out_of(b, timer, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "20"),
        page: "S and E on the page, a catching Timer event with a flow out only",
        draw: |b| {
            b.start((1.0, 1.0));
            b.end((3.0, 1.0));
            let i = b.event(CATCHING, "Timer", (5.0, 6.0));
            out_of(b, i, 1);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "20"),
        page: "E alone on the page, a catching Message event with no flow",
        draw: |b| {
            b.end((3.0, 1.0));
            vec![b.event(CATCHING, "Message", (5.0, 6.0))]
        },
    },
    Vector {
        rule: id!("BR", "20"),
        page: "S on the page, a catching Link, None, Compensation, Error and Cancel event with no flow",
        draw: |b| {
            b.start((1.0, 1.0));
            for (trigger, x) in ["Link", "None", "Compensation", "Error", "Cancel"].into_iter().zip([1.0, 3.0, 5.0, 7.0, 9.0]) {
                b.event(CATCHING, trigger, (x, 6.0));
            }
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "20"),
        page: "S on the page, a catching Timer event attached to T and one on X's bottom edge, with no flow",
        draw: |b| {
            b.start((1.0, 1.0));
            on_task(b, CATCHING, "Timer");
            on_sub_process(b, CATCHING, "Timer");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "20"),
        page: "no S and no E on the page, a catching Timer event with no flow",
        draw: |b| {
            b.event(CATCHING, "Timer", (5.0, 6.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "20"),
        page: "S on the page, a catching Timer event with a flow in",
        draw: |b| {
            b.start((1.0, 1.0));
            let i = b.event(CATCHING, "Timer", (5.0, 6.0));
            into(b, i, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "20"),
        page: "two sub-processes inside one, a catching Timer event in the first and E in the second",
        draw: |b| {
            let outer = b.sub_process((5.5, 4.4), (10.4, 7.6), None);
            b.sub_process((3.2, 4.4), (4.2, 3.0), Some(outer));
            b.sub_process((7.8, 4.4), (4.2, 3.0), Some(outer));
            let i = b.event(CATCHING, "Timer", (3.2, 4.4));
            b.end((7.8, 4.4));
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "20"),
        page: "three sub-processes deep, a catching Signal event with no flow beside S",
        draw: |b| vec![deep_beside_a_start(b, CATCHING, 3)],
    },
    Vector {
        rule: id!("BR", "20"),
        page: "four sub-processes deep, a catching Signal event with no flow beside S",
        draw: |b| {
            deep_beside_a_start(b, CATCHING, 4);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "21"),
        page: "S and E on the page, a throwing Signal event with a flow out only",
        draw: |b| {
            b.start((1.0, 1.0));
            b.end((3.0, 1.0));
            let i = b.event(THROWING, "Signal", (5.0, 6.0));
            out_of(b, i, 1);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "21"),
        page: "no S and no E on the page, a throwing Signal event with a flow out only",
        draw: |b| {
            let i = b.event(THROWING, "Signal", (5.0, 6.0));
            out_of(b, i, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "21"),
        page: "S on the page, a throwing None and Compensation event with no flow, and a Signal event with a flow in",
        draw: |b| {
            b.start((1.0, 1.0));
            b.event(THROWING, "None", (3.0, 2.0));
            b.event(THROWING, "Compensation", (5.0, 2.0));
            let i = b.event(THROWING, "Signal", (5.0, 6.0));
            into(b, i, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "21"),
        page: "three sub-processes deep, a throwing Signal event with no flow beside S",
        draw: |b| vec![deep_beside_a_start(b, THROWING, 3)],
    },
    Vector {
        rule: id!("BR", "21"),
        page: "four sub-processes deep, a throwing Signal event with no flow beside S",
        draw: |b| {
            deep_beside_a_start(b, THROWING, 4);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "23"),
        page: "a throwing None event with two flows in, and a throwing Compensation event with none",
        draw: |b| {
            let (two, none) = (b.event(THROWING, "None", (5.0, 6.0)), b.event(THROWING, "Compensation", (5.0, 2.0)));
            into(b, two, 2);
            vec![two, none]
        },
    },
    Vector {
        rule: id!("BR", "23"),
        page: "a throwing None event with one flow in",
        draw: |b| {
            let i = b.event(THROWING, "None", (5.0, 6.0));
            into(b, i, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "23"),
        page: "a throwing Message event and a catching None event with no flow in",
        draw: |b| {
            b.event(THROWING, "Message", (5.0, 6.0));
            b.event(CATCHING, "None", (5.0, 2.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "24"),
        page: "a free catching Compensation event with no flow in, and one with two",
        draw: |b| {
            let (none, two) = (b.event(CATCHING, "Compensation", (5.0, 2.0)), b.event(CATCHING, "Compensation", (5.0, 6.0)));
            into(b, two, 2);
            vec![none, two]
        },
    },
    Vector {
        rule: id!("BR", "24"),
        page: "a free catching Compensation event with one flow in",
        draw: |b| {
            let i = b.event(CATCHING, "Compensation", (5.0, 6.0));
            into(b, i, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "24"),
        page: "a catching Compensation event attached to T with no flow in, and one on X's bottom edge with two",
        draw: |b| {
            on_task(b, CATCHING, "Compensation");
            let i = on_sub_process(b, CATCHING, "Compensation").1;
            into(b, i, 2);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "25"),
        page: "I with no flow in, and I with two",
        draw: |b| {
            let (none, two) = (b.event(CATCHING, "None", (5.0, 2.0)), b.event(CATCHING, "None", (5.0, 6.0)));
            into(b, two, 2);
            vec![none, two]
        },
    },
    Vector {
        rule: id!("BR", "25"),
        page: "T -> I, and a catching Timer event with no flow in",
        draw: |b| {
            let i = b.event(CATCHING, "None", (5.0, 6.0));
            into(b, i, 1);
            b.event(CATCHING, "Timer", (5.0, 2.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "28"),
        page: "a catching Timer event attached to T, with a flow in",
        draw: |b| {
            let i = on_task(b, CATCHING, "Timer");
            into(b, i, 1);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "28"),
        page: "a non-interrupting Timer event on X's bottom edge, with a flow in",
        draw: |b| {
            let i = on_sub_process(b, NON_INTERRUPTING, "Timer").1;
            into(b, i, 1);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "28"),
        page: "a catching Timer event attached to T, with a flow out only",
        draw: |b| {
            let i = on_task(b, CATCHING, "Timer");
            out_of(b, i, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "28"),
        page: "a free catching Timer event and an attached throwing Message event, each with a flow in",
        draw: |b| {
            let (free, throwing) = (b.event(CATCHING, "Timer", (5.0, 2.0)), on_task(b, THROWING, "Message"));
            into(b, free, 1);
            into(b, throwing, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "32"),
        page: "a catching Link event with a flow in and a flow out, and a throwing one so",
        draw: |b| {
            let (one, two) = (b.event(CATCHING, "Link", (5.0, 6.0)), b.event(THROWING, "Link", (5.0, 2.0)));
            for i in [one, two] {
                into(b, i, 1);
                out_of(b, i, 1);
            }
            vec![one, two]
        },
    },
    Vector {
        rule: id!("BR", "32"),
        page: "a catching Link event with a flow out only, and a throwing one with a flow in only",
        draw: |b| {
            let (one, two) = (b.event(CATCHING, "Link", (5.0, 6.0)), b.event(THROWING, "Link", (5.0, 2.0)));
            out_of(b, one, 1);
            into(b, two, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "32"),
        page: "a catching Timer event with a flow in and a flow out",
        draw: |b| {
            let i = b.event(CATCHING, "Timer", (5.0, 6.0));
            into(b, i, 1);
            out_of(b, i, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "02"),
        page: "a catching Cancel event on the edge of X, whose transaction row is true",
        draw: |b| {
            let (x, _) = on_sub_process(b, CATCHING, "Cancel");
            b.set(x, "BpmnIsATransaction", "true");
            vec![]
        },
    },
    Vector { rule: id!("BR", "02"), page: "a catching Cancel event alone on the page", draw: |b| vec![b.event(CATCHING, "Cancel", (5.0, 6.0))] },
    Vector {
        rule: id!("BR", "02"),
        page: "a catching Cancel event on the edge of X, whose boundary is Transaction and whose transaction row is false",
        draw: |b| {
            let (x, i) = on_sub_process(b, CATCHING, "Cancel");
            b.set(x, "BpmnBoundaryType", "Transaction");
            b.set(x, "BpmnIsATransaction", "false");
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "02"),
        page: "a catching Cancel event attached to a collapsed sub-process whose transaction row is true, and one attached to T",
        draw: |b| {
            let c = b.collapsed((5.0, 3.0));
            b.set(c, "BpmnIsATransaction", "true");
            let (i, other) = (b.event(CATCHING, "Cancel", (5.0, 2.6)), on_task(b, CATCHING, "Cancel"));
            b.on_edge(i, c, "bottom");
            vec![other]
        },
    },
    Vector {
        rule: id!("BR", "02"),
        page: "a catching Error event and a non-interrupting Cancel event, both free",
        draw: |b| {
            b.event(CATCHING, "Error", (3.0, 6.0));
            b.event(NON_INTERRUPTING, "Cancel", (7.0, 6.0));
            vec![]
        },
    },
    Vector { rule: id!("BR", "31"), page: "I attached to T", draw: |b| vec![on_task(b, CATCHING, "None")] },
    Vector {
        rule: id!("BR", "31"),
        page: "a catching Link event on X's bottom edge, and I on it and glued to T at once",
        draw: |b| {
            let (x, link) = on_sub_process(b, CATCHING, "Link");
            let (t, i) = (b.task((5.0, 7.5)), b.event(CATCHING, "None", (4.0, 2.5)));
            b.on_edge(i, x, "bottom");
            b.attach(i, t);
            vec![link, i]
        },
    },
    Vector {
        rule: id!("BR", "31"),
        page: "a catching Timer event and a throwing Link event attached to T, and I free",
        draw: |b| {
            on_task(b, CATCHING, "Timer");
            let (t, i) = (b.task((8.0, 6.0)), b.event(THROWING, "Link", (8.0, 5.6)));
            b.on_edge(i, t, "bottom");
            b.event(CATCHING, "None", (2.0, 2.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "58"),
        page: "a throwing Message event attached to T, and one on X's bottom edge",
        draw: |b| vec![on_task(b, THROWING, "Message"), on_sub_process(b, THROWING, "None").1],
    },
    Vector {
        rule: id!("BR", "58"),
        page: "a throwing Message event free, with a flow in and a flow out, and one glued to X",
        draw: |b| {
            let (free, glued) = (b.event(THROWING, "Message", (5.0, 7.5)), b.event(THROWING, "Message", (9.5, 1.0)));
            into(b, free, 1);
            out_of(b, free, 1);
            let x = b.sub_process((5.5, 3.0), (5.0, 2.5), None);
            b.attach(glued, x);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "58"),
        page: "a catching Message event attached to T",
        draw: |b| {
            on_task(b, CATCHING, "Message");
            vec![]
        },
    },
    Vector { rule: id!("BR", "59"), page: "a catching Error event free", draw: |b| vec![b.event(CATCHING, "Error", (5.0, 6.0))] },
    Vector { rule: id!("BR", "59"), page: "a catching Error event with its middle on T's edge and no record", draw: |b| vec![let_go_on_a_task(b)] },
    Vector {
        rule: id!("BR", "59"),
        page: "a catching Error event attached to T by its record and its handle",
        draw: |b| {
            on_task(b, CATCHING, "Error");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "59"),
        page: "a catching Error event attached to a collapsed sub-process",
        draw: |b| {
            let (c, i) = (b.collapsed((5.0, 6.0)), b.event(CATCHING, "Error", (5.0, 5.6)));
            b.on_edge(i, c, "bottom");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "59"),
        page: "a catching Error event on X's bottom edge",
        draw: |b| {
            on_sub_process(b, CATCHING, "Error");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "59"),
        page: "a catching Error event on X's bottom edge and glued to T at once",
        draw: |b| {
            let (_, i) = on_sub_process(b, CATCHING, "Error");
            let t = b.task((5.0, 7.5));
            b.attach(i, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "59"),
        page: "a catching Error event inside X, and one glued to X that is on none of its edges",
        draw: |b| {
            let x = b.sub_process((5.5, 4.0), (5.0, 3.0), None);
            let (inside, glued) = (b.event(CATCHING, "Error", (5.5, 4.0)), b.event(CATCHING, "Error", (9.5, 6.5)));
            b.attach(glued, x);
            vec![inside, glued]
        },
    },
    Vector {
        rule: id!("BR", "59"),
        page: "a catching Timer event and a non-interrupting Error event, both free",
        draw: |b| {
            b.event(CATCHING, "Timer", (3.0, 6.0));
            b.event(NON_INTERRUPTING, "Error", (7.0, 6.0));
            vec![]
        },
    },
    Vector { rule: id!("BR", "67"), page: "a catching Compensation event free", draw: |b| vec![b.event(CATCHING, "Compensation", (5.0, 6.0))] },
    Vector {
        rule: id!("BR", "67"),
        page: "a catching Compensation event attached to T, one on X's bottom edge, and a throwing one free",
        draw: |b| {
            on_task(b, CATCHING, "Compensation");
            on_sub_process(b, CATCHING, "Compensation");
            b.event(THROWING, "Compensation", (9.5, 2.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "51"),
        page: "Q:T => a catching Timer event in P",
        draw: |b| {
            let (i, t) = in_two_pools(b, CATCHING, "Timer");
            b.flow(MESSAGE, t, i);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "51"),
        page: "Q:T => a catching Message event in P",
        draw: |b| {
            let (i, t) = in_two_pools(b, CATCHING, "Message");
            b.flow(MESSAGE, t, i);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "51"),
        page: "T => a catching Multiple event, T -> a catching Timer event",
        draw: |b| {
            let (i, timer, t) = (b.event(CATCHING, "Multiple", (5.0, 7.0)), b.event(CATCHING, "Timer", (5.0, 5.0)), b.task((2.0, 6.0)));
            b.flow(MESSAGE, t, i);
            b.flow(SEQUENCE, t, timer);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "52"),
        page: "a catching Message event in P => Q:T",
        draw: |b| {
            let (i, t) = in_two_pools(b, CATCHING, "Message");
            b.flow(MESSAGE, i, t);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "52"),
        page: "Q:T => a catching Message event in P, none out",
        draw: |b| {
            let (i, t) = in_two_pools(b, CATCHING, "Message");
            b.flow(MESSAGE, t, i);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "53"),
        page: "Q:T => a throwing Message event in P",
        draw: |b| {
            let (i, t) = in_two_pools(b, THROWING, "Message");
            b.flow(MESSAGE, t, i);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "53"),
        page: "a throwing Message event in P => Q:T",
        draw: |b| {
            let (i, t) = in_two_pools(b, THROWING, "Message");
            b.flow(MESSAGE, i, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "54"),
        page: "a throwing Signal event in P => Q:T",
        draw: |b| {
            let (i, t) = in_two_pools(b, THROWING, "Signal");
            b.flow(MESSAGE, i, t);
            vec![i]
        },
    },
    Vector {
        rule: id!("BR", "54"),
        page: "a throwing Message event in P => Q:T",
        draw: |b| {
            let (i, t) = in_two_pools(b, THROWING, "Message");
            b.flow(MESSAGE, i, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "54"),
        page: "a throwing Multiple event => T, a throwing Signal event -> T",
        draw: |b| {
            let (i, signal, t) = (b.event(THROWING, "Multiple", (2.0, 7.0)), b.event(THROWING, "Signal", (2.0, 5.0)), b.task((6.0, 6.0)));
            b.flow(MESSAGE, i, t);
            b.flow(SEQUENCE, signal, t);
            vec![]
        },
    },
];

#[test]
fn the_rules_about_intermediate_events_hold_on_their_vectors() {
    hold(VECTORS);
}

/// An event is attached on whichever edge of a sub-process it is, and on a task, in the drawing and in the file that is made of it.
#[test]
fn an_event_on_any_edge_is_attached_in_the_drawing_and_in_its_file() {
    let mut b = Bench::new();
    let (x, t) = (b.sub_process((5.5, 3.5), (6.0, 3.0), None), b.task((3.0, 7.0)));
    let free = b.event(CATCHING, "Error", (8.0, 7.0));
    let mut events = vec![free];
    for (activity, edge, at) in
        [(x, "left", (2.5, 3.5)), (x, "right", (8.5, 3.5)), (x, "top", (5.5, 5.0)), (x, "bottom", (5.5, 2.0)), (t, "top", (3.0, 7.4))]
    {
        let i = b.event(CATCHING, "Error", at);
        b.on_edge(i, activity, edge);
        events.push(i);
    }
    let drawn = b.drawing();
    for (what, drawing) in [("in its file", after_a_file(&drawn)), ("in the drawing", drawn)] {
        assert_eq!(raised_on(drawing.clone(), id!("BR", "59")), [free], "{what}");
        assert_eq!(raised_on(drawing, id!("BR", "16")), events, "{what}: nothing goes out of any of them");
    }
}

/// A file may attach an event to a task by a record **and** the text handle that names the task's point. The open drops a record that stands alone.
#[test]
fn an_event_of_a_file_is_attached_by_its_record_and_its_handle_together() {
    let states = [("both", true, true), ("the record alone", true, false), ("the handle alone", false, true), ("neither", false, false)];
    for (what, has_record, has_handle) in states {
        let mut b = Bench::new();
        let i = on_task(&mut b, CATCHING, "Error");
        let mut drawing = b.drawing();
        glue_the_handle(&mut drawing, i, b.shapes()[0], ["LOC(#)", "LOC(#)"]);
        if !has_handle {
            free_the_handle(&mut drawing, i);
        }
        if !has_record {
            take_the_records_out(&mut drawing);
        }
        let opened = after_a_file(&drawing);
        let want = if has_record && has_handle { vec![] } else { vec![i] };
        assert_eq!(raised_on(opened.clone(), id!("BR", "59")), want, "{what}");
        assert_eq!(raised_on(opened, id!("BR", "16")), [i], "{what}: nothing goes out of it");
    }
}

/// An event in a group is no target of a rule.
#[test]
fn an_event_in_a_group_raises_nothing() {
    let mut b = Bench::new();
    let kinds =
        [(CATCHING, "None"), (CATCHING, "Error"), (CATCHING, "Cancel"), (CATCHING, "Compensation"), (THROWING, "None"), (NON_INTERRUPTING, "Timer")];
    let events: Vec<u32> =
        kinds.into_iter().zip([1.0, 2.5, 4.0, 5.5, 7.0, 8.5]).map(|((kind, trigger), x)| b.event(kind, trigger, (x, 6.0))).collect();
    let rules: BTreeSet<&str> = VECTORS.iter().map(|vector| vector.rule).collect();
    let raising = |b: &Bench| rules.iter().copied().filter(|rule| !b.raises(rule).is_empty()).collect::<Vec<_>>();
    assert_eq!(
        raising(&b),
        [
            id!("BR", "02"),
            id!("BR", "16"),
            id!("BR", "17"),
            id!("BR", "23"),
            id!("BR", "24"),
            id!("BR", "25"),
            id!("BR", "26"),
            id!("BR", "59"),
            id!("BR", "67")
        ]
    );
    b.run("shape.group", json!({"ids": events}));
    assert_eq!(b.shapes().len(), 1);
    assert_eq!(raising(&b), Vec::<&str>::new());
}

/// What an [`asked_where`] asks is worked out only where its condition holds, and every other shape passes.
#[test]
fn a_rule_asks_nothing_of_the_shapes_that_its_condition_leaves_out() {
    let mut b = Bench::new();
    let (t, c, g) = (b.task((2.0, 6.0)), b.collapsed((5.0, 6.0)), b.gateway((8.0, 6.0)));
    let asked = asked_where(&is_a("Task"), &transaction());
    assert_eq!([t, c].map(|id| b.answers(id, &transaction())), [Some(false), Some(false)]);
    assert_eq!([t, c].map(|id| b.answers(id, &asked)), [Some(false), Some(true)]);
    // A gateway has no transaction row, so nothing that names one is true of it.
    assert_eq!([&asked, &transaction()].map(|condition| b.answers(g, condition)), [None, None]);
}

/// What an event is attached to is a transaction by its row, whichever activity it is.
#[test]
fn an_event_is_attached_to_a_transaction_by_an_edge_or_by_glue() {
    let mut b = Bench::new();
    let (t, x) = (b.task((2.0, 7.0)), b.sub_process((5.5, 3.5), (6.0, 3.0), None));
    let (on_t, on_x, free) =
        (b.event(CATCHING, "Cancel", (2.0, 6.6)), b.event(CATCHING, "Cancel", (5.5, 2.0)), b.event(CATCHING, "Cancel", (9.5, 7.0)));
    b.on_edge(on_t, t, "bottom");
    b.on_edge(on_x, x, "bottom");
    let events = [on_t, on_x, free];
    assert_eq!(events.map(|id| b.is(id, &attached_to_transaction())), [false, false, false]);
    b.set(t, "BpmnIsATransaction", "true");
    b.set(x, "BpmnIsATransaction", "true");
    assert_eq!(events.map(|id| b.is(id, &attached_to_transaction())), [true, true, false]);
}

/// The drawing as a VSDX file gives it back.
fn after_a_file(drawing: &Document) -> Document {
    let dir = Dir::new();
    let path = dir.path("events.vsdx");
    std::fs::write(&path, diacraft_vsdx::write(drawing, None).unwrap()).unwrap();
    doc(&reopened(&path)).clone()
}

/// The task T with an event attached to its bottom edge, as a command attaches it: by its pin.
fn on_task(b: &mut Bench, kind: &str, trigger: &str) -> u32 {
    let (t, i) = (b.task((5.0, 6.0)), b.event(kind, trigger, (5.0, 5.6)));
    b.on_edge(i, t, "bottom");
    i
}

/// The expanded sub-process X with an event on its bottom edge.
fn on_sub_process(b: &mut Bench, kind: &str, trigger: &str) -> (u32, u32) {
    let (x, i) = (b.sub_process((5.5, 3.5), (5.0, 2.5), None), b.event(kind, trigger, (5.5, 2.3)));
    b.on_edge(i, x, "bottom");
    (x, i)
}

/// The task T and a catching Error event that stands with its middle on T's edge and is attached to nothing.
fn let_go_on_a_task(b: &mut Bench) -> u32 {
    let i = on_task(b, CATCHING, "Error");
    assert_eq!(b.run("bpmn.detach_event", json!({"id": i}))["detached"], true);
    i
}

/// Sequence flows into the shape `id`, each from a task of its own.
fn into(b: &mut Bench, id: u32, flows: usize) {
    for y in [7.7, 1.0].into_iter().take(flows) {
        let t = b.task((1.2, y));
        b.flow(SEQUENCE, t, id);
    }
}

/// Sequence flows out of the shape `id`, each to a task of its own.
fn out_of(b: &mut Bench, id: u32, flows: usize) {
    for y in [7.7, 1.0].into_iter().take(flows) {
        let t = b.task((9.7, y));
        b.flow(SEQUENCE, id, t);
    }
}

/// An event in the pool P, and a task in the pool Q below it.
fn in_two_pools(b: &mut Bench, kind: &str, trigger: &str) -> (u32, u32) {
    b.pool((5.5, 6.5));
    b.pool((5.5, 3.0));
    (b.event(kind, trigger, (5.5, 6.5)), b.task((5.5, 3.0)))
}

/// A Signal event with no flow and a start event beside it, `levels` expanded sub-processes deep.
fn deep_beside_a_start(b: &mut Bench, kind: &str, levels: usize) -> u32 {
    nested(b, levels);
    let i = b.event(kind, "Signal", (4.7, 4.4));
    b.start((6.4, 4.4));
    i
}
