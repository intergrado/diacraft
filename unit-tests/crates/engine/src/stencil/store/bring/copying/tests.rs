//! The free names a copy gives the masters it adds, and the `USE()` formulas that go on naming them. A master whose `Name` and `NameU` differ cannot be written by a test package, so the
//! documents are built here.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Shape, ShapeList, Sheet, Value};

use super::Copying;
use crate::stencil::bring::Identity;
use crate::stencil::bring::bring_master;
use crate::stencil::bring::tests::{doc_with, master};

const NO_IDS: Identity = Identity { unique_is_unique: false, base_is_unique: false };

/// A shape whose fill names the master `name` by `USE()`.
fn naming(name: &str) -> Arc<Shape> {
    let mut shape = Shape::new(5);
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("FillPattern"), Cell::with_formula(&format!("USE(\"{name}\")"), Some(Value::from_text("254"))));
    shape.sheet = Arc::new(sheet);
    Arc::new(shape)
}

/// A master called `name` here and `universal` everywhere.
fn called(id: u32, name: &str, universal: &str) -> Master {
    let mut held = master(id, name, None, None);
    held.name_u = Some(Arc::from(universal));
    held
}

/// The pattern `Dots`, `Punkte` to other drawings, and the master `Framed` that names it.
fn framed_source() -> Document {
    let mut framed = master(1, "Framed", None, None);
    framed.shapes = ShapeList::from_vec(vec![naming("Punkte")]);
    doc_with(vec![framed, called(2, "Dots", "Punkte")])
}

fn names(d: &Document) -> Vec<(String, String)> {
    let text = |name: &Option<Arc<str>>| name.as_deref().unwrap_or_default().to_owned();
    d.masters.iter().map(|m| (text(&m.name), text(&m.name_u))).collect()
}

fn formula_of(shape: &Shape) -> &str {
    shape.sheet.cell("FillPattern").and_then(|cell| cell.formula.text()).unwrap()
}

/// The fill formula of the master `name`'s first shape.
fn used_by<'a>(d: &'a Document, name: &str) -> &'a str {
    let held = d.masters.iter().find(|m| m.name.as_deref() == Some(name)).unwrap();
    formula_of(held.shapes.get(0).unwrap())
}

fn pair(name: &str, universal: &str) -> (String, String) {
    (name.to_owned(), universal.to_owned())
}

/// A `USE()` of a master whose name is taken goes on naming the master the copy brought, under its new name, and a second copy finds both again. Catches a formula that names the drawing's
/// other master or none, and a pattern brought again for each drop.
#[test]
fn a_use_of_a_pattern_that_takes_a_free_name_names_the_pattern_under_it() {
    let from = framed_source();
    let mut doc = doc_with(vec![master(7, "Dots", None, None)]);
    let brought = bring_master(&mut doc, &from, 0, NO_IDS).unwrap();
    assert!(brought.added);
    assert_eq!(names(&doc), [pair("Dots", "Dots"), pair("Dots.8", "Punkte.8"), pair("Framed", "Framed")]);
    assert_eq!(used_by(&doc, "Framed"), "USE(\"Punkte.8\")");

    let again = bring_master(&mut doc, &from, 0, NO_IDS).unwrap();
    assert!(!again.added);
    assert_eq!(names(&doc).len(), 3, "neither master is added again");
}

/// A paste brings the masters its shapes name one by one, and the shapes of the copy name them as the drawing does. Catches a pasted shape that names the drawing's own master.
#[test]
fn the_shapes_of_a_paste_name_a_pasted_pattern_under_the_name_it_took() {
    let from = framed_source();
    let mut doc = doc_with(vec![master(7, "Dots", None, None)]);
    let mut copying = Copying::of_pasted();
    copying.add(&mut doc, &from, 1).unwrap();
    let shapes = copying.rename_uses(&mut doc, vec![naming("Punkte")]);
    assert_eq!(formula_of(&shapes[0]), "USE(\"Punkte.8\")");
}

