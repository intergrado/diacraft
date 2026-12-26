use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Owner, Row, Section, Shape, ShapeRef, Value};

use super::super::super::tests::{row, sheet_of};
use super::*;
use crate::read::Affine;
use crate::write::changes::compare::Anchor;
use crate::write::elements::own::PageTurn;

const MIDDLES: [(&str, &str); 4] = [("Width*0.5", "Height*1"), ("Width*0", "Height*0.5"), ("Width*0.5", "Height*0"), ("Width*1", "Height*0.5")];

fn number(v: f64) -> Cell {
    Cell::constant(Value::from_number(v).unwrap())
}

/// A level line drawn from (1, 1) to (5, 1) with a point at each of `points` (the row's number, and its `X` and `Y`, a formula or a number).
fn drawn(points: &[(u32, &str, &str)]) -> NewShape {
    let mut shape = Shape::new(1);
    let rows = vec![row("MoveTo", &[("X", Some("Width*0"), "0"), ("Y", None, "0")]), row("LineTo", &[("X", Some("Width*1"), "4"), ("Y", None, "0")])];
    let mut sheet = sheet_of(vec![(Some(0), rows)]);
    let cells = [("BeginX", 1.0), ("BeginY", 1.0), ("EndX", 5.0), ("EndY", 1.0), ("PinX", 3.0), ("PinY", 1.0), ("Width", 4.0), ("Height", 0.0)];
    for (name, v) in cells.into_iter().chain([("LocPinX", 2.0), ("LocPinY", 0.0), ("Angle", 0.0)]) {
        sheet.cells.insert(CellName::new(name), number(v));
    }
    let mut section = Section::new("Connection", None);
    for (ix, x, y) in points {
        let mut point = Row { ix: Some(*ix), ..Row::default() };
        for (name, text) in [("X", x), ("Y", y)] {
            let formula = text.contains('*').then_some(*text);
            point.cells.insert(CellName::new(name), Cell::read(formula, Some(if formula.is_some() { "0" } else { *text }), None, None, &mut 1_000));
        }
        section.rows.push(Arc::new(point));
    }
    if !points.is_empty() {
        sheet.sections.push(Arc::new(section));
    }
    shape.sheet = Arc::new(sheet);
    NewShape {
        shape: Arc::new(shape),
        after: Anchor::First,
        parent: None,
        in_group: None,
        outer: Affine::IDENTITY,
        outer_turn: PageTurn::NONE,
        at: ShapeRef::top(Owner::Page(0), 0),
        object: None,
    }
}

fn change(n: &mut NewShape, edit: impl FnOnce(&mut Shape)) {
    edit(Arc::make_mut(&mut n.shape));
}

fn glue(n: &NewShape) -> Option<LineGlue> {
    LineGlue::of(n, Kind::Line, &mut 0)
}

/// The rows of a line that are named, for a line whose points are its own.
fn named(n: &NewShape) -> Vec<usize> {
    match glue(n) {
        Some(LineGlue::Own { rows, .. }) => rows.iter().map(|r| r.row).collect(),
        other => panic!("its own points: {other:?}"),
    }
}

/// A point on the line is named by its row, and one beside it is not: an end glued to it is written free.
#[test]
fn a_point_on_the_line_is_named_and_one_beside_it_is_free() {
    let n = drawn(&[(0, "1", "0"), (1, "2", "0.5"), (2, "Width*1", "0")]);
    assert_eq!(named(&n), [0, 2]);
    let glue = glue(&n).unwrap();
    assert_eq!([100, 101, 102, 103].map(|part| glue.is_free(part)), [false, true, false, true]);
    assert!(!glue.is_free(3), "the whole of the line is always named");
}

/// A line with no point is marked too, so that a point added to it later is numbered the same way.
#[test]
fn a_line_with_no_point_has_its_own_numbering() {
    assert_eq!(named(&drawn(&[])), [0usize; 0]);
}

