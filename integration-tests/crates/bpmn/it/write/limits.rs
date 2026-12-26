//! The limits of a file to write are the reader's, each written at the number and refused one past it, and the texts and rows that stand at them.

use std::time::Instant;

use diacraft_bpmn::write::{Ids, Refusal, model};
use diacraft_bpmn::{Drawing, MAX_FILE_BYTES};

use super::make::{activity, common, drawn, file, flow, key, lane_set, node, nodes, one_process, page, process, task, text};
use super::model::{Bounds, Called, Collaboration, Key, Lane, Node, Participant, Plane, Row, Scope, Work};
use super::most::{close_together, everything_at_its_limit, row};
use super::{try_written, written};

const SHAPES: &str = "this drawing has more than 5,000 BPMN shapes, the most that DiaCraft writes into one process model";
const FLOWS: &str = "this drawing has more than 8,000 flows, the most that DiaCraft writes into one process model";
const POOLS: &str = "this drawing has more than 256 pools, the most that DiaCraft writes into one process model";
const LANES: &str = "this drawing has more than 128 lanes in one pool, the most that DiaCraft writes into one process model";
const PAGES: &str = "this drawing has more than 128 pages, the most that DiaCraft writes into one process model. Export with fewer pages";
const POINTS_EACH: &str = "a connector of this drawing has more than 10,000 points, the most that DiaCraft writes into a process model for one";
const POINTS: &str = "this drawing has more than 200,000 points in its connectors, the most that DiaCraft writes into one process model";
const PLACE: &str = "this drawing has a place or a size more than 1,000,000 units from zero, the most that DiaCraft writes into a process model";
const ROWS: &str = "an element of this drawing has more than 512 rows of Shape Data, the most that DiaCraft writes into a process model for one";
const ATTRIBUTE: &str = "a text of this drawing takes more than 256 KiB in a process model, the most that DiaCraft writes into one";
const FILE: &str = "the process model of this drawing takes more than 16 MiB, the most that DiaCraft writes into one file";

fn refused(file: &model::File) -> String {
    match try_written(file) {
        Err(Refusal::Limit(words)) => words,
        other => panic!("{:?}", other.map(drop)),
    }
}

/// The drawing that the reader makes of the written `file`.
fn read(file: &model::File) -> Drawing {
    diacraft_bpmn::read(&try_written(file).unwrap().bytes, 1 << 30).unwrap()
}

fn tasks(count: u32) -> Vec<Node> {
    (1..=count).map(|shape| task(shape, "")).collect()
}

#[test]
fn five_thousand_shapes_are_written_and_one_more_is_refused() {
    let shapes = |count| close_together(nodes(tasks(count)));
    assert_eq!(read(&shapes(5_000)).pages[0].nodes.len(), 5_000);
    assert_eq!(refused(&shapes(5_001)), SHAPES);
}

#[test]
fn annotations_groups_and_data_are_shapes_too() {
    let mut mixed = nodes(tasks(4_999));
    let content = &mut mixed.pages[0].processes[0].content;
    let note = super::model::Artifact::Annotation { common: common(key(20_000), ""), text: text("n") };
    content.artifacts = vec![note, super::model::Artifact::Group { common: common(key(20_001), ""), value: text("G") }];
    assert_eq!(refused(&close_together(drawn(mixed))), SHAPES);
}

#[test]
fn eight_thousand_flows_are_written_and_one_more_is_refused() {
    let flows = |count| {
        let flows = (0..count).map(|at| flow(100 + at, 1, 2)).collect();
        close_together(one_process(Scope { nodes: tasks(2), flows, ..Scope::default() }))
    };
    assert_eq!(read(&flows(8_000)).pages[0].links.len(), 8_000);
    assert_eq!(refused(&flows(8_001)), FLOWS);
}

fn pools(count: u32) -> model::File {
    let participants = (1..=count).map(|shape| Participant { common: common(key(shape), ""), process: None, is_many: false }).collect();
    let collaboration =
        Collaboration { common: common(Key::Collaboration(1), ""), participants, flows: Vec::new(), artifacts: Vec::new(), page_rows: Vec::new() };
    close_together(drawn(file(vec![page(1, Plane::Collaboration, Some(collaboration), Vec::new())])))
}

#[test]
fn two_hundred_and_fifty_six_pools_are_written_and_one_more_is_refused() {
    assert_eq!(read(&pools(256)).pages[0].pools.len(), 256);
    assert_eq!(refused(&pools(257)), POOLS);
}

