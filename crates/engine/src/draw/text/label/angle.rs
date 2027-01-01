//! Whose the angle of a connector's text is when it is routed: one a route gives, or one a person gave, which is kept and recorded in the row
//! `User.DiaCraftTextLocalAngle`.

use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, SectionKey, Shape, ShapeRef, SheetRef, Value, WriteOrigin};

use super::{LOCAL_ANGLE, UPRIGHT, upright, user_number, user_value, wrapped};
use crate::draw::Problem;
use crate::draw::connectors::Routed;
use crate::draw::read::Reader;
use crate::stencil::number_text;

/// The most two angles differ, in radians, and are one angle.
const SAME_ANGLE: f64 = 1.0e-7;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum NativeAngle {
    Automatic,
    Authored,
    /// A numeric angle with no local-angle marker, such as one a person typed or another program wrote. Record its intent once.
    LegacyLocal,
}

/// What the edit did to `TxtAngle`, read against the document the command found.
#[derive(Clone, Copy, PartialEq, Eq)]
enum InEdit {
    /// The cell holds what it held, or the connector was not there.
    Kept,
    /// It holds another angle, and one that a route writes itself: the upright one.
    Routed,
    /// A person gave the angle.
    Given,
    /// The default was written back, or the cell was taken away.
    Reset,
}

/// The text of the formula that `TxtAngle` of the connector at `sheet` has, its own or an inherited one. On a connector of `ours` an emptied cell, which says
/// `No Formula` where nothing is inherited, has none. In a file's connector those words are the file's setting and are given as they are.
pub(super) fn formula_of<'d>(reader: &'d Reader<'_>, sheet: &SheetRef, ours: bool) -> Option<&'d str> {
    let cell = reader.resolver().resolve(sheet, &CellAddr::direct("TxtAngle"))?.formula.cell?;
    if ours && matches!(cell.formula, FormulaSlot::NoFormula) { None } else { cell.formula.text() }
}

/// A handle turn installs a live heading formula. An explicit local turn sets the marker.
/// Consult the pre-edit frame only if neither records how the native label was turned.
pub(super) fn native_angle_on_reroute(marker: Option<f64>, formula: Option<&str>, old_upright_delta: impl FnOnce() -> Option<f64>) -> NativeAngle {
    if marker == Some(1.0) || formula.is_some() {
        NativeAngle::Authored
    } else if old_upright_delta().is_some_and(|delta| delta.abs() > SAME_ANGLE) {
        NativeAngle::LegacyLocal
    } else {
        NativeAngle::Automatic
    }
}

/// Whose angle the label of the connector at `sheet`, routed by DiaCraft, has, and the write that records it or takes the record away. `before` reads the
/// document as the command found it. `native` is a connector whose label DiaCraft places by its own rows. Any way of writing the cell in this command is a
/// person's (the ShapeSheet, `sheet.set_cell`, a batch, a paste), for what a route writes is upright.
pub(super) fn on_reroute(
    reader: &Reader<'_>,
    before: Option<&Reader<'_>>,
    at: &ShapeRef,
    sheet: &SheetRef,
    routed: &Routed,
    formula: Option<&str>,
    native: bool,
) -> (NativeAngle, Option<CellWrite>) {
    let marker = reader.doc().shape(at).and_then(|shape| user_number(&shape.sheet, LOCAL_ANGLE));
    // No sheet holds the cell, so nobody turned the label, whatever is recorded of it.
    if !reader.is_set(sheet, &CellAddr::direct("TxtAngle")) {
        return (NativeAngle::Automatic, marker.map(|_| forget()));
    }
    let unrecorded = formula.is_none() && marker != Some(1.0);
    match before.map_or(InEdit::Kept, |old| in_edit(reader, old, at, sheet, routed, formula)) {
        InEdit::Reset if formula.is_none() => (NativeAngle::Automatic, marker.map(|_| forget())),
        InEdit::Given if unrecorded => (NativeAngle::LegacyLocal, Some(record())),
        InEdit::Routed if unrecorded => (NativeAngle::Automatic, None),
        _ if native => {
            let found = native_angle_on_reroute(marker, formula, || {
                before.map(|old| {
                    let pose = old.pose(sheet);
                    wrapped(old.number(sheet, "TxtAngle") - upright(pose.angle, pose.flip_x != pose.flip_y))
                })
            });
            let write = (found == NativeAngle::LegacyLocal).then(record);
            (found, write)
        }
        // A connector with no rows of its own, one read again from `.odg`, keeps an angle that is recorded.
        _ if marker == Some(1.0) => (NativeAngle::Authored, None),
        _ => (NativeAngle::Automatic, None),
    }
}

