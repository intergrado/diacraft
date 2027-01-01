//! draw.io's wide arrows and pairs of lines, opened, edited and saved. What the outline of one is to be is worked out here
//! from the route that the connector has, in the px of the file.

pub(crate) mod files;
pub(crate) mod glued;
pub(crate) mod routes;
pub(crate) mod saves;
pub(crate) mod widths;

use std::sync::Arc;

use diacraft_calc::{Budget, EvalOptions, recalc_all_with};
use diacraft_doc::{Document, Owner, Resolver, Shape};
use diacraft_engine::draw::Pose;

use crate::io::formats::drawiofile::drawio_edge_glue::{drawn, edge, number, vtx};

pub(crate) const ARROW: &str = "shape=flexArrow;edgeStyle=orthogonalEdgeStyle;rounded=0;endArrow=classic;width=20;fillColor=#ffcc00;";

/// A place in the px of the file.
pub(crate) type P = (f64, f64);

/// Two boxes of 100 by 50, `a` at the left and `b` at the right and level with it, and a connector of `style` from one to the other: shapes 1, 2 and 3.
pub(crate) fn between(style: &str) -> String {
    format!("{}{}{}", vtx("a", 100.0, 100.0), vtx("b", 500.0, 100.0), edge("e", style, "a", "b", ""))
}

/// The shape `id` of the first page.
pub(crate) fn shape_of(doc: &Document, id: u32) -> Arc<Shape> {
    let page = doc.first_foreground_page().expect("a page").id;
    let at = doc.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}"));
    Resolver::new(doc).shape(&at).expect("the shape").clone()
}

/// Where each row of the outline of the connector `id` ends, in the px of the file.
pub(crate) fn outline(doc: &Document, id: u32) -> Vec<P> {
    let pose = Pose {
        pin: (number(doc, id, "PinX"), number(doc, id, "PinY")),
        loc: (number(doc, id, "LocPinX"), number(doc, id, "LocPinY")),
        angle: number(doc, id, "Angle"),
        flip_x: false,
        flip_y: false,
    };
    let shape = shape_of(doc, id);
    let mut sections = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    let outline = sections.find(|s| s.ix == Some(1)).expect("an outline");
    let place = |row: &Arc<diacraft_doc::Row>| {
        let n = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()?.number()).expect("a number");
        let at = pose.up((n("X"), n("Y")));
        (at.0 * 100.0, (11.0 - at.1) * 100.0)
    };
    outline.rows.iter().map(place).collect()
}

/// The outline that a wide arrow has along `route`: sharp corners, a body of `width` px, a line of 1 px, and at the end a head that is 6 px of size and 20 px wider than the body.
pub(crate) fn wanted(route: &[P], width: f64) -> Vec<P> {
    wanted_headed(route, width, 6.0)
}

/// [`wanted`] with a head of the size `size` px, which is three times as long: a plain arrow's is 10 (S-R44).
pub(crate) fn wanted_headed(route: &[P], width: f64, size: f64) -> Vec<P> {
    let half = width / 2.0;
    let back = -(3.0 * size + 1.5);
    let unit = |a: P, b: P| {
        let length = (b.0 - a.0).hypot(b.1 - a.1);
        ((b.0 - a.0) / length, (b.1 - a.1) / length)
    };
    // To the left of the way on a page whose y grows down.
    let left = |d: P| (d.1, -d.0);
    let legs: Vec<P> = route.windows(2).map(|leg| unit(leg[0], leg[1])).collect();
    let (first, last) = (legs[0], legs[legs.len() - 1]);
    let (begin, end) = (route[0], route[route.len() - 1]);
    let at = |p: P, d: P, along: f64, across: f64| (p.0 + d.0 * along + left(d).0 * across, p.1 + d.1 * along + left(d).1 * across);
    let corner = |k: usize, side: f64| {
        let (a, b) = (left(legs[k - 1]), left(legs[k]));
        let over = 1.0 + a.0 * b.0 + a.1 * b.1;
        (route[k].0 + side * half * (a.0 + b.0) / over, route[k].1 + side * half * (a.1 + b.1) / over)
    };
    let head = half + 10.5;
    let mut out = vec![at(begin, first, 0.5, 0.0), at(begin, first, 0.5, half), at(begin, first, 0.5, half)];
    out.extend((1..route.len() - 1).map(|k| corner(k, 1.0)));
    out.extend([
        at(end, last, back, half),
        at(end, last, back, head),
        at(end, last, -0.5, 0.0),
        at(end, last, back, -head),
        at(end, last, back, -half),
    ]);
    out.extend((1..route.len() - 1).rev().map(|k| corner(k, -1.0)));
    out.extend([at(begin, first, 0.5, -half), at(begin, first, 0.5, -half), at(begin, first, 0.5, 0.0)]);
    out
}

/// The outline of the arrow `id` is the one its route wants.
pub(crate) fn assert_follows(doc: &Document, id: u32, width: f64, what: &str) {
    assert_follows_headed(doc, id, (width, 6.0), what);
}

/// [`assert_follows`] with a head of the size `size` px ([`wanted_headed`]).
pub(crate) fn assert_follows_headed(doc: &Document, id: u32, (width, size): (f64, f64), what: &str) {
    let route = drawn(doc, id);
    let (got, want) = (outline(doc, id), wanted_headed(&route, width, size));
    assert_eq!(got.len(), want.len(), "{what}: the route is {route:?}");
    for (at, (got, want)) in got.iter().zip(&want).enumerate() {
        assert!(
            (got.0 - want.0).abs() < 1e-3 && (got.1 - want.1).abs() < 1e-3,
            "{what}: point {at} is {got:?} and not {want:?}; the route is {route:?}"
        );
    }
}

/// A full evaluation of the drawing changes nothing.
pub(crate) fn assert_the_evaluators(doc: &Document, what: &str) {
    let report = recalc_all_with(doc, &Budget::default(), EvalOptions::default());
    assert!(!report.budget_exhausted && !report.memory_exhausted);
    let differed: Vec<String> = report.differed.iter().map(|d| format!("{} {} saved {:?} actual {:?}", d.sheet, d.cell, d.saved, d.actual)).collect();
    assert!(differed.is_empty() && report.unsupported.is_empty(), "{what}: {differed:#?} {:?}", report.unsupported);
}
