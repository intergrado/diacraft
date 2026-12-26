//! Unit tests of the step that gives the connectors of an edit their containers: which connectors it asks for, on a page that has thousands.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, Shape, Value};
use diacraft_testkit::fixtures::blank_document;

use super::*;
use crate::draw::container::{Add, add};
use crate::draw::page_mut;
use crate::draw::ties::Ties;

/// The rectangles of the page, each with 20 lines from it and 20 to it.
const RECTANGLES: u32 = 100;
const LINES: u32 = 2_000;
const CONTAINER: u32 = 1;
const FIRST_RECTANGLE: u32 = 10;
const FIRST_LINE: u32 = 1_000;

fn put(shape: &mut Shape, name: &str, cell: Cell) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell);
}

fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&n.to_string())).with_unit("IN")
}

fn formula(source: &str) -> Cell {
    Cell::with_formula(source, Some(Value::from_text("0")))
}

/// The formula that names `ids` under `code`.
fn named(code: u32, ids: impl Iterator<Item = u32>) -> Cell {
    let marks: String = ids.map(|id| format!(",Sheet.{id}!SheetRef()")).collect();
    formula(&format!("SUM(DEPENDSON({code}{marks}))"))
}

/// The rectangles that the line at `n` runs between.
fn ends_of(n: u32) -> [u32; 2] {
    [n % RECTANGLES, (n + 1) % RECTANGLES].map(|at| FIRST_RECTANGLE + at)
}

/// A container that holds [`RECTANGLES`] shapes, and [`LINES`] connectors between these which are in no container, as a file may hold them.
fn page_of_lines() -> Document {
    let mut doc = blank_document();
    let added = add(&mut doc, 1, Add { style: "frame", heading: "", around: &[], centre: (5.0, 5.0), size: (10.0, 10.0), above: 0 }).unwrap();
    assert_eq!(added.id, CONTAINER);
    let rectangles = || FIRST_RECTANGLE..FIRST_RECTANGLE + RECTANGLES;
    edit(&mut doc, CONTAINER, |shape| put(shape, "Relationships", named(1, rectangles())));
    let page = page_mut(&mut doc, 1).unwrap();
    for id in rectangles() {
        let mut shape = Shape::new(id);
        shape.kind = ShapeType::Shape;
        for (name, v) in [("PinX", 4.5), ("PinY", 4.5), ("Width", 1.0), ("Height", 1.0), ("LocPinX", 0.5), ("LocPinY", 0.5), ("Angle", 0.0)] {
            put(&mut shape, name, number(v));
        }
        put(&mut shape, "Relationships", named(4, std::iter::once(CONTAINER)));
        page.shapes.push(Arc::new(shape));
    }
    for n in 0..LINES {
        let mut shape = Shape::new(FIRST_LINE + n);
        shape.kind = ShapeType::Shape;
        for name in ["BeginX", "BeginY", "EndX", "EndY"] {
            put(&mut shape, name, number(4.5));
        }
        page.shapes.push(Arc::new(shape));
        for (cell, to) in ["BeginX", "EndX"].into_iter().zip(ends_of(n)) {
            page.connects.push(Connect { from_sheet: FIRST_LINE + n, from_cell: Some(cell.into()), to_sheet: to, ..Connect::default() });
        }
    }
    doc
}

/// Changes the shape `id` of the page.
fn edit(doc: &mut Document, id: u32, change: impl FnOnce(&mut Shape)) {
    let page = page_mut(doc, 1).unwrap();
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    change(Arc::make_mut(page.shapes.get_mut(at).unwrap()));
}

/// The containers that the line at `n` names; `None` for a line with no cell of ties.
fn holders_of(doc: &Document, n: u32) -> Option<Vec<u32>> {
    let shape = doc.page(1).unwrap().shapes.iter().find(|shape| shape.id == FIRST_LINE + n).unwrap();
    Ties::of_shape(shape).map(|ties| ties.ids(crate::draw::ties::IN_CONTAINER))
}

/// The lines at an end of the first rectangle.
fn of_the_first() -> Vec<u32> {
    let found: Vec<u32> = (0..LINES).filter(|n| ends_of(*n).contains(&FIRST_RECTANGLE)).collect();
    assert_eq!(found.len(), 40, "the fixture");
    found
}

/// Runs the step after the edit that made `doc` of `before`. → how many connectors it asked for
fn asked(before: &Document, doc: &mut Document) -> usize {
    crate::tally::draw::reset();
    follow_flows(before, doc).unwrap();
    crate::tally::draw::flows_asked()
}

