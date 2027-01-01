//! The rules of the DiaCraft BPMN Rule Set that compare the things of a drawing with each other (section E): on
//! drawn pages, on hostile files, and what they cost.

use std::sync::Arc;

use diacraft_doc::{Connect, Document, Issue, Page, RowKey, RuleSet, TextPart};
use diacraft_engine::Session;
use diacraft_engine::validate::rule_sets::diacraft_bpmn;
use diacraft_engine::validate::{self, Checked, Cut, MAX_ISSUES};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit_base::id;
use serde_json::{Value, json};

use super::bench::{ASSOCIATION, Bench, MESSAGE, PAGE, Pool, SEQUENCE, Vector, hold_by};
use super::diacraft_links::{checking, raises};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

const VECTORS: &[Vector] = &[
    Vector { rule: id!("DB", "01"), page: "a start event attached to a task", draw: |b| vec![attached(b, "Start", "Message")] },
    Vector { rule: id!("DB", "01"), page: "an end event attached to a task", draw: |b| vec![attached(b, "End", "None")] },
    Vector {
        rule: id!("DB", "01"),
        page: "a non-interrupting error event attached to a task",
        draw: |b| vec![attached(b, "Intermediate (Non-Interrupting)", "Error")],
    },
    Vector {
        rule: id!("DB", "01"),
        page: "a non-interrupting compensation event attached to a task",
        draw: |b| vec![attached(b, "Intermediate (Non-Interrupting)", "Compensation")],
    },
    Vector {
        rule: id!("DB", "01"),
        page: "a timer event attached to a task, interrupting",
        draw: |b| {
            attached(b, "Intermediate", "Timer");
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "01"),
        page: "a timer event attached to a task, not interrupting",
        draw: |b| {
            attached(b, "Intermediate (Non-Interrupting)", "Timer");
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "01"),
        page: "a start and an end event on the edge of an expanded sub-process",
        draw: |b| {
            on_a_sub_process(b, "Start", "None", false);
            on_a_sub_process(b, "End", "None", false);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "01"),
        page: "a cancel event on the edge of a transaction",
        draw: |b| {
            on_a_sub_process(b, "Intermediate", "Cancel", true);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "01"),
        page: "a non-interrupting cancel event on the edge of a transaction",
        draw: |b| vec![on_a_sub_process(b, "Intermediate (Non-Interrupting)", "Cancel", true)],
    },
    Vector {
        rule: id!("DB", "01"),
        page: "a start event attached to a collapsed sub-process, and one that is attached to nothing",
        draw: |b| {
            let x = b.collapsed((3.0, 6.0));
            let s = b.event("Start", "None", (3.0, 5.6));
            b.on_edge(s, x, "bottom");
            b.start((8.0, 6.0));
            vec![s]
        },
    },
    Vector {
        rule: id!("DB", "05"),
        page: "two flows from one task to another",
        draw: |b| {
            let [from, to] = two_tasks(b);
            vec![b.flow(SEQUENCE, from, to), b.flow(SEQUENCE, from, to)]
        },
    },
    Vector {
        rule: id!("DB", "05"),
        page: "a plain, a default and a conditional flow from one task to another",
        draw: |b| {
            let [from, to] = two_tasks(b);
            let flows = ["None", "Default", "Expression"].map(|condition| {
                let flow = b.flow(SEQUENCE, from, to);
                b.set(flow, "BpmnConditionType", condition);
                flow
            });
            flows.to_vec()
        },
    },
    Vector {
        rule: id!("DB", "05"),
        page: "two message flows from a task of one pool to a task of another, and one back",
        draw: |b| {
            b.pool((5.5, 6.5));
            b.pool((5.5, 3.0));
            let (from, to) = (b.task((5.0, 6.5)), b.task((5.0, 3.0)));
            b.flow(MESSAGE, to, from);
            vec![b.flow(MESSAGE, from, to), b.flow(MESSAGE, from, to)]
        },
    },
    Vector {
        rule: id!("DB", "05"),
        page: "a flow, one back, an association beside them, and two with a loose end",
        draw: |b| {
            let [from, to] = two_tasks(b);
            b.flow(SEQUENCE, from, to);
            b.flow(SEQUENCE, to, from);
            b.flow(ASSOCIATION, from, to);
            b.flow(SEQUENCE, from, (5.0, 2.0));
            b.flow(SEQUENCE, from, (5.0, 2.0));
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "06"),
        page: "three lanes of a pool, the first and the last named the same but for blanks and letter case",
        draw: |b| {
            let lanes = pool_of_lanes(b, 7.0, &["Sales", "Purchasing", " sales "]).1;
            vec![lanes[0], lanes[2]]
        },
    },
    Vector { rule: id!("DB", "06"), page: "three lanes of one name", draw: |b| pool_of_lanes(b, 7.0, &["Sales", "Sales", "SALES"]).1 },
    Vector {
        rule: id!("DB", "06"),
        page: "two lanes that keep the label a lane is made with",
        draw: |b| {
            let pool = b.pool((5.5, 7.0));
            let second = id_of(&b.run("swimlane.insert", json!({"lane": pool.lane})));
            vec![pool.lane, second]
        },
    },
    Vector {
        rule: id!("DB", "06"),
        page: "lanes of one name in two pools, the first pool of that name too",
        draw: |b| {
            let (pool, _) = pool_of_lanes(b, 7.0, &["Sales", "Purchasing"]);
            text(b, pool.frame, "Sales");
            pool_of_lanes(b, 3.5, &["Sales", "Purchasing"]);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "06"),
        page: "two lanes with no text and two whose names differ by a letter of their own",
        draw: |b| {
            pool_of_lanes(b, 7.0, &["", "", "Straße", "STRASSE"]);
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "07"),
        page: "two phases of a pool with one name",
        draw: |b| {
            let pool = b.pool((5.5, 7.0));
            phases(b, pool, ["Order", "order"]).to_vec()
        },
    },
    Vector {
        rule: id!("DB", "07"),
        page: "phases of one name in two pools, one of them named as a lane",
        draw: |b| {
            for y in [7.0, 3.0] {
                let (pool, _) = pool_of_lanes(b, y, &["Order"]);
                phases(b, pool, ["Order", "Payment"]);
            }
            vec![]
        },
    },
    Vector { rule: id!("DB", "12"), page: "V5", draw: |b| v5(b)[1..].to_vec() },
    Vector {
        rule: id!("DB", "12"),
        page: "catching link events of one name in two pools, and two with no name",
        draw: |b| {
            links_in_two_pools(b, ["Intermediate", "Intermediate"]);
            link(b, "Intermediate", "", (3.0, 1.0));
            link(b, "Intermediate", "", (6.0, 1.0));
            vec![]
        },
    },
    Vector { rule: id!("DB", "13"), page: "V5", draw: |b| v5(b)[1..].to_vec() },
    Vector {
        rule: id!("DB", "13"),
        page: "the throwing event in another pool",
        draw: |b| vec![links_in_two_pools(b, ["Intermediate (Throwing)", "Intermediate"])[1]],
    },
    Vector {
        rule: id!("DB", "13"),
        page: "a catching event with no name, and a pair whose names differ by blanks and letter case",
        draw: |b| {
            link(b, "Intermediate", "", (3.0, 4.0));
            link(b, "Intermediate", "Pay", (3.0, 6.0));
            link(b, "Intermediate (Throwing)", " PAY ", (6.0, 6.0));
            vec![]
        },
    },
    Vector { rule: id!("DB", "14"), page: "V5", draw: |b| vec![v5(b)[0]] },
    Vector {
        rule: id!("DB", "14"),
        page: "the catching event in a sub-process, and a throwing event with no name",
        draw: |b| {
            b.sub_process((3.0, 4.0), (4.0, 3.0), None);
            link(b, "Intermediate", "Pay", (3.0, 4.0));
            link(b, "Intermediate (Throwing)", "", (8.0, 3.0));
            vec![link(b, "Intermediate (Throwing)", "Pay", (8.0, 6.0))]
        },
    },
    Vector {
        rule: id!("DB", "14"),
        page: "two throwing events of one name and the catching one, all in a sub-process",
        draw: |b| {
            b.sub_process((5.5, 4.0), (8.0, 5.0), None);
            link(b, "Intermediate (Throwing)", "Pay", (3.0, 4.0));
            link(b, "Intermediate (Throwing)", "Pay", (5.0, 4.0));
            link(b, "Intermediate", "Pay", (7.0, 4.0));
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "16"),
        page: "Two plain start events in one pool, a plain one and a message one in another",
        draw: |b| {
            b.pool((5.5, 6.5));
            b.pool((5.5, 3.0));
            b.start((3.5, 3.0));
            b.event("Start", "Message", (6.0, 3.0));
            vec![b.start((3.5, 6.5)), b.start((6.0, 6.5))]
        },
    },
    Vector {
        rule: id!("DB", "16"),
        page: "three plain start events in a sub-process",
        draw: |b| {
            b.sub_process((5.5, 4.0), (8.0, 5.0), None);
            [3.0, 5.0, 7.0].map(|x| b.start((x, 4.0))).to_vec()
        },
    },
    Vector {
        rule: id!("DB", "16"),
        page: "a plain start event on the page, one in a pool and one in a sub-process",
        draw: |b| {
            b.pool((5.5, 7.0));
            b.sub_process((4.0, 3.5), (4.0, 3.0), None);
            for at in [(5.5, 7.0), (4.0, 3.5), (9.0, 3.5)] {
                b.start(at);
            }
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "17"),
        page: "two pools of one name and one of another",
        draw: |b| {
            let pools = [("Supplier", 7.0), ("Customer", 5.0), ("supplier", 3.0)].map(|(name, y)| pool_named(b, name, y));
            vec![pools[0], pools[2]]
        },
    },
    Vector {
        rule: id!("DB", "17"),
        page: "two pools with no text, and one with the name of a lane",
        draw: |b| {
            pool_named(b, "", 7.0);
            pool_named(b, "", 5.0);
            let (pool, _) = pool_of_lanes(b, 3.0, &["Supplier"]);
            text(b, pool.frame, "Supplier");
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "18"),
        page: "a task, an event and a gateway of one name in two lanes of a pool",
        draw: |b| {
            b.pool((5.5, 7.0));
            b.run("swimlane.insert", json!({}));
            let elements = [b.task((3.5, 7.0)), b.end((5.5, 5.8)), b.gateway((7.5, 7.0))];
            elements.map(|id| text(b, id, "Check")).to_vec()
        },
    },
    Vector {
        rule: id!("DB", "18"),
        page: "tasks of one name in two pools, on the page, in a sub-process and in another",
        draw: |b| {
            b.pool((5.5, 7.7));
            b.pool((5.5, 6.2));
            b.sub_process((2.5, 3.0), (3.0, 3.0), None);
            b.sub_process((6.0, 3.0), (3.0, 3.0), None);
            for at in [(5.5, 7.7), (5.5, 6.2), (2.5, 3.0), (6.0, 3.0), (9.5, 3.0)] {
                named_task(b, "Check", at);
            }
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "18"),
        page: "a sub-process with the name of a task in it, a flow and a document with the name of a task, and two tasks with no name",
        draw: |b| {
            let x = b.sub_process((3.0, 4.0), (4.0, 3.0), None);
            text(b, x, "Check");
            named_task(b, "Check", (3.0, 4.0));
            let (pay, end) = (named_task(b, "Pay", (8.0, 6.0)), b.end((8.0, 3.0)));
            let flow = b.flow(SEQUENCE, pay, end);
            text(b, flow, "Pay");
            let document = b.shape("bpmn.data-object", (6.5, 7.0));
            text(b, document, "Pay");
            b.task((9.5, 7.0));
            b.task((9.5, 5.0));
            vec![]
        },
    },
    Vector {
        rule: id!("DB", "18"),
        page: "a link event and the one it leads to",
        draw: |b| {
            link(b, "Intermediate (Throwing)", "Pay", (3.0, 6.0));
            link(b, "Intermediate", "Pay", (6.0, 6.0));
            vec![]
        },
    },
];

