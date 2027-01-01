//! Snapping reaches every outline of a figure that has many and every shape of a page that has many (`docs/commands/page.md`): the pointer is pulled to the twelfth path of a
//! master as to the first, a figure of 64 paths is read whole within the query's budget, the shape whose box is nearer to the pointer is read before it, and the last of thousands of shapes
//! is a target as the first is.

use diacraft_doc::{Document, RowKey, ShapeType};
use diacraft_engine::snap::{MAX_BUILD_ELEMENTS, MAX_BUILD_POINTS, Query, Rect, SnapPage, SnapSettings, Snapped, Subject, Use, snap};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

/// Adds the path `ix` to `shape`: a `MoveTo` to the first of `points` and a `LineTo` to each of the others, in the shape's own inches.
fn path(mut shape: ShapeBuilder, ix: u32, points: &[(f64, f64)]) -> ShapeBuilder {
    for (i, (x, y)) in points.iter().enumerate() {
        let row = RowKey::Ix(u32::try_from(i).unwrap());
        let kind = if i == 0 { "MoveTo" } else { "LineTo" };
        shape = shape.row_type("Geometry", Some(ix), row.clone(), kind).row_cell("Geometry", Some(ix), row.clone(), "X", &x.to_string()).row_cell(
            "Geometry",
            Some(ix),
            row,
            "Y",
            &y.to_string(),
        );
    }
    shape
}

/// A master of one shape `w` by `h` inches holding `paths`.
fn master_of(w: f64, h: f64, paths: &[Vec<(f64, f64)>]) -> MasterBuilder {
    let mut shape = ShapeBuilder::new(1)
        .cell("Width", &w.to_string())
        .cell("Height", &h.to_string())
        .cell("LocPinX", &(w / 2.0).to_string())
        .cell("LocPinY", &(h / 2.0).to_string());
    for (ix, points) in paths.iter().enumerate() {
        shape = path(shape, u32::try_from(ix).unwrap(), points);
    }
    MasterBuilder::new().shape(shape)
}

/// The instance `id` of master `master`, `w` by `h` inches with its centre at `pin`, on a page drawn 1:1.
fn instance(id: u32, master: u32, pin: (f64, f64), (w, h): (f64, f64)) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .master(master)
        .kind(ShapeType::Shape)
        .cell("PinX", &pin.0.to_string())
        .cell("PinY", &pin.1.to_string())
        .cell("Width", &w.to_string())
        .cell("Height", &h.to_string())
        .cell("LocPinX", &(w / 2.0).to_string())
        .cell("LocPinY", &(h / 2.0).to_string())
        .cell("Angle", "0")
}

fn letter() -> PageBuilder {
    PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5")
}

/// The point `p` pulled on a page by what `on` turns on, at a strength the default gives, for a connector's end.
fn pull(doc: &Document, on: impl FnOnce(&mut SnapSettings), p: (f64, f64)) -> Snapped {
    let mut settings = SnapSettings { snap: true, glue: true, ..SnapSettings::none() };
    on(&mut settings);
    let page = SnapPage::read(doc, 1).unwrap();
    snap(doc, &page, &settings, &Query { subject: Subject::Point(p), using: Use::Connect, moving: &[], own_points: &[], zoom: 96.0 })
}

/// A zigzag of `rows` points from (0, `y`) across `w` inches, one path.
fn zigzag(rows: u32, y: f64, w: f64) -> Vec<(f64, f64)> {
    (0..rows).map(|i| (w * f64::from(i) / f64::from(rows - 1), y + if i.is_multiple_of(2) { 0.0 } else { 0.02 })).collect()
}

#[test]
fn the_pointer_is_pulled_to_the_twelfth_outline_of_a_sign_as_to_the_first() {
    // Twelve short strokes side by side; the twelfth stands from (3.5, 0.2) to (3.5, 0.5) of a frame 4 by 3 whose centre is at (5, 4), so from (6.5, 2.7) to (6.5, 3.0) on the page.
    let strokes: Vec<Vec<(f64, f64)>> = (0..12)
        .map(|i| {
            let x = 0.2 + 0.3 * f64::from(i);
            vec![(x, 0.2), (x, 0.5)]
        })
        .collect();
    let doc = DocBuilder::new().master(1, master_of(4.0, 3.0, &strokes)).page(1, letter().shape(instance(100, 1, (5.0, 4.0), (4.0, 3.0)))).build();
    for (from, to) in [((6.53, 3.02), (6.5, 3.0)), ((3.22, 2.72), (3.2, 2.7))] {
        let out = pull(&doc, |s| s.glue_vertices = true, from);
        let at = out.apply(from);
        assert!((at.0 - to.0).abs() < 1e-9 && (at.1 - to.1).abs() < 1e-9 && out.glue.is_some(), "{from:?} went to {at:?}, not {to:?}: {out:?}");
    }
}

