//! What the making of the elements of a file costs, as a count of its work.

use std::sync::Arc;

use diacraft_bpmn::write::model::{File, NodeKind, Scope, Work};
use diacraft_doc::{Connect, Connects, Document, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::fill;
use crate::bpmnfile::write::{Choice, Pages, make};
use crate::bpmnfile::written::Told;

/// As many pages as a file may have.
const PAGES: u32 = 128;

/// A task without a master, as a file of another program may hold it.
fn task(id: u32) -> ShapeBuilder {
    let task = ShapeBuilder::new(id).row_cell("Property", None, RowKey::name("BpmnElementType"), "Value", "Sub-Process");
    task.row_cell("User", None, RowKey::name("msvShapeCategories"), "Value", "Task")
}

/// `PAGES` pages of `each` tasks, the first of each page with a link to the next page and that of the last to the first.
fn drawing(each: u32) -> Document {
    let mut doc = DocBuilder::new();
    for page in 1..=PAGES {
        let next = format!("Tab {}", page % PAGES + 1);
        let first = task(1).row_cell("Hyperlink", None, RowKey::name("Row_1"), "SubAddress", &next);
        let blank = PageBuilder::new().name(&format!("Tab {page}")).shape(first);
        doc = doc.page(page, (2..=each).map(task).fold(blank, PageBuilder::shape));
    }
    doc.build()
}

/// How many flow nodes `file` has, those in its sub-processes too.
fn nodes(file: &File) -> usize {
    let mut open: Vec<&Scope> = file.pages.iter().flat_map(|page| &page.processes).map(|process| &process.content).collect();
    let mut count = 0;
    while let Some(scope) = open.pop() {
        count += scope.nodes.len();
        open.extend(scope.nodes.iter().filter_map(|node| match &node.kind {
            NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } => Some(content),
            _ => None,
        }));
    }
    count
}

/// The shapes that the making of the file of `each` tasks a page visits, and those it visits to find one by its `ID`.
fn work(each: u32) -> (usize, u64) {
    let doc = drawing(each);
    crate::tally::draw::reset();
    diacraft_doc::work::reset();
    let mut told = Told::default();
    let file = fill(&doc, &Choice { pages: Pages::All, simulation: false, details: true }, &mut told).unwrap();
    let work = (crate::tally::draw::nodes_walked(), diacraft_doc::work::finds_visited());
    assert_eq!((file.pages.len(), nodes(&file)), (128, 128 * usize::try_from(each).unwrap()), "each page and each task is in the file once");
    work
}

/// 4,992 tasks on 128 pages that lead to each other cost three times what a third of them do: no page is read again for a link to it, and no shape is looked for in all of its page.
#[test]
fn three_times_the_tasks_are_three_times_the_work() {
    let (small, large) = (work(13), work(39));
    assert!(large.0 >= 4_992 && large.0 <= 3 * small.0, "{small:?} and {large:?} shapes visited");
    assert!(large.1 <= 3 * small.1 + 4_992, "{small:?} and {large:?} shapes visited to find one");
}

/// A plain line without a master.
fn line(id: u32) -> ShapeBuilder {
    ["BeginX", "BeginY", "EndX", "EndY"].iter().fold(ShapeBuilder::new(id), |shape, cell| shape.cell(cell, "1"))
}

/// Two tasks with `count` flows from the first to the second, every third of them an association and every third a plain line.
fn two_tasks(count: u32) -> Document {
    let of_kind = |id: u32, kind: &str| line(id).row_cell("Property", None, RowKey::name("BpmnConnectingObjectType"), "Value", kind);
    let flow = |id: u32| match id % 3 {
        0 => of_kind(id, "Sequence Flow"),
        1 => of_kind(id, "Association"),
        _ => line(id),
    };
    let ids = 3..count + 3;
    let page = ids.clone().map(flow).fold(PageBuilder::new().shape(task(1)).shape(task(2)), PageBuilder::shape);
    let mut doc = DocBuilder::new().page(1, page).build();
    let end = |from: u32, cell: &str, to: u32| Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(cell)),
        to_sheet: to,
        to_cell: Some(Arc::from("PinX")),
        ..Connect::default()
    };
    let rows = ids.flat_map(|id| [end(id, "BeginX", 1), end(id, "EndX", 2)]).collect();
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).connects = Connects::from_vec(rows);
    doc
}

/// 8,000 flows between two shapes cost four times what a fourth of them do: no flow looks through the page or through the glue of the others.
#[test]
fn four_times_the_flows_between_two_shapes_are_four_times_the_work() {
    let work = |count: u32| {
        let doc = two_tasks(count);
        crate::tally::draw::reset();
        diacraft_doc::work::reset();
        let made = make(&doc, &Choice { pages: Pages::All, simulation: false, details: true }).unwrap();
        assert_eq!((made.elements, made.flows), (2, usize::try_from(count).unwrap()), "each flow is in the file once");
        [crate::tally::draw::nodes_walked(), crate::tally::draw::connect_rows_read(), usize::try_from(diacraft_doc::work::finds_visited()).unwrap()]
    };
    let (small, large) = (work(2_000), work(8_000));
    assert!(large[1] >= 16_000, "{large:?}: the glue is read");
    for (small, large) in small.into_iter().zip(large) {
        assert!(large <= 4 * small + 100, "{small} and {large} in all");
    }
}