/// Gives the shape its text. → the shape
fn text(b: &mut Bench, id: u32, words: &str) -> u32 {
    b.run("shape.set_text", json!({"id": id, "text": words}));
    id
}

fn named_task(b: &mut Bench, name: &str, at: (f64, f64)) -> u32 {
    let id = b.task(at);
    text(b, id, name)
}

fn two_tasks(b: &mut Bench) -> [u32; 2] {
    [b.task((3.0, 6.0)), b.task((8.0, 6.0))]
}

/// A link event of the type `kind` with the text `name`.
fn link(b: &mut Bench, kind: &str, name: &str, at: (f64, f64)) -> u32 {
    let id = b.event(kind, "Link", at);
    text(b, id, name)
}

/// A pool of one lane, as high as [`Bench::pool`] makes it, in which `name` is the text of the frame. → the frame
fn pool_named(b: &mut Bench, name: &str, y: f64) -> u32 {
    let pool = b.pool((5.5, y));
    text(b, pool.frame, name)
}

/// A pool whose first lane has its middle at `y`, and a lane under the other for each of `names`. → the pool and its lanes
fn pool_of_lanes(b: &mut Bench, y: f64, names: &[&str]) -> (Pool, Vec<u32>) {
    let pool = b.pool((5.5, y));
    let mut lanes = vec![pool.lane];
    while lanes.len() < names.len() {
        let last = lanes[lanes.len() - 1];
        lanes.push(id_of(&b.run("swimlane.insert", json!({"lane": last}))));
    }
    for (lane, name) in lanes.iter().zip(names) {
        text(b, *lane, name);
    }
    (pool, lanes)
}

