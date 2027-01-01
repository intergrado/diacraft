//! **The report line of an organization chart takes the chart's top-to-bottom route when it is dropped by hand and stays as it was when the command makes it**:
//! a chart of one manager and three reports in two looks, made by `orgchart.link` and by hand from the stencil's Dynamic connector, with one report moved by
//! hand; the corners of its line before and after are held to their numbers.

use diacraft_engine::Session;
use diacraft_engine::draw::connector_path;
use serde_json::json;

use crate::draw::connect::connectors::connect_style::cell;
use crate::draw::shapes::edit::{doc, id_of};
use crate::{blank_session, run};

/// The two looks of the organization chart stencil whose report lines are followed.
const LOOKS: [&str; 2] = ["orgchart", "orgchart-shaded"];

/// How far the first report is moved by hand, in inches.
const MOVE: P = (1.25, -0.75);

/// The corners of the line of the first report before and after the hand move, for each look: as the command makes the chart (`orgchart.link` and `orgchart.layout`), and as
/// the chart is made by hand from the stencil's Dynamic connector. The command's line is a plain connector between two points, whose first leg is half the page's space between lines long.
/// The line made by hand has the chart's own style, whose last leg is short. Moved, the first report is half behind the second, so its line goes round the second: from the side of the manager
/// and straight down.
const CORNERS: [(&str, &[P]); 8] = [
    ("orgchart command before", &[(4.25, 9.0625), (4.25, 8.8125), (2.125, 8.8125), (2.125, 8.5625)]),
    ("orgchart command after", &[(4.25, 9.0625), (4.25, 8.8125), (3.375, 8.8125), (3.375, 7.8125)]),
    ("orgchart hand before", &[(4.25, 9.0625), (4.25, 6.125), (2.0, 6.125), (2.0, 5.9375)]),
    ("orgchart hand after", &[(3.4375, 9.5), (3.25, 9.5), (3.25, 5.1875)]),
    ("orgchart-shaded command before", &[(4.25, 9.0625), (4.25, 8.8125), (2.125, 8.8125), (2.125, 8.5625)]),
    ("orgchart-shaded command after", &[(4.25, 9.0625), (4.25, 8.8125), (3.375, 8.8125), (3.375, 7.8125)]),
    ("orgchart-shaded hand before", &[(4.25, 9.0625), (4.25, 6.125), (2.0, 6.125), (2.0, 5.9375)]),
    ("orgchart-shaded hand after", &[(3.4375, 9.5), (3.25, 9.5), (3.25, 5.1875)]),
];

type P = (f64, f64);

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

fn drop_position(s: &mut Session, look: &str, kind: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": format!("{look}.{kind}"), "stencil": look, "page": 1, "x": x, "y": y})))
}

/// A chart of an executive and three managers made by `orgchart.link` and laid out by `orgchart.layout`. → the session, the three reports and the three report lines.
fn command_chart(look: &str) -> (Session, Vec<u32>, Vec<u32>) {
    let mut s = blank_session();
    let boss = drop_position(&mut s, look, "executive", 4.25, 9.5);
    let reports: Vec<u32> = [(2.0, 5.5), (4.25, 5.5), (6.5, 5.5)].into_iter().map(|(x, y)| drop_position(&mut s, look, "manager", x, y)).collect();
    let lines: Vec<u32> = reports
        .iter()
        .map(|&report| {
            let made = run(&mut s, "orgchart.link", json!({"id": report, "manager": boss, "page": 1}));
            u32::try_from(made["connector"].as_u64().expect("a connector")).expect("a shape id")
        })
        .collect();
    run(&mut s, "orgchart.layout", json!({"layout": "top_to_bottom", "spacing": 0.5, "page": 1}));
    (s, reports, lines)
}

/// The same chart made by hand: the positions dropped one by one, and each report joined to the manager by the stencil's Dynamic connector. → the session, the reports and
/// the lines.
fn hand_chart(look: &str) -> (Session, Vec<u32>, Vec<u32>) {
    let mut s = blank_session();
    let boss = drop_position(&mut s, look, "executive", 4.25, 9.5);
    let reports: Vec<u32> = [(2.0, 5.5), (4.25, 5.5), (6.5, 5.5)].into_iter().map(|(x, y)| drop_position(&mut s, look, "manager", x, y)).collect();
    let lines: Vec<u32> = reports
        .iter()
        .map(|&report| {
            let master = format!("{look}.dynamic-connector");
            id_of(&run(&mut s, "connector.add", json!({"from": {"id": boss}, "to": {"id": report}, "page": 1, "stencil": look, "master": master})))
        })
        .collect();
    (s, reports, lines)
}

fn corners(s: &Session, id: u32) -> Vec<P> {
    connector_path(doc(s), 1, id).unwrap_or_else(|| panic!("connector {id} has a path")).points
}

/// Moves `report` by hand.
fn move_by_hand(s: &mut Session, report: u32) {
    run(s, "shape.move", json!({"ids": [report], "dx": MOVE.0, "dy": MOVE.1, "page": 1}));
}

#[test]
fn an_organization_chart_moved_by_hand_has_its_route_before_and_after_in_two_looks() {
    let mut got: Vec<(String, Vec<P>)> = Vec::new();
    let mut cells: Vec<(&str, Option<f64>, f64)> = Vec::new();
    for look in LOOKS {
        // The command makes the chart; the first report is moved by hand.
        let (mut s, reports, lines) = command_chart(look);
        got.push((format!("{look} command before"), corners(&s, lines[0])));
        move_by_hand(&mut s, reports[0]);
        got.push((format!("{look} command after"), corners(&s, lines[0])));

        // The chart made by hand from the Dynamic connector: its line says the organization chart style and no straight-lined appearance of its own.
        let (mut s, reports, lines) = hand_chart(look);
        let d = doc(&s);
        cells.push((look, cell(d, lines[0], "ShapeRouteStyle"), cell(d, lines[0], "ConLineRouteExt").unwrap_or(0.0)));
        got.push((format!("{look} hand before"), corners(&s, lines[0])));
        move_by_hand(&mut s, reports[0]);
        got.push((format!("{look} hand after"), corners(&s, lines[0])));
    }
    let want_cells: Vec<(&str, Option<f64>, f64)> = LOOKS.iter().map(|&look| (look, Some(3.0), 0.0)).collect();
    assert_eq!(cells, want_cells, "the route cells of the hand-made report lines; the corners are {got:?}");
    let same = got.len() == CORNERS.len()
        && got
            .iter()
            .zip(CORNERS)
            .all(|((name, have), (row, want))| name == row && have.len() == want.len() && have.iter().zip(want).all(|(a, b)| near(*a, *b)));
    assert!(same, "the corners of the report lines are {got:?}");
}