/// One pool with `count` lanes.
fn lanes(count: u32) -> model::File {
    let pool = Key::PoolProcess { page: 1, shape: 1 };
    let participant = Participant { common: common(key(1), "P"), process: Some(pool), is_many: false };
    let collaboration = Collaboration {
        common: common(Key::Collaboration(1), ""),
        participants: vec![participant],
        flows: Vec::new(),
        artifacts: Vec::new(),
        page_rows: Vec::new(),
    };
    let lanes = (2..=count + 1).map(|shape| Lane { common: common(key(shape), "L"), members: Vec::new() }).collect();
    let content = Scope { lanes: vec![lane_set("", lanes)], ..Scope::default() };
    close_together(drawn(file(vec![page(1, Plane::Collaboration, Some(collaboration), vec![process(pool, "", content)])])))
}

#[test]
fn a_hundred_and_twenty_eight_lanes_of_a_pool_are_written_and_one_more_is_refused() {
    assert_eq!(read(&lanes(128)).pages[0].pools[0].lanes.len(), 128);
    assert_eq!(refused(&lanes(129)), LANES);
}

/// `count` pages of one task each.
fn pages(count: u32) -> model::File {
    let one = |number| {
        let mut step = task(1, "");
        step.common.key = Key::Shape { page: number, shape: 1 };
        let content = Scope { nodes: vec![step], ..Scope::default() };
        page(number, Plane::Process, None, vec![process(Key::PageProcess(number), "", content)])
    };
    close_together(drawn(file((1..=count).map(one).collect())))
}

#[test]
fn a_hundred_and_twenty_eight_pages_are_written_and_one_more_is_refused_with_the_way_out() {
    assert_eq!(read(&pages(128)).pages.len(), 128);
    assert_eq!(refused(&pages(129)), PAGES);
}

/// One flow for each of `lengths`, with that many points in its edge.
fn with_points(lengths: &[usize]) -> model::File {
    let flows = (0..lengths.len()).map(|at| flow(100 + u32::try_from(at).unwrap(), 1, 2)).collect();
    let mut file = close_together(one_process(Scope { nodes: tasks(2), flows, ..Scope::default() }));
    for (edge, length) in file.pages[0].diagram.edges.iter_mut().zip(lengths) {
        edge.points = (0..*length).map(|at| ((at % 100) as f64, 0.0)).collect();
    }
    file
}

#[test]
fn ten_thousand_points_of_a_connector_are_written_and_one_more_is_refused() {
    assert_eq!(read(&with_points(&[10_000])).pages[0].links[0].path.len(), 10_000);
    assert_eq!(refused(&with_points(&[10_001])), POINTS_EACH);
}

#[test]
fn two_hundred_thousand_points_of_all_connectors_are_written_and_more_are_refused() {
    let mut most = vec![10_000; 20];
    assert_eq!(read(&with_points(&most)).pages[0].links.len(), 20);
    most.push(2);
    assert_eq!(refused(&with_points(&most)), POINTS);
}

/// A task whose shape, label and page `set` moves.
fn moved(set: impl FnOnce(&mut model::Diagram)) -> model::File {
    let mut file = nodes(tasks(1));
    set(&mut file.pages[0].diagram);
    file
}

#[test]
fn a_place_a_million_units_from_zero_is_written_and_one_past_it_is_refused() {
    let far = 1_000_000.0;
    let past = 1_000_000.001;
    let box_at = |x, y, width, height| Bounds { x, y, width, height };
    for (x, y, width, height) in [(far, -far, 80.0, 60.0), (-far, far, far, far)] {
        assert!(try_written(&moved(|diagram| diagram.shapes[0].bounds = box_at(x, y, width, height))).is_ok(), "{x} {y}");
    }
    for (x, y, width, height) in
        [(past, 0.0, 80.0, 60.0), (-past, 0.0, 80.0, 60.0), (0.0, past, 80.0, 60.0), (0.0, 0.0, past, 60.0), (0.0, 0.0, 80.0, past)]
    {
        let file = moved(|diagram| diagram.shapes[0].bounds = box_at(x, y, width, height));
        assert_eq!(refused(&file), PLACE, "{x} {y} {width} {height}");
    }
    let label = moved(|diagram| diagram.shapes[0].label = Some(Some(box_at(past, 0.0, 1.0, 1.0))));
    assert_eq!(refused(&label), PLACE);
    assert_eq!(refused(&moved(|diagram| diagram.page.height = past)), PLACE);
    let mut line = with_points(&[2]);
    line.pages[0].diagram.edges[0].points[1] = (0.0, -past);
    assert_eq!(refused(&line), PLACE);
}