/// Rows with a gap in their numbers are named by nothing, and so are the four side middles of a drawn line, which other programs have elsewhere.
#[test]
fn a_gap_in_the_numbers_and_the_side_middles_of_a_drawn_line_are_named_by_nothing() {
    assert_eq!(glue(&drawn(&[(0, "1", "0"), (2, "2", "0")])), Some(LineGlue::Unsaid));
    let middles: Vec<_> = MIDDLES.iter().zip(0..).map(|((x, y), ix)| (ix, *x, *y)).collect();
    let mut n = drawn(&middles);
    assert_eq!(glue(&n), Some(LineGlue::Unsaid));
    assert!(LineGlue::Unsaid.is_free(100) && !LineGlue::Unsaid.is_free(3));
    // On an instance of a master, and on an arc, they are the points every shape has.
    change(&mut n, |shape| shape.master = Some(1));
    assert_eq!(glue(&n), Some(LineGlue::Standard));
    assert!(!LineGlue::Standard.is_free(100));
    let mut arc = drawn(&middles);
    change(&mut arc, bent);
    assert_eq!(LineGlue::of(&arc, Kind::Poly, &mut 0), Some(LineGlue::Standard));
}

/// Makes the outline an arc over the line, an inch high.
fn bent(shape: &mut Shape) {
    let end = [("X", Some("Width*1"), "4"), ("Y", None, "0"), ("A", None, "2"), ("B", None, "1"), ("C", None, "0"), ("D", None, "1")];
    let mut made = sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", Some("Width*0"), "0"), ("Y", None, "0")]), row("EllipticalArcTo", &end)])]);
    // (An open outline that fills is none a path says.)
    Arc::make_mut(&mut made.sections[0]).cells.insert(CellName::new("NoFill"), number(1.0));
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections[0] = Arc::clone(&made.sections[0]);
    sheet.cells.insert(CellName::new("Height"), number(1.0));
}

fn to_six_places(v: f64) -> f64 {
    (v * 1.0e6).round() / 1.0e6
}

/// The points of an arc are measured in the box of the arc: the top of it is one, and it is none of the line between its ends.
#[test]
fn a_point_of_an_arc_is_named_on_the_element_the_arc_is_written_as() {
    let mut n = drawn(&[(0, "2", "1"), (1, "4", "0")]);
    change(&mut n, bent);
    let named = |kind| match LineGlue::of(&n, kind, &mut 0) {
        Some(LineGlue::Own { rows, .. }) => rows.iter().map(|r| (r.row, to_six_places(r.point.x), to_six_places(r.point.y))).collect::<Vec<_>>(),
        other => panic!("its own points: {other:?}"),
    };
    assert_eq!(named(Kind::Poly), [(0, 0.5, 1.0), (1, 1.0, 0.0)]);
    assert_eq!(named(Kind::Line), [(1, 1.0, 0.5)], "a member of a group is the line between its ends");
}

/// **A line of another program keeps its own numbering**: the four standard rows, and an element for each row past them.
#[test]
fn a_line_as_the_reader_makes_it_keeps_the_numbers_of_its_file() {
    let mut points: Vec<_> = MIDDLES.iter().zip(0..).map(|((x, y), ix)| (ix, *x, *y)).collect();
    points.push((4, "1", "0"));
    let mut n = drawn(&points);
    assert_eq!(named(&n), [0, 1, 2, 3, 4], "a drawn line of the same points lists them all");
    let read = sheet_of(vec![(
        Some(0),
        vec![row("MoveTo", &[("X", None, "0"), ("Y", None, "0")]), row("LineTo", &[("X", Some("Width*1"), "4"), ("Y", None, "0")])],
    )]);
    change(&mut n, |shape| Arc::make_mut(&mut shape.sheet).sections[0] = Arc::clone(&read.sections[0]));
    assert_eq!(glue(&n), Some(LineGlue::Standard));
}

