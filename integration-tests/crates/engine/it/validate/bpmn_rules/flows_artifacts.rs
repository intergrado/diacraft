//! The vectors of the rules about flows, associations, data and messages, the pages that a pool's edge and a flow with no ties make, and the rule about messages of a file.

use std::sync::Arc;

use diacraft_calc::{Budget, Evaluation, Expression, Value as Calc};
use diacraft_doc::{CellAddr, Owner, Rule, RuleSet, SheetRef, Validation};
use diacraft_engine::validate::rule_sets::bpmn::bpmn;
use diacraft_engine::validate::rule_sets::bpmn::words::{all_glued, data, depth_less_edges, in_pool, one_shape_at_both_ends, parents};
use diacraft_testkit_base::id;
use serde_json::{Value, json};

use super::bench::{ASSOCIATION, Bench, MESSAGE, PAGE, Pool, SEQUENCE, Vector, hold};
use super::words::nested;
use crate::draw::shapes::edit::id_of;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The name of the rule about messages, and a test of it that calls the function no page documents: its blanks and letter cases are its own.
const MESSAGE_RULE: &str = "FlowToFromMessages";
const FILE_TEST: &str = "and( AGGCOUNT(GluedShapes( 0 )) > 0 ,  AGGCOUNT(EndPointShapes(1)) < 1, STRSAME(\"a & b\",\"A & B\", TRUE) )";

// ---- the vectors ------------------------------------------------------------------------------------------------------------------------

