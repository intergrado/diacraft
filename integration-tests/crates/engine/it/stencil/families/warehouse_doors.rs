//! The swing doors of Warehouse - Shipping and Receiving: the leaves and the swing arcs follow the door's width, over a box of no height.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_geom::kurbo::{Rect, Shape as _, Size};
use serde_json::json;

use crate::{blank_session, run};

const MM: f64 = 1.0 / 25.4;

/// An arc of a shape, as the point it starts at, its end and its control point.
type Arc = ((f64, f64), (f64, f64), (f64, f64));
/// A straight stroke of a shape, as its two ends.
type Stroke = ((f64, f64), (f64, f64));

fn drop(s: &mut Session, master: &str) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 4.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn at(d: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(d.find_shape(Owner::Page(1), id).expect("the shape"))
}

fn number(s: &Session, id: u32, cell: &str) -> f64 {
    let d = s.document().unwrap();
    Resolver::new(d)
        .resolve(&at(d, id), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or_else(|| panic!("shape {id} has no number in {cell}"))
}

/// Whether the shape's `Geometry` section `ix` is drawn.
fn shown(s: &Session, id: u32, ix: Option<u32>) -> bool {
    let d = s.document().unwrap();
    let found = Resolver::new(d).resolve(&at(d, id), &CellAddr::in_section("Geometry", ix, "NoShow"));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or(0.0) == 0.0
}

/// The box of what the shape draws, in its own frame, in inches: the sections it shows, built as the renderer builds them.
fn drawn_box(s: &Session, id: u32) -> Rect {
    let d = s.document().unwrap();
    let sheet = at(d, id);
    let resolver = Resolver::new(d);
    let size = Size::new(number(s, id, "Width"), number(s, id, "Height"));
    let mut found: Option<Rect> = None;
    for key in resolver.effective_sections(&sheet, "Geometry").expect("geometry") {
        if !shown(s, id, key.ix) {
            continue;
        }
        let rows = resolver.effective_rows(&sheet, &key).expect("rows");
        let (geometry, skipped) = diacraft_render::geom_rows(&rows);
        assert_eq!(skipped, 0, "a row of a type nobody reads");
        let built = diacraft_geom::build_paths(&geometry, size).expect("a path");
        if !built.stroke.elements().is_empty() {
            let outline = built.stroke.bounding_box();
            found = Some(found.map_or(outline, |all| all.union(outline)));
        }
    }
    found.expect("something drawn")
}

/// The arcs of the shape and its straight strokes.
fn strokes(s: &Session, id: u32) -> (Vec<Arc>, Vec<Stroke>) {
    let d = s.document().unwrap();
    let sheet = at(d, id);
    let resolver = Resolver::new(d);
    let (mut arcs, mut lines) = (Vec::new(), Vec::new());
    for key in resolver.effective_sections(&sheet, "Geometry").expect("geometry") {
        let mut pen = (0.0, 0.0);
        for row in resolver.effective_rows(&sheet, &key).expect("rows") {
            let number = |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number());
            let (Some(x), Some(y)) = (number("X"), number("Y")) else { continue };
            match row.row_type.as_deref() {
                Some("LineTo") => lines.push((pen, (x, y))),
                Some("EllipticalArcTo") => arcs.push((pen, (x, y), (number("A").unwrap(), number("B").unwrap()))),
                _ => {}
            }
            pen = (x, y);
        }
    }
    (arcs, lines)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

fn far(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Door `master` of `leaves` leaves at width `width`: its arcs sweep a quarter circle of the leaf's length from the leaf's end to the middle of the gap, and each leaf stands
/// up from its hinge.
#[track_caller]
fn swings(s: &Session, id: u32, leaves: usize) {
    let width = number(s, id, "Width");
    let leaf = width / leaves as f64;
    let (arcs, lines) = strokes(s, id);
    assert_eq!(arcs.len(), leaves, "{arcs:?}");
    for (n, (from, to, via)) in arcs.iter().enumerate() {
        let hinge = (if n == 0 { 0.0 } else { width }, from.1 - leaf);
        assert!((far(*from, hinge) - leaf).abs() < 1e-6, "the arc starts at the end of the leaf: {from:?}");
        assert!((far(*to, hinge) - leaf).abs() < 1e-6, "the arc ends a leaf's length from the hinge: {to:?}");
        assert!((far(*via, hinge) - leaf).abs() < 1e-6, "the arc is a circle about the hinge: {via:?}");
        assert!((to.0 - leaf).abs() < 1e-6, "the arc closes on the jamb, or on the middle of the gap: {to:?}");
        assert!(lines.iter().any(|(a, b)| near(*a, hinge) && near(*b, *from)), "leaf {n} stands from its hinge: {lines:?}");
    }
}

#[test]
fn a_dropped_swing_door_has_its_leaf_and_arc_above_a_box_of_no_height() {
    for (master, leaves) in [("warehouse-shipping.swing-door-1", 1), ("warehouse-shipping.swing-door-2", 2)] {
        let mut s = blank_session();
        let id = drop(&mut s, master);
        // The US door is 10 feet wide, at 1:96.
        assert!((number(&s, id, "Width") - 1.25).abs() < 1e-6, "{master}");
        assert!(number(&s, id, "Height").abs() < 1e-9, "{master}: the shape's own box stays flat");
        let leaf = number(&s, id, "Width") / leaves as f64;
        let drawn = drawn_box(&s, id);
        let high = drawn.height();
        assert!(high > leaf * 0.95 && high < leaf + 3.0 * MM, "{master}: drawn {high} high for a leaf of {leaf}");
        swings(&s, id, leaves);
    }
}

#[test]
fn a_wider_swing_door_swings_a_longer_leaf() {
    for (master, leaves) in [("warehouse-shipping.swing-door-1", 1), ("warehouse-shipping.swing-door-2", 2)] {
        let mut s = blank_session();
        let id = drop(&mut s, master);
        let width = number(&s, id, "Width");
        run(&mut s, "shape.size", json!({"ids": [id], "page": 1, "width": width * 2.0}));
        assert!((number(&s, id, "Width") - width * 2.0).abs() < 1e-6, "{master}");
        swings(&s, id, leaves);
        let leaf = width * 2.0 / leaves as f64;
        let high = drawn_box(&s, id).height();
        assert!(high > leaf * 0.95 && high < leaf + 3.0 * MM, "{master}: drawn {high} high for a leaf of {leaf}");
    }
}

/// The arcs a dropped door draws, as the sections it shows.
fn shown_arcs(s: &Session, id: u32) -> usize {
    let d = s.document().unwrap();
    let sheet = at(d, id);
    let resolver = Resolver::new(d);
    let mut arcs = 0;
    for key in resolver.effective_sections(&sheet, "Geometry").expect("geometry") {
        if shown(s, id, key.ix) {
            let rows = resolver.effective_rows(&sheet, &key).expect("rows");
            arcs += rows.iter().filter(|row| row.row_type.as_deref() == Some("EllipticalArcTo")).count();
        }
    }
    arcs
}

#[test]
fn show_leaves_adds_the_thickness_of_each_swing_door_leaf_and_the_swing_stays() {
    for (master, leaves) in [("warehouse-shipping.swing-door-1", 1), ("warehouse-shipping.swing-door-2", 2)] {
        let mut s = blank_session();
        let id = drop(&mut s, master);
        let shown_sections = |s: &Session| {
            let d = s.document().unwrap();
            Resolver::new(d).effective_sections(&at(d, id), "Geometry").expect("geometry").iter().filter(|key| shown(s, id, key.ix)).count()
        };
        assert_eq!((shown_sections(&s), shown_arcs(&s, id)), (2, leaves), "{master} on a drop");
        run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "ShowLeaves"}));
        assert_eq!((shown_sections(&s), shown_arcs(&s, id)), (3, leaves), "{master} with Show Leaves");
    }
}
