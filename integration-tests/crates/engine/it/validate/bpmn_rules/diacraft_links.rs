//! The expression rules of the DiaCraft BPMN Rule Set (section E): each on drawn pages, the templates and the files.

use std::sync::Arc;

use diacraft_doc::{Document, RuleSet, Validation};
use diacraft_engine::Session;
use diacraft_engine::validate::rule_sets::diacraft_bpmn;
use diacraft_engine::validate::{self, MAX_CHECK_STEPS, Runs, how_it_runs};
use diacraft_testkit_base::id;
use serde_json::json;

use super::bench::{ASSOCIATION, Bench, SEQUENCE, Vector, hold_by};
use super::steps;
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The set's rules, in order: number, name, category and words. Those of [`EXPRESSIONS`] are expressions, and code serves the others.
const RULES: &[(u32, &str, &str, &str)] = &[
    (1, "BoundaryEventNotAllowed", "Intermediate Events", "This kind of event cannot be attached to this activity."),
    (2, "CompensationWithoutAssociation", "Intermediate Events", "This compensation event is not linked to a compensation activity."),
    (3, "PageWithoutName", "Diagram", "This page has no name."),
    (4, "DuplicatePageName", "Diagram", "Another page has this page's name."),
    (5, "DuplicateFlow", "Sequence Flow, Message Flow", "Another flow of this kind joins the same two shapes."),
    (6, "DuplicateLaneName", "Pools and Lanes", "Another lane of this pool has the same name."),
    (7, "DuplicatePhaseName", "Pools and Lanes", "Another phase of this pool has the same name."),
    (8, "LinkEventWithoutName", "Intermediate Events", "This link event has no name."),
    (9, "ExpandedEventSubProcessFlow", "Sequence Flow, Sub-Process", "A sequence flow touches this event sub-process."),
    (10, "LinkCatchWithIncomingFlow", "Intermediate Events", "A sequence flow leads into this catching link event."),
    (11, "LinkThrowWithOutgoingFlow", "Intermediate Events", "A sequence flow leaves this throwing link event."),
    (12, "DuplicateLinkCatch", "Intermediate Events", "Another catching link event of this process has the same name."),
    (13, "LinkCatchWithoutThrow", "Intermediate Events", "No throwing link event of this process has this event's name."),
    (14, "LinkThrowWithoutCatch", "Intermediate Events", "No catching link event of this process has this event's name."),
    (15, "MixedGateway", "Gateways", "This gateway both merges and splits the flow."),
    (16, "SeveralNoneStartEvents", "Start Events", "This process has more than one start event with no trigger."),
    (17, "DuplicatePoolName", "Pools and Lanes", "Another pool of this drawing has the same name."),
    (18, "DuplicateElementName", "Names", "Another element of this process has the same name."),
    (19, "ElementNotAllowedHere", "Sub-Process", "This element cannot stand here."),
    (20, "SubProcessWithoutPage", "Sub-Process", "This sub-process leads to no page."),
    (21, "EventGatewayTarget", "Gateways", "This flow from an event-based gateway leads to an element that cannot wait for an event."),
    (22, "CompensationStartOutsideEventSubProcess", "Start Events", "This compensation start event is not in an event sub-process."),
];

/// The rules of the set that are expressions.
const EXPRESSIONS: &[u32] = &[2, 8, 9, 10, 11, 15, 21, 22];

