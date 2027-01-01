use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

const PAGE: u32 = 1;
const EVERYWHERE: Coverage = Coverage { x0: -1.0e6, y0: -1.0e6, x1: 1.0e6, y1: 1.0e6 };

fn shape(id: u32, (x, y): P, (width, height): P) -> ShapeBuilder {
    let cells = [("PinX", x), ("PinY", y), ("Width", width), ("Height", height), ("LocPinX", width / 2.0), ("LocPinY", height / 2.0)];
    cells.iter().fold(ShapeBuilder::new(id), |shape, (name, value)| shape.cell(name, &value.to_string()))
}

/// A line between two places, as a connector holds itself: `bend` is a number of its path.
fn line(id: u32, from: P, to: P, bend: f64) -> ShapeBuilder {
    let ends = [("BeginX", from.0), ("BeginY", from.1), ("EndX", to.0), ("EndY", to.1)];
    let placed = shape(id, ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0), (to.0 - from.0, to.1 - from.1));
    let placed = ends.iter().fold(placed, |shape, (name, value)| shape.cell(name, &value.to_string()));
    placed.row_type("Geometry", Some(0), diacraft_engine::doc::RowKey::Ix(0), "LineTo").row_cell(
        "Geometry",
        Some(0),
        diacraft_engine::doc::RowKey::Ix(0),
        "X",
        &bend.to_string(),
    )
}

fn drawing(shapes: Vec<ShapeBuilder>) -> Document {
    let page = PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5");
    DocBuilder::new().page(PAGE, shapes.into_iter().fold(page, PageBuilder::shape)).build()
}

fn between(before: Vec<ShapeBuilder>, now: Vec<ShapeBuilder>) -> Option<Moves> {
    Moves::between(&drawing(before), &drawing(now), PAGE, (0.0, 0.0), &EVERYWHERE)
}

#[test]
fn shapes_that_go_one_way_are_one_way_and_a_shape_that_stays_is_none() {
    let size = (1.0, 1.0);
    let before = vec![shape(1, (1.0, 1.0), size), shape(2, (4.0, 1.0), size), shape(3, (6.0, 2.0), size), shape(4, (8.0, 8.0), size)];
    let now = vec![shape(1, (1.0, 1.0), size), shape(2, (2.0, 1.0), size), shape(3, (4.0, 2.0), size), shape(4, (8.0, 5.0), size)];
    let moves = between(before, now).unwrap();
    assert_eq!(moves.ways, vec![Way { back: (2.0, 0.0), shapes: vec![2, 3] }, Way { back: (0.0, 3.0), shapes: vec![4] }]);
    assert!(moves.redrawn.is_empty());
}

#[test]
fn a_shape_with_another_size_or_turn_and_a_line_laid_anew_are_redrawn() {
    let size = (1.0, 1.0);
    let before = vec![
        shape(1, (1.0, 1.0), size),
        shape(2, (4.0, 1.0), size),
        shape(3, (6.0, 1.0), size),
        line(4, (1.0, 1.0), (4.0, 2.0), 0.5),
        line(5, (2.0, 2.0), (5.0, 5.0), 0.5),
        line(6, (7.0, 7.0), (8.0, 8.0), 0.5),
    ];
    let now = vec![
        shape(1, (3.0, 1.0), size),
        shape(2, (5.0, 1.0), (2.0, 1.0)),
        shape(3, (6.0, 1.0), size).cell("Angle", "0.5"),
        line(4, (3.0, 1.0), (4.0, 2.0), 0.5),
        line(5, (2.0, 2.0), (5.0, 5.0), 0.9),
        line(6, (7.0, 7.0), (8.0, 8.0), 0.5),
    ];
    let moves = between(before, now).unwrap();
    assert_eq!(moves.ways, vec![Way { back: (-2.0, 0.0), shapes: vec![1] }]);
    assert_eq!(moves.redrawn, [2, 3, 4, 5], "the last line has the path it had");
}

#[test]
fn a_line_whose_ends_both_go_one_way_goes_with_them() {
    let size = (1.0, 1.0);
    let moves = between(
        vec![shape(1, (1.0, 1.0), size), line(2, (1.0, 1.0), (3.0, 2.0), 0.5)],
        vec![shape(1, (1.5, 1.0), size), line(2, (1.5, 1.0), (3.5, 2.0), 0.5)],
    );
    assert_eq!(moves.unwrap().ways, vec![Way { back: (-0.5, 0.0), shapes: vec![1, 2] }]);
}

#[test]
fn a_page_that_was_carried_takes_its_shapes_with_it_unseen() {
    let size = (1.0, 1.0);
    let before = drawing(vec![shape(1, (1.0, 1.0), size), shape(2, (4.0, 1.0), size)]);
    let now = drawing(vec![shape(1, (9.5, 1.0), size), shape(2, (11.5, 1.0), size)]);
    let moves = Moves::between(&before, &now, PAGE, (8.5, 0.0), &EVERYWHERE).unwrap();
    assert_eq!(moves.ways, vec![Way { back: (1.0, 0.0), shapes: vec![2] }], "shape 1 stayed where it is seen");
}

