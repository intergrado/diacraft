//! The shapes of the drawing as its file was last read or saved: those of the masters are among them, so that a save into the file asks for what they hold.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Held, HeldGroup, Owner, Passthrough, RawAttrs, Shape, ShapeRef, ShapeType};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::super::{Compare, MAX_STEPS};
use crate::io::check::{Class, Rewritten, Said};

/// A drawing of one master and one page, each with a shape of the `ID` 1.
fn drawing() -> Document {
    let shape = || ShapeBuilder::new(1).kind(ShapeType::Shape).cell_u("PinX", "1", "IN");
    DocBuilder::new().master(1, MasterBuilder::new().name("M").shape(shape())).page(1, PageBuilder::new().name("A").shape(shape())).build()
}

fn master_shape(doc: &mut Document) -> &mut Shape {
    let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    Arc::make_mut(master.shapes.get_mut(0).unwrap())
}

fn page_shape(doc: &mut Document) -> &mut Shape {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    Arc::make_mut(page.shapes.get_mut(0).unwrap())
}

/// Gives the shape the outline an `.odg` reader holds beside its cells.
fn hold_outline(shape: &mut Shape) {
    let attrs = RawAttrs::from_pairs([("svg:viewBox", "0 0 1 1"), ("svg:d", "M 0 0")]);
    shape.ext.make_mut().odf.held.push(Held { group: HeldGroup::Geometry, stamp: None, attrs, kept: Passthrough::new() });
}

/// How many geometry differences a check of a save into the file counts, where the file read back is `after`.
fn geometry_told(before: &Document, baseline: &Document, after: &Document) -> u64 {
    let mut walk = Compare::new(before, after, false, MAX_STEPS).for_splice(Some(baseline), &Rewritten::default(), &Said::default());
    assert_eq!(walk.run(), Ok(()));
    walk.tally.count(Class::Geometry)
}

#[test]
fn a_shape_of_a_master_is_asked_for_the_outline_it_holds_as_a_shape_of_a_page_is() {
    for (what, pick) in [("a master", master_shape as fn(&mut Document) -> &mut Shape), ("a page", page_shape)] {
        let mut before = drawing();
        hold_outline(pick(&mut before));
        let mut after = before.clone();
        pick(&mut after).ext = Default::default();
        assert_eq!(geometry_told(&before, &before, &after), 1, "the outline a shape of {what} holds and the file lacks");
        assert_eq!(geometry_told(&before, &before, &before), 0, "the outline of a shape of {what} that came back");
    }
}

#[test]
fn a_master_added_since_the_file_was_read_is_not_asked_for_the_outline_it_holds() {
    let mut before = drawing();
    hold_outline(master_shape(&mut before));
    let mut baseline = before.clone();
    baseline.masters = Default::default();
    let mut after = before.clone();
    master_shape(&mut after).ext = Default::default();
    assert_eq!(geometry_told(&before, &baseline, &after), 0, "the master is new to the file, as a new shape of a page is");
}

/// Past its steps [`super::of`] gives no shape at all. A shape that it does not know is none that changed, so an instance of a master is still asked for the path of its outline.
#[test]
fn a_shape_of_a_master_that_was_not_walked_counts_as_unchanged() {
    let mut before = drawing();
    page_shape(&mut before).master = Some(1);
    let mut walk = Compare::new(&before, &before, false, MAX_STEPS).for_splice(Some(&before), &Rewritten::default(), &Said::default());
    let splice = walk.splice.as_mut().unwrap();
    (splice.unedited, splice.known) = (Some(HashSet::new()), HashMap::new());
    assert!(!walk.master_changed(&ShapeRef { owner: Owner::Page(1), path: vec![0] }, 1));
}
