//! One file with as much of everything as a file may hold at once, or a share of that.

use super::make::{activity, common, drawn, file, flow, key, lane_set, node, page, process, task, text};
use super::model::{Bounds, Collaboration, File, Key, Lane, Node, Participant, Plane, Row, Scope, SubProcess, Work};

/// The most points of one edge.
const POINTS_EACH: u32 = 10_000;

/// `file` with a small box for every shape and two points for every edge, so that no place is past a limit.
pub fn close_together(mut file: File) -> File {
    for page in &mut file.pages {
        for shape in &mut page.diagram.shapes {
            shape.bounds = Bounds { x: 10.0, y: 10.0, width: 80.0, height: 60.0 };
        }
        for edge in &mut page.diagram.edges {
            edge.points = vec![(0.0, 0.0), (10.0, 10.0)];
        }
    }
    file
}

pub fn row(at: u32) -> Row {
    Row { name: text(&format!("R{at}")), ..Row::default() }
}

/// A sub-process with 31 sub-processes one inside the next in it, their keys from 1.
fn thirty_two_deep() -> Node {
    let sub =
        |shape, content| node(shape, "", activity(Work::SubProcess { sort: SubProcess::Plain, is_triggered: false, content, page_rows: Vec::new() }));
    (2..=32).fold(sub(1, Scope::default()), |inner, shape| sub(shape, Scope { nodes: vec![inner], ..Scope::default() }))
}

/// A file with as much of everything as it may hold at once, each number divided by `part`: 128 pages, 5,000 shapes, 8,000 flows, 256 pools, 128 lanes in one, 200,000 points with 10,000 to
/// one edge and 512 rows of an element. Its sub-processes are 32 deep, whatever the part.
pub fn everything_at_its_limit(part: u32) -> File {
    let (pages, pools, lanes) = (128 / part, 256 / part, 128 / part);
    let pool = Key::PoolProcess { page: 1, shape: 30_000 };
    let participant = |shape| Participant { common: common(key(shape), ""), process: (shape == 30_000).then_some(pool), is_many: false };
    let collaboration = Collaboration {
        common: common(Key::Collaboration(1), ""),
        participants: (30_000..30_000 + pools).map(participant).collect(),
        flows: Vec::new(),
        artifacts: Vec::new(),
        page_rows: Vec::new(),
    };
    let lanes = (20_000..20_000 + lanes).map(|shape| Lane { common: common(key(shape), "L"), members: Vec::new() }).collect();
    let mut steps = vec![thirty_two_deep()];
    steps.extend((1_000..1_000 + 5_000 / part - 32 - (pages - 1)).map(|shape| task(shape, "Work")));
    steps[1].common.rows = (0..512 / part).map(row).collect();
    let flows = (40_000..40_000 + 8_000 / part).map(|shape| flow(shape, 1_000, 1_001)).collect();
    let content = Scope { lanes: vec![lane_set("", lanes)], nodes: steps, flows, ..Scope::default() };
    let mut all = vec![page(1, Plane::Collaboration, Some(collaboration), vec![process(pool, "Pool", content)])];
    all.extend((2..=pages).map(|number| {
        let mut step = task(1, "");
        step.common.key = Key::Shape { page: number, shape: 1 };
        let content = Scope { nodes: vec![step], ..Scope::default() };
        page(number, Plane::Process, None, vec![process(Key::PageProcess(number), "", content)])
    }));
    let mut whole = close_together(drawn(file(all)));
    // Every edge has two points already, and the first ones get as many more as one may have.
    let mut left = (200_000 - 2 * 8_000) / part;
    for edge in &mut whole.pages[0].diagram.edges {
        let more = left.min(POINTS_EACH - 2);
        left -= more;
        edge.points = (0..2 + more).map(|point| (f64::from(point % 100), 0.0)).collect();
    }
    whole
}
