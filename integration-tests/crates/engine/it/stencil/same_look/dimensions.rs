//! The figure of each kind of dimension through a file: saved and opened again as a `.vsdx`, an `.odg` and a `.diacraft`, it is the drawing it was, with a handle moved off its place at the drop.

use diacraft_doc::{Document, Owner, ShapeRef};
use diacraft_engine::Session;
use serde_json::json;

use super::drawing::Drawing;
use super::drop_sizes::{self, Page};
use super::reader::Reader;
use crate::support::odg_build::Dir;
use crate::{check_session, run};

/// The masters of the two dimensioning stencils that have a figure of their kind, and the handle moved before the save: its cell and its new place. A handle that sets the shape's own size is
/// none of them, since size is no part of what [`Drawing`] compares: the height of the line of Aligned out uneven is the shape's `Height`, so there the end of the longer extension line moves. The first
/// handle of a set of dimensions brings its line when it is past the end.
const MOVED: [(&str, &str, &str); 24] = [
    ("dimensioning-architectural.aligned-out-even", "Controls.Row_1.Y", "11 mm"),
    ("dimensioning-architectural.aligned-out-uneven", "Controls.Row_1.Y", "-12 mm"),
    ("dimensioning-architectural.horizontal-baseline", "Controls.Row_1", "40 mm"),
    ("dimensioning-architectural.horizontal-outside", "Controls.Row_1.Y", "11 mm"),
    ("dimensioning-architectural.vertical-baseline", "Controls.Row_1", "40 mm"),
    ("dimensioning-architectural.vertical-outside", "Controls.Row_1.Y", "11 mm"),
    ("dimensioning-engineering.aligned-out-even", "Controls.Row_1.Y", "11 mm"),
    ("dimensioning-engineering.aligned-out-uneven", "Controls.Row_1.Y", "-12 mm"),
    ("dimensioning-engineering.angle-center", "Controls.Row_1", "20 mm"),
    ("dimensioning-engineering.angle-even", "Controls.Row_1", "20 mm"),
    ("dimensioning-engineering.angle-outside", "Controls.Row_1", "20 mm"),
    ("dimensioning-engineering.angle-uneven", "Controls.Row_1", "20 mm"),
    ("dimensioning-engineering.arc-radius", "Controls.Row_1.Y", "4 mm"),
    ("dimensioning-engineering.diameter-outside", "Controls.Row_1.Y", "4 mm"),
    ("dimensioning-engineering.horizontal-baseline", "Controls.Row_1", "40 mm"),
    ("dimensioning-engineering.horizontal-outside", "Controls.Row_1.Y", "11 mm"),
    ("dimensioning-engineering.ordinate-horizontal", "Controls.Row_1.Y", "8 mm"),
    ("dimensioning-engineering.ordinate-multi-horizontal", "Controls.Row_1", "40 mm"),
    ("dimensioning-engineering.ordinate-multi-vertical", "Controls.Row_1", "40 mm"),
    ("dimensioning-engineering.ordinate-vertical", "Controls.Row_1.Y", "8 mm"),
    ("dimensioning-engineering.radius", "Controls.Row_1.Y", "4 mm"),
    ("dimensioning-engineering.radius-outside", "Controls.Row_1.Y", "4 mm"),
    ("dimensioning-engineering.vertical-baseline", "Controls.Row_1", "40 mm"),
    ("dimensioning-engineering.vertical-outside", "Controls.Row_1.Y", "11 mm"),
];

/// What each shape of the first page draws, in the page's order.
fn drawings(doc: &Document) -> Vec<Drawing> {
    let page = doc.pages.iter().next().unwrap();
    (0..page.shapes.len()).map(|at| Reader::new(doc, &[ShapeRef::top(Owner::Page(page.id), u32::try_from(at).unwrap())]).drawing()).collect()
}

/// A page with every master of [`MOVED`], in that order, and what each drew at its drop.
fn page_of_dimensions() -> (Session, Vec<Drawing>) {
    let mut s = drop_sizes::blank(Page::Metric);
    let page = s.document().unwrap().pages.iter().next().unwrap().id;
    let ids: Vec<u64> = MOVED
        .iter()
        .map(|(master, _, _)| run(&mut s, "shape.drop", json!({"master": master, "page": page, "x": 4.0, "y": 5.5}))["id"].as_u64().unwrap())
        .collect();
    let dropped = drawings(s.document().unwrap());
    for (id, (_, cell, place)) in ids.iter().zip(MOVED) {
        run(&mut s, "sheet.set_cell", json!({"page": page, "id": id, "cell": cell, "formula": place}));
    }
    (s, dropped)
}

#[test]
fn each_kind_of_dimension_is_the_same_drawing_in_each_format() {
    let (mut s, dropped) = page_of_dimensions();
    let made = drawings(s.document().unwrap());
    assert_eq!((dropped.len(), made.len()), (MOVED.len(), MOVED.len()));
    let unmoved: Vec<&str> =
        MOVED.iter().zip(dropped.iter().zip(&made)).filter(|(_, (before, after))| before.alike(after)).map(|((master, ..), _)| *master).collect();
    assert!(unmoved.is_empty(), "the handle moves the figure of each, but not of {unmoved:?}");
    let dir = Dir::new();
    for name in ["dimensions.vsdx", "dimensions.odg", "dimensions.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut read = Session::isolated();
        run(&mut read, "file.open", json!({"path": path}));
        assert_eq!(check_session(&read), Ok(()), "{name}");
        let again = drawings(read.document().unwrap());
        assert_eq!(again.len(), made.len(), "{name}");
        let changed: Vec<&str> =
            MOVED.iter().zip(made.iter().zip(&again)).filter(|(_, (a, b))| !a.alike(b)).map(|((master, ..), _)| *master).collect();
        assert!(changed.is_empty(), "{name}: drawn otherwise: {changed:?}");
    }
}