/// Divides the pool in two phases with the names. → the phases
fn phases(b: &mut Bench, pool: Pool, names: [&str; 2]) -> [u32; 2] {
    b.run("swimlane.insert_phase", json!({"phase": pool.lane}));
    let info = b.run("swimlane.info", json!({}));
    let made = info["structures"].as_array().unwrap().iter().find(|structure| structure["frame"] == pool.frame).unwrap();
    let phases = [0, 1].map(|at| id_of(&made["phases"][at]));
    assert_eq!(made["phases"].as_array().unwrap().len(), 2, "the pool has two phases");
    for (phase, name) in phases.iter().zip(names) {
        text(b, *phase, name);
    }
    phases
}

/// An event of the type `kind` with the trigger or result `trigger`, attached to a task. → the event
fn attached(b: &mut Bench, kind: &str, trigger: &str) -> u32 {
    let (t, event) = (b.task((3.0, 6.0)), b.event(kind, trigger, (3.0, 5.6)));
    b.on_edge(event, t, "bottom");
    event
}

/// An event on the edge of an expanded sub-process of its own. → the event
fn on_a_sub_process(b: &mut Bench, kind: &str, trigger: &str, is_transaction: bool) -> u32 {
    let x = b.sub_process((3.0, 4.0), (3.0, 2.0), None);
    if is_transaction {
        b.set(x, "BpmnIsATransaction", "true");
    }
    let event = b.event(kind, trigger, (3.0, 1.0));
    b.on_edge(event, x, "bottom");
    event
}

