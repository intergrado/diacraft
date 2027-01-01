//! The sides that a line glued to the whole of two boxes takes, by its routing style, against the readings of `sides_by_style.tsv`: the ends and each corner within
//! [`NEAR`], and for a few of the shortest Zs the ends and the number of legs. The words above the table say what each of its columns holds.
//!
//! Each group of rows (one style, one kind of boxes, one page spacing) is one drawing: the connector is made with the second box at the first row's place, and the second box is then
//! moved from row to row.

use diacraft_engine::Session;
use diacraft_engine::draw::route_style_of;
use diacraft_testkit_base::tsv::{self, Row};
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, num, route};
use crate::support::stencil_box::stencil_box;
use crate::{check_session, run};

const TABLE: &str = include_str!("sides_by_style.tsv");

/// How far a corner may stand from where it was read, in inches.
const NEAR: f64 = 0.002;

/// The middle of the first box on the page.
const MIDDLE: P = (4.0, 5.0);

/// The columns that say which drawing a row is of.
const GROUP: [&str; 4] = ["style", "boxes", "avenue", "node"];

type P = (f64, f64);

/// A box of `size` whose middle is at `at`, with a connection point at the middle of each side or with none.
fn boxed(s: &mut Session, at: P, size: P, with_points: bool) -> u32 {
    let corners = [[at.0 - size.0 / 2.0, at.1 - size.1 / 2.0], [at.0 + size.0 / 2.0, at.1 + size.1 / 2.0]];
    if with_points {
        return stencil_box(s, corners);
    }
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": corners})))
}

/// The corners a row gives, on the page.
fn corners(row: &Row) -> Vec<P> {
    row.get("points")
        .split(' ')
        .map(|corner| {
            let (x, y) = corner.split_once(',').unwrap();
            (MIDDLE.0 + x.parse::<f64>().unwrap(), MIDDLE.1 + y.parse::<f64>().unwrap())
        })
        .collect()
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() <= NEAR && (a.1 - b.1).abs() <= NEAR
}

/// Whether connector `c` runs as `row` says, its end cells at the two ends of its line.
fn holds(s: &Session, c: u32, row: &Row) -> bool {
    let (d, line, want) = (doc(s), route(doc(s), c), corners(row));
    let ends = [(num(d, c, "BeginX"), num(d, c, "BeginY")), (num(d, c, "EndX"), num(d, c, "EndY"))];
    let (first, last) = (want[0], want[want.len() - 1]);
    let is_course = row.get("hold") == "legs" || line.iter().zip(&want).all(|(a, b)| near(*a, *b));
    is_course && line.len() == want.len() && near(line[0], first) && near(line[line.len() - 1], last) && near(ends[0], first) && near(ends[1], last)
}

/// Draws each row of the table whose style is one of `styles` and asserts that it holds, and that there are as many as `counts` says that hold the course, the legs and the rule's
/// line.
#[track_caller]
fn assert_styles(styles: &[i64], counts: [usize; 3]) {
    let rows: Vec<Row> = tsv::rows(TABLE).into_iter().filter(|row| styles.contains(&row.i64("style"))).collect();
    let (mut drawn, mut wrong) = ([0_usize; 3], Vec::new());
    for group in rows.chunk_by(|a, b| GROUP.iter().all(|column| a.get(column) == b.get(column))) {
        let first = &group[0];
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "us"}));
        let (avenue, node) = (first.f64("avenue"), first.f64("node"));
        run(&mut s, "page.set_routing", json!({"between_shapes": {"x": avenue, "y": avenue}, "connector_to_shape": {"x": node, "y": node}}));
        if first.i64("style") > 0 {
            let style = route_style_of(first.f64("style"));
            let mut cells = json!({"style": style.family()});
            if let Some(direction) = style.direction() {
                cells["direction"] = json!(direction);
            }
            run(&mut s, "page.set_routing", cells);
        }
        let with_points = first.get("boxes") == "points";
        let place = |row: &Row| (MIDDLE.0 + row.f64("dx"), MIDDLE.1 + row.f64("dy"));
        let a = boxed(&mut s, MIDDLE, (1.0, 0.6), with_points);
        let size = if first.get("boxes") == "big" { (2.5, 1.2) } else { (1.0, 0.6) };
        let mut at = place(first);
        let b = boxed(&mut s, at, size, with_points);
        let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})));
        for row in group {
            let to = place(row);
            if to != at {
                run(&mut s, "shape.move", json!({"page": 1, "ids": [b], "dx": to.0 - at.0, "dy": to.1 - at.1}));
                at = to;
            }
            drawn[["course", "legs", "rule"].iter().position(|hold| *hold == row.get("hold")).unwrap()] += 1;
            if !holds(&s, c, row) {
                let cells: Vec<&str> = GROUP.iter().chain(&["dx", "dy", "hold", "points"]).map(|column| row.get(column)).collect();
                let got: Vec<String> = route(doc(&s), c).iter().map(|p| format!("{:.3},{:.3}", p.0 - MIDDLE.0, p.1 - MIDDLE.1)).collect();
                wrong.push(format!("{} but runs {}", cells.join(" "), got.join(" ")));
            }
        }
        assert_eq!(check_session(&s), Ok(()));
    }
    assert_eq!(drawn, counts, "the rows of the styles {styles:?}: held by their course, by their legs, by the rule's line");
    let shown = wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n");
    assert!(wrong.is_empty(), "{} of {} lines run another way:\n{shown}", wrong.len(), rows.len());
}

#[test]
fn right_angle_and_network_lines_run_as_read() {
    assert_styles(&[0, 1, 9], [306, 0, 4]);
}

#[test]
fn flowchart_lines_run_along_the_flow_as_read() {
    assert_styles(&[5, 6, 12, 13], [561, 29, 12]);
}

#[test]
fn organization_chart_lines_turn_near_the_end_as_read() {
    assert_styles(&[3, 4, 10, 11], [425, 4, 61]);
}

#[test]
fn tree_lines_are_one_slanted_leg_as_read() {
    assert_styles(&[7, 8, 14, 15], [330, 0, 0]);
}

#[test]
fn simple_lines_turn_half_way_as_read() {
    assert_styles(&[17, 18, 19, 20], [330, 0, 0]);
}

#[test]
fn simple_lines_that_go_level_or_upright_first_take_one_bend_as_read() {
    assert_styles(&[21, 22], [186, 4, 8]);
}

#[test]
fn straight_and_centre_to_centre_lines_run_as_read() {
    assert_styles(&[2, 16], [264, 0, 0]);
}

#[test]
fn the_table_holds_every_reading_and_every_style() {
    let rows = tsv::rows(TABLE);
    let styles: std::collections::BTreeSet<i64> = rows.iter().map(|row| row.i64("style")).collect();
    assert_eq!(rows.len(), 2524);
    assert!(styles.into_iter().eq(0..=22));
}