const VECTORS: &[Vector] = &[
    Vector { rule: id!("DB", "02"), page: "a compensation event attached to T, with no association", draw: |b| vec![attached_to_a_task(b)] },
    Vector {
        rule: id!("DB", "02"),
        page: "an association from the attached event to a task for compensation",
        draw: |b| {
            let i = attached_to_a_task(b);
            let t = compensating_task(b, (3.0, 3.0));
            b.flow(ASSOCIATION, i, t);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "02"),
        page: "an association from a task for compensation to the attached event",
        draw: |b| {
            let i = attached_to_a_task(b);
            let t = compensating_task(b, (3.0, 3.0));
            b.flow(ASSOCIATION, t, i);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "02"),
        page: "an association from the attached event to a task that is not for compensation",
        draw: |b| {
            let i = attached_to_a_task(b);
            let t = b.task((3.0, 3.0));
            b.flow(ASSOCIATION, i, t);
            vec![i]
        },
    },
    Vector {
        rule: id!("DB", "02"),
        page: "a free compensation event and an attached message event",
        draw: |b| {
            b.event("Intermediate", "Compensation", (7.0, 6.0));
            let t = b.task((3.0, 6.0));
            let i = b.event("Intermediate", "Message", (3.0, 5.6));
            b.on_edge(i, t, "bottom");
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "02"),
        page: "the attached event and the task for compensation in one pool",
        draw: |b| {
            b.pool((5.5, 6.5));
            let i = attached_in_the_pool(b);
            let t = compensating_task(b, (7.0, 6.5));
            b.flow(ASSOCIATION, i, t);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "02"),
        page: "the task for compensation in another pool",
        draw: |b| {
            b.pool((5.5, 6.5));
            b.pool((5.5, 3.0));
            let i = attached_in_the_pool(b);
            let t = compensating_task(b, (7.0, 3.0));
            b.flow(ASSOCIATION, i, t);
            vec![i]
        },
    },
    Vector {
        rule: id!("DB", "02"),
        page: "the task for compensation outside every pool",
        draw: |b| {
            b.pool((5.5, 6.5));
            let i = attached_in_the_pool(b);
            let t = compensating_task(b, (7.0, 2.0));
            b.flow(ASSOCIATION, i, t);
            vec![i]
        },
    },
    Vector {
        rule: id!("DB", "02"),
        page: "an event on the edge of an expanded sub-process, the task for compensation outside it",
        draw: |b| {
            let i = on_the_edge_of_a_sub_process(b);
            let t = compensating_task(b, (8.5, 3.0));
            b.flow(ASSOCIATION, i, t);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "02"),
        page: "an event on the edge of an expanded sub-process, the task for compensation inside it",
        draw: |b| {
            let i = on_the_edge_of_a_sub_process(b);
            let t = compensating_task(b, (3.5, 4.5));
            b.flow(ASSOCIATION, i, t);
            vec![i]
        },
    },
    Vector {
        rule: id!("DB", "02"),
        page: "an event attached to a task of a sub-process, the task for compensation in the same sub-process",
        draw: |b| {
            let i = attached_in_a_sub_process(b);
            let t = compensating_task(b, (7.5, 4.0));
            b.flow(ASSOCIATION, i, t);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "02"),
        page: "an event attached to a task of a sub-process, the task for compensation outside it",
        draw: |b| {
            let i = attached_in_a_sub_process(b);
            let t = compensating_task(b, (10.2, 4.0));
            b.flow(ASSOCIATION, i, t);
            vec![i]
        },
    },
    Vector {
        rule: id!("DB", "08"),
        page: "a catching and a throwing link event with no name",
        draw: |b| vec![b.event("Intermediate", "Link", (3.0, 6.0)), b.event("Intermediate (Throwing)", "Link", (6.0, 6.0))],
    },
    Vector {
        rule: id!("DB", "08"),
        page: "a catching and a throwing link event with a name",
        draw: |b| {
            for (kind, x) in [("Intermediate", 3.0), ("Intermediate (Throwing)", 6.0)] {
                let i = b.event(kind, "Link", (x, 6.0));
                b.run("shape.set_text", json!({"id": i, "text": "A"}));
            }
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "08"),
        page: "a plain event and a message event with no name",
        draw: |b| {
            b.event("Intermediate", "None", (3.0, 6.0));
            b.event("Intermediate (Throwing)", "Message", (6.0, 6.0));
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "09"),
        page: "an event sub-process with a flow into it",
        draw: |b| {
            let (x, t) = (event_sub_process(b), b.task((1.0, 4.0)));
            b.flow(SEQUENCE, t, x);
            vec![x]
        },
    },
    Vector {
        rule: id!("DB", "09"),
        page: "an event sub-process with a flow out of it",
        draw: |b| {
            let (x, t) = (event_sub_process(b), b.task((10.0, 4.0)));
            b.flow(SEQUENCE, x, t);
            vec![x]
        },
    },
    Vector {
        rule: id!("DB", "09"),
        page: "an event sub-process with no flow, and a plain sub-process with a flow into it",
        draw: |b| {
            event_sub_process(b);
            let (x, t) = (b.sub_process((5.5, 1.5), (3.0, 1.5), None), b.task((1.0, 1.5)));
            b.flow(SEQUENCE, t, x);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "10"),
        page: "S -> a catching link event",
        draw: |b| {
            let (s, i) = (b.start((2.0, 6.0)), b.event("Intermediate", "Link", (5.0, 6.0)));
            b.flow(SEQUENCE, s, i);
            vec![i]
        },
    },
    Vector {
        rule: id!("DB", "10"),
        page: "a catching link event -> E, and S -> a throwing link event",
        draw: |b| {
            let (c, e) = (b.event("Intermediate", "Link", (2.0, 6.0)), b.end((5.0, 6.0)));
            b.flow(SEQUENCE, c, e);
            let (s, t) = (b.start((2.0, 3.0)), b.event("Intermediate (Throwing)", "Link", (5.0, 3.0)));
            b.flow(SEQUENCE, s, t);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "11"),
        page: "a throwing link event -> E",
        draw: |b| {
            let (t, e) = (b.event("Intermediate (Throwing)", "Link", (2.0, 6.0)), b.end((5.0, 6.0)));
            b.flow(SEQUENCE, t, e);
            vec![t]
        },
    },
    Vector {
        rule: id!("DB", "11"),
        page: "S -> a throwing link event, and a catching link event -> E",
        draw: |b| {
            let (s, t) = (b.start((2.0, 6.0)), b.event("Intermediate (Throwing)", "Link", (5.0, 6.0)));
            b.flow(SEQUENCE, s, t);
            let (c, e) = (b.event("Intermediate", "Link", (2.0, 3.0)), b.end((5.0, 3.0)));
            b.flow(SEQUENCE, c, e);
            vec![]
        },
    },
    Vector { rule: id!("DB", "15"), page: "a gateway with two flows in and two out", draw: |b| vec![gateway_with(b, "Exclusive", 2, 2)] },
    Vector { rule: id!("DB", "15"), page: "a parallel gateway with two flows in and two out", draw: |b| vec![gateway_with(b, "Parallel", 2, 2)] },
    Vector {
        rule: id!("DB", "15"),
        page: "a gateway with two flows in and one out",
        draw: |b| {
            gateway_with(b, "Exclusive", 2, 1);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "15"),
        page: "a gateway with one flow in and two out",
        draw: |b| {
            gateway_with(b, "Exclusive", 1, 2);
            vec![]
        },
    },
    Vector { rule: id!("DB", "22"), page: "a compensation start event in a plain sub-process", draw: |b| vec![compensation_start_inside(b)] },
    Vector {
        rule: id!("DB", "22"),
        page: "a compensation start event at the top level",
        draw: |b| vec![b.event("Start", "Compensation", (3.0, 4.0))],
    },
    Vector {
        rule: id!("DB", "22"),
        page: "a compensation start event in an event sub-process",
        draw: |b| {
            let x = event_sub_process(b);
            let s = b.event("Start", "Compensation", (5.5, 4.0));
            assert_eq!(b.found(s, "PARENTCONTAINERS()"), [x], "the event stands in the sub-process");
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "22"),
        page: "a compensation start event in a plain sub-process inside an event sub-process",
        draw: |b| vec![compensation_start_nested(b, false)],
    },
    Vector {
        rule: id!("DB", "22"),
        page: "a compensation start event in an event sub-process inside a plain sub-process",
        draw: |b| {
            compensation_start_nested(b, true);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "22"),
        page: "a message start event at the top level",
        draw: |b| {
            b.event("Start", "Message", (3.0, 4.0));
            vec![]
        },
    },
];

