//! The index of a level answers as a walk of the level does: the peers of a name, the names given, the shape a whole name read, and how a renamed shape stood.

use std::sync::Arc;

use diacraft_doc::{Document, Owner, ShapeRef};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::LevelNames;
use crate::draw::change_ids::{Move, Standing};

/// Page 1: `Door`/`Portal` (`Name`/`NameU`) 1, `door` 2, a deleted `Window` 3, two nameless instances of the master `Desk.5` 4 and 8, the shape named `Gate.9` 5 and `Gate` 9 at 6, and the
/// shape `Gate` 7 before it.
fn level() -> Document {
    let page = PageBuilder::new()
        .shape(ShapeBuilder::new(1).named("Door", "Portal"))
        .shape(ShapeBuilder::new(2).named("door", "door"))
        .shape(ShapeBuilder::new(3).named("Window", "Window").deleted())
        .shape(ShapeBuilder::new(4).master(5))
        .shape(ShapeBuilder::new(5).named("Gate.9", "Gate.9"))
        .shape(ShapeBuilder::new(7).named("Gate", "Gate"))
        .shape(ShapeBuilder::new(9).named("Gate", "Gate"))
        .shape(ShapeBuilder::new(8).master(5));
    DocBuilder::new().master(5, MasterBuilder::new().named("Desk.5", "Desk.5")).page(1, page).build()
}

/// The shape at `place` of the top of page 1.
fn at(place: u32) -> ShapeRef {
    ShapeRef { owner: Owner::Page(1), path: vec![place] }
}

fn moved(doc: &Document, place: u32) -> Move {
    let shape = doc.shape(&at(place)).unwrap();
    let name = shape.name_u.clone().or_else(|| shape.name.clone());
    let stem = crate::draw::change_ids::stem_of(doc, shape);
    Move { at: at(place), was: shape.id, now: shape.id, name, stem }
}

#[test]
fn a_name_is_taken_by_another_shape_that_is_not_deleted_in_any_case_or_by_a_rename_that_gave_it() {
    let doc = level();
    let mut names = LevelNames::default();
    // Its own names are not another's; `Door` is the second shape's in another case, and `portal` the first's universal name.
    assert!(names.is_taken(&doc, &at(0), "DOOR"));
    assert!(!names.is_taken(&doc, &at(0), "Portal"));
    assert!(names.is_taken(&doc, &at(1), "PORTAL"));
    assert!(!names.is_taken(&doc, &at(0), "Window"), "a deleted shape holds nothing");
    assert!(!names.is_taken(&doc, &at(0), "Hall"));
    names.give(&doc, &at(0), "Hall");
    assert!(names.is_taken(&doc, &at(1), "HALL"), "given by this edit");
}

#[test]
fn a_whole_name_that_reads_another_shape_by_its_name_or_stem_and_its_id_is_captured() {
    let doc = level();
    let mut names = LevelNames::default();
    let id = |found: Option<(Arc<str>, u32)>| found.map(|(name, id)| (name.to_string(), id));
    assert_eq!(id(names.captured(&doc, &at(0), "door.2")), Some(("door.2".to_owned(), 2)), "by the name and ID of shape 2");
    assert_eq!(id(names.captured(&doc, &at(1), "door.2")), None, "its own");
    assert_eq!(id(names.captured(&doc, &at(0), "Desk.4")), Some(("Desk.4".to_owned(), 4)), "by the stem and ID of an instance");
    assert_eq!(id(names.captured(&doc, &at(0), "Window.3")), None, "deleted");
    assert_eq!(id(names.captured(&doc, &at(0), "Hall.1")), None);
    assert_eq!(id(names.captured(&doc, &at(0), "Portal")), None, "no number");
}

#[test]
fn a_renamed_shape_is_read_again_and_no_longer_holds_its_old_name() {
    let mut doc = level();
    let mut names = LevelNames::default();
    assert!(names.is_taken(&doc, &at(1), "Portal"));
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    shape.name = Some(Arc::from("Hatch"));
    shape.name_u = Some(Arc::from("Hatch"));
    names.renamed(&doc, &at(0));
    assert!(!names.is_taken(&doc, &at(1), "Portal"));
    assert!(names.is_taken(&doc, &at(1), "hatch"));
}

#[test]
fn a_renamed_shape_stands_as_a_formula_read_it() {
    let doc = level();
    let mut names = LevelNames::default();
    // `Gate` at place 5 is the first shape of that name; the one at place 6 is not reached by the name alone.
    assert_eq!(names.standing(&doc, &moved(&doc, 5)), Standing { alone: true, whole_held: false, instance: false });
    // Shape 5 holds `Gate.9` as its whole name: `Gate.9!` read it, not shape 9 by name and ID.
    assert_eq!(names.standing(&doc, &moved(&doc, 6)), Standing { alone: false, whole_held: true, instance: false });
    // The first instance of `Desk` with ID 4 is read by `Desk.4`; the one with ID 8 by `Desk.8`.
    assert!(names.standing(&doc, &moved(&doc, 3)).instance);
    assert!(names.standing(&doc, &moved(&doc, 7)).instance);
    // A shape with neither name nor stem is read by no name.
    let bare = Move { at: at(3), was: 4, now: 4, name: None, stem: None };
    assert_eq!(names.standing(&doc, &bare), Standing::default());
}
