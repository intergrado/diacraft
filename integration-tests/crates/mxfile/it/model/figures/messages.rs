//! Messages between lifelines: each end lies on the stem, at the point that is nearest to the next point of its route, and is glued to that
//! point, so that messages keep their heights. Every place is the file's own, in px with y down.

use diacraft_doc::{Shape, Value};
use diacraft_mxfile::Read;

use crate::model::edge_vectors::{begin, edge, end, glue_of, only_connector, route, way};
use crate::model::mapping_vectors::shapes_model::{read_cells, top, vtx};

/// A lifeline as draw.io's palette has it.
const LIFELINE: &str = "shape=umlLifeline;perimeter=lifelinePerimeter;portConstraint=eastwest;html=1;";

/// The first `ToPart` of point glue: 100 plus the row.
const POINT: u32 = 100;

/// The `Connection` row an end is glued to: its index, the formulas of its place and its direction.
struct Row {
    ix: u32,
    x: Option<String>,
    y: Option<String>,
    dir: (f64, f64),
}

/// Two lifelines, `a` 100 by 300 px at (100, 200) and `b` the same at `b_at`, each with the keys `more`, and a connector with `keys` from `a` to `b` through `waypoints`.
fn message(more: &str, b_at: (f64, f64), keys: &str, waypoints: &[(f64, f64)]) -> Read {
    let inside = if waypoints.is_empty() { String::new() } else { way(waypoints) };
    let lifeline = |id: &str, (x, y): (f64, f64)| vtx(id, "1", &format!("{LIFELINE}{more}"), x, y, 100.0, 300.0);
    read_cells(&format!("{}{}{}", lifeline("a", (100.0, 200.0)), lifeline("b", b_at), edge("e", keys, "a", "b", &inside)))
}

/// The row of `shape` that an end is glued to, by its `ToPart`.
fn row_of(shape: &Shape, part: u32) -> Row {
    let ix = part.checked_sub(POINT).expect("point glue");
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Connection").expect("a Connection section");
    let row = section.rows.iter().find(|row| row.ix == Some(ix)).expect("the row the end is glued to");
    let formula = |cell: &str| row.cells.get(cell).and_then(|c| c.formula.text()).map(str::to_owned);
    let number = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or(f64::NAN);
    Row { ix, x: formula("X"), y: formula("Y"), dir: (number("DirX"), number("DirY")) }
}

/// The two ends of the only connector at their places (within 0.5 px), and the rows they are glued to.
#[track_caller]
fn ends(read: &Read, from: (f64, f64), to: (f64, f64)) -> [Row; 2] {
    let c = only_connector(read);
    for (name, at, want) in [("the begin", begin(&c), from), ("the end", end(&c), to)] {
        assert!((at.0 - want.0).abs() <= 0.5 && (at.1 - want.1).abs() <= 0.5, "{name}: {at:?} is not {want:?}");
    }
    let glue = glue_of(read, c.id);
    let shapes = top(read);
    ["BeginX", "EndX"].map(|cell| {
        let held = glue.iter().find(|g| g.0 == cell).expect("a glued end");
        let shape = shapes.iter().find(|s| s.id == held.2).expect("the shape it is glued to");
        assert!(held.4 >= POINT, "{cell} is glued to a point of the lifeline, and not to the whole of it: {}", held.4);
        row_of(shape, held.4)
    })
}

/// Each end is glued to a point in the middle of its lifeline, and a row the reader added faces no way.
#[track_caller]
fn on_upright_stems(rows: [Row; 2]) {
    for row in rows {
        assert_eq!(row.x.as_deref(), Some("Width*0.5"), "a point of the stem");
        if row.ix >= 4 {
            assert_eq!(row.dir, (0.0, 0.0), "a message leaves a stem to either side");
        }
    }
}

#[test]
fn v114_a_straight_message_lies_at_the_height_of_its_waypoint() {
    for (waypoint, more, height) in [
        ((300.0, 300.0), "", 300.0),
        ((300.0, 420.0), "", 420.0),
        // Held to the foot of the head, to the foot of the box, and to the top of the second head.
        ((300.0, 220.0), "", 240.0),
        ((300.0, 600.0), "", 500.0),
        ((300.0, 480.0), "lifelineMirror=1;", 460.0),
    ] {
        let read = message(more, (400.0, 200.0), "", &[waypoint]);
        on_upright_stems(ends(&read, (150.0, height), (450.0, height)));
    }
}

#[test]
fn v114_two_messages_from_either_side_have_two_heights() {
    // The first from the left and the second from the right, each through a waypoint of its own.
    let lifelines = format!("{}{}", vtx("a", "1", LIFELINE, 100.0, 200.0, 100.0, 300.0), vtx("b", "1", LIFELINE, 400.0, 200.0, 100.0, 300.0));
    for (source, target, height) in [("a", "b", 300.0), ("b", "a", 420.0)] {
        let read = read_cells(&format!("{lifelines}{}", edge("e", "", source, target, &way(&[(300.0, height)]))));
        let (from, to) = if source == "a" { (150.0, 450.0) } else { (450.0, 150.0) };
        on_upright_stems(ends(&read, (from, height), (to, height)));
    }
}

