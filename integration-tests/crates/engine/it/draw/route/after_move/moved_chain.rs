//! Lines glued to lines, moved together: a line that went along with its shapes is routed again where a line it hangs on is routed into another path and takes it elsewhere.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Value};
use diacraft_engine::draw::connector_path;
use diacraft_engine::{EngineError, Session};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::draw::shapes::edit_foreign::end_of;
use crate::{blank_session, check_session, run};

type P = (f64, f64);

fn number(value: f64) -> Cell {
    Cell::constant(Value::from_number(value).unwrap())
}

/// Gives the connector `id` of page 1 the path through `corners` on the page, as a drawing may hold one that the router would not make now.
fn older_path(s: &mut Session, id: u32, corners: &[P]) {
    let (begin, end) = end_of(doc(s), id);
    let angle = (end.1 - begin.1).atan2(end.0 - begin.0);
    s.edit("an older path", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet);
        let mut section = Section::new("Geometry", Some(0));
        section.cells.insert(CellName::new("NoFill"), number(1.0));
        for (ix, p) in (1..).zip(corners) {
            let (dx, dy) = (p.0 - begin.0, p.1 - begin.1);
            let kind = if ix == 1 { "MoveTo" } else { "LineTo" };
            let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
            row.cells.insert(CellName::new("X"), number(dx * angle.cos() + dy * angle.sin()));
            row.cells.insert(CellName::new("Y"), number(dy * angle.cos() - dx * angle.sin()));
            section.rows.push(Arc::new(row));
        }
        sheet.sections.retain(|section| section.name.as_str() != "Geometry");
        sheet.sections.push(Arc::new(section));
        Ok::<(), EngineError>(())
    })
    .unwrap();
}

/// The corners of connector `id` on the page.
fn corners(s: &Session, id: u32) -> Vec<P> {
    connector_path(doc(s), 1, id).unwrap().points
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// The route of connector `id` runs from its begin to its end.
fn assert_reaches(s: &Session, id: u32, what: &str) {
    let (points, (begin, end)) = (corners(s, id), end_of(doc(s), id));
    assert!(near(points[0], begin) && near(points[points.len() - 1], end), "{what}: {points:?} is not from {begin:?} to {end:?}");
}

#[test]
fn a_line_at_the_begin_of_a_line_that_went_along_reaches_it_where_that_line_is_routed_again() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 7.5);
    let b = drop_shape(&mut s, "rectangle", 9.0, 1.5);
    // A line with free ends whose middle leg stands at x 5.5, where the router would give it one bend, above its begin.
    let free = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 4.0}, "to": {"x": 7.0, "y": 6.0}})));
    older_path(&mut s, free, &[(1.0, 4.0), (5.5, 4.0), (5.5, 6.0), (7.0, 6.0)]);
    // A second line from a place on it to the box B, and a third from the box A to the begin of the second.
    let hung = id_of(&run(&mut s, "connector.add", json!({"from": {"id": free}, "to": {"id": b}})));
    let top = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": hung}})));
    let ((begin, _), (_, tip)) = (end_of(doc(&s), hung), end_of(doc(&s), top));
    assert!(near(tip, begin), "the third line ends at the begin of the second: {tip:?} and {begin:?}");
    run(&mut s, "shape.move", json!({"ids": [a, b, free, hung, top], "dx": 0.5, "dy": 0.25}));
    // The free line is routed again, so the place the second line hangs on is elsewhere, and the second line's begin with it.
    assert!(near(corners(&s, free)[1], (1.5, 6.25)), "the free line is routed anew: {:?}", corners(&s, free));
    assert!(!near(end_of(doc(&s), hung).0, (begin.0 + 0.5, begin.1 + 0.25)), "the second line's begin moved by more than the move");
    for (id, what) in [(free, "the free line"), (hung, "the line hung on it"), (top, "the line at the begin of that")] {
        assert_reaches(&s, id, what);
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_line_routed_beside_a_line_whose_end_goes_to_another_side_of_its_box_runs_from_where_that_leaves_it() {
    let mut s = blank_session();
    let of_size = |s: &mut Session, (x, y): P, (w, h): P| {
        let id = drop_shape(s, "rectangle", x, y);
        run(s, "shape.resize", json!({"id": id, "x": x - w / 2.0, "y": y - h / 2.0, "width": w, "height": h}));
        id
    };
    let target = of_size(&mut s, (7.25, 5.75), (1.5, 1.0));
    let between = of_size(&mut s, (4.25, 5.75), (1.25, 1.5));
    let far = of_size(&mut s, (5.75, 20.0), (1.5, 0.75));
    run(&mut s, "page.set_routing", json!({"split": false}));
    run(&mut s, "shape.set_behavior", json!({"ids": [target, between, far], "placement": "route_around"}));
    // The first line goes past the box between to the lower side of the target. The second hangs on it, and the third on the second.
    let first = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 3.5}, "to": {"id": target}})));
    let hung = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 6.75, "y": 6.25}, "to": {"id": first, "x": 7.5, "y": 5.25}})));
    let last = id_of(&run(&mut s, "connector.add", json!({"from": {"id": hung, "x": 4.5, "y": 7.75}, "to": {"x": 5.25, "y": 1.25}})));
    let before = (end_of(doc(&s), first), end_of(doc(&s), hung), end_of(doc(&s), last));
    // The far box comes to stand across the first line and the third, which are routed together. The first is looked at from the middle of the target's left side again, and the end of the
    // second goes there and back with it.
    run(&mut s, "shape.move", json!({"ids": [far], "dx": 0.0, "dy": -16.75}));
    let after = (end_of(doc(&s), first), end_of(doc(&s), hung), end_of(doc(&s), last));
    for (was, is) in [(before.0, after.0), (before.1, after.1), (before.2, after.2)] {
        assert!(near(was.0, is.0) && near(was.1, is.1), "every end is where it was: {was:?}, {is:?}");
    }
    for (id, what) in [(first, "the first line"), (hung, "the line hung on it"), (last, "the line hung on that")] {
        assert_reaches(&s, id, what);
    }
    assert_eq!(check_session(&s), Ok(()));
}