#[test]
fn shapes_that_are_out_of_view_before_and_after_are_not_on_their_way() {
    let size = (1.0, 1.0);
    let seen = Coverage { x0: 0.0, y0: 0.0, x1: 5.0, y1: 5.0 };
    let at = |a: P, b: P, c: P| drawing(vec![shape(1, a, size), shape(2, b, size), shape(3, c, size)]);
    let before = at((20.0, 2.0), (3.0, 2.0), (20.0, 20.0));
    let now = at((3.0, 2.0), (20.0, 2.0), (30.0, 20.0));
    let moves = Moves::between(&before, &now, PAGE, (0.0, 0.0), &seen).unwrap();
    let ids: Vec<u32> = moves.ways.iter().flat_map(|way| way.shapes.clone()).collect();
    assert_eq!(ids, [1, 2], "one that comes in and one that goes out; the third is seen at neither place");
    let far = Moves::between(&at((20.0, 20.0), (3.0, 2.0), (2.0, 2.0)), &at((30.0, 20.0), (3.0, 2.0), (2.0, 2.0)), PAGE, (0.0, 0.0), &seen);
    assert_eq!(far, None, "nothing in view moved");
}

#[test]
fn other_shapes_another_scale_and_lines_alone_are_no_glide() {
    let size = (1.0, 1.0);
    let one = || vec![shape(1, (1.0, 1.0), size)];
    assert_eq!(between(one(), one()), None, "nothing moved");
    assert_eq!(between(one(), vec![shape(2, (2.0, 1.0), size)]), None, "another shape");
    let two = vec![shape(1, (1.0, 1.0), size), shape(2, (4.0, 1.0), size)];
    assert_eq!(between(two, vec![shape(1, (2.0, 1.0), size)]), None, "a shape is gone");
    let two = vec![shape(1, (1.0, 1.0), size), shape(2, (4.0, 1.0), size)];
    assert_eq!(between(two, vec![shape(1, (2.0, 1.0), size), shape(3, (4.0, 1.0), size)]), None, "one is gone and another is new");
    assert_eq!(between(vec![line(1, (1.0, 1.0), (4.0, 2.0), 0.5)], vec![line(1, (1.0, 1.0), (4.0, 2.0), 0.9)]), None, "a line alone");
    let scaled = PageBuilder::new().cell("PageScale", "1").cell("DrawingScale", "10").shape(shape(1, (2.0, 1.0), size));
    let scaled = DocBuilder::new().page(PAGE, scaled).build();
    assert_eq!(Moves::between(&drawing(one()), &scaled, PAGE, (0.0, 0.0), &EVERYWHERE), None, "another scale");
    assert_eq!(Moves::between(&drawing(one()), &drawing(one()), 9, (0.0, 0.0), &EVERYWHERE), None, "no such page");
}

#[test]
fn what_the_step_made_stands_from_the_start_and_the_others_go_their_way() {
    let size = (1.0, 1.0);
    let before = || vec![shape(1, (1.0, 1.0), size), shape(2, (4.0, 1.0), size)];
    let way = vec![Way { back: (2.0, 0.0), shapes: vec![2] }];
    let guide = || shape(3, (2.0, 0.0), size).kind(ShapeType::Guide);
    let at_the_end = between(before(), vec![shape(1, (1.0, 1.0), size), shape(2, (2.0, 1.0), size), guide()]);
    assert_eq!(at_the_end, Some(Moves { ways: way.clone(), redrawn: vec![] }), "a guide after the page's shapes");
    let in_front = between(before(), vec![shape(4, (7.0, 7.0), size), shape(1, (1.0, 1.0), size), shape(2, (2.0, 1.0), size)]);
    assert_eq!(in_front, Some(Moves { ways: way, redrawn: vec![] }), "a shape before them, which leaves each at another place in the list");
}

#[test]
fn shapes_that_change_their_order_are_told_by_their_id() {
    let size = (1.0, 1.0);
    let before = vec![shape(1, (1.0, 1.0), size), shape(2, (4.0, 1.0), size), shape(3, (6.0, 1.0), size)];
    let now = vec![shape(3, (6.0, 1.0), size), shape(1, (1.0, 1.0), size), shape(2, (4.0, 3.0), size)];
    assert_eq!(between(before, now).unwrap().ways, vec![Way { back: (0.0, -2.0), shapes: vec![2] }]);
}

#[test]
fn past_the_most_shapes_there_is_no_glide() {
    let size = (0.1, 0.1);
    let row = |count: usize, y: f64| (0..count).map(|i| shape(i as u32 + 1, (i as f64 * 0.01, y), size)).collect::<Vec<_>>();
    let most = between(row(MAX_ON_THEIR_WAY, 1.0), row(MAX_ON_THEIR_WAY, 2.0)).unwrap();
    assert_eq!(most.ways.iter().map(|way| way.shapes.len()).sum::<usize>(), MAX_ON_THEIR_WAY);
    assert_eq!(between(row(MAX_ON_THEIR_WAY + 1, 1.0), row(MAX_ON_THEIR_WAY + 1, 2.0)), None, "too many on their way");
    let crowd = |moved: f64| {
        let mut shapes = row(MAX_ON_THE_PAGE + 1, 1.0);
        shapes[0] = shape(1, (0.0, moved), size);
        shapes
    };
    assert_eq!(between(crowd(1.0), crowd(2.0)), None, "too many on the page");
}
