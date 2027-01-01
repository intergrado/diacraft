use diacraft_doc::{CellAddr, RowKey};

use super::*;
use crate::solutions::process::graph::ProcessGraph;
use crate::solutions::process::graph::tests::{at, data, drop_at, element, graph_of, put, run, session, set_data, text};
use crate::solutions::process::words::Word;

const TASK: ElementKind = ElementKind::Task { task: Task::Plain, repeats: Repeats::No, for_compensation: false };

fn sub_process(is_expanded: bool, boundary: Boundary) -> ElementKind {
    ElementKind::SubProcess { is_expanded, boundary, repeats: Repeats::No, for_compensation: false, is_transaction: false, is_ad_hoc: false }
}

fn event(position: Position, trigger: Trigger) -> ElementKind {
    ElementKind::Event { position, trigger }
}

fn gateway(gateway: Gateway) -> ElementKind {
    ElementKind::Gateway { gateway, has_marker: false }
}

/// The kind of `master` dropped with its rows set by the Shape Data command. No word of a menu is odd.
fn kind_with(master: &str, rows: &[(&str, serde_json::Value)]) -> ElementKind {
    let mut s = session();
    let id = drop_at(&mut s, master, 4.0, 5.0);
    for (row, value) in rows {
        set_data(&mut s, id, row, value.clone());
    }
    let graph = graph_of(&s);
    let element = element(&graph, id);
    assert!(!element.odd_words, "{master} {rows:?}");
    element.kind
}

/// The kind of `master` dropped with its cells written by hand, and whether a word is odd. `None` for no element.
fn kind_of_cells(master: &str, cells: &[(CellAddr, &str)]) -> Option<(ElementKind, bool)> {
    let mut s = session();
    let id = drop_at(&mut s, master, 4.0, 5.0);
    let mut doc = s.document().unwrap().clone();
    for (addr, value) in cells {
        put(&mut doc, id, addr, text(value));
    }
    let graph = ProcessGraph::read(&doc, 1).unwrap();
    graph.elements.iter().find(|element| element.shape == id).map(|element| (element.kind, element.odd_words))
}

fn categories() -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name("msvShapeCategories"), "Value")
}

#[test]
fn each_master_of_the_stencil_is_of_its_kind() {
    let masters = [
        ("task", TASK),
        ("gateway", gateway(Gateway::Exclusive)),
        ("start-event", event(Position::Start, Trigger::None)),
        ("intermediate-event", event(Position::Intermediate, Trigger::None)),
        ("end-event", event(Position::End, Trigger::None)),
        ("sub-process", sub_process(false, Boundary::Default)),
        ("expanded-sub-process", sub_process(true, Boundary::Default)),
        ("call-activity", sub_process(false, Boundary::Call)),
        ("data-object", ElementKind::Data),
        ("data-store", ElementKind::Store),
        ("message", ElementKind::Message),
        ("text-annotation", ElementKind::Annotation),
        ("group", ElementKind::Group),
        ("pool", ElementKind::Pool),
        ("lane", ElementKind::Lane),
    ];
    for (master, kind) in masters {
        assert_eq!(kind_with(master, &[]), kind, "{master}");
        let is_flow_object =
            matches!(kind, ElementKind::Event { .. } | ElementKind::Task { .. } | ElementKind::SubProcess { .. } | ElementKind::Gateway { .. });
        assert_eq!((kind.is_flow_object(), kind.is_expanded()), (is_flow_object, master == "expanded-sub-process"), "{master}");
    }
}

#[test]
fn each_word_of_a_tasks_menu_is_read() {
    for task in Task::ITEMS {
        assert_eq!(
            kind_with("task", &[("BpmnTaskType", task.word().into())]),
            ElementKind::Task { task: *task, repeats: Repeats::No, for_compensation: false }
        );
    }
    for repeats in Repeats::ITEMS {
        let kind = ElementKind::Task { task: Task::Plain, repeats: *repeats, for_compensation: false };
        assert_eq!(kind_with("task", &[("BpmnLoopType", repeats.word().into())]), kind);
    }
    let kind = ElementKind::Task { task: Task::Plain, repeats: Repeats::No, for_compensation: true };
    assert_eq!(kind_with("task", &[("BpmnIsForCompensation", true.into())]), kind);
    assert_eq!(kind_with("task", &[("BpmnTaskType", "Abstract".into())]), TASK, "an abstract task is a plain one");
}

