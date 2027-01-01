//! The generator of a sketch: the sides of a shape's sections, what it counts, what is painted of each and
//! where the line ends go.

use diacraft_geom::GeomRow;
use kurbo::{BezPath, PathEl, Point, Size};

use super::*;

fn cells(amount: u8, line_change: f64, fill_change: f64, seed: u16) -> Cells {
    Cells { amount, line_change, fill_change, line_weight: 0.0, seed }
}

fn sketcher() -> Sketcher {
    Sketcher { cells: cells(5, 0.3, 0.3, 7), id: 1, headed: false }
}

fn path_rows(points: &[(f64, f64)]) -> Vec<GeomRow> {
    let mut rows = vec![GeomRow::MoveTo { x: points[0].0, y: points[0].1 }];
    rows.extend(points[1..].iter().map(|&(x, y)| GeomRow::LineTo { x, y }));
    rows
}

fn a_box() -> Vec<GeomRow> {
    path_rows(&[(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (0.0, 2.0), (0.0, 0.0)])
}

fn both(rows: &[GeomRow]) -> Section<'_> {
    Section { rows, stroke: true, fill: true }
}

fn draw(sketcher: &Sketcher, sections: &[Section<'_>]) -> Sketched {
    let plan = sketcher.plan(sections, Size::new(4.0, 4.0), 0.0).expect("within the cap");
    sketcher.draw(&plan)
}

fn moves(path: &BezPath) -> usize {
    path.elements().iter().filter(|el| matches!(el, PathEl::MoveTo(_))).count()
}

#[test]
fn the_points_of_the_painted_parts_are_counted() {
    let rows = a_box();
    // Four sides of seven points, for the line and for the fill.
    let both_painted = sketcher().plan(&[both(&rows)], Size::new(4.0, 4.0), 0.0).expect("within the cap");
    assert_eq!(both_painted.points, 56);
    let line_only = [Section { rows: &rows, stroke: true, fill: false }];
    assert_eq!(sketcher().plan(&line_only, Size::new(4.0, 4.0), 0.0).map(|p| p.points), Ok(28));
    let hidden = [Section { rows: &rows, stroke: false, fill: false }];
    assert_eq!(sketcher().plan(&hidden, Size::new(4.0, 4.0), 0.0).map(|p| p.points), Ok(0));
}

#[test]
fn a_shape_that_needs_more_points_than_the_cap_is_refused() {
    let zigzag = |segments: u32| path_rows(&(0..=segments).map(|i| (f64::from(i), f64::from(i % 2))).collect::<Vec<_>>());
    let most = Sketcher { cells: cells(5, 0.2, 0.2, 7), id: 1, headed: false };
    // Seven points a side: 400 sides are 2,800 points and 401 are 2,807. With the fill beside the line it is 200 sides and 201.
    let line_only = |rows: &[GeomRow]| most.plan(&[Section { rows, stroke: true, fill: false }], Size::new(4.0, 4.0), 0.0).map(|p| p.points);
    assert_eq!(line_only(&zigzag(400)), Ok(2_800));
    assert_eq!(line_only(&zigzag(401)), Err(TooManyPoints));
    let filled = |rows: &[GeomRow]| most.plan(&[both(rows)], Size::new(4.0, 4.0), 0.0).map(|p| p.points);
    assert_eq!(filled(&zigzag(200)), Ok(2_800));
    assert_eq!(filled(&zigzag(201)), Err(TooManyPoints));
}

#[test]
fn equal_cells_and_an_equal_id_draw_the_same_each_time() {
    let rows = a_box();
    assert_eq!(draw(&sketcher(), &[both(&rows)]), draw(&sketcher(), &[both(&rows)]));
    let other = Sketcher { id: 2, ..sketcher() };
    assert_ne!(draw(&sketcher(), &[both(&rows)]), draw(&other, &[both(&rows)]));
}

#[test]
fn the_ends_of_an_open_line_move_and_take_its_line_ends() {
    let rows = path_rows(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0)]);
    let made = draw(&sketcher(), &[Section { rows: &rows, stroke: true, fill: false }]);
    let Some(PathEl::MoveTo(first)) = made.stroke.elements().first() else { panic!("a move first: {:?}", made.stroke) };
    assert!(first.distance(Point::ORIGIN) > 0.0 && first.distance(Point::ORIGIN) <= 0.3 / 6.0 + 1.0e-12, "{first:?}");
    let last = made.stroke.elements().iter().rev().find_map(|el| if let PathEl::CurveTo(_, _, p) = el { Some(*p) } else { None }).expect("a curve");
    let ends = Tips::new(vec![*first], vec![last]);
    assert_eq!(made.tips, ends);
}

#[test]
fn a_closed_outline_takes_no_line_ends() {
    let rows = a_box();
    assert_eq!(draw(&sketcher(), &[both(&rows)]).tips, Tips::default());
}

#[test]
fn a_section_that_paints_nothing_uses_up_its_numbers_all_the_same() {
    let (first, second) = (a_box(), path_rows(&[(0.0, 3.0), (3.0, 3.0), (3.0, 4.0)]));
    let line = |rows| Section { rows, stroke: true, fill: false };
    let with = draw(&sketcher(), &[line(&first), line(&second)]);
    let without = draw(&sketcher(), &[Section { rows: &first, stroke: false, fill: false }, line(&second)]);
    // The second path's strokes are the last of the whole line either way.
    assert!(with.stroke.elements().ends_with(without.stroke.elements()), "{:?} and {:?}", with.stroke, without.stroke);
    assert_eq!(moves(&without.fill), 0);
}

#[test]
fn a_section_of_two_paths_fills_one_ring_and_strokes_each_path() {
    let mut rows = a_box();
    rows.extend(path_rows(&[(1.0, 0.5), (2.0, 0.5), (2.0, 1.5), (1.0, 0.5)]));
    let made = draw(&sketcher(), &[both(&rows)]);
    assert_eq!(moves(&made.fill), 1, "one ring: {:?}", made.fill);
    assert_eq!(made.fill.elements().last(), Some(&PathEl::ClosePath));
    let other = a_box();
    let two_sections = draw(&sketcher(), &[both(&a_box()), both(&other)]);
    assert_eq!(moves(&two_sections.fill), 2, "a ring a section");
}

#[test]
fn a_change_of_nought_still_draws_each_path_as_strokes() {
    let rows = a_box();
    let still = Sketcher { cells: cells(5, 0.0, 0.0, 7), id: 1, headed: false };
    let made = draw(&still, &[both(&rows)]);
    assert!(made.stroke.elements().iter().any(|el| matches!(el, PathEl::CurveTo(..))), "{:?}", made.stroke);
}

#[test]
fn no_section_draws_nothing() {
    let made = draw(&sketcher(), &[]);
    assert!(made.stroke.is_empty() && made.fill.is_empty());
}

#[test]
fn line_ends_change_the_numbers_of_open_paths_only() {
    let open = path_rows(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0)]);
    let headed = Sketcher { headed: true, ..sketcher() };
    let line = |rows| Section { rows, stroke: true, fill: false };
    assert_ne!(draw(&sketcher(), &[line(&open)]).stroke, draw(&headed, &[line(&open)]).stroke);
    let closed = a_box();
    assert_eq!(draw(&sketcher(), &[line(&closed)]).stroke, draw(&headed, &[line(&closed)]).stroke);
}