/// What the issues of the DiaCraft rule `rule` (such) are on, in ascending order: the shapes, or for a rule about pages the pages.
pub(super) fn raises(b: &Bench, rule: &str) -> Vec<u32> {
    let id: u32 = rule.strip_prefix("DB-").and_then(|id| id.parse().ok()).unwrap_or_else(|| panic!("{rule} is no rule"));
    let mut set = RuleSet { id: 1, ..diacraft_bpmn() };
    set.rules.retain(|held| held.id == id);
    assert_eq!(set.rules.len(), 1, "the set holds {rule}");
    let checked = validate::run(&checking(b.drawing(), set), None);
    assert_eq!((checked.rules_run, checked.cut, checked.notes), (1, None, Vec::<String>::new()), "{rule} is run to its end");
    let mut on: Vec<u32> = checked.validation.issues.iter().map(|issue| issue.shape.or(issue.page).unwrap()).collect();
    on.sort_unstable();
    on
}

/// `drawing` with `set` as its one rule set.
pub(super) fn checking(mut drawing: Document, set: RuleSet) -> Document {
    drawing.validation = Arc::new(Validation { rule_sets: vec![Arc::new(set)], ..Validation::default() });
    drawing
}

/// A task at (3, 6) with a catching compensation event attached to its bottom: the event.
fn attached_to_a_task(b: &mut Bench) -> u32 {
    let (t, i) = (b.task((3.0, 6.0)), b.event("Intermediate", "Compensation", (3.0, 5.6)));
    b.on_edge(i, t, "bottom");
    i
}