#[test]
fn an_activity_is_a_task_or_a_sub_process_as_its_rows_say() {
    assert_eq!(kind_with("task", &[("BpmnActivityType", "Sub-Process".into())]), sub_process(false, Boundary::Default));
    assert_eq!(kind_with("sub-process", &[("BpmnActivityType", "Task".into())]), TASK);
    assert_eq!(kind_with("task", &[("BpmnBoundaryType", "Call".into())]), sub_process(false, Boundary::Call), "a task that calls is a call activity");
    // A shape whose activity row is empty is what its category says.
    for (master, kind) in [("task", TASK), ("sub-process", sub_process(false, Boundary::Default))] {
        assert_eq!(kind_of_cells(master, &[(data("BpmnActivityType"), "")]), Some((kind, false)), "{master}");
    }
}

#[test]
fn each_word_of_a_sub_processs_menu_is_read() {
    for (master, is_expanded) in [("sub-process", false), ("expanded-sub-process", true)] {
        for boundary in Boundary::ITEMS {
            assert_eq!(kind_with(master, &[("BpmnBoundaryType", boundary.word().into())]), sub_process(is_expanded, *boundary), "{master}");
        }
        let marked = [
            ("BpmnLoopType", "Sequential MultiInstance".into()),
            ("BpmnIsForCompensation", true.into()),
            ("BpmnIsATransaction", true.into()),
            ("BpmnAdHoc", true.into()),
        ];
        let kind = ElementKind::SubProcess {
            is_expanded,
            boundary: Boundary::Default,
            repeats: Repeats::Sequential,
            for_compensation: true,
            is_transaction: true,
            is_ad_hoc: true,
        };
        assert_eq!(kind_with(master, &marked), kind, "{master}");
    }
}

#[test]
fn each_position_and_each_trigger_of_an_events_menu_is_read() {
    for position in Position::ITEMS {
        assert_eq!(kind_with("intermediate-event", &[("BpmnEventType", position.word().into())]), event(*position, Trigger::None));
    }
    for trigger in Trigger::ITEMS {
        // The list of the row differs from master to master: Terminate is an end event's alone, Timer no end event's.
        let (master, position) = match trigger {
            Trigger::Terminate => ("end-event", Position::End),
            _ => ("intermediate-event", Position::Intermediate),
        };
        assert_eq!(kind_with(master, &[("BpmnTriggerOrResult", trigger.word().into())]), event(position, *trigger));
    }
}

#[test]
fn each_gateway_of_the_menu_is_read_and_the_marker_is_that_of_the_one_that_decides_on_data() {
    for item in Gateway::ITEMS {
        assert_eq!(kind_with("gateway", &[("BpmnGatewayType", item.word().into())]), gateway(*item));
    }
    assert_eq!(kind_with("gateway", &[("BpmnExclusiveType", "Event".into())]), gateway(Gateway::EventBased));
    assert_eq!(kind_with("gateway", &[("BpmnMarkerVisible", true.into())]), ElementKind::Gateway { gateway: Gateway::Exclusive, has_marker: true });
    let marker_and = |row: &'static str, word: &'static str| kind_with("gateway", &[("BpmnMarkerVisible", true.into()), (row, word.into())]);
    assert_eq!(marker_and("BpmnExclusiveType", "Event"), gateway(Gateway::EventBased), "the marker of another gateway says nothing");
    assert_eq!(marker_and("BpmnGatewayType", "Parallel"), gateway(Gateway::Parallel));
    // What decides an exclusive gateway says nothing of another.
    assert_eq!(kind_with("gateway", &[("BpmnExclusiveType", "Event".into()), ("BpmnGatewayType", "Inclusive".into())]), gateway(Gateway::Inclusive));
}

#[test]
fn a_word_is_read_in_any_letter_case_and_with_blanks_round_it() {
    let service = ElementKind::Task { task: Task::Service, repeats: Repeats::No, for_compensation: false };
    assert_eq!(kind_of_cells("task", &[(data("BpmnTaskType"), " sERVICE ")]), Some((service, false)));
    assert_eq!(kind_of_cells("task", &[(data("BpmnElementType"), "SUB-PROCESS"), (categories(), "bpmn; tASK ")]), Some((TASK, false)));
    assert_eq!(kind_of_cells("gateway", &[(data("BpmnExclusiveType"), "EVENT")]), Some((gateway(Gateway::EventBased), false)));
    assert_eq!(kind_of_cells("start-event", &[(data("BpmnEventType"), "end")]), Some((event(Position::End, Trigger::None), false)));
}