/// The link events of one process that throw "A", "A" and "B", and those that catch "A", "C" and "C". → the one that throws "B", and the two that catch "C"
fn v5(b: &mut Bench) -> [u32; 3] {
    link(b, "Intermediate (Throwing)", "A", (2.0, 7.0));
    link(b, "Intermediate (Throwing)", "A", (4.0, 7.0));
    let b_thrown = link(b, "Intermediate (Throwing)", "B", (6.0, 7.0));
    link(b, "Intermediate", "A", (2.0, 4.0));
    [b_thrown, link(b, "Intermediate", "C", (4.0, 4.0)), link(b, "Intermediate", "C", (6.0, 4.0))]
}

/// A link event of the name "Pay" in each of two pools, of the types `kinds`.
fn links_in_two_pools(b: &mut Bench, kinds: [&str; 2]) -> [u32; 2] {
    let at = [(5.5, 7.0), (5.5, 4.0)];
    for middle in at {
        b.pool(middle);
    }
    [link(b, kinds[0], "Pay", at[0]), link(b, kinds[1], "Pay", at[1])]
}

/// A task without a master, as a file of another program may hold it.
fn task(id: u32) -> ShapeBuilder {
    bpmn_shape(id, "Sub-Process", "Task")
}

/// A shape with the `BpmnElementType` `element` and the category `category`.
fn bpmn_shape(id: u32, element: &str, category: &str) -> ShapeBuilder {
    let shape = ShapeBuilder::new(id).row_cell("Property", None, RowKey::name("BpmnElementType"), "Value", element);
    shape.row_cell("User", None, RowKey::name("msvShapeCategories"), "Value", category)
}