/// A task in the upper pool with a catching compensation event attached to its bottom: the event.
fn attached_in_the_pool(b: &mut Bench) -> u32 {
    let (t, i) = (b.task((3.5, 6.5)), b.event("Intermediate", "Compensation", (3.5, 6.1)));
    b.on_edge(i, t, "bottom");
    i
}

/// A compensation event on the bottom edge of an expanded sub-process that spans 1.5 to 5.5 across and 3 to 6 up: the event.
fn on_the_edge_of_a_sub_process(b: &mut Bench) -> u32 {
    let x = b.sub_process((3.5, 4.5), (4.0, 3.0), None);
    let i = b.event("Intermediate", "Compensation", (3.5, 3.1));
    b.on_edge(i, x, "bottom");
    i
}

/// A task with a compensation event attached to it, in an expanded sub-process that spans 1.5 to 9.5 across: the event.
fn attached_in_a_sub_process(b: &mut Bench) -> u32 {
    b.sub_process((5.5, 4.0), (8.0, 5.0), None);
    let (t, i) = (b.task((3.5, 4.0)), b.event("Intermediate", "Compensation", (3.5, 3.6)));
    b.on_edge(i, t, "bottom");
    i
}

/// A task for compensation.
fn compensating_task(b: &mut Bench, at: (f64, f64)) -> u32 {
    let id = b.task(at);
    b.set(id, "BpmnIsForCompensation", "true");
    id
}

/// An expanded event sub-process in the middle of the page.
fn event_sub_process(b: &mut Bench) -> u32 {
    let id = b.sub_process((5.5, 4.0), (4.0, 3.0), None);
    b.set(id, "BpmnBoundaryType", "Event");
    id
}

/// A compensation start event in the middle of a plain expanded sub-process: the event.
fn compensation_start_inside(b: &mut Bench) -> u32 {
    let x = b.sub_process((4.0, 4.0), (4.0, 3.0), None);
    let s = b.event("Start", "Compensation", (4.0, 4.0));
    assert_eq!(b.found(s, "PARENTCONTAINERS()"), [x], "the event stands in the sub-process");
    s
}

/// A compensation start event in an expanded sub-process that stands in another one, the event sub-process being the inner or the outer of the two: the event.
fn compensation_start_nested(b: &mut Bench, inner_is_the_event_one: bool) -> u32 {
    let outer = b.sub_process((5.5, 4.0), (8.0, 5.0), None);
    let inner = b.sub_process((4.0, 4.0), (3.0, 2.0), Some(outer));
    b.set(if inner_is_the_event_one { inner } else { outer }, "BpmnBoundaryType", "Event");
    let s = b.event("Start", "Compensation", (4.0, 4.0));
    let mut held = [outer, inner];
    held.sort_unstable();
    assert_eq!(b.found(s, "PARENTCONTAINERS()"), held, "the event stands in both");
    s
}

/// A gateway of the type `kind` with `into` flows in and `out` flows out.
fn gateway_with(b: &mut Bench, kind: &str, into: u8, out: u8) -> u32 {
    let g = b.gateway((5.5, 4.0));
    b.set(g, "BpmnGatewayType", kind);
    for n in 0..into {
        let t = b.task((2.0, 6.0 - 3.0 * f64::from(n)));
        b.flow(SEQUENCE, t, g);
    }
    for n in 0..out {
        let t = b.task((9.0, 6.0 - 3.0 * f64::from(n)));
        b.flow(SEQUENCE, g, t);
    }
    g
}

#[test]
fn the_set_holds_twenty_two_rules_with_the_numbers_of_their_rows() {
    let set = diacraft_bpmn();
    let got: Vec<(u32, &str, &str, &str)> = set.rules.iter().map(|rule| (rule.id, &*rule.name_u, &*rule.category, &*rule.description)).collect();
    assert_eq!(got, RULES);
    for rule in &set.rules {
        let is_about_pages = [3, 4].contains(&rule.id);
        assert!(rule.target == u32::from(is_about_pages) && !rule.ignored, "{}", rule.name_u);
        let is_expression = EXPRESSIONS.contains(&rule.id);
        assert_eq!(matches!(how_it_runs(&set, rule), Runs::Expressions), is_expression, "{}", rule.name_u);
        assert_eq!(rule.filter.is_empty() && rule.test.is_empty(), !is_expression, "{}: another program works nothing out for it", rule.name_u);
    }
}

