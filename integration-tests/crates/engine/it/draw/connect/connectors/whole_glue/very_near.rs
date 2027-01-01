//! The line on the whole of two boxes with a small gap between them or none, against `very_near.tsv`: through the gap where its last leg has room there, else with one
//! bend that fits, and else round both boxes. The words above the table say what its columns hold.
//!
//! The rows of one style and one color scheme are one drawing: the connector is made with the second box at the first row's place, and the second box is then moved from row to row. A line nobody
//! routes, a figure's say, keeps the sides that face each other.

use diacraft_engine::Session;
use diacraft_testkit_base::tsv::{self, Row};
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, num, route};
use crate::support::stencil_box::stencil_box;
use crate::{check_session, run};

const TABLE: &str = include_str!("very_near.tsv");

/// How far a corner may stand from its place in the table, which has four decimals.
const NEAR: f64 = 1.0e-4;

/// The middle of the first box on the page.
const MIDDLE: P = (4.0, 5.0);

type P = (f64, f64);

/// A box of `size` with a connection point at the middle of each side, its middle at `at`.
fn boxed(s: &mut Session, at: P, size: P) -> u32 {
    stencil_box(s, [[at.0 - size.0 / 2.0, at.1 - size.1 / 2.0], [at.0 + size.0 / 2.0, at.1 + size.1 / 2.0]])
}

/// A new drawing whose page routes by `style` and has the color scheme `scheme`. Nothing splits a line there.
fn drawing(style: i64, scheme: i64) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "page.set_routing", json!({"split": false}));
    for (cell, number) in [("RouteStyle", style), ("ColorSchemeIndex", scheme)] {
        run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": cell, "formula": number.to_string()}));
    }
    s
}

fn place(row: &Row) -> P {
    (MIDDLE.0 + row.f64("dx"), MIDDLE.1 + row.f64("dy"))
}

/// The corners a row gives, on the page.
fn corners(row: &Row) -> Vec<P> {
    let corner =
        |text: &str| text.split_once(',').map(|(x, y)| (MIDDLE.0 + x.parse::<f64>().unwrap(), MIDDLE.1 + y.parse::<f64>().unwrap())).unwrap();
    row.get("points").split(' ').map(corner).collect()
}

/// What is wrong with connector `c`, which is to run as `row` says, its end cells at the two ends of its line.
fn off(s: &Session, c: u32, row: &Row) -> Option<String> {
    let (d, got, want) = (doc(s), route(doc(s), c), corners(row));
    let near = |a: P, b: P| (a.0 - b.0).abs() <= NEAR && (a.1 - b.1).abs() <= NEAR;
    let ends = [(num(d, c, "BeginX"), num(d, c, "BeginY")), (num(d, c, "EndX"), num(d, c, "EndY"))];
    let same =
        got.len() == want.len() && got.iter().zip(&want).all(|(a, b)| near(*a, *b)) && near(ends[0], want[0]) && near(ends[1], want[want.len() - 1]);
    let told = |line: &[P]| line.iter().map(|p| format!("{:.4},{:.4}", p.0 - MIDDLE.0, p.1 - MIDDLE.1)).collect::<Vec<_>>().join(" ");
    let what = ["style", "scheme", "dx", "dy"].map(|column| row.get(column)).join(" ");
    (!same).then(|| format!("{what}: runs {}, want {}", told(&got), told(&want)))
}

/// Draws each row of the table whose style is one of `styles`: `count` rows.
#[track_caller]
fn assert_styles(styles: &[i64], count: usize) {
    let rows: Vec<Row> = tsv::rows(TABLE).into_iter().filter(|row| styles.contains(&row.i64("style"))).collect();
    assert_eq!(rows.len(), count, "the rows of the styles {styles:?}");
    let mut wrong = Vec::new();
    for group in rows.chunk_by(|a, b| ["style", "scheme"].iter().all(|column| a.get(column) == b.get(column))) {
        let mut s = drawing(group[0].i64("style"), group[0].i64("scheme"));
        let mut at = place(&group[0]);
        let (a, b) = (boxed(&mut s, MIDDLE, (1.0, 0.6)), boxed(&mut s, at, (0.8, 0.7)));
        let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})));
        for row in group {
            let to = place(row);
            if to != at {
                run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": to.0 - at.0, "dy": to.1 - at.1}));
                at = to;
            }
            wrong.extend(off(&s, c, row));
        }
        assert_eq!(check_session(&s), Ok(()));
    }
    assert!(wrong.is_empty(), "{} of {count} lines run another way:\n{}", wrong.len(), wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn a_right_angle_and_a_network_line_turn_once_beside_near_boxes_or_go_round_them() {
    assert_styles(&[0, 9], 108);
}

#[test]
fn a_flowcharts_line_halves_its_turn_until_it_has_room_and_goes_round_boxes_that_touch() {
    assert_styles(&[5, 6], 108);
}

#[test]
fn an_organization_charts_line_has_five_legs_between_boxes_beside_each_other() {
    assert_styles(&[3, 4], 108);
}

#[test]
fn a_simple_line_halves_its_turn_twice_at_the_most_and_then_goes_round_the_two_boxes() {
    assert_styles(&[17, 18, 21, 22], 216);
}

#[test]
fn a_figure_that_nobody_routes_keeps_its_ends_on_the_sides_that_face_each_other() {
    let mut s = drawing(0, 1);
    let (a, b) = (boxed(&mut s, MIDDLE, (1.0, 0.6)), boxed(&mut s, (4.95, 5.1), (0.8, 0.7)));
    let master = json!({"page": 1, "stencil": "dimensioning-engineering", "master": "dimensioning-engineering.horizontal", "from": {"id": a}, "to": {"id": b}});
    let c = id_of(&run(&mut s, "connector.add", master));
    let d = doc(&s);
    assert_eq!([num(d, c, "BeginX"), num(d, c, "EndX")].map(|x| (x * 1.0e6).round() / 1.0e6), [4.5, 4.55]);
}