pub(super) const VECTORS: &[Vector] = &[
    Vector {
        rule: id!("BR", "01"),
        page: "a data object linked to a data store, and a message linked to a data object",
        draw: |b| {
            let [one, two] = [7.0, 4.0].map(|y| b.shape("bpmn.data-object", (7.0, y)));
            let (store, m) = (b.shape("bpmn.data-store", (3.0, 7.0)), message(b, (3.0, 4.0)));
            vec![b.flow(ASSOCIATION, one, store), b.flow(ASSOCIATION, m, two)]
        },
    },
    Vector {
        rule: id!("BR", "01"),
        page: "a data object linked to a task, to itself and to nothing",
        draw: |b| {
            let (d, t) = (b.shape("bpmn.data-object", (3.0, 6.0)), b.task((7.0, 6.0)));
            b.flow(ASSOCIATION, d, t);
            b.flow(ASSOCIATION, d, d);
            b.flow(ASSOCIATION, d, (3.0, 3.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "03"),
        page: "a sequence flow from one pool to another",
        draw: |b| {
            let (_, [one, two]) = pools(b);
            vec![b.flow(SEQUENCE, one, two)]
        },
    },
    Vector {
        rule: id!("BR", "03"),
        page: "sequence flows in one lane and between two lanes of a pool",
        draw: |b| {
            let (pool, one, two) = lane_of_two(b);
            let other = in_a_second_lane(b, pool);
            b.flow(SEQUENCE, one, two);
            b.flow(SEQUENCE, two, other);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "03"),
        page: "a sequence flow from a pool to a task outside every pool, and one the other way",
        draw: |b| {
            let (_, one, two) = lane_of_two(b);
            let outside = b.task((5.5, 2.0));
            vec![b.flow(SEQUENCE, one, outside), b.flow(SEQUENCE, outside, two)]
        },
    },
    Vector {
        rule: id!("BR", "03"),
        page: "a sequence flow let go in a lane with both ends loose, and one between tasks of no pool",
        draw: |b| {
            b.pool((5.5, 6.5));
            b.shape("bpmn.sequence-flow", (5.5, 6.5));
            let (one, two) = (b.task((3.0, 2.0)), b.task((7.0, 2.0)));
            b.flow(SEQUENCE, one, two);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "03"),
        page: "a sequence flow from a task of a lane to a sub-process that stands in the lane",
        draw: |b| {
            let (x, _, beside) = sub_process_in_a_lane(b);
            joined(b, SEQUENCE, &whole(beside), &at_point(x, 7));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "03"),
        page: "three sequence flows of a task that was moved out of the pool",
        draw: |b| {
            let (pool, one, three) = lane_of_two(b);
            let two = b.task((5.4, 6.5));
            let other = in_a_second_lane(b, pool);
            let flows = [(one, two), (two, three), (two, other)].map(|(from, to)| b.flow(SEQUENCE, from, to));
            b.run("shape.move", json!({"ids": [two], "dx": 0.0, "dy": -5.0}));
            flows.to_vec()
        },
    },
    Vector {
        rule: id!("BR", "04"),
        page: "message flows in one lane and between two lanes of a pool",
        draw: |b| {
            let (pool, one, two) = lane_of_two(b);
            let other = in_a_second_lane(b, pool);
            vec![b.flow(MESSAGE, one, two), b.flow(MESSAGE, two, other)]
        },
    },
    Vector {
        rule: id!("BR", "04"),
        page: "a message flow let go in a lane with both ends loose",
        draw: |b| {
            b.pool((5.5, 6.5));
            vec![b.shape("bpmn.message-flow", (5.5, 6.5))]
        },
    },
    Vector {
        rule: id!("BR", "04"),
        page: "a message flow from one pool to another, and a sequence flow in a lane",
        draw: |b| {
            let (_, [one, two]) = pools(b);
            let beside = b.task((8.0, 6.5));
            b.flow(MESSAGE, one, two);
            b.flow(SEQUENCE, one, beside);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "12"),
        page: "sequence flows into a sub-process and out of it",
        draw: |b| {
            let t = b.task((1.2, 7.5));
            b.sub_process((5.5, 4.0), (6.0, 3.0), None);
            let (one, two) = (b.task((4.0, 4.0)), b.task((7.0, 4.0)));
            vec![b.flow(SEQUENCE, t, one), b.flow(SEQUENCE, two, t)]
        },
    },
    Vector {
        rule: id!("BR", "12"),
        page: "sequence flows in a sub-process, to an event on its edge and to the sub-process itself, and one let go in it",
        draw: |b| {
            let t = b.task((1.2, 7.5));
            let x = b.sub_process((5.5, 4.0), (6.0, 3.0), None);
            let (one, two) = (b.task((4.0, 4.0)), b.task((7.0, 4.0)));
            let edge = b.event("Intermediate", "Timer", (5.5, 5.5));
            b.on_edge(edge, x, "top");
            b.flow(SEQUENCE, one, two);
            b.flow(SEQUENCE, t, edge);
            joined(b, SEQUENCE, &whole(t), &at_point(x, 1));
            b.shape("bpmn.sequence-flow", (5.5, 3.2));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "12"),
        page: "a sequence flow out of a sub-process that stands in a lane",
        draw: |b| {
            let (_, [_, two], beside) = sub_process_in_a_lane(b);
            vec![b.flow(SEQUENCE, two, beside)]
        },
    },
    Vector {
        rule: id!("BR", "12"),
        page: "in a lane, a sequence flow in a sub-process and one to the sub-process itself",
        draw: |b| {
            let (x, [one, two], beside) = sub_process_in_a_lane(b);
            b.flow(SEQUENCE, one, two);
            joined(b, SEQUENCE, &whole(beside), &at_point(x, 7));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "12"),
        page: "sequence flows from each of four depths to the next: the one from the third to the fourth is not looked at",
        draw: |b| {
            let (_, at) = at_each_depth(b, 4);
            let flows = [0, 1, 2, 3].map(|depth| b.flow(SEQUENCE, at[depth], at[depth + 1]));
            flows[..3].to_vec()
        },
    },
    Vector {
        rule: id!("BR", "12"),
        page: "in a sub-process, a sequence flow to an event on the edge of one inside it",
        draw: |b| {
            let (round, at) = at_each_depth(b, 2);
            let edge = b.event("Intermediate", "Timer", (5.5, 7.6));
            b.on_edge(edge, round[1], "top");
            b.flow(SEQUENCE, at[1], edge);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "12"),
        page: "sequence flows let go one deep and two deep, then glued by the begin to an event of the page",
        draw: |b| {
            let (_, at) = at_each_depth(b, 2);
            let [_, deeper] = [7.9, 4.4].map(|y| {
                let id = b.shape("bpmn.sequence-flow", (5.5, y));
                glue(b, id, "begin", &whole(at[0]));
                id
            });
            vec![deeper]
        },
    },
    Vector {
        rule: id!("BR", "41"),
        page: "a data object alone, and a data store that only a sequence flow is glued to",
        draw: |b| {
            let (object, store) = (b.shape("bpmn.data-object", (3.0, 6.0)), b.shape("bpmn.data-store", (3.0, 3.0)));
            let t = b.task((7.0, 3.0));
            b.flow(SEQUENCE, t, store);
            vec![object, store]
        },
    },
    Vector {
        rule: id!("BR", "41"),
        page: "a data object linked to a task, and a task linked to a data store",
        draw: |b| {
            let (object, store) = (b.shape("bpmn.data-object", (3.0, 6.0)), b.shape("bpmn.data-store", (3.0, 3.0)));
            let t = b.task((7.0, 4.5));
            b.flow(ASSOCIATION, object, t);
            b.flow(ASSOCIATION, t, store);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "42"),
        page: "an association between two tasks, and one with both ends loose",
        draw: |b| {
            let (one, two) = pair(b);
            vec![b.flow(ASSOCIATION, one, two), b.flow(ASSOCIATION, (3.0, 3.0), (7.0, 3.0))]
        },
    },
    Vector {
        rule: id!("BR", "42"),
        page: "a compensation event linked to a task that is for compensation, both ways round",
        draw: |b| {
            let (event, t) = compensation(b, true);
            b.flow(ASSOCIATION, event, t);
            b.flow(ASSOCIATION, t, event);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "42"),
        page: "a compensation event linked to a task that is not for compensation",
        draw: |b| {
            let (event, t) = compensation(b, false);
            vec![b.flow(ASSOCIATION, event, t)]
        },
    },
    Vector {
        rule: id!("BR", "42"),
        page: "a task that is for compensation linked to a task and to an event with another trigger",
        draw: |b| {
            let (_, t) = compensation(b, true);
            let (other, timer) = (b.task((3.0, 3.0)), b.event("Intermediate", "Timer", (7.0, 3.0)));
            vec![b.flow(ASSOCIATION, other, t), b.flow(ASSOCIATION, timer, t)]
        },
    },
    Vector {
        rule: id!("BR", "42"),
        page: "a task linked to a note, a data object, a data store and a message",
        draw: |b| {
            let t = b.task((3.0, 4.5));
            for (master, y) in [("text-annotation", 7.5), ("data-object", 6.0), ("data-store", 4.0), ("message", 2.0)] {
                let other = b.shape(&format!("bpmn.{master}"), (7.0, y));
                b.flow(ASSOCIATION, t, other);
            }
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "44"),
        page: "a sequence flow and a message flow with both ends on one task",
        draw: |b| {
            let t = b.task((5.5, 5.0));
            vec![b.flow(SEQUENCE, t, t), b.flow(MESSAGE, t, t)]
        },
    },
    Vector {
        rule: id!("BR", "44"),
        page: "flows between two tasks, loose flows, and an association with both ends on one task",
        draw: |b| {
            let (one, two) = pair(b);
            b.flow(SEQUENCE, one, two);
            b.flow(MESSAGE, two, one);
            b.flow(SEQUENCE, one, (3.0, 3.0));
            b.flow(SEQUENCE, (5.0, 3.0), (7.0, 3.0));
            b.flow(ASSOCIATION, one, one);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "45"),
        page: "a sequence flow with its end loose",
        draw: |b| {
            let t = b.task((3.0, 6.0));
            vec![b.flow(SEQUENCE, t, (7.0, 6.0))]
        },
    },
    Vector {
        rule: id!("BR", "45"),
        page: "a message flow with its begin loose",
        draw: |b| {
            let t = b.task((7.0, 6.0));
            vec![b.flow(MESSAGE, (3.0, 6.0), t)]
        },
    },
    Vector {
        rule: id!("BR", "45"),
        page: "a sequence flow glued at both ends, and an association with both loose",
        draw: |b| {
            let (one, two) = pair(b);
            b.flow(SEQUENCE, one, two);
            b.flow(ASSOCIATION, (3.0, 3.0), (7.0, 3.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "46"),
        page: "associations with an end loose, and one from a message to the middle of a message flow",
        draw: |b| {
            let (_, [one, two]) = pools(b);
            let flow = b.flow(MESSAGE, one, two);
            let m = message(b, (8.0, 4.7));
            let on_flow = joined(b, ASSOCIATION, &whole(m), &whole(flow));
            vec![b.flow(ASSOCIATION, one, (9.8, 7.8)), b.flow(ASSOCIATION, (9.8, 1.0), two), on_flow]
        },
    },
    Vector {
        rule: id!("BR", "46"),
        page: "an association glued at both ends, and a sequence flow with an end loose",
        draw: |b| {
            let (one, two) = pair(b);
            b.flow(ASSOCIATION, one, two);
            b.flow(SEQUENCE, one, (3.0, 3.0));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "47"),
        page: "a sequence flow from a task to each shape that takes no part in a flow",
        draw: |b| {
            let t = b.task((1.2, 7.5));
            let each = outside_the_flow(b);
            each.map(|(id, place)| {
                joined(b, SEQUENCE, &whole(t), &place);
                id
            })
            .to_vec()
        },
    },
    Vector {
        rule: id!("BR", "47"),
        page: "a data object with a sequence flow going out, and a task with one",
        draw: |b| {
            let (d, t) = (b.shape("bpmn.data-object", (3.0, 6.0)), b.task((7.0, 6.0)));
            b.flow(SEQUENCE, d, t);
            vec![d]
        },
    },
    Vector {
        rule: id!("BR", "47"),
        page: "data objects with an association, with what the Connector tool draws, with a plain connector and with a drawn line",
        draw: |b| {
            let t = b.task((3.0, 4.5));
            let [linked, tool, plain, line] = [7.5, 5.7, 3.9, 2.1].map(|y| b.shape("bpmn.data-object", (7.0, y)));
            b.flow(ASSOCIATION, linked, t);
            let drawn = b.run("connector.add", json!({"from": whole(t), "to": whole(tool), "context": "tool"}));
            assert_eq!(drawn["flow"], "association", "{drawn}");
            b.run("connector.add", json!({"from": whole(t), "to": whole(plain)}));
            let ends = json!({"tool": "line", "points": [[3.5, 4.5], [6.75, 2.1]], "begin": at_point(t, 7), "end": at_point(line, 0)});
            let drawn = b.run("shape.draw", ends);
            assert!(!drawn["begin"].is_null() && !drawn["end"].is_null(), "the line is glued at both ends: {drawn}");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "48"),
        page: "a message flow from a gateway to a task of another pool",
        draw: |b| {
            let (_, [_, t]) = pools(b);
            let g = b.gateway((8.0, 6.5));
            b.flow(MESSAGE, g, t);
            vec![g]
        },
    },
    Vector {
        rule: id!("BR", "48"),
        page: "a message flow from a task to each shape that takes no part in a flow: a pool and a message are none of the rule's",
        draw: |b| {
            let t = b.task((1.2, 7.5));
            let each = outside_the_flow(b);
            for (_, place) in &each {
                joined(b, MESSAGE, &whole(t), place);
            }
            each[..5].iter().map(|(id, _)| *id).collect()
        },
    },
    Vector {
        rule: id!("BR", "48"),
        page: "a message flow from a task to a task of another pool, and a gateway with a sequence flow",
        draw: |b| {
            let (_, [one, two]) = pools(b);
            let g = b.gateway((8.0, 6.5));
            b.flow(MESSAGE, one, two);
            b.flow(SEQUENCE, one, g);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "60"),
        page: "a conditional flow out of a start, an intermediate and an end event",
        draw: |b| {
            let t = b.task((7.0, 4.5));
            let events = [("Start", 7.0), ("Intermediate", 4.5), ("End", 2.0)].map(|(kind, y)| b.event(kind, "None", (3.0, y)));
            for event in events {
                conditional(b, event, t);
            }
            events.to_vec()
        },
    },
    Vector {
        rule: id!("BR", "60"),
        page: "a plain flow out of an event, and a conditional flow from a task into an event",
        draw: |b| {
            let (s, t, e) = (b.start((2.0, 6.0)), b.task((5.0, 6.0)), b.end((8.0, 6.0)));
            b.flow(SEQUENCE, s, t);
            conditional(b, t, e);
            vec![]
        },
    },
    Vector { rule: id!("BR", "72"), page: "a message alone", draw: |b| vec![message(b, (3.0, 6.0))] },
    Vector {
        rule: id!("BR", "72"),
        page: "a task linked to a message",
        draw: |b| {
            let (t, m) = (b.task((3.0, 6.0)), message(b, (7.0, 6.0)));
            b.flow(ASSOCIATION, t, m);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "72"),
        page: "a message linked to a task",
        draw: |b| {
            let (t, m) = (b.task((3.0, 6.0)), message(b, (7.0, 6.0)));
            b.flow(ASSOCIATION, m, t);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "72"),
        page: "a message flow that ends on a message",
        draw: |b| {
            let (t, m) = (b.task((3.0, 6.0)), message(b, (7.0, 6.0)));
            b.flow(MESSAGE, t, m);
            vec![m]
        },
    },
    Vector {
        rule: id!("BR", "72"),
        page: "a message flow that begins on a message",
        draw: |b| {
            let (t, m) = (b.task((3.0, 6.0)), message(b, (7.0, 6.0)));
            b.flow(MESSAGE, m, t);
            vec![m]
        },
    },
    Vector {
        rule: id!("BR", "72"),
        page: "a plain connector from a task to a message",
        draw: |b| {
            let (t, m) = (b.task((3.0, 6.0)), message(b, (7.0, 6.0)));
            b.run("connector.add", json!({"from": whole(t), "to": whole(m)}));
            vec![m]
        },
    },
    Vector {
        rule: id!("BR", "72"),
        page: "what the Connector tool draws from a task to a message",
        draw: |b| {
            let (t, m) = (b.task((3.0, 6.0)), message(b, (7.0, 6.0)));
            let drawn = b.run("connector.add", json!({"from": whole(t), "to": whole(m), "context": "tool"}));
            assert_eq!(drawn["flow"], "association", "{drawn}");
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "72"),
        page: "a sequence flow from a task to a message",
        draw: |b| {
            let (t, m) = (b.task((3.0, 6.0)), message(b, (7.0, 6.0)));
            b.flow(SEQUENCE, t, m);
            vec![m]
        },
    },
    Vector {
        rule: id!("BR", "72"),
        page: "a message linked to the middle of a message flow between two pools",
        draw: |b| {
            let (_, [one, two]) = pools(b);
            let flow = b.flow(MESSAGE, one, two);
            let m = message(b, (8.0, 4.7));
            joined(b, ASSOCIATION, &whole(m), &whole(flow));
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "72"),
        page: "a message linked to a task, with a sequence flow from another",
        draw: |b| {
            let (one, two) = pair(b);
            let m = message(b, (5.0, 3.0));
            b.flow(ASSOCIATION, one, m);
            b.flow(SEQUENCE, two, m);
            vec![m]
        },
    },
];

/// The vectors of the rule about messages in which a message is glued by its pin: such a glue is in the drawing once a file of it is opened.
const PINNED: &[Vector] = &[
    Vector {
        rule: id!("BR", "72"),
        page: "a message on the middle of a message flow between two pools, glued there by its pin",
        draw: |b| {
            let (_, [one, two]) = pools(b);
            let flow = b.flow(MESSAGE, one, two);
            let m = message(b, (8.0, 4.7));
            pin(b, m, flow, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("BR", "72"),
        page: "a message glued by its pin to the bottom of a task, and linked to another task",
        draw: |b| {
            let (one, two) = pair(b);
            let m = message(b, (3.0, 3.0));
            pin(b, m, one, 11);
            b.flow(ASSOCIATION, two, m);
            vec![m]
        },
    },
];

#[test]
fn the_rules_about_flows_and_artifacts_hold_on_their_vectors() {
    hold(VECTORS);
}

// ---- pages of their own -----------------------------------------------------------------------------------------------------------------

#[test]
fn a_message_flow_from_the_edge_of_a_pool_to_another_pool_and_to_a_task_in_it_raises_nothing() {
    let mut b = Bench::new();
    let ([p, q], [own, t]) = pools(&mut b);
    let mut flows: Vec<u32> = Vec::new();
    for to in [at_point(q.frame, 3), whole(t)] {
        let drawn = b.run("connector.add", json!({"from": at_point(p.frame, 20), "to": to, "context": "tool"}));
        assert_eq!(drawn["flow"], "message", "{drawn}");
        flows.push(id_of(&drawn));
    }
    // A frame is not among what it holds, so a flow from it to a task of its own is in no pool either.
    flows.push(joined(&mut b, MESSAGE, &at_point(p.frame, 20), &whole(own)));
    for flow in flows {
        assert_eq!(b.found(flow, &parents("TRUE")), Vec::<u32>::new(), "a flow that is glued to a pool's edge is in no container");
    }
    for rule in [id!("BR", "03"), id!("BR", "04"), id!("BR", "12"), id!("BR", "44"), id!("BR", "45"), id!("BR", "47"), id!("BR", "48")] {
        assert_eq!(b.raises(rule), Vec::<u32>::new(), "{rule}");
    }
}

/// The rules about pools read the flow's own ties, and no rule works out where a flow without ties would be.
#[test]
fn a_flow_with_no_ties_is_in_no_pool_whatever_holds_its_ends() {
    let mut b = Bench::new();
    let (_, one, two) = lane_of_two(&mut b);
    let (sequence, sent) = (b.flow(SEQUENCE, one, two), b.flow(MESSAGE, one, two));
    assert_eq!((b.raises(id!("BR", "03")), b.raises(id!("BR", "04"))), (vec![], vec![sent]), "with their ties both are in the pool");
    let mut drawing = b.drawing();
    for id in [sequence, sent] {
        let at = SheetRef::Shape(drawing.find_shape(Owner::Page(PAGE), id).unwrap());
        assert!(drawing.counted_mut(&at).unwrap().remove_cell(&CellAddr::direct("Relationships")).is_some(), "the flow {id} had ties");
    }
    let raised = |id: u32, place: u32| {
        let rule = bpmn().rules.into_iter().find(|rule| rule.id == place).unwrap();
        let at = SheetRef::Shape(drawing.find_shape(Owner::Page(PAGE), id).unwrap());
        let [applies, passes] = [&rule.filter, &rule.test]
            .map(|text| matches!(Evaluation::new(&drawing, Budget::default()).evaluate(&at, &Expression::parse(text)), Calc::Bool(true)));
        applies && !passes
    };
    assert_eq!((raised(sequence, 3), raised(sent, 4)), (true, false));
}

// ---- the rule about messages of a file --------------------------------------------------------------------------------------------------

/// The set of a file that has the one rule about messages.
fn set_of_a_file() -> RuleSet {
    let rule = Rule {
        id: 72,
        name_u: Arc::from(MESSAGE_RULE),
        category: Arc::from("Mine"),
        description: Arc::from("What the file says of messages"),
        filter: Arc::from("HasCategory( \"Message\" )"),
        test: Arc::from(FILE_TEST),
        ..Rule::default()
    };
    RuleSet { name_u: Arc::from("BPMN 2.0"), enabled: true, hidden: Some(false), rules: vec![rule], ..RuleSet::default() }
}

/// The page of `b` as a `.vsdx` file that holds the set `set`.
fn filed(b: &Bench, set: RuleSet) -> Vec<u8> {
    let mut drawing = b.drawing();
    drawing.validation = Arc::new(Validation { rule_sets: vec![Arc::new(RuleSet { id: 1, ..set })], ..Validation::default() });
    diacraft_vsdx::write(&drawing, None).unwrap()
}

/// The rule about messages as the file `bytes` holds it, from its first sign to its last.
fn rule_text(bytes: &[u8]) -> String {
    let parts = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let xml = String::from_utf8(parts.part("/visio/validation.xml").unwrap().to_vec()).unwrap();
    let start = xml.find("<Rule ID=\"72\"").unwrap_or_else(|| panic!("the file holds no rule 72: {xml}"));
    let end = start + xml[start..].find("</Rule>").unwrap();
    xml[start..end].to_owned()
}

/// Opens the file `name` of `dir`, checks the drawing and saves it as `saved`: the shapes that the rule about messages raises an issue on, in ascending order.
fn reported(dir: &Dir, name: &str, saved: &str) -> Vec<u32> {
    let mut s = opened(&dir.path(name));
    let checked = run(&mut s, "process.check_diagram", json!({}));
    assert_eq!((&checked["imported"], &checked["notes"]), (&json!(false), &json!([])), "every rule of the file's set is run: {checked}");
    let told = run(&mut s, "process.issues", json!({}));
    let of_messages = told["issues"].as_array().unwrap().iter().filter(|issue| issue["name_u"] == MESSAGE_RULE);
    let mut on: Vec<u32> = of_messages.map(|issue| u32::try_from(issue["shape"].as_u64().unwrap()).unwrap()).collect();
    on.sort_unstable();
    run(&mut s, "file.save_as", json!({"path": dir.path(saved)}));
    on
}

/// A file's own rule about messages and DiaCraft's raise the same issues on every case, before a save and after it, and a save leaves the text of the file's rule as it is.
#[test]
fn a_files_own_rule_about_messages_gives_the_results_of_diacrafts_and_keeps_its_text() {
    let mut wrong: Vec<String> = Vec::new();
    for vector in VECTORS.iter().filter(|vector| vector.rule == id!("BR", "72")).chain(PINNED) {
        let mut b = Bench::new();
        let want = (vector.draw)(&mut b);
        for (whose, set) in [("the file's", set_of_a_file()), ("DiaCraft's", bpmn())] {
            let (dir, bytes) = (Dir::new(), filed(&b, set));
            dir.write("made.vsdx", &bytes);
            let got = [reported(&dir, "made.vsdx", "saved.vsdx"), reported(&dir, "saved.vsdx", "again.vsdx")];
            if got != [want.clone(), want.clone()] {
                wrong.push(format!("{}, by {whose} rule: {got:?} and not {want:?}", vector.page));
            }
            let held = rule_text(&bytes);
            assert_eq!(held.contains("EndPointShapes(1)) &lt; 1"), whose == "the file's", "{held}");
            for name in ["saved.vsdx", "again.vsdx"] {
                assert_eq!(rule_text(&dir.read(name)), held, "{}, {name}", vector.page);
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ---- the words these rules are written with ---------------------------------------------------------------------------------------------

#[test]
fn a_flow_has_one_shape_at_both_ends_only_when_both_are_glued_to_it() {
    let mut b = Bench::new();
    let (one, two) = pair(&mut b);
    let flows = [b.flow(SEQUENCE, one, one), b.flow(SEQUENCE, one, two), b.flow(SEQUENCE, one, (3.0, 3.0)), b.flow(SEQUENCE, (5.0, 3.0), (7.0, 3.0))];
    assert_eq!(flows.map(|id| b.is(id, &one_shape_at_both_ends())), [true, false, false, false]);
}

#[test]
fn a_depth_less_the_edges_is_that_of_what_is_round_the_sub_process() {
    let mut b = Bench::new();
    let (round, at) = at_each_depth(&mut b, 2);
    let edges = [(0.8, 8.2), (5.5, 7.6)].map(|place| b.event("Intermediate", "Timer", place));
    for (edge, x) in edges.into_iter().zip(round) {
        b.on_edge(edge, x, "top");
    }
    assert_eq!([at[0], at[1], at[2]].map(|id| b.number(id, &depth_less_edges())), [0.0, 1.0, 2.0]);
    assert_eq!(edges.map(|id| b.number(id, &depth_less_edges())), [0.0, 1.0], "an event on an edge is as deep as the sub-process");
}

#[test]
fn a_data_object_and_a_data_store_are_data() {
    let mut b = Bench::new();
    let made = ["data-object", "data-store", "message", "task"].map(|master| b.shape(&format!("bpmn.{master}"), (3.0, 6.0)));
    assert_eq!(made.map(|id| b.is(id, &data())), [true, true, false, false]);
}

#[test]
fn every_connector_glued_to_a_shape_is_found_whatever_its_kind_and_its_direction() {
    let mut b = Bench::new();
    let (one, two) = pair(&mut b);
    let mut made = vec![b.flow(SEQUENCE, one, two), b.flow(MESSAGE, two, one), b.flow(ASSOCIATION, one, one)];
    made.push(id_of(&b.run("connector.add", json!({"from": whole(one), "to": whole(two)}))));
    assert_eq!(b.found(one, &all_glued()), made);
    assert_eq!(b.found(two, &all_glued()), [made[0], made[1], made[3]]);
}

// ---- places a flow is glued to ----------------------------------------------------------------------------------------------------------

/// The whole of a shape. For a flow it is the connection point the flow has, which is at its middle.
fn whole(id: u32) -> Value {
    json!({"id": id})
}

/// The connection point `point` of a shape, from 0.
fn at_point(id: u32, point: u32) -> Value {
    json!({"id": id, "point": point})
}

/// A connection point given to a shape that has none and takes glue at its points only: at its middle.
fn at_new_point(b: &mut Bench, id: u32) -> Value {
    let told = b.run("sheet.sections", json!({"id": id}));
    let has_none = told["can_add"].as_array().unwrap().iter().any(|section| section["label"] == "Connection Points");
    b.run(if has_none { "sheet.add_section" } else { "sheet.add_row" }, json!({"id": id, "section": "Connections"}));
    for (cell, formula) in [("Connections.X1", "Width*0.5"), ("Connections.Y1", "Height*0.5")] {
        b.run("sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
    }
    at_point(id, 0)
}

fn glue(b: &mut Bench, flow: u32, end: &str, target: &Value) {
    b.run("connector.reconnect", json!({"id": flow, "end": end, "target": target}));
}

/// A flow of the kind `kind` between two places of shapes, drawn as an association and then given its kind.
fn joined(b: &mut Bench, kind: &str, from: &Value, to: &Value) -> u32 {
    let id = b.flow(ASSOCIATION, (9.2, 0.2), (10.2, 0.2));
    glue(b, id, "begin", from);
    glue(b, id, "end", to);
    b.set(id, "BpmnConnectingObjectType", kind);
    id
}

/// Glues the middle of the shape `id` to the connection point `row` of `target`, from 1, by its pin. The record of that glue is made when the drawing is opened from a file.
fn pin(b: &mut Bench, id: u32, target: u32, row: u32) {
    for (cell, axis) in [("PinX", "PNTX"), ("PinY", "PNTY")] {
        let point = format!("PNT(Sheet.{target}!Connections.X{row},Sheet.{target}!Connections.Y{row})");
        let formula = format!("{axis}(LOCTOPAR({point},Sheet.{target}!EventXFMod,EventXFMod))+0DL");
        b.run("sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
    }
}

// ---- pages ------------------------------------------------------------------------------------------------------------------------------

/// Two tasks side by side.
fn pair(b: &mut Bench) -> (u32, u32) {
    (b.task((3.0, 6.0)), b.task((7.0, 6.0)))
}

/// Two pools, one over the other, and a task in the lane of each.
fn pools(b: &mut Bench) -> ([Pool; 2], [u32; 2]) {
    let made = [6.5, 3.0].map(|y| b.pool((5.5, y)));
    (made, [6.5, 3.0].map(|y| b.task((5.5, y))))
}

/// A pool, and two tasks in its lane.
fn lane_of_two(b: &mut Bench) -> (Pool, u32, u32) {
    (b.pool((5.5, 6.5)), b.task((3.6, 6.5)), b.task((7.2, 6.5)))
}

/// A task in a second lane of `pool`.
fn in_a_second_lane(b: &mut Bench, pool: Pool) -> u32 {
    let lane = id_of(&b.run("swimlane.insert", json!({"lane": pool.lane})));
    let at = middle(b, lane);
    b.task(at)
}

/// The middle of a shape that is not turned, in inches.
fn middle(b: &Bench, id: u32) -> (f64, f64) {
    (b.number(id, "PinX-LocPinX+Width*0.5"), b.number(id, "PinY-LocPinY+Height*0.5"))
}

/// Expanded sub-processes one inside the other, `levels` deep, and an event at each depth: the first at the page's top level.
fn at_each_depth(b: &mut Bench, levels: usize) -> (Vec<u32>, Vec<u32>) {
    let round = nested(b, levels);
    let places = [(0.6, 0.3), (0.75, 4.4), (1.6, 4.4), (2.7, 4.4), (5.5, 4.4)];
    (round, places.into_iter().take(levels + 1).map(|at| b.event("Intermediate", "None", at)).collect())
}

/// A lane that holds an expanded sub-process: the sub-process, two tasks in it, and a task of the lane beside it.
fn sub_process_in_a_lane(b: &mut Bench) -> (u32, [u32; 2], u32) {
    let pool = b.pool((5.5, 6.0));
    b.run("swimlane.resize", json!({"id": pool.lane, "size": 3.5}));
    let x = b.sub_process((30.0, -10.0), (3.6, 2.6), None);
    let (lane, from) = (middle(b, pool.lane), middle(b, x));
    b.run("shape.move", json!({"ids": [x], "dx": lane.0 - 1.2 - from.0, "dy": lane.1 - from.1}));
    let at = middle(b, x);
    let inside = [-0.9, 0.9].map(|dx| b.task((at.0 + dx, at.1)));
    let beside = b.task((at.0 + 3.6, at.1));
    assert!(b.is(x, &in_pool()) && b.is(beside, &in_pool()), "the sub-process and the task beside it are in the lane");
    (x, inside, beside)
}

/// The shapes that take no part in a flow, and where a flow is glued to each: a note, a data object, a data store, a group, a lane, a pool's frame and a message.
fn outside_the_flow(b: &mut Bench) -> [(u32, Value); 7] {
    let [note, object, store, message] = [("text-annotation", 3.5), ("data-object", 5.2), ("data-store", 6.9), ("message", 8.8)]
        .map(|(master, x)| b.shape(&format!("bpmn.{master}"), (x, 7.5)));
    let group = b.shape("bpmn.group", (3.0, 5.0));
    b.run("shape.size", json!({"ids": [group], "width": 3.0, "height": 2.0}));
    let pool = b.pool((5.5, 2.0));
    let (of_group, of_lane) = (at_new_point(b, group), at_new_point(b, pool.lane));
    [
        (note, whole(note)),
        (object, whole(object)),
        (store, whole(store)),
        (group, of_group),
        (pool.lane, of_lane),
        (pool.frame, at_point(pool.frame, 3)),
        (message, whole(message)),
    ]
}

/// A sequence flow with a condition.
fn conditional(b: &mut Bench, from: u32, to: u32) -> u32 {
    let id = b.flow(SEQUENCE, from, to);
    b.set(id, "BpmnConditionType", "Expression");
    id
}

/// An event with the trigger Compensation, and a task that is for compensation or is not.
fn compensation(b: &mut Bench, is_for: bool) -> (u32, u32) {
    let (event, t) = (b.event("Intermediate", "Compensation", (3.0, 6.0)), b.task((7.0, 6.0)));
    if is_for {
        b.set(t, "BpmnIsForCompensation", "true");
    }
    (event, t)
}

fn message(b: &mut Bench, at: (f64, f64)) -> u32 {
    b.shape("bpmn.message", at)
}