#[test]
fn the_rules_that_are_expressions_hold_on_their_vectors() {
    hold_by(VECTORS, raises);
}

/// Adds the throwing targets and the gateways that start a process. The other targets of the plain exclusive event gateway are, and both rules stand where both raise.
#[test]
fn a_flow_from_an_event_based_gateway_leads_to_what_can_wait() {
    type Draw = fn(&mut Bench) -> u32;
    let gateways: [(&str, &str, &str); 3] = [
        ("an exclusive event gateway", "BpmnExclusiveType", "Event"),
        ("an exclusive event gateway that starts a process", "BpmnGatewayType", "Exclusive Event (Instantiate)"),
        ("a parallel event gateway that starts a process", "BpmnGatewayType", "Parallel Event (Instantiate)"),
    ];
    // Each target, whether a throwing event and whether it can wait for an event.
    let targets: [(&str, Draw, bool, bool); 10] = [
        ("a task", |b| b.task((7.0, 6.0)), false, false),
        ("a receive task", |b| task_of(b, "Receive"), false, true),
        ("a message event", |b| b.event("Intermediate", "Message", (7.0, 6.0)), false, true),
        ("a timer event", |b| b.event("Intermediate", "Timer", (7.0, 6.0)), false, true),
        ("a signal event", |b| b.event("Intermediate", "Signal", (7.0, 6.0)), false, true),
        ("a conditional event", |b| b.event("Intermediate", "Conditional", (7.0, 6.0)), false, true),
        ("a multiple event", |b| b.event("Intermediate", "Multiple", (7.0, 6.0)), false, true),
        ("a throwing message event", |b| b.event("Intermediate (Throwing)", "Message", (7.0, 6.0)), true, false),
        ("an end event", |b| b.end((7.0, 6.0)), false, false),
        ("a gateway", |b| b.gateway((7.0, 6.0)), false, false),
    ];
    let mut wrong = Vec::new();
    for (place, (from, row, value)) in gateways.into_iter().enumerate() {
        let starts_a_process = place > 0;
        for (to, draw, throws, waits) in targets {
            let mut b = Bench::new();
            let g = b.gateway((3.0, 6.0));
            b.set(g, row, value);
            let t = draw(&mut b);
            let flow = b.flow(SEQUENCE, g, t);
            let want = if throws || (starts_a_process && !waits) { vec![flow] } else { vec![] };
            let got = raises(&b, id!("DB", "21"));
            if got != want {
                wrong.push(format!("{from} -> {to}: raised on {got:?} and not on {want:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Different things, and a page where both find a fault holds both issues.
#[test]
fn db_21_does_not_repeat_br_38() {
    let mut b = Bench::new();
    let g = b.gateway((3.0, 6.0));
    b.set(g, "BpmnExclusiveType", "Event");
    let t = b.event("Intermediate (Throwing)", "Message", (7.0, 7.0));
    let throwing = b.flow(SEQUENCE, g, t);
    let task = b.task((7.0, 5.0));
    let plain = b.flow(SEQUENCE, g, task);
    assert_eq!((raises(&b, id!("DB", "21")), b.raises(id!("BR", "38"))), (vec![throwing], vec![plain]));
}

#[test]
fn a_flow_from_a_data_gateway_and_a_loose_flow_are_not_asked_to_wait() {
    let mut b = Bench::new();
    let (data, task) = (b.gateway((2.0, 6.0)), b.task((7.0, 6.0)));
    b.flow(SEQUENCE, data, task);
    let starter = b.gateway((2.0, 3.0));
    b.set(starter, "BpmnGatewayType", "Parallel Event (Instantiate)");
    b.flow(SEQUENCE, starter, (6.0, 3.0));
    assert_eq!(raises(&b, id!("DB", "21")), Vec::<u32>::new());
}

/// A receive task at (7, 6).
fn task_of(b: &mut Bench, kind: &str) -> u32 {
    let id = b.task((7.0, 6.0));
    b.set(id, "BpmnTaskType", kind);
    id
}

/// A page of 512 plain shapes is no target of any rule of the set, and what the rules take of the steps a check may spend is printed.
#[test]
fn a_page_of_five_hundred_plain_shapes_raises_nothing_and_stays_within_the_steps() {
    let mut b = Bench::new();
    b.run("shape.drop", json!({"master": "rectangle", "x": 5.0, "y": 4.0}));
    while b.shapes().len() < 500 {
        let ids = b.shapes();
        b.run("shape.duplicate", json!({"ids": ids}));
    }
    assert_eq!(b.shapes().len(), 512);
    let (drawing, set, one) = (b.drawing(), diacraft_bpmn(), b.shapes()[0]);
    let expressions: Vec<_> = set.rules.iter().filter(|rule| !rule.filter.is_empty()).collect();
    assert_eq!(expressions.len(), EXPRESSIONS.len());
    for rule in &expressions {
        assert_ne!(b.answers(one, &rule.filter), Some(true), "{} applies to no plain shape", rule.name_u);
    }
    let each: Vec<(u32, u64)> = expressions.iter().map(|rule| (rule.id, steps(&drawing, rule.target, &rule.filter, &rule.test))).collect();
    let all: u64 = each.iter().map(|(_, taken)| taken).sum();
    println!("steps by rule: {each:?}; all eight: {all}; a check may spend {MAX_CHECK_STEPS}");
    assert!(all <= MAX_CHECK_STEPS, "{all} of {MAX_CHECK_STEPS}");
    let checked = validate::run(&checking(drawing, RuleSet { id: 1, ..set }), None);
    assert_eq!((checked.validation.issues.len(), checked.cut), (0, None));
}

/// The BPMN Diagram and the five finished processes raise nothing of the two sets they hold.
#[test]
fn the_bpmn_templates_raise_no_issue() {
    let templates = [
        "bpmn_diagram",
        "bpmn_purchase_request",
        "bpmn_employee_onboarding",
        "bpmn_help_desk_ticket",
        "bpmn_leave_request",
        "bpmn_customer_complaint",
    ];
    let mut raised = Vec::new();
    for template in templates {
        for units in ["us", "metric"] {
            let mut s = blank_session();
            run(&mut s, "file.new", json!({"template": template, "units": units}));
            let sets = &doc(&s).validation.rule_sets;
            let rules: Vec<(&str, usize)> = sets.iter().map(|set| (&*set.name_u, set.rules.len())).collect();
            assert_eq!(rules, [("BPMN 2.0", 76), ("DiaCraftBPMN", RULES.len())], "{template} holds the sets");
            let answer = run(&mut s, "process.check_diagram", json!({}));
            assert_eq!((&answer["cut"], &answer["notes"]), (&json!(false), &json!([])), "{template} {units}: every rule was run");
            let issues = run(&mut s, "process.issues", json!({}));
            raised.extend(issues["issues"].as_array().unwrap().iter().map(|issue| format!("{template} {units}: {issue}")));
        }
    }
    assert!(raised.is_empty(), "{}", raised.join("\n"));
}

/// The rules of the drawing's sets as they are compared after a file round trip.
fn rules_of(s: &Session) -> Vec<(u32, String, String, String, u32, String, String)> {
    let rules = doc(s).validation.rule_sets.iter().flat_map(|set| &set.rules);
    rules
        .map(|rule| {
            let text = |held: &Arc<str>| held.to_string();
            (rule.id, text(&rule.name_u), text(&rule.category), text(&rule.description), rule.target, text(&rule.filter), text(&rule.test))
        })
        .collect()
}

#[test]
fn the_set_and_its_issues_come_back_from_every_file() {
    let mut s = blank_session();
    run(&mut s, "process.import_rules", json!({"from": "diacraft_bpmn"}));
    let link = id_of(&run(&mut s, "shape.drop", json!({"master": "bpmn.intermediate-event", "stencil": "bpmn", "page": 1, "x": 3.0, "y": 5.0})));
    run(&mut s, "shapedata.set", json!({"id": link, "row": "BpmnTriggerOrResult", "value": "Link"}));
    run(&mut s, "process.check_diagram", json!({}));
    let before = rules_of(&s);
    assert_eq!(before.iter().map(|rule| rule.0).collect::<Vec<_>>(), RULES.iter().map(|rule| rule.0).collect::<Vec<_>>());
    let raised = |s: &Session| doc(s).validation.issues.iter().map(|issue| issue.rule).collect::<Vec<_>>();
    assert_eq!(raised(&s), [8]);
    let dir = Dir::new();
    for name in ["set.vsdx", "set.odg", "set.diacraft"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut back = Session::isolated();
        back.execute("file.open", &json!({"path": dir.path(name)})).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(rules_of(&back), before, "{name}");
        assert_eq!(raised(&back), [8], "{name}");
    }
}