/// A page with the tasks 1 to `count`, each with the text `name`.
fn tasks(count: u32, name: &str) -> PageBuilder {
    (1..=count).fold(PageBuilder::new(), |page, id| page.shape(task(id).text(name)))
}

/// The set with the rules of the numbers `ids` alone.
fn only(ids: &[u32]) -> RuleSet {
    let mut set = RuleSet { id: 1, ..diacraft_bpmn() };
    set.rules.retain(|rule| ids.contains(&rule.id));
    assert_eq!(set.rules.len(), ids.len(), "{ids:?}");
    set
}

/// A check of `drawing` against the rules of the numbers `ids`.
fn checked(drawing: Document, ids: &[u32]) -> Checked {
    validate::run(&checking(drawing, only(ids)), None)
}

/// The pages and shapes of the issues, in the order the check raised them.
fn places(checked: &Checked) -> Vec<(u32, Option<u32>)> {
    checked.validation.issues.iter().map(|issue| (issue.page.unwrap(), issue.shape)).collect()
}

fn page_mut(drawing: &mut Document, at: usize) -> &mut Page {
    Arc::make_mut(drawing.pages.get_mut(at).unwrap())
}

#[test]
fn the_rules_that_compare_hold_on_their_vectors() {
    hold_by(VECTORS, raises);
}

/// Where a rule of `BPMN 2.0` raises an issue on an attached event, raises none, and the event is about is attached to nothing.
#[test]
fn db_01_does_not_repeat_the_rules_of_the_other_set() {
    let said = [("Cancel", "Intermediate", id!("BR", "02")), ("None", "Intermediate", id!("BR", "31")), ("Link", "Intermediate", id!("BR", "31"))];
    let thrown = [("Message", "Intermediate (Throwing)", id!("BR", "58")), ("Signal", "Intermediate (Throwing)", id!("BR", "58"))];
    for (trigger, kind, rule) in said.into_iter().chain(thrown) {
        let mut b = Bench::new();
        let event = attached(&mut b, kind, trigger);
        assert_eq!((b.raises(rule), raises(&b, id!("DB", "01"))), (vec![event], vec![]), "{kind} {trigger}");
    }
    let mut b = Bench::new();
    let event = b.event("Intermediate", "Error", (3.0, 5.6));
    assert_eq!((b.raises(id!("BR", "59")), raises(&b, id!("DB", "01"))), (vec![event], vec![]));
}

/// A shape in a group is no target of a rule, and none that another is compared with.
#[test]
fn a_shape_in_a_group_is_compared_with_nothing() {
    let mut b = Bench::new();
    let (first, second) = (named_task(&mut b, "Check", (3.0, 6.0)), named_task(&mut b, "Check", (6.0, 6.0)));
    assert_eq!(raises(&b, id!("DB", "18")), [first, second]);
    // The step without a name that shares the group has no name to compare.
    let other = b.task((6.0, 3.0));
    assert_eq!(raises(&b, id!("DB", "18")), [first, second]);
    b.run("shape.group", json!({"ids": [second, other]}));
    assert_eq!(raises(&b, id!("DB", "18")), Vec::<u32>::new());
}

/// The fault goes, and the issue with it: the name of one of three is changed, then of a second.
#[test]
fn an_issue_goes_when_its_shape_takes_another_name() {
    let mut b = Bench::new();
    let tasks = [2.0, 5.0, 8.0].map(|x| named_task(&mut b, "Check", (x, 6.0)));
    assert_eq!(raises(&b, id!("DB", "18")), tasks);
    text(&mut b, tasks[0], "Check the stock");
    assert_eq!(raises(&b, id!("DB", "18")), tasks[1..]);
    text(&mut b, tasks[1], "Pay");
    assert_eq!(raises(&b, id!("DB", "18")), Vec::<u32>::new());
}

