use diacraft_doc::{Document, Owner};
use serde_json::{Value, json};

use super::super::sides::sides_of;
use super::super::walls::inherited;
use super::control_drag_writes;
use crate::Session;
use crate::draw::Reader;

/// One handle: its master, its row, the corners of the figure, the two corners it moves and by how much.
type Case<'a> = (&'a str, &'a str, &'a [(f64, f64)], [usize; 2], (f64, f64));

/// A drawing at 1:100 with one shape of the master `master`.
fn session_of(master: &str) -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    s.execute("page.scale", &json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"})).unwrap();
    s.execute("shape.drop", &json!({"master": master, "page": 1, "x": 4.0, "y": 4.0})).unwrap();
    s
}

/// The corners of the room's outside line, in millimetres.
fn corners(doc: &Document) -> Vec<(f64, f64)> {
    let at = doc.find_shape(Owner::Page(1), 1).unwrap();
    let reader = Reader::new(doc);
    let sides = sides_of(&reader, 1, &at, &inherited(doc, &at));
    sides
        .iter()
        .filter_map(|band| band.side.as_ref())
        .map(|side| side.to_room((side.stretches()[0].0, 0.0)))
        .map(|p| (p.0 * 25.4, p.1 * 25.4))
        .collect()
}

fn near(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3)
}

/// Each handle of the "L" and the "T" moves one wall across itself, and nothing else of the figure.
#[test]
fn each_handle_moves_the_wall_it_stands_at() {
    let (w, h) = (3000.0, 2500.0);
    let l = [(0.0, 0.0), (w, 0.0), (w, 0.5 * h), (0.5 * w, 0.5 * h), (0.5 * w, h), (0.0, h)];
    let t = [(0.0, 0.6 * h), (0.33 * w, 0.6 * h), (0.33 * w, 0.0), (0.67 * w, 0.0), (0.67 * w, 0.6 * h), (w, 0.6 * h), (w, h), (0.0, h)];
    let cases: [Case<'_>; 6] = [
        ("walls-shell-structure.l-room", "Row_1", &l, [2, 3], (0.0, 100.0)),
        ("walls-shell-structure.l-room", "Row_2", &l, [3, 4], (100.0, 0.0)),
        ("walls-doors-windows.t-room", "Row_1", &t, [3, 4], (100.0, 0.0)),
        ("walls-doors-windows.t-room", "Row_2", &t, [4, 5], (0.0, 100.0)),
        ("walls-doors-windows.t-room", "Row_3", &t, [0, 1], (0.0, 100.0)),
        ("walls-doors-windows.t-room", "Row_4", &t, [1, 2], (100.0, 0.0)),
    ];
    for (master, row, figure, moved, by) in cases {
        let mut s = session_of(master);
        assert!(near(&corners(s.document().unwrap()), figure), "{master}: {:?}", corners(s.document().unwrap()));
        let paper = |mm: f64| mm / 25.4 / 100.0;
        // The handle is asked for the other axis too, and does not go there.
        let answer = s.execute("shape.move_control", &json!({"id": 1, "row": row, "dx": paper(100.0), "dy": paper(100.0), "page": 1})).unwrap();
        assert_eq!(answer["law"], master, "{answer}");
        let wanted: Vec<(f64, f64)> =
            figure.iter().enumerate().map(|(n, p)| if moved.contains(&n) { (p.0 + by.0, p.1 + by.1) } else { *p }).collect();
        let now = corners(s.document().unwrap());
        assert!(near(&now, &wanted), "{master} {row}: {now:?} and not {wanted:?}");
    }
}

#[test]
fn a_wall_stops_where_the_one_beside_it_would_be_as_short_as_it_is_thick() {
    // The upright wall of 0.12 m at 1.5 m: the upper wall is then 0.12 m long between the lines of its neighbours, or the level one.
    for (dx, x) in [(-9_000.0, 360.0), (9_000.0, 2_760.0)] {
        let mut s = session_of("walls-shell-structure.l-room");
        s.execute("shape.move_control", &json!({"id": 1, "row": "Row_2", "dx": dx / 25.4 / 100.0, "dy": 0.0, "page": 1})).unwrap();
        let now = corners(s.document().unwrap());
        assert_eq!(now.len(), 6, "the room is still a room");
        assert!((now[3].0 - x).abs() < 1e-3 && (now[4].0 - x).abs() < 1e-3, "asked to go {dx}, the wall is at {:?}", now[3]);
    }
}

#[test]
fn a_handle_of_another_shape_and_the_one_of_the_text_are_left_to_the_general_rule() {
    let s = session_of("walls-shell-structure.l-room");
    let doc = s.document().unwrap();
    let ask = |master: &str, row: &str| -> Option<Value> { control_drag_writes(master, doc, 1, 1, row, (1.0, 1.0)) };
    assert!(ask("walls-shell-structure.l-room", "Row_2").is_some());
    assert!(ask("walls-shell-structure.l-room", "Row_3").is_none(), "Reposition Text");
    assert!(ask("walls-shell-structure.l-room", "Row_9").is_none(), "no such row");
    assert!(ask("walls-shell-structure.door", "Row_2").is_none());
}
