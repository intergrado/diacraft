//! A diagram with more to remember, while its page is worked out, than there is room for beside it opens all the same, some shapes at a time, and holds what it holds where there is room.

use diacraft_calc::{Budget as Work, EvalOptions, Scope, commit_in, commit_scratch_estimate};
use diacraft_engine::Session;
use diacraft_engine::memory::Budget;
use diacraft_mxfile::Limits;
use diacraft_sheetxml::model::held_bytes_of;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::{Value, json};

use crate::support::native_common::Dir;

/// The memory a session may hold.
const ALL: u64 = diacraft_vsdx::MAX_MEMORY;

/// A diagram of `shapes` boxes with a word each, and `connectors` right-angle connectors, each from a box to the one below it. Their jetty is no number, so the reader cannot
/// draw them and the finishing step routes them.
fn diagram(shapes: usize, connectors: usize) -> Vec<u8> {
    let boxes = (0..shapes).map(|i| {
        let place = format!("<mxGeometry x=\"{}\" y=\"{}\" width=\"80\" height=\"40\" as=\"geometry\"/>", i % 100 * 120, i / 100 * 90);
        format!("<mxCell id=\"v{i}\" value=\"Shape {i}\" vertex=\"1\" parent=\"1\">{place}</mxCell>")
    });
    let connectors = (0..connectors).map(|i| {
        let from = i * 41 % (shapes - 100);
        let ends = format!("source=\"v{from}\" target=\"v{}\" style=\"edgeStyle=orthogonalEdgeStyle;jettySize=x;\"", from + 100);
        format!("<mxCell id=\"e{i}\" edge=\"1\" parent=\"1\" {ends}><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>")
    });
    mxfile(&[plain_page("P", &boxes.chain(connectors).collect::<String>())]).into_bytes()
}

/// Opens the file at `path` in a session that has `room` bytes for it. → what the open answers or refuses with, and the session.
fn open(path: &str, room: u64) -> (Result<Value, String>, Session) {
    let budget = Budget::private();
    let mut s = Session::with_budget(budget.clone());
    let others = budget.hold(ALL.saturating_sub(budget.held()).saturating_sub(room));
    let answer = s.execute("file.open", &json!({ "path": path })).map_err(|refusal| refusal.to_string());
    drop(others);
    (answer, s)
}

#[test]
fn a_diagram_opens_with_every_value_where_its_page_does_not_fit_whole() {
    let bytes = diagram(3_000, 20);
    let dir = Dir::new();
    let path = dir.write("large.drawio", &bytes);
    let mut read = diacraft_mxfile::read(&bytes, &Limits::default()).unwrap();
    let charged = read.report.model_bytes + bytes.len() as u64;
    let model = held_bytes_of([&read.doc], u64::MAX);
    let page = Scope::Page(read.doc.pages.get(0).unwrap().id);
    let estimate = commit_scratch_estimate(&read.doc, page);
    let held = commit_in(&mut read.doc, &Work::default(), EvalOptions::default(), page).stats.bytes_peak;
    drop(read);
    // Half of what the page holds while it is worked out, and what the reader asks for the file.
    let room = model + held / 2;
    assert!(room > charged, "{room} bytes, and the reader asks for {charged}");
    assert!(estimate > held / 2, "the page is estimated at {estimate} of the {held} bytes it holds");

    let (free, whole) = open(&path, ALL);
    let free = free.unwrap();
    assert_eq!(free["imported"]["routed"], 20);
    let (tight, parts) = open(&path, room);
    let tight = tight.unwrap();
    assert_eq!((&tight["imported"], &tight["file"]), (&free["imported"], &free["file"]));
    assert_eq!(parts.document().unwrap().pages, whole.document().unwrap().pages);

    let (refused, none) = open(&path, charged / 2);
    let words = refused.unwrap_err();
    assert!(words.contains("out_of_memory") && words.contains("for its shapes"), "{words}");
    assert!(none.document().is_none());
}

#[test]
#[ignore = "a measurement of time and memory, read by a person"]
fn measure_the_open_of_a_diagram_of_30000_shapes() {
    measure(&diagram(30_000, 20));
}

#[test]
#[ignore = "a measurement of time and memory, read by a person"]
fn measure_the_open_of_a_diagram_of_15000_shapes_and_as_many_connectors() {
    measure(&diagram(15_000, 15_000));
}

/// Prints what the diagram `bytes` takes to open: in rooms that hold the model and a tenth or a half of what its page is estimated at, and then in all the room there is. The most the process held is
/// read after each, so a later figure is that of the largest so far.
fn measure(bytes: &[u8]) {
    let dir = Dir::new();
    let path = dir.write("measured.drawio", bytes);
    let read = diacraft_mxfile::read(bytes, &Limits::default()).unwrap();
    let charged = read.report.model_bytes + bytes.len() as u64;
    let model = held_bytes_of([&read.doc], u64::MAX);
    let estimate = commit_scratch_estimate(&read.doc, Scope::Page(read.doc.pages.get(0).unwrap().id));
    drop(read);
    let most_held = || {
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        status.lines().find_map(|line| line.strip_prefix("VmHWM:").map(str::trim).map(str::to_owned)).unwrap_or_default()
    };
    println!("MEASURED file {} bytes, model {model}, asked by the reader {charged}, estimate {estimate}, process {}", bytes.len(), most_held());
    for (name, room) in [("a tenth", (model + estimate / 10).max(charged)), ("a half", (model + estimate / 2).max(charged)), ("all", ALL)] {
        let start = std::time::Instant::now();
        let (answer, _session) = open(&path, room);
        let said = answer.map_or_else(|refusal| refusal, |answer| answer["imported"]["notes"].to_string());
        println!("MEASURED {name}: room {room}, {:.1} s, process {}, {said}", start.elapsed().as_secs_f64(), most_held());
    }
}