#[test]
fn a_field_counts_by_the_words_it_shows() {
    let field = vec![TextPart::Chars(Arc::from("Sa")), TextPart::Fld { ix: 0, text: Arc::from("les ") }];
    let page = PageBuilder::new().shape(task(1).text("Sales")).shape(task(2).text_parts(field)).shape(task(3).text("Sa"));
    let found = checked(DocBuilder::new().page(1, page).build(), &[18]);
    assert_eq!(places(&found), [(1, Some(1)), (1, Some(2))]);
}

/// The target is the page. A page takes the name of a background page too, and a background page is no target.
#[test]
fn a_page_without_a_name_and_pages_of_one_name_are_raised_as_pages() {
    let pages = [(1, "Order"), (2, ""), (3, " ORDER"), (4, "Straße"), (5, "STRASSE"), (6, "  "), (7, "Border")];
    let named = pages.into_iter().fold(DocBuilder::new(), |doc, (id, name)| doc.page(id, PageBuilder::new().name(name)));
    let drawing = named.page(8, PageBuilder::new().name("border").background()).page(9, PageBuilder::new().name("").background()).build();
    let found = checked(drawing, &[3, 4]);
    let of = |rule: u32| -> Vec<(Option<u32>, Option<u32>)> {
        found.validation.issues.iter().filter(|issue| issue.rule == rule).map(|issue| (issue.page, issue.shape)).collect()
    };
    assert_eq!(of(3), [2, 6].map(|page| (Some(page), None)));
    assert_eq!(of(4), [1, 3, 7].map(|page| (Some(page), None)));
}

/// Looks over all the pages, and at one.
#[test]
fn pools_of_one_name_on_two_pages_are_raised_and_lanes_and_tasks_are_not() {
    let mut s = blank_session();
    let second = id_of(&run(&mut s, "page.add", json!({"name": "Second"})));
    let mut drop = |master: &str, page: u32, at: (f64, f64), name: &str| {
        let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": page, "x": at.0, "y": at.1})));
        run(&mut s, "shape.set_text", json!({"id": id, "page": page, "text": name}));
        id
    };
    let pools = [PAGE, second].map(|page| (page, Some(drop("bpmn.pool", page, (5.5, 6.0), "Supplier"))));
    for page in [PAGE, second] {
        drop("bpmn.task", page, (5.5, 6.0), "Check");
    }
    drop("bpmn.pool", second, (5.5, 2.0), "Customer");
    let drawing = doc(&s).clone();
    assert_eq!(places(&checked(drawing.clone(), &[17])), pools);
    assert!(places(&checked(drawing, &[6, 18])).is_empty());
}

/// A flow or a start event whose row holds a word that is no kind is told as the first kind, and is compared with nothing.
#[test]
fn a_word_that_is_no_kind_makes_no_double() {
    let line = |id: u32, kind: &str| {
        let line = ["BeginX", "BeginY", "EndX", "EndY"].iter().fold(ShapeBuilder::new(id), |shape, cell| shape.cell(cell, "1"));
        line.row_cell("Property", None, RowKey::name("BpmnConnectingObjectType"), "Value", kind)
    };
    let raised_with = |kind: &str| {
        let page = PageBuilder::new().shape(task(1)).shape(task(2)).shape(line(3, kind)).shape(line(4, kind)).shape(line(5, "Sequence Flow"));
        let mut drawing = DocBuilder::new().page(1, page).build();
        for (flow, cell, to) in [3, 4, 5].iter().flat_map(|flow| [(*flow, "BeginX", 1), (*flow, "EndX", 2)]) {
            page_mut(&mut drawing, 0).connects.push(Connect {
                from_sheet: flow,
                from_cell: Some(cell.into()),
                to_sheet: to,
                to_cell: Some("PinX".into()),
                ..Connect::default()
            });
        }
        places(&checked(drawing, &[5]))
    };
    assert_eq!(raised_with("Sequence Flow"), [3, 4, 5].map(|flow| (1, Some(flow))));
    assert!(raised_with("Conveyor").is_empty());

    let start = |id: u32, trigger: &str| {
        let event = bpmn_shape(id, "Event", "Event").row_cell("Property", None, RowKey::name("BpmnEventType"), "Value", "Start");
        event.row_cell("Property", None, RowKey::name("BpmnTriggerOrResult"), "Value", trigger)
    };
    let starts = |trigger: &str| {
        let page = PageBuilder::new().shape(start(1, "None")).shape(start(2, trigger));
        places(&checked(DocBuilder::new().page(1, page).build(), &[16]))
    };
    assert_eq!(starts("None"), [(1, Some(1)), (1, Some(2))]);
    assert!(starts("Whistle").is_empty());
}

