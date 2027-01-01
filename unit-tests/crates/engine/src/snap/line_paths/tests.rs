use std::sync::Arc;

use diacraft_doc::{Connect, Connects, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// How far a path is looked for in these tests, in paper inches.
const REACH: f64 = 0.1;

/// The way by which a path takes the end of a line, which is free there.
const PATH: Way = Way { target: Target::Outline, strength: 8, glues: false };

/// A line from (0, `y`) to (4, `y`) whose path has `rows` rows.
fn line(id: u32, y: f64, rows: u32) -> ShapeBuilder {
    let cells = [("BeginX", 0.0), ("BeginY", y), ("EndX", 4.0), ("EndY", y), ("PinX", 0.0), ("PinY", y), ("Width", 4.0), ("Height", 0.0)];
    let cells = cells.iter().chain(&[("LocPinX", 0.0), ("LocPinY", 0.0), ("Angle", 0.0)]);
    let mut shape = cells.fold(ShapeBuilder::new(id), |shape, (name, value)| shape.cell(name, &value.to_string()));
    for ix in 1..=rows {
        let (key, x) = (RowKey::Ix(ix), 4.0 * f64::from(ix - 1) / f64::from(rows - 1));
        shape = shape.row_type("Geometry", Some(0), key.clone(), if ix == 1 { "MoveTo" } else { "LineTo" });
        for (name, value) in [("X", x), ("Y", 0.0)] {
            shape = shape.row_cell("Geometry", Some(0), key.clone(), name, &value.to_string());
        }
    }
    shape
}

/// A page of `lines`, with each pair of `glued` the line whose begin is glued and what it is glued to.
fn page(lines: Vec<ShapeBuilder>, glued: &[(u32, u32)]) -> Document {
    let page = lines.into_iter().fold(PageBuilder::new(), PageBuilder::shape);
    let mut doc = DocBuilder::new().page(1, page).build();
    let row = |(from, to): &(u32, u32)| Connect { from_sheet: *from, from_cell: Some(Arc::from("BeginX")), to_sheet: *to, ..Connect::default() };
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).connects = Connects::from_vec(glued.iter().map(row).collect());
    doc
}

/// The line of `paths` whose path is nearest (2, `y`), `moving` being the shapes that move.
fn near(paths: &LinePaths, y: f64, moving: &[u32]) -> Option<u32> {
    paths.nearest(PATH, (2.0, y), REACH, moving).nearest.map(|(id, ..)| id)
}

#[test]
fn a_line_hangs_on_what_its_ends_are_glued_to_through_others_and_a_ring_of_them_ends_the_walk() {
    // 2 hangs on 1, and 3 on 2; 4 and 5 hang on one another.
    let doc = page((1..=5).map(|id| line(id, f64::from(id), 2)).collect(), &[(2, 1), (3, 2), (4, 5), (5, 4)]);
    let paths = LinePaths::read(&doc, 1, 1.0, 100);
    for id in 1..=5 {
        assert_eq!(near(&paths, f64::from(id) + 0.05, &[]), Some(id));
    }
    let pulls = |moving: u32| (1..=5).filter(|id| near(&paths, f64::from(*id) + 0.05, &[moving]).is_some()).collect::<Vec<_>>();
    assert_eq!([pulls(1), pulls(2), pulls(3), pulls(4)], [vec![4, 5], vec![1, 4, 5], vec![1, 2, 4, 5], vec![1, 2, 3]]);
}

#[test]
fn a_line_past_the_shapes_that_are_read_and_one_of_too_many_rows_are_left_out_and_every_answer_says_so() {
    let doc = page((1..=3).map(|id| line(id, f64::from(id), 2)).collect(), &[]);
    let (all, some) = (LinePaths::read(&doc, 1, 1.0, 3), LinePaths::read(&doc, 1, 1.0, 2));
    assert_eq!((near(&all, 3.05, &[]), near(&some, 3.05, &[]), near(&some, 2.05, &[])), (Some(3), None, Some(2)));
    assert!(!all.nearest(PATH, (2.0, 9.0), REACH, &[]).cut && some.nearest(PATH, (2.0, 9.0), REACH, &[]).cut);
    let doc = page(vec![line(1, 1.0, 400), line(2, 2.0, 401)], &[]);
    let paths = LinePaths::read(&doc, 1, 1.0, 100);
    assert_eq!((near(&paths, 1.05, &[]), near(&paths, 2.05, &[])), (Some(1), None));
    assert!(paths.nearest(PATH, (2.0, 9.0), REACH, &[]).cut);
}

/// Of many lines on one another those looked at are capped, and the pieces of their paths too: the answer says that something was left out.
#[test]
fn a_question_among_more_lines_or_pieces_than_it_looks_at_says_so() {
    let many = u32::try_from(MAX_LINES).unwrap() + 1;
    let paths = LinePaths::read(&page((1..=many).map(|id| line(id, 1.0, 2)).collect(), &[]), 1, 1.0, 10_000);
    let found = paths.nearest(PATH, (2.0, 1.05), REACH, &[]);
    assert!(found.nearest.is_some() && found.cut, "{found:?}");
    let paths = LinePaths::read(&page((1..=60).map(|id| line(id, 1.0, 300)).collect(), &[]), 1, 1.0, 10_000);
    let found = paths.nearest(PATH, (2.0, 1.05), REACH, &[]);
    assert!(found.nearest.is_some() && found.cut && found.pieces <= MAX_TARGET_PIECES + 300, "{found:?}");
}

/// The corners of a path are its ends and where a straight piece meets another or it turns, not where the pieces of one curve meet.
#[test]
fn a_curve_has_the_vertices_of_its_ends_alone_and_a_path_of_legs_every_corner() {
    let path = |data: &str| BezPath::from_svg(data).unwrap();
    let vertices = |path: BezPath| reading::vertices_of(&path).iter().map(|at| (at.x, at.y)).collect::<Vec<_>>();
    assert_eq!(vertices(path("M0 0L2 0L2 2L4 2")), [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (4.0, 2.0)]);
    assert_eq!(vertices(path("M0 0L2 0L4 0")), [(0.0, 0.0), (2.0, 0.0), (4.0, 0.0)], "a vertex between two pieces of one leg");
    // Two halves of a wave that go on in one another, and two that meet in a corner.
    assert_eq!(vertices(path("M0 0C1 1 2 1 3 0C4 -1 5 -1 6 0")), [(0.0, 0.0), (6.0, 0.0)]);
    assert_eq!(vertices(path("M0 0C1 1 2 1 3 0C4 1 5 1 6 0")), [(0.0, 0.0), (3.0, 0.0), (6.0, 0.0)]);
    assert_eq!(vertices(path("M0 0L1 0M2 0C2 1 3 1 3 0L4 0")), [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0), (4.0, 0.0)]);
}