#[test]
fn v114_a_message_with_no_waypoint_is_level_with_the_centre_it_aims_at() {
    on_upright_stems(ends(&message("", (400.0, 200.0), "", &[]), (150.0, 350.0), (450.0, 350.0)));
    // A right-angle one is level with its own lifeline's centre at each end. Its route is the engine's to make.
    let read = message("", (400.0, 260.0), "edgeStyle=orthogonalEdgeStyle;", &[]);
    on_upright_stems(ends(&read, (150.0, 350.0), (450.0, 410.0)));
}

#[test]
fn v114_a_fixed_end_is_the_point_of_the_stem_nearest_to_its_place() {
    let read = message("", (400.0, 200.0), "exitX=1;exitY=0.25;", &[(300.0, 300.0)]);
    on_upright_stems(ends(&read, (150.0, 275.0), (450.0, 300.0)));
}

#[test]
fn v114_a_lifeline_turned_by_its_direction_has_its_stem_level() {
    let a = vtx("a", "1", &format!("{LIFELINE}direction=south;"), 100.0, 200.0, 300.0, 100.0);
    let b = vtx("b", "1", LIFELINE, 400.0, 200.0, 100.0, 300.0);
    let read = read_cells(&format!("{a}{b}{}", edge("e", "", "a", "b", &way(&[(200.0, 400.0)]))));
    let [first, second] = ends(&read, (200.0, 250.0), (450.0, 400.0));
    assert_eq!(first.y.as_deref(), Some("Height*0.5"), "a point of the level stem");
    assert_eq!((first.dir, second.dir), ((0.0, 0.0), (0.0, 0.0)));
}

/// A right-angle message with waypoints takes the height of the bend next to it, whatever its edge style, and its leg stands at a right angle to the stem, near the foot too.
#[test]
fn a_right_angle_message_leaves_the_stem_level() {
    // One waypoint has an upright leg through it, and the end is level with the centre it goes on to (S-R58 point 4). An elbow's two outer legs are level with its waypoint (point 3), and so
    // are the legs through two waypoints at one height.
    for (keys, waypoints, heights) in [
        ("edgeStyle=orthogonalEdgeStyle;", &[(300.0, 300.0)][..], (300.0, 350.0)),
        ("edgeStyle=orthogonalEdgeStyle;", &[(300.0, 495.0)], (495.0, 350.0)),
        ("edgeStyle=segmentEdgeStyle;", &[(300.0, 330.0)], (330.0, 350.0)),
        ("edgeStyle=elbowEdgeStyle;", &[(300.0, 420.0)], (420.0, 420.0)),
        ("edgeStyle=orthogonalEdgeStyle;", &[(250.0, 300.0), (350.0, 300.0)], (300.0, 300.0)),
    ] {
        let read = message("", (400.0, 200.0), keys, waypoints);
        on_upright_stems(ends(&read, (150.0, heights.0), (450.0, heights.1)));
        let points = route(&only_connector(&read));
        let level = |a: Option<&(f64, f64)>, b: Option<&(f64, f64)>| a.zip(b).is_some_and(|(a, b)| (a.1 - b.1).abs() < 0.01);
        assert!(level(points.first(), points.get(1)), "{keys} {waypoints:?}: the first leg is level: {points:?}");
        assert!(level(points.last(), points.iter().nth_back(1)), "{keys} {waypoints:?}: the last leg is level: {points:?}");
    }
}

/// A lifeline that lies over another has a message that leaves by its foot and meets the top of the other's stem.
#[test]
fn an_upright_message_runs_from_the_foot_of_a_stem_to_the_top_of_the_next() {
    let lifeline = "shape=umlLifeline;perimeter=lifelinePerimeter;html=1;";
    let cells = [
        vtx("a", "1", lifeline, 100.0, 100.0, 100.0, 300.0),
        vtx("b", "1", lifeline, 100.0, 600.0, 100.0, 300.0),
        edge("e", "edgeStyle=orthogonalEdgeStyle;", "a", "b", ""),
    ]
    .concat();
    on_upright_stems(ends(&read_cells(&cells), (150.0, 400.0), (150.0, 640.0)));
}

/// With no perimeter of its own a lifeline is its box, and an end there is glued to the whole shape as on any other.
#[test]
fn an_end_on_a_lifeline_with_no_perimeter_of_its_own_is_glued_to_the_whole_shape() {
    let lifeline = "shape=umlLifeline;html=1;";
    let cells =
        [vtx("a", "1", lifeline, 100.0, 200.0, 100.0, 300.0), vtx("b", "1", lifeline, 400.0, 200.0, 100.0, 300.0), edge("e", "", "a", "b", "")]
            .concat();
    let read = read_cells(&cells);
    let c = only_connector(&read);
    assert_eq!(begin(&c).0, 200.0, "on the side of the box");
    assert!(glue_of(&read, c.id).iter().all(|g| g.4 == 3), "{:?}", glue_of(&read, c.id));
}