#[test]
fn two_hundred_pages_of_one_name_are_each_raised_once() {
    let page = || tasks(2, "Check").name("Plan");
    let drawing = (1..=200).fold(DocBuilder::new(), |doc, id| doc.page(id, page())).build();
    let found = checked(drawing, &[4, 18]);
    assert_eq!((found.raised, found.cut, found.notes), (600, None, Vec::<String>::new()));
}

/// On a page with more elements than a process may have, a rule that reads the process is not run and what was said there stays; the other pages and rules go on.
#[test]
fn a_page_too_large_to_read_is_left_out_and_keeps_its_issues() {
    let large = tasks(5_001, "Check").name("");
    let mut drawing = checking(DocBuilder::new().page(1, large).page(2, tasks(2, "Check")).build(), only(&[3, 18]));
    let old = |id: u32, page: u32, shape: u32| {
        let issue = Issue { id, ignored: true, page: Some(page), shape: Some(shape), rule_set: 1, rule: 18, ..Issue::default() };
        Arc::new(issue)
    };
    Arc::make_mut(&mut drawing.validation).issues = vec![old(7, 1, 4_000), old(8, 2, 99)];
    let found = validate::run(&drawing, None);
    let on = |rule: u32| -> Vec<(u32, Option<u32>, bool)> {
        let of_rule = found.validation.issues.iter().filter(|issue| issue.rule == rule);
        of_rule.map(|issue| (issue.page.unwrap(), issue.shape, issue.ignored)).collect()
    };
    assert_eq!(on(3), [(1, None, false)], "a rule about the page itself reads no process");
    assert_eq!(on(18), [(2, Some(1), false), (2, Some(2), false), (1, Some(4_000), true)]);
    assert_eq!((found.rules_run, found.cut), (2, None));
    let why = "the rule DuplicateElementName of DiaCraftBPMN was not run on page 1: This page has more than 5,000 BPMN elements.";
    assert_eq!(found.notes, [why]);
}

/// The check stops at the issues it raises, says so, and keeps what was said of the shapes behind the stop.
#[test]
fn a_check_of_twelve_thousand_tasks_of_one_name_stops_at_its_issues() {
    let drawing = (1..=3).fold(DocBuilder::new(), |doc, id| doc.page(id, tasks(4_000, "Check"))).build();
    let mut drawing = checking(drawing, only(&[18]));
    let ignored = Issue { id: 7, ignored: true, page: Some(3), shape: Some(4_000), rule_set: 1, rule: 18, ..Issue::default() };
    Arc::make_mut(&mut drawing.validation).issues = vec![Arc::new(ignored)];
    let found = validate::run(&drawing, None);
    assert_eq!((found.raised, found.cut, found.targets), (MAX_ISSUES, Some(Cut::Issues), 12_000));
    assert!(found.validation.issues.iter().any(|issue| issue.id == 7 && issue.ignored));
}

/// 120 shapes that each show the 1 MiB text of one master would be compared by 120 MiB of text. The check stops before it reads them, says that it stopped at its work, and keeps the
/// issues of the rule. Two texts of that size are compared.
#[test]
fn texts_of_a_mebibyte_are_compared_within_the_work_of_a_check() {
    let long = "x".repeat(1 << 20);
    let master = || MasterBuilder::new().shape(task(5).text(&long));
    let drawing = |count: u32| {
        let page = (1..=count).fold(PageBuilder::new(), |page, id| page.shape(ShapeBuilder::new(id).master(2)));
        DocBuilder::new().master(2, master()).page(1, page).build()
    };
    let two = checked(drawing(2), &[18]);
    assert_eq!((places(&two), two.cut), (vec![(1, Some(1)), (1, Some(2))], None));
    let mut many = checking(drawing(120), only(&[18]));
    let old = Issue { id: 7, page: Some(1), shape: Some(3), rule_set: 1, rule: 18, ..Issue::default() };
    Arc::make_mut(&mut many.validation).issues = vec![Arc::new(old)];
    let found = validate::run(&many, None);
    assert_eq!((places(&found), found.cut, found.rules_run), (vec![(1, Some(3))], Some(Cut::Work), 0));
}

