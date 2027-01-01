//! What a join writes: the turn and the place of the part that arrives, as formulas of the cells of the other, so that their two ends meet, look at each other
//! and stay together. Between a pipe and a fitting the pipe holds on: its end is glued to the fitting's point.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, ShapeRef, SheetRef, Value};

use super::choose::{Drawn, turn};
use super::facing::facing;
use super::parts::{End, EndRef, Part, Parts};
use super::take::{CellChange, How, taken};
use super::{Arrived, Fitted, let_go};
use crate::draw::{End as LineEnd, Problem, Reader, Which, layers, protect, reconnect_connector, settle, write_cells};
use crate::schedule::parts::{length, user};
use crate::stencil::hooks::frame::{from_pin, turned};

/// What holds two parts together.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    /// The part that arrives is a pipe: its end is glued to the other's point.
    ItsGlue,
    /// The other part is a pipe: its end is glued to the point of the part that arrives.
    TheirGlue,
    /// The formulas of the part that arrives.
    Formulas,
}

/// A join that was made: what holds it, the sizes of the part that arrived, and what is said of it.
struct Joined {
    held: Held,
    drawn: Drawn,
    fitted: Fitted,
    notes: Vec<String>,
}

/// Joins the part of the end `own` to the end `to`, and adds what is said of it to `arrived`. A join that fails changes nothing, and says why. → whether it was joined.
pub(super) fn join(doc: &mut Document, page: u32, parts: &mut Parts, (own, to): (EndRef, EndRef), how: How, arrived: &mut Arrived) -> bool {
    let before = doc.clone();
    match try_join(doc, page, parts, own, to, how) {
        Ok(Some(Joined { held, drawn, fitted, notes })) => {
            parts.note_joined(own, to, if held == Held::TheirGlue { to.0 } else { own.0 }, drawn);
            arrived.fitted.push(fitted);
            arrived.notes.extend(notes);
            true
        }
        Ok(None) => false,
        Err(problem) => {
            *doc = before;
            // i18n: A part is a pipe fitting or another piece that is joined to others.
            arrived.notes.push(format!(crate::said!("the part was not joined: {why}"), why = problem.message));
            false
        }
    }
}

fn try_join(doc: &mut Document, page: u32, parts: &Parts, own: EndRef, to: EndRef, how: How) -> Result<Option<Joined>, Problem> {
    let (Some(part), Some(other), Some(to_end)) = (parts.get(own.0), parts.get(to.0), parts.end(to)) else { return Ok(None) };
    let held = match (part.is_pipe, other.is_pipe) {
        (true, _) if may_glue(doc, page, (part, own.1), other) => Held::ItsGlue,
        (true, _) => return Ok(None),
        (false, true) if may_glue(doc, page, (other, to.1), part) => Held::TheirGlue,
        (false, _) => Held::Formulas,
    };
    let sheet = SheetRef::Shape(part.at.clone());
    let (writes, drawn, fitted, notes) = {
        let reader = Reader::new(doc);
        let Some(taken) = taken(&reader, parts, own, to, how) else { return Ok(None) };
        let mut writes = taken.writes;
        if held != Held::ItsGlue {
            let side_changes = taken.swapped != (reader.addr_number(&sheet, &user("Swap")) != 0.0);
            let Some(cells) = held_by(&reader, (&part.at, own.1, side_changes), (to.0, &other.at, to.1)) else { return Ok(None) };
            writes.extend(cells);
        } else if how == How::OnEnd {
            writes.extend(laid(&reader, &sheet, own.1, to_end));
        }
        if held == Held::Formulas {
            writes.push((sheet.clone(), user("JoinEnd"), CellEdit::Value(Value::from_text(&own.1.to_string()))));
        }
        let (end, to_end) = (own.1.saturating_sub(1), to.1.saturating_sub(1));
        let fitted = Fitted { id: own.0, end, to: to.0, to_end, size: taken.size, swapped: taken.swapped };
        (writes, taken.drawn, fitted, taken.notes)
    };
    if !writes.is_empty() {
        let before = doc.clone();
        write_cells(doc, writes)?;
        settle(doc, &before, page, &[own.0], &[])?;
    }
    match held {
        Held::Formulas => {}
        Held::ItsGlue => glue(doc, page, own, to)?,
        Held::TheirGlue => {
            // The part stands where the formulas put it, with plain numbers: the pipe follows it and not the other way round.
            let numbers = doc.shape(&part.at).map(|shape| let_go::writes(&sheet, shape, None, to.0)).unwrap_or_default();
            write_cells(doc, numbers)?;
            glue(doc, page, to, own)?;
        }
    }
    Ok(Some(Joined { held, drawn, fitted, notes }))
}