#[test]
fn a_word_that_is_no_item_gives_the_first_item_and_is_odd_and_an_empty_row_is_not_odd() {
    let rows = [
        ("task", "BpmnTaskType", TASK),
        ("task", "BpmnLoopType", TASK),
        ("task", "BpmnBoundaryType", TASK),
        ("task", "BpmnIsForCompensation", TASK),
        ("task", "BpmnActivityType", TASK),
        ("task", "BpmnElementType", TASK),
        ("sub-process", "BpmnBoundaryType", sub_process(false, Boundary::Default)),
        ("sub-process", "BpmnIsATransaction", sub_process(false, Boundary::Default)),
        ("sub-process", "BpmnAdHoc", sub_process(false, Boundary::Default)),
        ("intermediate-event", "BpmnEventType", event(Position::Start, Trigger::None)),
        ("intermediate-event", "BpmnTriggerOrResult", event(Position::Intermediate, Trigger::None)),
        ("gateway", "BpmnGatewayType", gateway(Gateway::Exclusive)),
        ("gateway", "BpmnExclusiveType", gateway(Gateway::Exclusive)),
        ("gateway", "BpmnMarkerVisible", gateway(Gateway::Exclusive)),
    ];
    for (master, row, kind) in rows {
        assert_eq!(kind_of_cells(master, &[(data(row), "Orbit")]), Some((kind, true)), "{master} {row}");
        assert_eq!(kind_of_cells(master, &[(data(row), "")]), Some((kind, false)), "{master} {row} empty");
    }
    // An event or a transaction starts no task: its border has two items alone.
    assert_eq!(kind_of_cells("task", &[(data("BpmnBoundaryType"), "Transaction")]), Some((TASK, true)));
}

#[test]
fn a_shape_whose_categories_and_rows_fit_no_one_figure_is_of_an_unknown_kind() {
    for (what, cells) in [("two figures", (categories(), "Task;Gateway")), ("a row of another figure", (data("BpmnElementType"), "Gateway"))] {
        assert_eq!(kind_of_cells("task", &[cells]), Some((ElementKind::Unknown, false)), "{what}");
    }
    assert!(!ElementKind::Unknown.is_flow_object());
    // Two words for one figure are no quarrel.
    assert_eq!(kind_of_cells("task", &[(categories(), "Task;Collapsed Sub-Process")]).map(|found| found.0), Some(TASK));
}

#[test]
fn a_shape_with_the_category_or_the_row_alone_is_no_element() {
    assert_eq!(kind_of_cells("task", &[(categories(), "")]), None, "no category");
    assert_eq!(kind_of_cells("task", &[(categories(), "Tasks;CFF List")]), None, "no category of a figure");
    let mut s = session();
    let plain =
        u32::try_from(run(&mut s, "shape.drop", serde_json::json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}))["id"].as_u64().unwrap())
            .unwrap();
    let mut doc = s.document().unwrap().clone();
    put(&mut doc, plain, &categories(), text("Task"));
    assert!(ProcessGraph::read(&doc, 1).unwrap().elements.is_empty(), "no row");
    put(&mut doc, plain, &data("BpmnElementType"), text("Sub-Process"));
    let graph = ProcessGraph::read(&doc, 1).unwrap();
    assert_eq!(graph.elements[at(&graph, plain)].kind, TASK, "both, on a shape of another stencil");
}

#[test]
fn a_receive_task_that_says_so_and_what_waits_for_the_first_event_start_a_process() {
    let yes = || ("BpmnInstantiate", serde_json::json!(true));
    let word = |row: &'static str, value: &str| (row, serde_json::json!(value));
    for (master, rows, expected) in [
        ("task", vec![word("BpmnTaskType", "Instantiating Receive")], true),
        ("task", vec![word("BpmnTaskType", "Receive"), yes()], true),
        ("task", vec![word("BpmnTaskType", "Receive")], false),
        ("task", vec![word("BpmnTaskType", "Send"), yes()], false),
        ("sub-process", vec![yes()], false),
        ("gateway", vec![word("BpmnGatewayType", "Exclusive Event (Instantiate)")], true),
        ("gateway", vec![word("BpmnGatewayType", "Parallel Event (Instantiate)")], true),
        ("gateway", vec![word("BpmnExclusiveType", "Event")], false),
    ] {
        let mut s = session();
        let id = drop_at(&mut s, master, 4.0, 5.0);
        for (row, value) in &rows {
            set_data(&mut s, id, row, value.clone());
        }
        assert_eq!(element(&graph_of(&s), id).instantiates, expected, "{master} {rows:?}");
    }
}