#[test]
fn a_sign_of_sixty_four_outlines_is_read_whole_within_the_budget_and_the_answer_says_what_was_cut() {
    // 64 zigzags of 60 rows are 3,840 points of the query's 4,096: every path is built. All of them lie in the band by the pointer, and the crossings of 64 paths, which the
    // switch of the crossings asks for, are more than the 64 pairs a query weighs, so it says `truncated`.
    let paths: Vec<Vec<(f64, f64)>> = (0..64).map(|i| zigzag(60, 0.001 * f64::from(i), 4.0)).collect();
    let doc = DocBuilder::new().master(1, master_of(4.0, 4.0, &paths)).page(1, letter().shape(instance(100, 1, (5.0, 4.0), (4.0, 4.0)))).build();
    let out = pull(
        &doc,
        |s| {
            s.glue_geometry = true;
            s.intersections = true;
        },
        (3.0, 2.0),
    );
    let work = out.outline;
    assert_eq!((work.built, work.points, work.left_out), (64, 3_840, 0), "{work:?}");
    assert!(work.points <= MAX_BUILD_POINTS && work.elements <= MAX_BUILD_ELEMENTS, "{work:?}");
    assert!(out.truncated, "the crossings of 64 paths are cut: {out:?}");
}

#[test]
fn a_sign_farther_from_the_pointer_takes_no_part_of_the_budget_from_the_nearer_shape() {
    // The sign (64 paths of 100 rows, 6,400 points) has the lower ID, and its box is 0.04 inch from the pointer; the square's is 0.02. The square is read first.
    let paths: Vec<Vec<(f64, f64)>> = (0..64).map(|i| zigzag(100, 0.05 * f64::from(i), 4.0)).collect();
    let square = vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]];
    let page = letter().shape(instance(100, 1, (3.5, 4.0), (4.0, 4.0))).shape(instance(101, 2, (6.02, 4.0), (1.0, 1.0)));
    let doc = DocBuilder::new().master(1, master_of(4.0, 4.0, &paths)).master(2, master_of(1.0, 1.0, &square)).page(1, page).build();
    let from = (5.54, 4.52);
    let out = pull(&doc, |s| s.glue_vertices = true, from);
    let at = out.apply(from);
    assert!((at.0 - 5.52).abs() < 1e-9 && (at.1 - 4.5).abs() < 1e-9, "the square's corner: {at:?}: {out:?}");
    assert!(out.outline.points <= MAX_BUILD_POINTS && out.truncated, "the sign is cut: {out:?}");
}

/// A box of 1 by 1 with its pin at (`x`, `y`).
fn unit_box(id: u32, x: f64, y: f64) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .cell("PinX", &x.to_string())
        .cell("PinY", &y.to_string())
        .cell("Width", "1")
        .cell("Height", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("Angle", "0")
}

#[test]
fn the_ten_thousand_and_first_shape_is_a_target() {
    let mut page = PageBuilder::new().cell("PageWidth", "1000").cell("PageHeight", "1000");
    for i in 0..10_000_u32 {
        page = page.shape(unit_box(i + 1, f64::from(i % 300) * 1.5 + 1.0, f64::from(i / 300) * 1.5 + 1.0));
    }
    // Alone at a place no other shape's edge or middle lines up with.
    page = page.shape(unit_box(10_001, 801.33, 901.27));
    let doc = DocBuilder::new().page(1, page).build();
    let read = SnapPage::read(&doc, 1).unwrap();
    let mut settings = SnapSettings::none();
    (settings.snap, settings.alignment_box) = (true, true);
    // Its left edge 0.03 inch from the left edge of the last shape (800.83).
    let moving = Rect { x0: 800.86, y0: 920.0, x1: 801.86, y1: 921.0 };
    let query = Query { subject: Subject::Box(moving), using: Use::Place, moving: &[], own_points: &[], zoom: 96.0 };
    let out = snap(&doc, &read, &settings, &query);
    assert!((out.dx - (800.83 - 800.86)).abs() < 1e-9, "snapped to the last shape: {out:?}");
    let index = read.shapes(&doc);
    assert_eq!((index.read, index.total, index.truncated, out.truncated), (10_001, 10_001, false, false), "{out:?}");
}
