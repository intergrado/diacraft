use diacraft_doc::{CellName, Section, Shape, Value};

use super::super::super::super::Home;
use super::super::super::super::tests::{number, sheet};
use super::*;
use crate::read::Affine;
use crate::write::elements::own::PageTurn;

const ZERO: (Option<&str>, f64) = (None, 0.0);
const START: Said<'_> = ("MoveTo", ZERO, ZERO);

/// A row's kind and its two cells, each a formula or nothing and its value.
type Said<'a> = (&'a str, (Option<&'a str>, f64), (Option<&'a str>, f64));

/// The line from (1, 1) to (5, 1), `width` inches wide, whose rows are `rows`, with the flags `flags`.
fn line(width: f64, rows: &[Said<'_>], flags: &[&str]) -> Shape {
    let mut made = sheet(&[
        ("BeginX", number(1.0)),
        ("BeginY", number(1.0)),
        ("EndX", number(5.0)),
        ("EndY", number(1.0)),
        ("PinX", number(3.0)),
        ("PinY", number(1.0)),
        ("Width", number(width)),
        ("Height", number(0.0)),
        ("LocPinX", number(width / 2.0)),
        ("Angle", number(0.0)),
    ]);
    let mut section = Section::new("Geometry", Some(0));
    flags.iter().for_each(|flag| drop(section.cells.insert(CellName::new(flag), Cell::constant(Value::from_text("1")))));
    for (kind, x, y) in rows {
        let mut row = Row { row_type: Some((*kind).into()), ..Row::default() };
        for (name, (formula, value)) in [("X", x), ("Y", y)] {
            row.cells.insert(CellName::new(name), Cell::read(*formula, Some(&value.to_string()), None, None, &mut 1_000));
        }
        section.rows.push(Arc::new(row));
    }
    made.sections.push(Arc::new(section));
    let mut shape = Shape::new(1);
    shape.sheet = Arc::new(made);
    shape
}

fn node(shape: &Shape) -> Node<'_> {
    Node {
        shape,
        ord: 1,
        id: shape.id,
        parent: None,
        home: Home::Page,
        outer: Affine::IDENTITY,
        outer_turn: PageTurn::NONE,
        own_turn: None,
        of_changed_master: false,
    }
}

/// The rows that a line of a file is read with.
fn plain() -> Shape {
    line(4.0, &[START, ("LineTo", (Some("Width*1"), 4.0), ZERO)], &[])
}

fn is_another(now: &Shape) -> bool {
    is_drawn_otherwise(&node(&plain()), &node(now), &mut 0)
}

#[test]
fn a_line_is_drawn_otherwise_once_its_rows_leave_the_way_between_its_ends() {
    let middle = |y: f64| line(4.0, &[START, ("LineTo", (Some("Width*0.5"), 2.0), (None, y)), ("LineTo", (Some("Width*1"), 4.0), ZERO)], &[]);
    assert!(is_another(&middle(0.5)), "a corner");
    assert!(!is_another(&middle(0.0)), "a point on the way");
    assert!(is_another(&line(4.0, &[START, ("LineTo", (Some("Width*0.5"), 2.0), ZERO)], &[])), "half the way");
    assert!(is_another(&line(4.0, &[START, ("LineTo", (Some("Width*2"), 8.0), ZERO)], &[])), "past the end");
    assert!(is_another(&line(4.0, &[START], &[])) && is_another(&line(4.0, &[], &[])), "nothing is drawn");
    for flag in ["NoLine", "NoShow"] {
        assert!(is_another(&line(4.0, &[START, ("LineTo", (Some("Width*1"), 4.0), ZERO)], &[flag])), "{flag}");
    }
}

#[test]
fn a_line_that_another_formula_or_the_other_direction_draws_is_one_still() {
    for (kind, at) in [("Width", 4.0), ("Width*2/2", 4.0)] {
        assert!(!is_another(&line(4.0, &[START, ("LineTo", (Some(kind), at), ZERO)], &[])), "{kind}");
    }
    assert!(!is_another(&line(4.0, &[("MoveTo", (Some("Width*1"), 4.0), ZERO), ("LineTo", ZERO, ZERO)], &[])), "from its end to its begin");
    assert!(!is_another(&line(4.0, &[START, ("LineTo", (Some("Width*1"), 4.0), ZERO)], &["NoFill"])), "a line has no area");
    // A width that is typed over moves the end of the row by its formula: no row was edited.
    assert!(!is_another(&line(6.0, &[START, ("LineTo", (Some("Width*1"), 6.0), ZERO)], &[])));
}

/// A line that DiaCraft wrote for a figure that no outline says was never drawn as its element is, so an edit of it is no reason to refuse the save.
#[test]
fn a_figure_that_the_file_has_as_a_line_may_be_edited() {
    let figure = |y: f64| line(4.0, &[START, ("LineTo", (Some("Width*0.5"), 2.0), (None, y)), ("LineTo", (Some("Width*1"), 4.0), ZERO)], &[]);
    assert!(!is_drawn_otherwise(&node(&figure(0.5)), &node(&figure(1.0)), &mut 0));
}

/// A member of a group that is a master's connector may be a line in the file. A line jump on it is no figure, whether it is an arc, a polyline or a gap, and an arc to its end is one.
#[test]
fn a_line_jump_on_a_connector_of_a_master_is_no_other_way() {
    let rows = |kind: &'static str| line(4.0, &[START, ("LineTo", (None, 1.9), ZERO), (kind, (None, 2.1), ZERO), ("LineTo", (None, 4.0), ZERO)], &[]);
    let of_a_master = |shape: Shape| Shape { master_shape: Some(17), ..shape };
    for kind in ["ArcTo", "PolylineTo", "MoveTo"] {
        assert!(!is_another(&of_a_master(rows(kind))), "{kind}");
        assert!(is_another(&rows(kind)), "{kind} on a line of no master");
    }
    assert!(is_another(&of_a_master(line(4.0, &[START, ("ArcTo", (None, 4.0), ZERO)], &[]))), "a bent line");
    let corner = ("LineTo", (None, 2.0), (None, 0.5));
    assert!(is_another(&of_a_master(line(4.0, &[START, corner, ("LineTo", (None, 4.0), ZERO)], &[]))), "a corner");
}
