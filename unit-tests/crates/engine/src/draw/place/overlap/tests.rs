use diacraft_doc::{Document, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// A one-inch square with its centre at (`x`, 1) on a page 20 by 20 inches, its outline one closed path: only a shape with an area takes part in the check.
fn square(id: u32, x: f64) -> ShapeBuilder {
    let mut square = ShapeBuilder::new(id)
        .cell("PinX", &x.to_string())
        .cell("PinY", "1")
        .cell("Width", "1")
        .cell("Height", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("Angle", "0");
    for (ix, (x, y)) in (1..).zip([("0", "0"), ("1", "0"), ("1", "1"), ("0", "1"), ("0", "0")]) {
        let row = RowKey::Ix(ix);
        square = square.row_type("Geometry", Some(0), row.clone(), if ix == 1 { "MoveTo" } else { "LineTo" });
        square = square.row_cell("Geometry", Some(0), row.clone(), "X", x).row_cell("Geometry", Some(0), row, "Y", y);
    }
    square
}

/// A page whose sweep is stopped after `most` pairs says which shapes had pairs left to measure and were not found to overlap; a page measured whole has none.
#[test]
fn a_page_that_is_cut_names_the_shapes_it_did_not_finish() {
    let page = [1.0, 1.5, 1.8, 10.0]
        .into_iter()
        .zip(1..)
        .fold(PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20"), |page, (x, id)| page.shape(square(id, x)));
    let doc = DocBuilder::new().page(1, page).build();
    let whole = overlapping(&doc, 1);
    assert_eq!((whole.shapes, whole.cut, whole.left), (vec![1, 2, 3], false, vec![]));
    let cut = overlapping_within(&doc, 1, 1);
    assert_eq!((cut.shapes, cut.cut, cut.left), (vec![1, 2], true, vec![3, 4]));
}

/// A closed rectangle `w` by `h` inches with its centre at (`x`, `y`).
fn rect(id: u32, (x, y): (f64, f64), (w, h): (f64, f64)) -> ShapeBuilder {
    let (wide, high) = (w.to_string(), h.to_string());
    let mut rect = framed(id, (x, y), (w, h));
    for (ix, (x, y)) in (1..).zip([("0", "0"), (wide.as_str(), "0"), (wide.as_str(), high.as_str()), ("0", high.as_str()), ("0", "0")]) {
        let row = RowKey::Ix(ix);
        rect = rect.row_type("Geometry", Some(0), row.clone(), if ix == 1 { "MoveTo" } else { "LineTo" });
        rect = rect.row_cell("Geometry", Some(0), row.clone(), "X", x).row_cell("Geometry", Some(0), row, "Y", y);
    }
    rect
}

/// A shape `w` by `h` inches with its centre at (`x`, `y`) and no outline.
fn framed(id: u32, (x, y): (f64, f64), (w, h): (f64, f64)) -> ShapeBuilder {
    let [x, y, w, h, half_w, half_h] = [x, y, w, h, w / 2.0, h / 2.0].map(|n| n.to_string());
    ShapeBuilder::new(id)
        .cell("PinX", &x)
        .cell("PinY", &y)
        .cell("Width", &w)
        .cell("Height", &h)
        .cell("LocPinX", &half_w)
        .cell("LocPinY", &half_h)
        .cell("Angle", "0")
}

/// A group `w` by `h` inches with its centre at `at` and no figure of its own, whose two members are its left and its right half.
fn halves(id: u32, at: (f64, f64), (w, h): (f64, f64)) -> ShapeBuilder {
    framed(id, at, (w, h)).group().child(rect(id * 100 + 1, (w / 4.0, h / 2.0), (w / 2.0, h))).child(rect(
        id * 100 + 2,
        (w * 0.75, h / 2.0),
        (w / 2.0, h),
    ))
}

/// A drawing of one page 100 by 100 inches with `shapes` on it.
fn page_of(shapes: impl IntoIterator<Item = ShapeBuilder>) -> Document {
    let page = shapes.into_iter().fold(PageBuilder::new().cell("PageWidth", "100").cell("PageHeight", "100"), PageBuilder::shape);
    DocBuilder::new().page(1, page).build()
}

/// The `ID`s of the shapes that overlap another on page 1 of `doc`.
fn found(doc: &Document) -> Vec<u32> {
    overlapping(doc, 1).shapes
}

/// Shapes in rows whose boxes share nothing cost the path library nothing: no area of a group is made for them.
#[test]
fn groups_in_rows_are_not_united_and_no_pair_of_them_is_measured() {
    let rows = (0_u32..100).map(|i| halves(i + 1, (f64::from(i % 10) * 2.0 + 1.0, f64::from(i / 10) * 2.0 + 1.0), (1.0, 1.0)));
    let doc = page_of(rows);
    let before = crate::tally::draw::sweeps_called();
    assert_eq!(found(&doc), [0_u32; 0]);
    assert_eq!(crate::tally::draw::sweeps_called(), before, "the path library was not called");
}

/// The area of a group is made once for a page, however many shapes its box meets.
#[test]
fn a_group_that_meets_many_shapes_is_united_once() {
    // A long group, and five small ones across it that do not meet each other: each meets the long one alone.
    let small = (0_u32..5).map(|i| halves(i + 2, (f64::from(i) * 2.0 + 2.0, 2.0), (1.0, 1.0)));
    let doc = page_of(std::iter::once(halves(1, (6.0, 2.0), (10.0, 0.5))).chain(small));
    let before = crate::tally::draw::sweeps_called();
    assert_eq!(found(&doc), [1, 2, 3, 4, 5, 6]);
    let called = crate::tally::draw::sweeps_called() - before;
    assert!(called <= 11, "six areas made and five pairs measured: {called}");
}

/// A member that is marked as deleted counts for nothing: a shape that lies over its place alone does not overlap the group.
#[test]
fn a_member_that_is_marked_as_deleted_counts_for_nothing() {
    let probe = || rect(2, (6.0, 1.0), (0.5, 0.5));
    let group = |right: ShapeBuilder| framed(1, (4.0, 1.0), (6.0, 1.0)).group().child(rect(11, (0.5, 0.5), (1.0, 1.0))).child(right);
    let right = || rect(12, (5.0, 0.5), (1.0, 1.0));
    assert_eq!(found(&page_of([group(right()), probe()])), [1, 2]);
    assert_eq!(found(&page_of([group(right().deleted()), probe()])), [0_u32; 0]);
}

/// A group that does not draw its own figure (`DisplayMode` 0) is measured by its members alone.
#[test]
fn a_figure_that_a_group_does_not_draw_counts_for_nothing() {
    // The figure of the group is its whole box, its one member a small square at its right end; the probe lies over the figure alone.
    let group = |mode: &str| rect(1, (3.0, 1.0), (4.0, 1.0)).group().cell("DisplayMode", mode).child(rect(11, (3.5, 0.5), (0.5, 0.5)));
    let probe = || rect(2, (1.5, 1.0), (0.5, 0.5));
    assert_eq!(found(&page_of([group("2"), probe()])), [1, 2]);
    assert_eq!(found(&page_of([group("0"), probe()])), [0_u32; 0]);
}

/// A page that holds more parts than are read is cut and says so: the shapes from the first that was not read are left.
#[test]
fn a_page_with_more_parts_than_are_read_is_cut() {
    // Three groups of three shapes each, the group and its two halves: seven parts are two groups and a part of the third.
    let doc = page_of([halves(1, (2.0, 2.0), (1.0, 1.0)), halves(2, (2.2, 2.0), (1.0, 1.0)), halves(3, (8.0, 2.0), (1.0, 1.0))]);
    let cut = overlapping_capped(&doc, 1, MAX_PAIRS, 7);
    assert_eq!((cut.shapes, cut.cut, cut.left), (vec![1, 2], true, vec![3]));
    let whole = overlapping(&doc, 1);
    assert_eq!((whole.shapes, whole.cut, whole.left), (vec![1, 2], false, vec![]));
}