/// Glues the end `pipe` of a pipe to the point of the end `to`.
fn glue(doc: &mut Document, page: u32, pipe: EndRef, to: EndRef) -> Result<(), Problem> {
    let target = LineEnd::Shape { id: to.0, point: to.1.checked_sub(1) };
    reconnect_connector(doc, page, pipe.0, line_end(pipe.1), &target).map(|_| ())
}

/// The end of the line that the end `number` of a pipe is.
fn line_end(number: u32) -> Which {
    if number == 1 { Which::End } else { Which::Begin }
}

/// Whether the end `number` of a pipe may be glued to `other`: the layers of both allow it, and the pipe's end is not locked.
fn may_glue(doc: &Document, page: u32, (pipe, number): (&Part, u32), other: &Part) -> bool {
    let reader = Reader::new(doc);
    layers::glue_barred(reader.worked(), page, &other.at).is_none()
        && layers::first_locked(doc, page, &[pipe.id]).is_ok_and(|locked| locked.is_none())
        && protect::end_refusal(doc, page, pipe.id, line_end(number) == Which::Begin).is_ok_and(|refused| refused.is_none())
}

/// The cells that hold the part at `own`, by its end `number`, to the end `by_number` of the shape `by` at `by_at`: the turn that makes the two look at each other, and
/// the place that makes them meet. `swaps` is whether its sides are swapped by the same edit. `None` for an end with no direction.
pub(super) fn held_by(
    reader: &Reader<'_>,
    (own, number, swaps): (&ShapeRef, u32, bool),
    (by, by_at, by_number): (u32, &ShapeRef, u32),
) -> Option<Vec<CellChange>> {
    let (sheet, by_sheet) = (SheetRef::Shape(own.clone()), SheetRef::Shape(by_at.clone()));
    let way = facing(reader, &sheet, number)?;
    let way = if swaps { (-way.0, way.1) } else { way };
    let other = format!("Sheet.{by}!");
    let sign = |sheet: &SheetRef, flip: &str| if reader.number(sheet, flip) == 0.0 { "1" } else { "-1" };
    let point = |shape: &str, sheet: &SheetRef, number: u32| {
        let (x, y) = (format!("Connections.X{number}"), format!("Connections.Y{number}"));
        from_pin(shape, (&x, &y), (sign(sheet, "FlipX"), sign(sheet, "FlipY")))
    };
    let (there_x, there_y) = turned(&point(&other, &by_sheet, by_number), &format!("{other}Angle"));
    let (own_x, own_y) = turned(&point("", &sheet, number), "Angle");
    let held = reader.doc().shape(own)?;
    // A cell keeps the unit it is shown in.
    let cell = |name: &str, text: &str, usual: &str| {
        let unit = held.sheet.cell(name).and_then(|cell| cell.unit.as_deref()).unwrap_or(usual);
        (sheet.clone(), CellAddr::direct(name), CellEdit::Cell(Cell::with_formula(text, None).with_unit(unit)))
    };
    Some(vec![
        cell("Angle", &format!("{other}Angle{}", degrees(turn(way, facing(reader, &by_sheet, by_number)?))), "DEG"),
        cell("PinX", &format!("{other}PinX+{there_x}-({own_x})"), "IN"),
        cell("PinY", &format!("{other}PinY+{there_y}-({own_y})"), "IN"),
    ])
}

/// An angle added to another in a formula, in degrees, with the noise of the arithmetic taken off: `+90 deg`, `-22.5 deg`.
fn degrees(radians: f64) -> String {
    let rounded = (radians.to_degrees() * 1.0e10).round() / 1.0e10;
    // A zero has no sign.
    format!("{:+} deg", rounded + 0.0)
}

/// The cells that lay a pipe dropped on the end `to` from there straight away from it, as long as it is: the end `number` of the pipe meets it.
fn laid(reader: &Reader<'_>, sheet: &SheetRef, number: u32, to: &End) -> Vec<CellChange> {
    let long = reader.number(sheet, "Width");
    let Some(way) = to.direction.filter(|_| long.is_finite()) else { return Vec::new() };
    let far = (to.place.0 + way.0 * long, to.place.1 + way.1 * long);
    let (begin, end) = if number == 1 { (far, to.place) } else { (to.place, far) };
    [("BeginX", begin.0), ("BeginY", begin.1), ("EndX", end.0), ("EndY", end.1)]
        .into_iter()
        .map(|(name, value)| (sheet.clone(), CellAddr::direct(name), CellEdit::Cell(length(value))))
        .collect()
}