/// A copy of a whole stencil is a copy of its masters as they are. Catches a Save As that renames what the file holds.
#[test]
fn a_copy_of_the_masters_of_a_stencil_keeps_their_names() {
    // Two masters of one name that differ in what they hold, so that neither is the other.
    let mut other = master(2, "Star", None, None);
    other.shapes = ShapeList::from_vec(vec![naming("Star")]);
    let from = doc_with(vec![master(1, "Star", None, None), other]);
    let mut doc = Document::new_blank();
    let mut copying = Copying::of_masters();
    for position in 0..2 {
        copying.bring(&mut doc, &from, position, NO_IDS).unwrap();
    }
    assert_eq!(names(&doc), [pair("Star", "Star"), pair("Star", "Star")]);
}

/// A copy of many masters reads the names of the drawing's masters once for them all. Catches a walk of the drawing for each master added, which is the product of the two.
#[test]
fn a_copy_of_many_masters_reads_the_names_of_the_drawing_once() {
    let many = |count: u32| (1..=count).map(|k| master(k, &format!("M{k}"), None, None)).collect::<Vec<_>>();
    let read = |added: u32| {
        let from = doc_with(many(added));
        let mut doc = doc_with(
            many(500)
                .into_iter()
                .map(|mut held| {
                    held.id += 10_000;
                    held
                })
                .collect(),
        );
        let mut copying = Copying::of_pasted();
        crate::tally::stencil::reset();
        for position in 0..added as usize {
            copying.add(&mut doc, &from, position).unwrap();
        }
        crate::tally::stencil::drawing_names_read_count()
    };
    assert_eq!(read(10), 500, "the names of 500 masters read once for 10 added");
    assert_eq!(read(100), 500, "and once for 100 added");
}

/// The master `name` of one line that is `weight` wide and `members` members.
fn drawn(id: u32, name: &str, weight: &str, members: u32) -> Master {
    let mut shape = Shape::new(5);
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("LineWeight"), Cell::constant(Value::from_text(weight)));
    shape.sheet = Arc::new(sheet);
    shape.children = ShapeList::from_vec((0..members).map(|k| Arc::new(Shape::new(6 + k))).collect());
    Master { shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..master(id, name, None, None) }
}

/// The form that a save gives a master is worked out when no master of the drawing holds what comes as it is, once for each master that could be it, and once for a copy of many. Catches a drop
/// that works out the masters of the whole drawing, and a paste that works each of them out again for each master it brings.
#[test]
fn the_form_of_a_master_after_a_save_is_made_once_and_only_when_it_tells() {
    let held: Vec<Master> =
        (0..20).map(|k| drawn(10 + k, &if k == 0 { "Star".to_owned() } else { format!("Star.{k}") }, &format!("0.{}", 100 + k), 1)).collect();
    let others = (0..20).map(|k| drawn(50 + k, &format!("Other {k}"), "0.5", 1));
    let mut doc = doc_with(held.into_iter().chain(others).collect());
    let from = doc_with(vec![drawn(1, "Star", "0.119", 1), drawn(2, "Star", "0.119", 2), drawn(3, "Star", "0.7", 1), drawn(4, "Star", "0.8", 1)]);
    let mut copying = Copying::of_pasted();
    let mut forms = |position: usize| {
        crate::tally::stencil::reset();
        let brought = copying.bring(&mut doc, &from, position, NO_IDS).unwrap();
        (brought.added, crate::tally::stencil::master_forms_made())
    };
    assert_eq!(forms(0), (false, 0), "the last of the twenty holds it as it came");
    assert_eq!(forms(1), (true, 0), "none of them has two members");
    assert_eq!(forms(2), (true, 21), "the twenty and the one that came");
    assert_eq!(forms(3), (true, 2), "the one that was added since and the one that came");
}
