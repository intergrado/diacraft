//! A connection point's direction may be written out of its shape or into it, as files of another program do: the way out is the one of the two that leaves the shape's box by the shorter way.
//! The drawings are made with DiaCraft's own Rectangle, whose directions point out; the inward ones are the same drawing with the points' directions turned round.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Owner, Resolver, Row, Section, SectionKey, SheetRef, Value};
use diacraft_engine::draw::connector_path;
use diacraft_engine::{EngineError, Session};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, run};

/// The connection points of the Rectangle by `IX`: the middles of the four sides, and the middle of the shape.
const SIDES: [u32; 4] = [0, 1, 2, 3];
const MIDDLE: u32 = 4;

type P = (f64, f64);

/// What a test does to the two boxes (shapes 1 and 2) before the directions are turned and the connector is made.
type Prepare = dyn Fn(&mut Session);

/// Writes into shape `id` of page 1 the cells `cells` of its `Connection` rows, by the row's `IX`, over the master's.
fn set_points(s: &mut Session, id: u32, rows: &[(u32, Vec<(&'static str, f64)>)]) {
    s.edit("points of a file", |d| {
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let mut shape = Arc::make_mut(page.shapes.get_mut(usize::try_from(at.path[0]).unwrap()).unwrap());
        for step in &at.path[1..] {
            shape = Arc::make_mut(shape.children.get_mut(usize::try_from(*step).unwrap()).unwrap());
        }
        let sheet = Arc::make_mut(&mut shape.sheet);
        let mut section =
            sheet.sections.iter().find(|s| s.name.as_str() == "Connection").map_or_else(|| Section::new("Connection", None), |s| (**s).clone());
        for (ix, cells) in rows {
            let mut row = section.rows.iter().find(|r| r.ix == Some(*ix)).map_or_else(|| Row { ix: Some(*ix), ..Row::default() }, |r| (**r).clone());
            for (name, value) in cells {
                row.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*value).unwrap()));
            }
            let kept: Vec<Arc<Row>> = section.rows.iter().filter(|r| r.ix != Some(*ix)).cloned().collect();
            section.rows = kept.into_iter().chain(std::iter::once(Arc::new(row))).collect();
        }
        sheet.sections.retain(|s| s.name.as_str() != "Connection");
        sheet.sections.push(Arc::new(section));
        Ok::<(), EngineError>(())
    })
    .unwrap();
}

/// The `DirX` and `DirY` of each `Connection` row of shape `id`, turned round.
fn turned_round(s: &Session, id: u32) -> Vec<(u32, Vec<(&'static str, f64)>)> {
    let d = doc(s);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let rows = Resolver::new(d).effective_rows(&sheet, &SectionKey::new("Connection", None)).unwrap();
    rows.iter()
        .map(|row| {
            let at = |name: &str| {
                row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
            };
            let diacraft_doc::RowKey::Ix(ix) = row.key else { panic!("a point row by number") };
            (ix, vec![("DirX", -at("DirX")), ("DirY", -at("DirY"))])
        })
        .collect()
}

/// The corners of the connector from point `a` of shape 1 to point `b` of shape 2 once shape 2 has moved, with the directions turned round where `inward`.
fn moved_route(inward: bool, prepare: &Prepare, a: u32, b: u32) -> Vec<P> {
    let mut s = blank_session();
    assert_eq!(drop_shape(&mut s, "rectangle", 2.0, 2.0), 1);
    assert_eq!(drop_shape(&mut s, "rectangle", 6.0, 5.0), 2);
    prepare(&mut s);
    if inward {
        for id in [1, 2] {
            let rows = turned_round(&s, id);
            set_points(&mut s, id, &rows);
        }
    }
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 1, "point": a}, "to": {"id": 2, "point": b}})));
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0.3, "dy": 0.2}));
    connector_path(doc(&s), 1, c).unwrap().points
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

fn same_path(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| near(*x, *y))
}

/// The inward and the outward directions give one path, for every pair of the points `from` and `to`.
fn assert_inward_is_as_outward(what: &str, prepare: &Prepare, from: &[u32], to: &[u32]) {
    for &a in from {
        for &b in to {
            let (out, into) = (moved_route(false, prepare, a, b), moved_route(true, prepare, a, b));
            assert!(same_path(&out, &into), "{what}, point {a} to point {b}: out {out:?}, into {into:?}");
        }
    }
}

fn nothing(_: &mut Session) {}

#[test]
fn a_point_on_a_side_leaves_the_box_whichever_way_its_direction_is_written() {
    assert_inward_is_as_outward("the four sides", &nothing, &SIDES, &SIDES);
}

/// A sixth point at the lower left corner, its direction along x.
fn corner_point(s: &mut Session) {
    for id in [1, 2] {
        set_points(s, id, &[(5, vec![("X", 0.0), ("Y", 0.0), ("DirX", -1.0), ("DirY", 0.0)])]);
    }
}

