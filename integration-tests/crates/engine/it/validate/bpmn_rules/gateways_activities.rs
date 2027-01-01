//! The vectors of the rules about gateways and about activities.

use diacraft_engine::validate::rule_sets::bpmn::words::glued_with;
use diacraft_testkit_base::id;
use serde_json::json;

use super::bench::{ASSOCIATION, Bench, MESSAGE, PAGE, SEQUENCE, Vector, hold};

pub(super) const VECTORS: &[Vector] = &[
    Vector {
        rule: id!("BR", "13"),
        page: "S -> G and E, nothing out of G",
        draw: |b| {
            let (s, g) = (b.start((2.0, 6.0)), b.gateway((4.0, 6.0)));
            b.end((8.0, 6.0));
            b.flow(SEQUENCE, s, g);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "13"),
        page: "T -> G with no start and no end event, nothing out of G",
        draw: |b| {
            let (t, g) = (b.task((2.0, 6.0)), b.gateway((4.0, 6.0)));
            b.flow(SEQUENCE, t, g);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "13"),
        page: "S on the page, X1 holding G alone and X2 holding S -> G, nothing out of either G",
        draw: |b| {
            b.start((1.0, 8.0));
            b.sub_process((2.7, 4.0), (4.6, 3.0), None);
            b.gateway((2.7, 4.0));
            b.sub_process((8.0, 4.0), (4.6, 3.0), None);
            let (s, g) = (b.start((7.0, 4.0)), b.gateway((9.0, 4.0)));
            b.flow(SEQUENCE, s, g);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "14"),
        page: "G -> E and S, nothing into G but an association",
        draw: |b| {
            let (s, g, e) = (b.start((2.0, 6.0)), b.gateway((5.0, 6.0)), b.end((8.0, 6.0)));
            b.flow(SEQUENCE, g, e);
            b.flow(ASSOCIATION, s, g);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "14"),
        page: "G -> T with no start and no end event, nothing into G",
        draw: |b| {
            let (g, t) = (b.gateway((4.0, 6.0)), b.task((7.0, 6.0)));
            b.flow(SEQUENCE, g, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "14"),
        page: "S -> G -> E",
        draw: |b| {
            let (s, g, e) = (b.start((2.0, 6.0)), b.gateway((5.0, 6.0)), b.end((8.0, 6.0)));
            b.flow(SEQUENCE, s, g);
            b.flow(SEQUENCE, g, e);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "36"),
        page: "S -> G -> T",
        draw: |b| {
            let (s, g, t) = (b.start((2.0, 6.0)), b.gateway((4.0, 6.0)), b.task((7.0, 6.0)));
            b.flow(SEQUENCE, s, g);
            b.flow(SEQUENCE, g, t);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "36"),
        page: "S -> G, G -> T1, G -> T2",
        draw: |b| {
            let (s, g) = (b.start((2.0, 6.0)), b.gateway((4.0, 6.0)));
            let (one, two) = (b.task((7.0, 7.0)), b.task((7.0, 5.0)));
            b.flow(SEQUENCE, s, g);
            b.flow(SEQUENCE, g, one);
            b.flow(SEQUENCE, g, two);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "36"),
        page: "T1 -> G, T2 -> G, G -> E",
        draw: |b| {
            let (one, two) = (b.task((2.0, 7.0)), b.task((2.0, 5.0)));
            let (g, e) = (b.gateway((5.0, 6.0)), b.end((8.0, 6.0)));
            b.flow(SEQUENCE, one, g);
            b.flow(SEQUENCE, two, g);
            b.flow(SEQUENCE, g, e);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "37"),
        page: "two exclusive data gateways, one that shows its X and one that does not",
        draw: |b| {
            marked(b, (3.0, 6.0));
            b.gateway((6.0, 6.0));
            vec![PAGE]
        },
    },
    Vector {
        rule: id!("BR", "37"),
        page: "two exclusive data gateways that show their X, beside an exclusive event gateway and a parallel one",
        draw: |b| {
            marked(b, (2.0, 6.0));
            marked(b, (4.0, 6.0));
            event_gateway(b, (6.0, 6.0));
            typed(b, "Parallel", (8.0, 6.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "37"),
        page: "two exclusive data gateways that do not show their X",
        draw: |b| {
            b.gateway((3.0, 6.0));
            b.gateway((6.0, 6.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "38"),
        page: "an exclusive event gateway -> T",
        draw: |b| {
            let (g, t) = (event_gateway(b, (3.0, 6.0)), b.task((7.0, 6.0)));
            vec![b.flow(SEQUENCE, g, t)]
        },
    },
    Vector {
        rule: id!("BR", "38"),
        page: "an exclusive event gateway -> a Receive task, and -> a catching Timer event",
        draw: |b| {
            let g = event_gateway(b, (3.0, 6.0));
            let (t, i) = (task_of(b, "Receive", (7.0, 7.0)), b.event("Intermediate", "Timer", (7.0, 5.0)));
            b.flow(SEQUENCE, g, t);
            b.flow(SEQUENCE, g, i);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "38"),
        page: "an exclusive event gateway -> a throwing Message, Timer and Signal event",
        draw: |b| {
            let g = event_gateway(b, (3.0, 6.0));
            for (result, y) in [("Message", 7.5), ("Timer", 6.0), ("Signal", 4.5)] {
                let i = b.event("Intermediate (Throwing)", result, (7.0, y));
                b.flow(SEQUENCE, g, i);
            }
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "38"),
        page: "an exclusive event gateway -> a catching Conditional and a catching Multiple event, and a flow out of it with its end loose",
        draw: |b| {
            let g = event_gateway(b, (3.0, 6.0));
            let (one, two) = (b.event("Intermediate", "Conditional", (7.0, 7.0)), b.event("Intermediate", "Multiple", (7.0, 5.0)));
            vec![b.flow(SEQUENCE, g, one), b.flow(SEQUENCE, g, two), b.flow(SEQUENCE, g, (5.0, 3.0))]
        },
    },
    Vector {
        rule: id!("BR", "38"),
        page: "the two gateways that start a process on an event, and an exclusive data gateway, each -> T",
        draw: |b| {
            let t = b.task((8.0, 6.0));
            let made =
                [typed(b, "Exclusive Event (Instantiate)", (3.0, 7.5)), typed(b, "Parallel Event (Instantiate)", (3.0, 6.0)), b.gateway((3.0, 4.5))];
            for g in made {
                b.flow(SEQUENCE, g, t);
            }
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "39"),
        page: "an exclusive event gateway -> T and -> a catching Message event",
        draw: |b| {
            let (g, t, i) = (event_gateway(b, (3.0, 6.0)), b.task((7.0, 7.0)), b.event("Intermediate", "Message", (7.0, 5.0)));
            b.flow(SEQUENCE, g, t);
            b.flow(SEQUENCE, g, i);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "39"),
        page: "an exclusive event gateway -> two catching Message events",
        draw: |b| {
            let g = event_gateway(b, (3.0, 6.0));
            to_events(b, g, ["Message", "Message"]);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "39"),
        page: "an exclusive event gateway -> a Send task and -> a throwing Message event",
        draw: |b| {
            let g = event_gateway(b, (3.0, 6.0));
            let (t, i) = (task_of(b, "Send", (7.0, 7.0)), b.event("Intermediate (Throwing)", "Message", (7.0, 5.0)));
            b.flow(SEQUENCE, g, t);
            b.flow(SEQUENCE, g, i);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "39"),
        page: "a catching Message event -> an exclusive event gateway -> T, and a flow out of the gateway with its end loose",
        draw: |b| {
            let (i, g, t) = (b.event("Intermediate", "Message", (1.0, 6.0)), event_gateway(b, (3.0, 6.0)), b.task((7.0, 7.0)));
            b.flow(SEQUENCE, i, g);
            b.flow(SEQUENCE, g, t);
            b.flow(SEQUENCE, g, (7.0, 5.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "61"),
        page: "a parallel gateway and a complex one, each with a conditional flow out",
        draw: |b| {
            let (p, c, t) = (typed(b, "Parallel", (3.0, 7.0)), typed(b, "Complex", (3.0, 5.0)), b.task((7.0, 6.0)));
            conditional(b, p, t);
            conditional(b, c, t);
            vec![p, c]
        },
    },
    Vector {
        rule: id!("BR", "61"),
        page: "a parallel gateway with a conditional flow in and a plain flow out",
        draw: |b| {
            let (before, p, after) = (b.task((1.5, 6.0)), typed(b, "Parallel", (4.5, 6.0)), b.task((8.0, 6.0)));
            conditional(b, before, p);
            b.flow(SEQUENCE, p, after);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "61"),
        page: "an inclusive gateway with a conditional flow out",
        draw: |b| {
            let (g, t) = (typed(b, "Inclusive", (3.0, 6.0)), b.task((7.0, 6.0)));
            conditional(b, g, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "62"),
        page: "an exclusive data gateway with a conditional flow out, and T with one",
        draw: |b| {
            let (t, g, after) = (b.task((1.5, 6.0)), b.gateway((4.5, 6.0)), b.task((8.0, 6.0)));
            conditional(b, t, g);
            conditional(b, g, after);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "62"),
        page: "an exclusive data gateway with a plain flow out",
        draw: |b| {
            let (g, t) = (b.gateway((3.0, 6.0)), b.task((7.0, 6.0)));
            b.flow(SEQUENCE, g, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "68"),
        page: "an exclusive event gateway with one flow out",
        draw: |b| {
            let (g, i) = (event_gateway(b, (3.0, 6.0)), b.event("Intermediate", "Timer", (7.0, 6.0)));
            b.flow(SEQUENCE, g, i);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "68"),
        page: "an exclusive event gateway with two flows out",
        draw: |b| {
            let g = event_gateway(b, (3.0, 6.0));
            to_events(b, g, ["Timer", "Message"]);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "68"),
        page: "the two gateways that start a process on an event, one with nothing out and one with a message flow besides its one flow out",
        draw: |b| {
            let (one, two) = (typed(b, "Exclusive Event (Instantiate)", (3.0, 7.0)), typed(b, "Parallel Event (Instantiate)", (3.0, 5.0)));
            let t = b.task((7.0, 5.0));
            b.flow(SEQUENCE, two, t);
            b.flow(MESSAGE, two, t);
            vec![one, two]
        },
    },
    Vector {
        rule: id!("BR", "68"),
        page: "an exclusive event gateway with two flows out whose ends are loose, and a parallel gateway with nothing out",
        draw: |b| {
            let g = event_gateway(b, (3.0, 6.0));
            typed(b, "Parallel", (3.0, 3.0));
            b.flow(SEQUENCE, g, (7.0, 7.0));
            b.flow(SEQUENCE, g, (7.0, 5.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "69"),
        page: "an exclusive event gateway -> a Receive task with a catching Timer event attached",
        draw: |b| {
            let g = event_gateway(b, (3.0, 6.0));
            let t = receive_with_an_event(b);
            b.flow(SEQUENCE, g, t);
            vec![t]
        },
    },
    Vector {
        rule: id!("BR", "69"),
        page: "an exclusive event gateway -> a Receive task with no event attached",
        draw: |b| {
            let (g, t) = (event_gateway(b, (3.0, 6.0)), task_of(b, "Receive", (7.0, 6.0)));
            b.flow(SEQUENCE, g, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "69"),
        page: "a parallel gateway that starts a process on an event -> a Receive task that is glued to a catching event",
        draw: |b| {
            let (g, t) = (typed(b, "Parallel Event (Instantiate)", (3.0, 6.0)), task_of(b, "Receive", (7.0, 6.0)));
            let i = b.event("Intermediate", "Timer", (7.0, 5.6));
            b.attach(t, i);
            b.flow(SEQUENCE, g, t);
            vec![t]
        },
    },
    Vector {
        rule: id!("BR", "69"),
        page: "an exclusive data gateway, and a flow with its begin loose, -> a Receive task with a catching Timer event attached",
        draw: |b| {
            let g = b.gateway((3.0, 6.0));
            let t = receive_with_an_event(b);
            b.flow(SEQUENCE, g, t);
            b.flow(SEQUENCE, (3.0, 3.0), t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "71"),
        page: "an exclusive event gateway -> a catching Message event and -> a Receive task",
        draw: |b| {
            let g = event_gateway(b, (3.0, 6.0));
            to_message_and_receive(b, g);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "71"),
        page: "an exclusive event gateway -> two catching Message events",
        draw: |b| {
            let g = event_gateway(b, (3.0, 6.0));
            to_events(b, g, ["Message", "Message"]);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "71"),
        page: "an exclusive gateway that starts a process on an event -> a catching Message event and -> a Receive task",
        draw: |b| {
            let g = typed(b, "Exclusive Event (Instantiate)", (3.0, 6.0));
            to_message_and_receive(b, g);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "71"),
        page: "an exclusive event gateway -> a throwing Message event and -> a Receive task, and another -> a catching Message event and -> T",
        draw: |b| {
            let (one, two) = (event_gateway(b, (2.0, 7.0)), event_gateway(b, (2.0, 3.0)));
            let (throwing, receive) = (b.event("Intermediate (Throwing)", "Message", (6.0, 8.0)), task_of(b, "Receive", (6.0, 6.0)));
            let (catching, plain) = (b.event("Intermediate", "Message", (6.0, 4.0)), b.task((6.0, 2.0)));
            for (from, to) in [(one, throwing), (one, receive), (two, catching), (two, plain)] {
                b.flow(SEQUENCE, from, to);
            }
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "15"),
        page: "S -> T and E, nothing out of T",
        draw: |b| {
            let (s, t) = (b.start((2.0, 6.0)), b.task((5.0, 6.0)));
            b.end((8.0, 6.0));
            b.flow(SEQUENCE, s, t);
            vec![t]
        },
    },
    Vector {
        rule: id!("BR", "15"),
        page: "S -> T and E, nothing out of T, which is for compensation",
        draw: |b| {
            let (s, t) = (b.start((2.0, 6.0)), for_compensation(b, |b| b.task((5.0, 6.0))));
            b.end((8.0, 6.0));
            b.flow(SEQUENCE, s, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "15"),
        page: "S beside a collapsed sub-process, a call activity and an expanded sub-process, nothing out of any",
        draw: |b| {
            b.start((1.0, 7.5));
            b.sub_process((5.5, 3.5), (6.0, 3.0), None);
            vec![b.collapsed((4.0, 7.5)), b.shape("bpmn.call-activity", (7.0, 7.5))]
        },
    },
    Vector {
        rule: id!("BR", "15"),
        page: "T with no start and no end event",
        draw: |b| {
            b.task((5.0, 6.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "19"),
        page: "S, and T -> E with nothing into T",
        draw: |b| {
            b.start((2.0, 6.0));
            let (t, e) = (b.task((5.0, 6.0)), b.end((8.0, 6.0)));
            b.flow(SEQUENCE, t, e);
            vec![t]
        },
    },
    Vector {
        rule: id!("BR", "19"),
        page: "S -> T -> E, and a task for compensation with nothing into it",
        draw: |b| {
            let (s, t, e) = (b.start((2.0, 6.0)), b.task((5.0, 6.0)), b.end((8.0, 6.0)));
            for_compensation(b, |b| b.task((5.0, 3.0)));
            b.flow(SEQUENCE, s, t);
            b.flow(SEQUENCE, t, e);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "33"),
        page: "P:Receive => Q:T",
        draw: |b| {
            let (receive, t) = in_two_pools(b, "Receive");
            b.flow(MESSAGE, receive, t);
            vec![receive]
        },
    },
    Vector {
        rule: id!("BR", "33"),
        page: "Q:T => P:Receive, and a sequence flow out of the Receive task",
        draw: |b| {
            let (receive, t) = in_two_pools(b, "Receive");
            b.flow(MESSAGE, t, receive);
            b.flow(SEQUENCE, receive, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "34"),
        page: "Q:T => P:Send",
        draw: |b| {
            let (send, t) = in_two_pools(b, "Send");
            b.flow(MESSAGE, t, send);
            vec![send]
        },
    },
    Vector {
        rule: id!("BR", "34"),
        page: "P:Send => Q:T, and a sequence flow into the Send task",
        draw: |b| {
            let (send, t) = in_two_pools(b, "Send");
            b.flow(MESSAGE, send, t);
            b.flow(SEQUENCE, t, send);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "35"),
        page: "Q:T => P:Manual",
        draw: |b| {
            let (manual, t) = in_two_pools(b, "Manual");
            b.flow(MESSAGE, t, manual);
            vec![manual]
        },
    },
    Vector {
        rule: id!("BR", "35"),
        page: "Q:T => P:User",
        draw: |b| {
            let (user, t) = in_two_pools(b, "User");
            b.flow(MESSAGE, t, user);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "35"),
        page: "P:Script => Q:T",
        draw: |b| {
            let (script, t) = in_two_pools(b, "Script");
            b.flow(MESSAGE, script, t);
            vec![script]
        },
    },
    Vector {
        rule: id!("BR", "35"),
        page: "Q:T => a collapsed sub-process of P that keeps the word Manual, and a sequence flow into a Manual task",
        draw: |b| {
            let (was, t) = in_two_pools(b, "Manual");
            b.set(was, "BpmnActivityType", "Sub-Process");
            let manual = task_of(b, "Manual", (3.5, 3.0));
            b.flow(MESSAGE, t, was);
            b.flow(SEQUENCE, t, manual);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "40"),
        page: "T with one conditional flow out and nothing else",
        draw: |b| {
            let (t, after) = (b.task((3.0, 6.0)), b.task((7.0, 6.0)));
            conditional(b, t, after);
            vec![t]
        },
    },
    Vector {
        rule: id!("BR", "40"),
        page: "T with a conditional and a plain flow out",
        draw: |b| {
            let (t, after) = (b.task((3.0, 6.0)), b.task((7.0, 6.0)));
            conditional(b, t, after);
            b.flow(SEQUENCE, t, after);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "40"),
        page: "T with two conditional flows out, a collapsed sub-process with one and a message flow, and an expanded one with one",
        draw: |b| {
            let (t, c) = (b.task((2.0, 7.5)), b.collapsed((5.0, 7.5)));
            let (x, after) = (b.sub_process((5.5, 3.5), (6.0, 3.0), None), b.task((8.0, 7.5)));
            for from in [t, t, c, x] {
                conditional(b, from, after);
            }
            b.flow(MESSAGE, c, after);
            vec![c, x]
        },
    },
    Vector {
        rule: id!("BR", "43"),
        page: "a task for compensation with a flow in",
        draw: |b| {
            let (before, t) = (b.task((3.0, 6.0)), for_compensation(b, |b| b.task((7.0, 6.0))));
            b.flow(SEQUENCE, before, t);
            vec![t]
        },
    },
    Vector {
        rule: id!("BR", "43"),
        page: "a task for compensation with an association only",
        draw: |b| {
            let (i, t) = (b.event("Intermediate", "Compensation", (3.0, 6.0)), for_compensation(b, |b| b.task((7.0, 6.0))));
            b.flow(ASSOCIATION, i, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "43"),
        page: "a flow from an expanded to a collapsed sub-process, both for compensation",
        draw: |b| {
            let x = for_compensation(b, |b| b.sub_process((5.5, 3.5), (6.0, 3.0), None));
            let c = for_compensation(b, |b| b.collapsed((5.5, 7.5)));
            b.flow(SEQUENCE, x, c);
            vec![x, c]
        },
    },
    Vector {
        rule: id!("BR", "63"),
        page: "a flow into a collapsed event sub-process",
        draw: |b| {
            let (t, c) = (b.task((3.0, 6.0)), b.collapsed((7.0, 6.0)));
            b.set(c, "BpmnBoundaryType", "Event");
            b.flow(SEQUENCE, t, c);
            vec![c]
        },
    },
    Vector {
        rule: id!("BR", "63"),
        page: "a flow into a collapsed sub-process with the boundary Default",
        draw: |b| {
            let (t, c) = (b.task((3.0, 6.0)), b.collapsed((7.0, 6.0)));
            b.flow(SEQUENCE, t, c);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "63"),
        page: "a flow from a collapsed event sub-process to an expanded one",
        draw: |b| {
            let (c, x) = (b.collapsed((5.5, 7.5)), b.sub_process((5.5, 3.5), (6.0, 3.0), None));
            b.set(c, "BpmnBoundaryType", "Event");
            b.set(x, "BpmnBoundaryType", "Event");
            b.flow(SEQUENCE, c, x);
            vec![c]
        },
    },
    Vector {
        rule: id!("BR", "70"),
        page: "a task of the version 14",
        draw: |b| {
            let t = b.task((5.0, 6.0));
            of_version(b, t, "14");
            vec![t]
        },
    },
    Vector {
        rule: id!("BR", "70"),
        page: "a task as it is dropped, one of the version 15, and a gateway of the version 14",
        draw: |b| {
            b.task((2.0, 6.0));
            let (t, g) = (b.task((5.0, 6.0)), b.gateway((8.0, 6.0)));
            of_version(b, t, "15");
            of_version(b, g, "14");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "73"),
        page: "an ad hoc X that holds a collapsed sub-process and no task",
        draw: |b| {
            let x = ad_hoc(b);
            b.collapsed((5.5, 4.0));
            vec![x]
        },
    },
    Vector {
        rule: id!("BR", "73"),
        page: "an ad hoc X that holds a task",
        draw: |b| {
            ad_hoc(b);
            b.task((5.5, 4.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "73"),
        page: "an ad hoc X whose only task stands in a sub-process inside it",
        draw: |b| {
            let x = ad_hoc(b);
            b.sub_process((5.5, 4.0), (4.4, 3.0), Some(x));
            b.task((5.5, 4.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "73"),
        page: "an empty X that is not ad hoc",
        draw: |b| {
            b.sub_process((5.5, 4.0), (6.0, 3.0), None);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "74"),
        page: "an ad hoc X that holds S",
        draw: |b| {
            let x = ad_hoc(b);
            b.start((5.5, 4.0));
            vec![x]
        },
    },
    Vector {
        rule: id!("BR", "74"),
        page: "an ad hoc X that holds two tasks and an intermediate event, S and E beside it",
        draw: |b| {
            ad_hoc(b);
            b.task((3.5, 4.0));
            b.task((7.5, 4.0));
            b.event("Intermediate", "Timer", (5.5, 4.0));
            b.start((0.4, 8.1));
            b.end((10.6, 8.1));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "74"),
        page: "an ad hoc X with E in a sub-process inside it that is not ad hoc",
        draw: |b| {
            let x = ad_hoc(b);
            b.sub_process((5.5, 4.0), (4.4, 3.0), Some(x));
            b.end((5.5, 4.0));
            vec![x]
        },
    },
    Vector {
        rule: id!("BR", "75"),
        page: "X that holds a Message start event",
        draw: |b| {
            let x = b.sub_process((5.5, 4.0), (6.0, 3.0), None);
            b.event("Start", "Message", (5.5, 4.0));
            vec![x]
        },
    },
    Vector {
        rule: id!("BR", "75"),
        page: "X that holds S",
        draw: |b| {
            b.sub_process((5.5, 4.0), (6.0, 3.0), None);
            b.start((5.5, 4.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "75"),
        page: "X that holds an event sub-process with its Message start event",
        draw: |b| {
            let x = b.sub_process((5.5, 4.0), (9.0, 6.0), None);
            let inner = b.sub_process((5.5, 4.0), (4.4, 3.0), Some(x));
            b.set(inner, "BpmnBoundaryType", "Event");
            b.event("Start", "Message", (5.5, 4.0));
            vec![x]
        },
    },
    Vector {
        rule: id!("BR", "75"),
        page: "X1 that holds a non-interrupting Timer start event, and X2 that holds a catching and an end Message event",
        draw: |b| {
            let one = b.sub_process((2.7, 4.0), (4.6, 3.0), None);
            b.event("Start (Non-Interrupting)", "Timer", (2.7, 4.0));
            b.sub_process((8.0, 4.0), (4.6, 3.0), None);
            b.event("Intermediate", "Message", (7.0, 4.0));
            b.event("End", "Message", (9.0, 4.0));
            vec![one]
        },
    },
];

/// A fault that two rules find: its name, the two rules, and what draws it, giving the shape at fault.
type Fault = (&'static str, [&'static str; 2], fn(&mut Bench) -> u32);

#[test]
fn the_rules_about_gateways_and_activities_hold_on_their_vectors() {
    hold(VECTORS);
}

/// A rule leaves nothing out because another says it too.
#[test]
fn two_rules_that_find_the_same_fault_both_raise_it() {
    let faults: [Fault; 5] = [
        ("a parallel gateway with a conditional flow out", [id!("BR", "61"), id!("BR", "62")], |b| with_a_conditional_flow(b, "Parallel")),
        ("a complex gateway with a conditional flow out", [id!("BR", "61"), id!("BR", "62")], |b| with_a_conditional_flow(b, "Complex")),
        ("an event-based gateway with one flow in and one out", [id!("BR", "36"), id!("BR", "68")], |b| {
            let (s, g, i) = (b.start((1.5, 6.0)), event_gateway(b, (4.0, 6.0)), b.event("Intermediate", "Timer", (7.0, 6.0)));
            b.flow(SEQUENCE, s, g);
            b.flow(SEQUENCE, g, i);
            g
        }),
        ("an exclusive event gateway -> a Receive task and -> a catching Message event", [id!("BR", "39"), id!("BR", "71")], |b| {
            let g = event_gateway(b, (3.0, 6.0));
            to_message_and_receive(b, g);
            g
        }),
        ("a gateway with nothing out where a start event is used", [id!("BR", "13"), id!("BR", "36")], |b| {
            let (s, g) = (b.start((1.5, 6.0)), b.gateway((4.0, 6.0)));
            b.flow(SEQUENCE, s, g);
            g
        }),
    ];
    for (page, rules, draw) in faults {
        let mut b = Bench::new();
        let at = draw(&mut b);
        assert_eq!(rules.map(|rule| b.raises(rule)), [vec![at], vec![at]], "{page}: {rules:?}");
    }
}

/// The glue between two shapes is seen from both, and a flow that joins them is none.
#[test]
fn a_shape_is_glued_with_the_one_it_is_glued_to_and_with_the_one_glued_to_it() {
    let mut b = Bench::new();
    let (t, i, other) = (b.task((4.0, 6.0)), b.event("Intermediate", "Timer", (4.0, 5.6)), b.task((8.0, 6.0)));
    b.attach(i, t);
    b.flow(SEQUENCE, t, other);
    assert_eq!([t, i, other].map(|id| b.found(id, &glued_with())), [vec![i], vec![t], vec![]]);
}

/// A gateway of the type `kind`, as its row holds it.
fn typed(b: &mut Bench, kind: &str, at: (f64, f64)) -> u32 {
    let id = b.gateway(at);
    b.set(id, "BpmnGatewayType", kind);
    id
}

/// An exclusive event gateway.
fn event_gateway(b: &mut Bench, at: (f64, f64)) -> u32 {
    let id = b.gateway(at);
    b.set(id, "BpmnExclusiveType", "Event");
    id
}

/// An exclusive data gateway that shows its X.
fn marked(b: &mut Bench, at: (f64, f64)) -> u32 {
    let id = b.gateway(at);
    b.set(id, "BpmnMarkerVisible", "true");
    id
}

/// A task of the type `kind`.
fn task_of(b: &mut Bench, kind: &str, at: (f64, f64)) -> u32 {
    let id = b.task(at);
    b.set(id, "BpmnTaskType", kind);
    id
}

/// A Receive task at (7, 6) with a catching Timer event attached to it.
fn receive_with_an_event(b: &mut Bench) -> u32 {
    let (t, i) = (task_of(b, "Receive", (7.0, 6.0)), b.event("Intermediate", "Timer", (7.0, 5.6)));
    b.attach(i, t);
    t
}

/// A sequence flow that is conditional.
fn conditional(b: &mut Bench, from: u32, to: u32) -> u32 {
    let id = b.flow(SEQUENCE, from, to);
    b.set(id, "BpmnConditionType", "Expression");
    id
}

/// A gateway of the type `kind` with a conditional flow out.
fn with_a_conditional_flow(b: &mut Bench, kind: &str) -> u32 {
    let (g, t) = (typed(b, kind, (3.0, 6.0)), b.task((7.0, 6.0)));
    conditional(b, g, t);
    g
}

/// Two catching events with these triggers, and a flow to each from `from`.
fn to_events(b: &mut Bench, from: u32, triggers: [&str; 2]) {
    for (trigger, y) in triggers.into_iter().zip([7.0, 5.0]) {
        let i = b.event("Intermediate", trigger, (7.0, y));
        b.flow(SEQUENCE, from, i);
    }
}

/// A catching Message event and a Receive task, and a flow to each from `from`.
fn to_message_and_receive(b: &mut Bench, from: u32) {
    let (i, t) = (b.event("Intermediate", "Message", (7.0, 7.0)), task_of(b, "Receive", (7.0, 5.0)));
    b.flow(SEQUENCE, from, i);
    b.flow(SEQUENCE, from, t);
}

/// The activity that `draw` draws, for compensation.
fn for_compensation(b: &mut Bench, draw: fn(&mut Bench) -> u32) -> u32 {
    let id = draw(b);
    b.set(id, "BpmnIsForCompensation", "true");
    id
}

/// An ad hoc expanded sub-process, 9 inches wide and 6 high, its middle at (5.5, 4).
fn ad_hoc(b: &mut Bench) -> u32 {
    let id = b.sub_process((5.5, 4.0), (9.0, 6.0), None);
    b.set(id, "BpmnAdHoc", "true");
    id
}

/// A task of the type `kind` in the pool P, and one with no type in the pool Q below it.
fn in_two_pools(b: &mut Bench, kind: &str) -> (u32, u32) {
    b.pool((5.5, 6.5));
    b.pool((5.5, 3.0));
    (task_of(b, kind, (5.5, 6.5)), b.task((5.5, 3.0)))
}

/// Gives a shape the user-defined cell that says of what version of a stencil it is.
fn of_version(b: &mut Bench, id: u32, version: &str) {
    b.run("sheet.add_row", json!({"id": id, "section": "User", "name": "visVersion"}));
    b.run("sheet.set_cell", json!({"id": id, "cell": "User.visVersion", "formula": version}));
}
