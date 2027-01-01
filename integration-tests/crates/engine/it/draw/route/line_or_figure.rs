//! **A glued line of a file that is no connector is never routed**: whatever it draws, one stroke of straight pieces, a line with jumps or a figure, it keeps its
//! rows when the box it is glued to moves.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, CellName, Owner, Resolver, Row, Section, SectionKey, SheetRef, Value, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run};

/// A row of a drawing: its type, `X` and `Y`, in the shape's own frame.
type Step = (&'static str, f64, f64);

fn number(value: f64) -> Cell {
    Cell::constant(Value::from_number(value).unwrap())
}

/// A box, and a line 3 inches long glued by its begin to it, whose `Geometry` holds the rows `steps` and `NoFill` as `filled` says, as a file of another program may hold it. →
/// the session, the box and the line.
fn glued(steps: &[Step], filled: bool) -> (Session, u32, u32) {
    let mut s = blank_session();
    let held = drop_shape(&mut s, "rectangle", 1.5, 4.0);
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2, 4], [5, 4]]})));
    s.edit("path of a file", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|shape| shape.id == line).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet);
        let mut section = Section::new("Geometry", Some(0));
        section.cells.insert(CellName::new("NoFill"), number(if filled { 0.0 } else { 1.0 }));
        for (ix, (kind, x, y)) in (1..).zip(steps) {
            let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(*kind)), ..Row::default() };
            row.cells.insert(CellName::new("X"), number(*x));
            row.cells.insert(CellName::new("Y"), number(*y));
            section.rows.push(Arc::new(row));
        }
        sheet.sections.retain(|section| section.name.as_str() != "Geometry");
        sheet.sections.push(Arc::new(section));
        Ok::<(), EngineError>(())
    })
    .unwrap();
    run(&mut s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"id": held}}));
    (s, held, line)
}

/// The rows the line draws.
fn drawn(s: &Session, line: u32) -> Vec<(String, f64, f64)> {
    let d = doc(s);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), line).unwrap());
    let rows = Resolver::new(d).effective_rows(&sheet, &SectionKey::new("Geometry", Some(0))).unwrap();
    rows.iter()
        .map(|row| {
            let at =
                |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.clone()?.number()).unwrap();
            (row.row_type.as_deref().unwrap().to_owned(), at("X"), at("Y"))
        })
        .collect()
}

fn move_up(s: &mut Session, shape: u32) {
    run(s, "shape.move", json!({"ids": [shape], "dx": 0.0, "dy": 1.0}));
}

#[test]
fn a_glued_line_of_two_strokes_keeps_them_when_its_box_moves() {
    let (mut s, held, line) = glued(&[("MoveTo", 0.0, 0.1), ("LineTo", 3.0, 0.1), ("MoveTo", 0.0, -0.1), ("LineTo", 3.0, -0.1)], false);
    let was = drawn(&s, line);
    move_up(&mut s, held);
    assert_eq!(drawn(&s, line), was, "a double line is a figure and no line");
}

#[test]
fn a_glued_closed_and_filled_outline_keeps_its_drawing_when_its_box_moves() {
    let arrow = [
        ("MoveTo", 0.0, -0.1),
        ("LineTo", 2.7, -0.1),
        ("LineTo", 2.7, -0.25),
        ("LineTo", 3.0, 0.0),
        ("LineTo", 2.7, 0.25),
        ("LineTo", 2.7, 0.1),
        ("LineTo", 0.0, 0.1),
        ("LineTo", 0.0, -0.1),
    ];
    let (mut s, held, line) = glued(&arrow, true);
    let was = drawn(&s, line);
    move_up(&mut s, held);
    assert_eq!(drawn(&s, line), was, "a block arrow is a figure and no line");
}

#[test]
fn a_glued_line_that_is_no_connector_gets_no_line_jump_and_keeps_its_rows_when_its_box_moves() {
    let (mut s, held, line) = glued(&[("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("LineTo", 3.0, 0.0)], false);
    s.edit("page cell", |d| {
        d.write_cell(&SheetRef::Page(1), &CellAddr::direct("LineJumpStyle"), CellEdit::Value(Value::from_text("2")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    let was = drawn(&s, line);
    run(&mut s, "connector.add", json!({"from": {"x": 3.5, "y": 2.0}, "to": {"x": 3.5, "y": 6.0}}));
    assert_eq!(drawn(&s, line), was, "a line that is no connector takes no jump");
    move_up(&mut s, held);
    assert_eq!(drawn(&s, line), was, "and keeps its rows");
}

/// [`glued`] for a path with one `ArcTo` row of the bow `bow`.
fn glued_with_an_arc(steps: &[Step], bow: f64) -> (Session, u32, u32) {
    let (mut s, held, line) = glued(steps, false);
    let ix = steps.iter().position(|step| step.0 == "ArcTo").unwrap() + 1;
    run(&mut s, "sheet.set_cell", json!({"id": line, "cell": format!("Geometry1.A{ix}"), "formula": bow.to_string()}));
    (s, held, line)
}

/// Half a circle that goes on along its leg is a line jump. One that folds back over the way the line came is part of the drawing.
#[test]
fn half_a_circle_that_folds_back_over_its_leg_is_no_line_jump() {
    let with_arc_to = |x: f64| [("MoveTo", 0.0, 0.0), ("LineTo", 1.5, 0.0), ("ArcTo", x, 0.0), ("LineTo", 3.0, 0.0)];
    let (mut s, held, line) = glued_with_an_arc(&with_arc_to(1.3), 0.1);
    let was = drawn(&s, line);
    move_up(&mut s, held);
    assert_eq!(drawn(&s, line), was, "the half circle goes back: a figure, whose rows stay");

    let (mut s, held, line) = glued_with_an_arc(&with_arc_to(1.7), 0.1);
    let was = drawn(&s, line);
    move_up(&mut s, held);
    assert_eq!(drawn(&s, line), was, "the half circle goes on: a line, and no connector either");
}

/// A jump over two lines close together leaves a gap longer than a chord. A line that holds it, on a page whose jumps are gaps, keeps it as any other row.
#[test]
fn a_glued_line_of_a_file_with_the_long_gap_of_one_jump_over_two_lines_keeps_it_when_its_box_moves() {
    let (mut s, held, line) = glued(&[("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("MoveTo", 1.2, 0.0), ("LineTo", 3.0, 0.0)], false);
    s.edit("page cell", |d| {
        d.write_cell(&SheetRef::Page(1), &CellAddr::direct("LineJumpStyle"), CellEdit::Value(Value::from_text("2")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    let was = drawn(&s, line);
    move_up(&mut s, held);
    assert_eq!(drawn(&s, line), was, "a line that is no connector keeps its rows");
}

/// On a page whose jumps are arcs, a move along the leg that no jump is as long as starts a second stroke: a figure, whose rows stay.
#[test]
fn a_glued_line_with_a_long_move_along_its_leg_is_a_figure_where_the_jumps_are_no_gaps() {
    let (mut s, held, line) = glued(&[("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("MoveTo", 1.2, 0.0), ("LineTo", 3.0, 0.0)], false);
    let was = drawn(&s, line);
    move_up(&mut s, held);
    assert_eq!(drawn(&s, line), was, "two strokes are a figure");
}