/// A page that is made of a file: every connector between two shapes has its containers, and one that ends on another connector is in what holds that one and its shape. The first of the page ends on
/// the last, so that it waits for what the last is in. One with a loose end is asked for nothing.
#[test]
fn every_connector_of_a_page_made_of_a_file_has_its_containers() {
    let mut doc = page_of_lines();
    let page = page_mut(&mut doc, 1).unwrap();
    let loose = FIRST_LINE + 1;
    let mut rows: Vec<Connect> =
        page.connects.iter().filter(|row| row.from_sheet != loose || row.from_cell.as_deref() == Some("BeginX")).cloned().collect();
    for row in rows.iter_mut().filter(|row| row.from_sheet == FIRST_LINE && row.from_cell.as_deref() == Some("EndX")) {
        row.to_sheet = FIRST_LINE + LINES - 1;
    }
    page.connects = rows.into_iter().collect();
    tie_flows(&mut doc, 1).unwrap();
    for n in 0..LINES {
        let want = (FIRST_LINE + n != loose).then(|| vec![CONTAINER]);
        assert_eq!(holders_of(&doc, n), want, "the line at {n}");
    }
    let before = doc.clone();
    tie_flows(&mut doc, 1).unwrap();
    assert!(doc == before, "a second time there is nothing to do");
}

#[test]
fn a_shape_that_moves_asks_for_its_own_connectors_and_for_no_other() {
    let before = page_of_lines();
    let mut doc = before.clone();
    edit(&mut doc, FIRST_RECTANGLE, |shape| put(shape, "PinX", number(4.6)));
    for n in of_the_first() {
        let end = if ends_of(n)[0] == FIRST_RECTANGLE { "BeginX" } else { "EndX" };
        edit(&mut doc, FIRST_LINE + n, |shape| put(shape, end, number(4.6)));
    }
    assert_eq!(asked(&before, &mut doc), 40);
    let its_own = of_the_first();
    for n in 0..LINES {
        let want = its_own.contains(&n).then(|| vec![CONTAINER]);
        assert_eq!(holders_of(&doc, n), want, "the line at {n}: the others keep the ties they were read with");
    }
}

#[test]
fn a_shape_that_leaves_its_container_asks_for_its_own_connectors_and_an_edit_of_a_height_for_none() {
    let mut before = page_of_lines();
    for n in 0..LINES {
        edit(&mut before, FIRST_LINE + n, |shape| put(shape, "Relationships", named(4, std::iter::once(CONTAINER))));
    }
    let all = (FIRST_RECTANGLE..FIRST_RECTANGLE + RECTANGLES).chain(FIRST_LINE..FIRST_LINE + LINES);
    edit(&mut before, CONTAINER, |shape| put(shape, "Relationships", named(1, all.clone())));

    let mut doc = before.clone();
    edit(&mut doc, FIRST_RECTANGLE, |shape| put(shape, "Height", number(2.0)));
    assert_eq!(asked(&before, &mut doc), 0, "a height is no reason");

    let mut doc = before.clone();
    edit(&mut doc, FIRST_RECTANGLE, |shape| {
        Arc::make_mut(&mut shape.sheet).cells.remove(&CellName::new("Relationships"));
    });
    edit(&mut doc, CONTAINER, |shape| put(shape, "Relationships", named(1, all.filter(|id| *id != FIRST_RECTANGLE))));
    assert_eq!(asked(&before, &mut doc), 40);
    let its_own = of_the_first();
    for n in 0..LINES {
        let want = if its_own.contains(&n) { Vec::new() } else { vec![CONTAINER] };
        assert_eq!(holders_of(&doc, n), Some(want), "the line at {n}");
    }
}

#[test]
fn only_the_lines_whose_glue_an_edit_changed_are_asked_for() {
    let before = page_of_lines();
    let mut doc = before.clone();
    // A line is glued to another rectangle: its row goes and another is put at the end, with 1,999 lines between.
    let page = page_mut(&mut doc, 1).unwrap();
    let rows: Vec<Connect> = page.connects.iter().filter(|row| row.from_sheet != FIRST_LINE).cloned().collect();
    page.connects = rows.into_iter().collect();
    for (cell, to) in [("BeginX", FIRST_RECTANGLE), ("EndX", FIRST_RECTANGLE + 7)] {
        page.connects.push(Connect { from_sheet: FIRST_LINE, from_cell: Some(cell.into()), to_sheet: to, ..Connect::default() });
    }
    assert_eq!(asked(&before, &mut doc), 1);
    assert_eq!([0, 1].map(|n| holders_of(&doc, n)), [Some(vec![CONTAINER]), None]);
}