#[test]
fn five_hundred_and_twelve_rows_of_an_element_are_written_and_one_more_is_refused() {
    let with = |of_element: u32, of_page: u32| {
        let mut file = nodes(tasks(1));
        let process = &mut file.pages[0].processes[0];
        process.content.nodes[0].common.rows = (0..of_element).map(row).collect();
        process.page_rows = (0..of_page).map(row).collect();
        file
    };
    assert!(try_written(&with(512, 512)).is_ok());
    assert_eq!(refused(&with(513, 0)), ROWS);
    assert_eq!(refused(&with(0, 513)), ROWS);
}

#[test]
fn an_attribute_of_256_kib_is_written_and_one_more_byte_is_refused() {
    let named = |length: usize| nodes(vec![task(1, &"a".repeat(length))]);
    assert!(try_written(&named(256 << 10)).is_ok());
    assert_eq!(refused(&named((256 << 10) + 1)), ATTRIBUTE);
}

#[test]
fn a_file_of_16_mib_is_written_and_one_more_byte_is_refused() {
    let padded = |length: usize| {
        let mut file = nodes(tasks(1));
        file.pages[0].processes[0].content.nodes[0].common.documentation = text(&"x".repeat(length));
        file
    };
    let least = try_written(&padded(1)).unwrap().bytes.len();
    let most = MAX_FILE_BYTES - least + 1;
    assert_eq!(try_written(&padded(most)).unwrap().bytes.len(), MAX_FILE_BYTES);
    assert_eq!(refused(&padded(most + 1)), FILE);
}

#[test]
fn a_documentation_of_32_768_characters_comes_back_whole() {
    let mut file = nodes(tasks(1));
    file.pages[0].processes[0].content.nodes[0].common.documentation = text(&"é".repeat(32_768));
    let drawing = read(&file);
    assert_eq!(drawing.pages[0].nodes[0].label.documentation.chars().count(), 32_768);
    assert!(drawing.notes.get(diacraft_bpmn::notes::class::TEXT_CUT).is_none());
}

#[test]
fn hostile_texts_ids_and_links_give_a_file_that_opens() {
    let name = "a<b>&\"\n\u{1}z";
    let call = |page: u32, shape: u32, of: u32| {
        let mut step = node(shape, "", activity(Work::Call(Called::Process(Key::PageProcess(of)))));
        step.common.key = Key::Shape { page, shape };
        step
    };
    let mut first = task(1, name);
    first.common.rows = vec![Row { name: text(&"n".repeat(10_000)), ..Row::default() }];
    let pages_of = |number: u32, nodes: Vec<Node>| {
        let content = Scope { nodes, ..Scope::default() };
        page(number, Plane::Process, None, vec![process(Key::PageProcess(number), "", content)])
    };
    // The two processes call each other.
    let mut file = drawn(file(vec![pages_of(1, vec![first, call(1, 2, 2)]), pages_of(2, vec![call(2, 3, 1)])]));
    file.kept = vec![(key(1), text("x\" y=\""))];
    file.namespace = Some(text("urn:a\nb"));
    let ids = Ids::of(&file);
    assert_eq!(ids.replaced(), [key(1)]);
    let result = try_written(&file).unwrap();
    assert_eq!(result.dropped, 1);
    let whole = written(&file);
    assert!(whole.contains("targetNamespace=\"urn:app.diacraft:bpmn\""), "{whole}");
    let drawing = diacraft_bpmn::read(whole.as_bytes(), 1 << 28).unwrap();
    assert_eq!(drawing.pages[0].nodes[0].label.name.as_ref(), "a<b>&\"\nz");
    assert_eq!(drawing.pages[0].nodes[0].label.id.as_ref(), "activity_1_1");
}

#[test]
fn a_file_with_everything_at_its_limit_is_written() {
    let file = everything_at_its_limit(1);
    let ids = Ids::of(&file);
    let start = Instant::now();
    let whole = diacraft_bpmn::write::write(&file, &ids, None).unwrap();
    println!("all limits: written {} bytes in {:?}", whole.bytes.len(), start.elapsed());
    let start = Instant::now();
    let read = diacraft_bpmn::read(&whole.bytes, 1 << 30);
    println!(
        "all limits: read in {:?}: {}",
        start.elapsed(),
        read.map_or_else(|error| error.to_string(), |drawing| format!("{} pages", drawing.pages.len()))
    );
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let peak = status.lines().find(|line| line.starts_with("VmHWM")).unwrap_or("VmHWM unknown");
    println!("all limits: {peak}");
}
