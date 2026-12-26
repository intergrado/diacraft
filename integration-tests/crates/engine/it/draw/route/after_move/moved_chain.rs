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
    // A line with free ends whose middle leg stands at x 5.5, where the router would put it at x 4.
    let free = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 4.0}, "to": {"x": 7.0, "y": 6.0}})));
    older_path(&mut s, free, &[(1.0, 4.0), (5.5, 4.0), (5.5, 6.0), (7.0, 6.0)]);
    // A second line from a place on it to the box B, and a third from the box A to the begin of the second.
    let hung = id_of(&run(&mut s, "connector.add", json!({"from": {"id": free}, "to": {"id": b}})));
    let top = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": hung}})));
    let ((begin, _), (_, tip)) = (end_of(doc(&s), hung), end_of(doc(&s), top));
    assert!(near(tip, begin), "the third line ends at the begin of the second: {tip:?} and {begin:?}");
    run(&mut s, "shape.move", json!({"ids": [a, b, free, hung, top], "dx": 0.5, "dy": 0.25}));
    // The free line is routed again, so the place the second line hangs on is elsewhere, and the second line's begin with it.
    assert!(near(corners(&s, free)[1], (4.5, 4.25)), "the free line is routed anew: {:?}", corners(&s, free));
    assert!(!near(end_of(doc(&s), hung).0, (begin.0 + 0.5, begin.1 + 0.25)), "the second line's begin moved by more than the move");
    for (id, what) in [(free, "the free line"), (hung, "the line hung on it"), (top, "the line at the begin of that")] {
        assert_reaches(&s, id, what);
    }
    assert_eq!(check_session(&s), Ok(()));
}