#[test]
fn a_point_at_a_corner_leaves_by_the_side_its_direction_is_square_to() {
    assert_inward_is_as_outward("a corner", &corner_point, &[5], &[0, 1, 2, 3, 5]);
}

fn turned(s: &mut Session) {
    run(s, "shape.rotate", json!({"ids": [1], "angle": 30}));
    run(s, "shape.rotate", json!({"ids": [2], "angle": 90}));
}

#[test]
fn a_turned_shape_s_point_leaves_its_turned_box() {
    assert_inward_is_as_outward("turned shapes", &turned, &SIDES, &SIDES);
}

fn flipped(s: &mut Session) {
    run(s, "shape.flip", json!({"ids": [1], "axis": "horizontal"}));
    run(s, "shape.flip", json!({"ids": [2], "axis": "vertical"}));
}

#[test]
fn a_flipped_shape_s_point_leaves_its_box() {
    assert_inward_is_as_outward("flipped shapes", &flipped, &SIDES, &SIDES);
}

/// Shape 1 becomes a member of a group with a box far off.
fn grouped(s: &mut Session) {
    let other = drop_shape(s, "rectangle", 2.0, 8.0);
    run(s, "shape.group", json!({"ids": [1, other]}));
}

#[test]
fn a_point_of_a_member_of_a_group_leaves_the_member_s_box() {
    assert_inward_is_as_outward("a member of a group", &grouped, &SIDES, &SIDES);
}

/// The middle point's direction is taken away.
fn faceless_middle(s: &mut Session) {
    for id in [1, 2] {
        set_points(s, id, &[(MIDDLE, vec![("DirX", 0.0), ("DirY", 0.0)])]);
    }
}

#[test]
fn a_middle_point_s_direction_says_nothing_of_the_way_out() {
    for b in SIDES {
        let (faceless, turned) = (moved_route(false, &faceless_middle, MIDDLE, b), moved_route(false, &nothing, MIDDLE, b));
        assert!(same_path(&faceless, &turned), "to point {b}: a middle point with a direction {turned:?}, without {faceless:?}");
        let into = moved_route(true, &nothing, MIDDLE, b);
        assert!(same_path(&faceless, &into), "to point {b}: the direction turned round {into:?}, none {faceless:?}");
    }
}

/// Point 5 of shape 1 at the shares (`x`, `y`) of its box, looking along (`dx`, 0).
fn point_at(x: f64, y: f64, dx: f64) -> impl Fn(&mut Session) {
    move |s: &mut Session| {
        let (w, h) = (num(doc(s), 1, "Width"), num(doc(s), 1, "Height"));
        set_points(s, 1, &[(5, vec![("X", x * w), ("Y", y * h), ("DirX", dx), ("DirY", 0.0)])]);
    }
}

/// How far the line's first leg goes along x, where it is level.
fn first_leg(points: &[P]) -> f64 {
    assert!((points[1].1 - points[0].1).abs() < 1.0e-6, "a level first leg: {points:?}");
    points[1].0 - points[0].0
}

#[test]
fn a_point_inside_the_box_or_outside_it_leaves_by_the_shorter_way() {
    // Inside, a quarter of the width from the left, as the middle of a slanted side is; and a quarter of the width left of the box.
    for (what, x) in [("inside", 0.25), ("outside", -0.25)] {
        for dx in [1.0, -1.0] {
            let prepare = point_at(x, 0.5, dx);
            assert_inward_is_as_outward(what, &prepare, &[5], &SIDES);
            let points = moved_route(false, &prepare, 5, 0);
            assert!(first_leg(&points) < 0.0, "{what}, written {dx}: the way out is to the left: {points:?}");
        }
    }
}

#[test]
fn a_direction_with_two_ways_as_long_and_one_along_its_side_are_kept() {
    // Half way across and off the middle: the two ways out are as long.
    let tie = point_at(0.5, 0.25, 1.0);
    let (written, turned) = (moved_route(false, &tie, 5, 0), moved_route(true, &tie, 5, 0));
    assert!(first_leg(&written) > 0.0 && first_leg(&turned) < 0.0, "as written: {written:?} and {turned:?}");
    // On the left side, a quarter up and at the middle, looking up along the side: the line starts up, though the corner below is nearer.
    for (ix, y) in [(5, 0.25), (3, 0.5)] {
        let along = move |s: &mut Session| {
            let h = num(doc(s), 1, "Height");
            set_points(s, 1, &[(ix, vec![("X", 0.0), ("Y", y * h), ("DirX", 0.0), ("DirY", 1.0)])]);
        };
        let points = moved_route(false, &along, ix, 3);
        assert!((points[1].0 - points[0].0).abs() < 1.0e-6 && points[1].1 > points[0].1, "up along its side: {points:?}");
    }
}