fn in_edit(reader: &Reader<'_>, old: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef, routed: &Routed, formula: Option<&str>) -> InEdit {
    let (Some(now), Some(was)) = (reader.doc().shape(at), old.doc().shape(at)) else { return InEdit::Kept };
    if taken_away(was.sheet.cell("TxtAngle"), now.sheet.cell("TxtAngle")) {
        return InEdit::Reset;
    }
    let value = reader.number(sheet, "TxtAngle");
    if wrapped(value - old.number(sheet, "TxtAngle")).abs() <= SAME_ANGLE {
        return InEdit::Kept;
    }
    if formula.is_none() && value.abs() <= SAME_ANGLE {
        return InEdit::Reset;
    }
    // A route made twice in one command reads the angle the first one wrote, for the frame it had then or has now.
    let routes = [reader.pose(sheet), routed.pose, old.pose(sheet)];
    let written = routes.iter().any(|pose| wrapped(value - upright(pose.angle, pose.flip_x != pose.flip_y)).abs() <= SAME_ANGLE);
    if written { InEdit::Routed } else { InEdit::Given }
}

/// Whether a cell's own formula or value was cleared: a ShapeSheet cell emptied, or taken out of the sheet.
fn taken_away(was: Option<&Cell>, now: Option<&Cell>) -> bool {
    let cleared = |cell: &Cell| matches!(cell.formula, FormulaSlot::NoFormula | FormulaSlot::Inherit);
    was.is_some_and(|was| now.is_none_or(|now| cleared(now) && !cleared(was)))
}

fn record() -> CellWrite {
    CellWrite { addr: user_value(LOCAL_ANGLE), edit: CellEdit::Value(Value::from_text("1")), origin: WriteOrigin::Drawing }
}

/// A connector that a reader made, with the turn that keeps words upright on it, also those that a person types later and with no route.
pub(in crate::draw) fn stood_upright(mut shape: Shape) -> Shape {
    let angle = shape.sheet.cell("Angle").and_then(|cell| cell.value.as_ref()?.number()).unwrap_or_default();
    let turn = Cell::with_formula(UPRIGHT, Some(Value::from_text(&number_text(-angle))));
    // (Refused only for a sheet with as many cells as one may hold, which a connector just made is far from.)
    drop(shape.counted_sheet().set_cell(&CellAddr::direct("TxtAngle"), turn));
    shape
}

/// The write that takes the record of a person's angle away. No cell write takes a row out, so [`take_out_records`] reads this one and takes the row out.
fn forget() -> CellWrite {
    CellWrite { addr: user_value(LOCAL_ANGLE), edit: CellEdit::ClearFormula, origin: WriteOrigin::Drawing }
}

/// Takes out of `writes` those that [`forget`] made, and takes their rows out of the sheets.
pub(super) fn take_out_records(doc: &mut Document, writes: &mut Vec<(SheetRef, CellWrite)>) -> Result<(), Problem> {
    let row: CellAddr = user_value(LOCAL_ANGLE);
    let mut gone = Vec::new();
    writes.retain(|(sheet, write)| {
        let forgets = write.addr == row && write.edit == CellEdit::ClearFormula;
        if forgets {
            gone.push(sheet.clone());
        }
        !forgets
    });
    let key = SectionKey::new("User", None);
    for sheet in gone {
        let Some(mut counted) = doc.counted_mut(&sheet) else { continue };
        counted.section_mut(&key)?.retain_rows(|held| held.name.as_deref() != Some(LOCAL_ANGLE));
        counted.remove_sections(|s| {
            s.name.as_str() == "User"
                && s.ix.is_none()
                && s.rows.is_empty()
                && s.cells.is_empty()
                && !s.del
                && s.raw.is_empty()
                && s.passthrough.is_empty()
                && s.ext.is_empty()
        });
    }
    Ok(())
}