/// A connector, a shape with a box and a line that is written as a connector are none of these.
#[test]
fn a_shape_that_is_written_as_no_line_has_no_such_points() {
    let mut n = drawn(&[(0, "1", "0")]);
    assert_eq!(LineGlue::of(&n, Kind::Connector, &mut 0), None);
    assert_eq!(kind_of(&n, false, false), Kind::Line);
    assert_eq!(kind_of(&n, true, false), Kind::Poly);
    assert_eq!(kind_of(&n, false, true), Kind::Connector, "a glued line is a connector");
    change(&mut n, |shape| {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("ShapeRouteStyle"), number(1.0));
    });
    assert_eq!(kind_of(&n, false, false), Kind::Connector);
    change(&mut n, |shape| {
        Arc::make_mut(&mut shape.sheet).cells.remove("BeginX");
    });
    assert_eq!(glue(&n), None, "a shape with a box");
}

/// A drawn line's rows are the line between its ends as well, whatever flags its section holds: `Width*0` for the first `X`, and nothing else of them may differ.
#[test]
fn the_rows_of_a_drawn_line_are_the_line_between_its_ends_and_each_part_of_them_by_itself_makes_another_outline() {
    let start = || row("MoveTo", &[("X", Some("Width*0"), "0"), ("Y", None, "0")]);
    let end = || row("LineTo", &[("X", Some("Width*1"), "1"), ("Y", None, "0")]);
    let flagged = |name: &str| {
        let mut sheet = sheet_of(vec![(Some(0), vec![start(), end()])]);
        if let Some(section) = sheet.sections.first_mut() {
            std::sync::Arc::make_mut(section)
                .cells
                .insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")));
        }
        sheet
    };
    assert!(is_drawn_line_outline(&sheet_of(vec![(Some(0), vec![start(), end()])])));
    assert!(is_drawn_line_outline(&flagged("NoFill")));
    assert!(!is_drawn_line_outline(&flagged("Width")), "a cell that is no flag");
    let not_it: Vec<(&str, Sheet)> = vec![
        ("two sections", sheet_of(vec![(Some(0), vec![start(), end()]), (Some(1), vec![start(), end()])])),
        ("three rows", sheet_of(vec![(Some(0), vec![start(), end(), end()])])),
        ("the reader's own start", sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", None, "0"), ("Y", None, "0")]), end()])])),
        ("a start along the frame", sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", Some("Width*0.5"), "1"), ("Y", None, "0")]), end()])])),
        ("a start off the chord", sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", Some("Width*0"), "0"), ("Y", None, "1")]), end()])])),
        (
            "a Y that is a formula",
            sheet_of(vec![(Some(0), vec![row("MoveTo", &[("X", Some("Width*0"), "0"), ("Y", Some("Height*0"), "0")]), end()])]),
        ),
        ("an arc", sheet_of(vec![(Some(0), vec![start(), row("ArcTo", &[("X", Some("Width*1"), "1"), ("Y", None, "0")])])])),
    ];
    for (what, sheet) in not_it {
        assert!(!is_drawn_line_outline(&sheet), "{what}");
    }
}

/// An arc over the way between the ends is a figure of its own, and the line between them is none. A connector is routed, and only the route style of a fixed geometry leaves the figure one.
#[test]
fn a_figure_of_its_own_is_more_than_a_line_and_is_not_routed() {
    let mut arc = drawn(&[]);
    assert!(!is_own_figure(&arc.shape.sheet), "a drawn line");
    change(&mut arc, bent);
    assert!(is_own_figure(&arc.shape.sheet));
    let with = |cells: &[(&str, f64)]| {
        let mut sheet = (*arc.shape.sheet).clone();
        for (name, value) in cells {
            sheet.cells.insert(CellName::new(name), number(*value));
        }
        sheet
    };
    assert!(is_own_figure(&with(&[("ShapeRouteStyle", 16.0), ("ConLineRouteExt", 1.0)])));
    assert!(!is_own_figure(&with(&[("ShapeRouteStyle", 1.0)])) && !is_own_figure(&with(&[("ConLineRouteExt", 1.0)])));
    let mut without_ends = with(&[]);
    drop(without_ends.cells.remove("BeginX"));
    assert!(!is_own_figure(&without_ends));
}