/// A pool that names itself as its list of lanes, and lanes that name each other: the read ends, and no rule raises an issue on them.
#[test]
fn a_pool_that_is_its_own_list_is_read_to_an_end() {
    let ties = |shape: ShapeBuilder, ties: &str| shape.text("Sales").formula("Relationships", &format!("SUM({ties})"), "0");
    let lists_itself = "DEPENDSON(1,Sheet.1!SheetRef()),DEPENDSON(2,Sheet.1!SheetRef(),Sheet.2!SheetRef(),Sheet.3!SheetRef())";
    let pool = ties(bpmn_shape(1, "Pool", "Pool"), lists_itself);
    let lane = |id: u32, other: u32| {
        let named = format!("DEPENDSON(2,Sheet.{other}!SheetRef()),DEPENDSON(5,Sheet.1!SheetRef(),Sheet.{other}!SheetRef())");
        ties(bpmn_shape(id, "Lane", "Swimlane"), &named)
    };
    let page = PageBuilder::new().shape(pool).shape(lane(2, 3)).shape(lane(3, 2)).shape(task(4).text("Sales"));
    let all: Vec<u32> = diacraft_bpmn().rules.iter().map(|rule| rule.id).collect();
    let found = checked(DocBuilder::new().page(1, page).build(), &all);
    assert_eq!((found.rules_run, found.cut), (all.len(), None), "{:?}", found.notes);
    assert!(places(&found).iter().all(|(_, shape)| matches!(shape, Some(2 | 3))), "{:?}", places(&found));
}

/// A program that serves none of these rules reads two empty expressions, for which it works nothing out. The issues and their marks come back from every file.
#[test]
fn the_issues_of_these_rules_come_back_from_every_file_and_the_expressions_are_empty() {
    let mut s = blank_session();
    run(&mut s, "process.import_rules", json!({"from": "diacraft_bpmn"}));
    for x in [2.0, 5.0] {
        let id = id_of(&run(&mut s, "shape.drop", json!({"master": "bpmn.start-event", "stencil": "bpmn", "page": 1, "x": x, "y": 5.0})));
        run(&mut s, "shape.set_text", json!({"id": id, "text": "Order received"}));
    }
    run(&mut s, "process.check_diagram", json!({}));
    let list = run(&mut s, "process.issues", json!({}));
    // Only the two starts of one name have a fix button: the other rules that they raise have none.
    let has_the_right_fix = |issue: &Value| match issue["name_u"].as_str() {
        Some("DuplicateElementName") => issue["fix"]["action"] == "select_all",
        _ => issue["fix"].is_null(),
    };
    assert!(list["issues"].as_array().unwrap().iter().all(has_the_right_fix), "{list}");
    let held = |s: &Session| -> Vec<(u32, Option<u32>, Option<u32>)> {
        doc(s).validation.issues.iter().map(|issue| (issue.rule, issue.page, issue.shape)).collect()
    };
    let before = held(&s);
    assert_eq!(before.iter().map(|issue| issue.0).collect::<Vec<_>>(), [16, 16, 18, 18]);
    let dir = Dir::new();
    for name in ["names.vsdx", "names.odg", "names.diacraft"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut back = Session::isolated();
        back.execute("file.open", &json!({"path": dir.path(name)})).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(held(&back), before, "{name}");
        let rules = &doc(&back).validation.rule_sets[0].rules;
        assert!(rules.iter().filter(|rule| [16, 18].contains(&rule.id)).all(|rule| rule.filter.is_empty() && rule.test.is_empty()), "{name}");
    }
}
