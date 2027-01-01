//! What a command means to put in a cell.

use super::{Rgb, look, open_body};
use diacraft_doc::{Cell, CellAddr, FormulaSlot, SheetRef, Value};
use diacraft_units::Unit;

/// What a command means to put in a cell.
#[derive(Clone, Debug)]
pub(crate) enum New {
    /// A value of its own and no formula.
    Value(String),
    /// A colour: its formula and its value.
    Colour(Rgb),
    /// The theme's answer: the formula `THEMEVAL()` with the marker `Themed` as its value, as the `Theme` style and the shapes a Quick Style was put on hold it.
    Themed,
    /// A colour picked from the page's theme (`theme/palette.rs`): its formula (`THEMEGUARD(THEMEVAL("AccentColor2"))`) and the colour it works out to now, which the
    /// cell holds until the recalculation that follows the write works it out on the shape.
    Theme { formula: String, value: String },
    /// A formula of its own and the value it holds until it is worked out: the `USE` of a line end's master.
    Formula { formula: String, value: String },
    /// A length of its own in inches and no formula, with the code of the unit it was typed in.
    Length(String, &'static str),
    /// An angle of its own in radians and no formula, with the unit `DEG`.
    Angle(String),
}

impl New {
    pub(crate) fn number(n: f64) -> New {
        New::Value(number_text(n))
    }

    pub(crate) fn whole(n: u32) -> New {
        New::Value(n.to_string())
    }

    /// [`New::number`] in the unit `unit`, which is the one the cell has when none was typed.
    pub(crate) fn length(inches: f64, unit: Option<Unit>) -> New {
        unit.map_or_else(|| New::number(inches), |unit| New::Length(number_text(inches), unit.code()))
    }

    /// [`New::number`] in radians, with the unit `DEG`.
    pub(crate) fn angle(radians: f64) -> New {
        New::Angle(number_text(radians))
    }

    /// `old` (the cell as the sheet holds it, or nothing) with this written into it: the unit, the other attributes and the text it had are kept, but for the mark of
    /// an automatic colour, which a write ends.
    pub(crate) fn written_over(&self, old: Option<&Cell>) -> Cell {
        let mut cell = old.cloned().unwrap_or_default();
        match self {
            New::Value(text) => {
                cell.formula = FormulaSlot::Absent;
                cell.value = Some(Value::from_text(text));
            }
            New::Length(text, unit) => {
                cell.formula = FormulaSlot::Absent;
                cell.value = Some(Value::from_text(text));
                cell.unit = Some((*unit).into());
            }
            New::Angle(text) => {
                cell.formula = FormulaSlot::Absent;
                cell.value = Some(Value::from_text(text));
                cell.unit = Some("DEG".into());
            }
            New::Colour(rgb) => {
                let fresh = Cell::with_formula(&rgb.formula(), Some(Value::from_text(&rgb.hex())));
                cell.formula = fresh.formula;
                cell.value = fresh.value;
            }
            New::Themed => {
                let fresh = Cell::with_formula("THEMEVAL()", Some(Value::from_text("Themed")));
                cell.formula = fresh.formula;
                cell.value = fresh.value;
            }
            New::Theme { formula, value } | New::Formula { formula, value } => {
                let fresh = Cell::with_formula(formula, Some(Value::from_text(value)));
                cell.formula = fresh.formula;
                cell.value = fresh.value;
            }
        }
        cell.begin_write();
        cell
    }
}

/// The text of a number in a cell: its value's text, or `0` for one that has no number.
pub(crate) fn number_text(n: f64) -> String {
    Value::from_number(n).map_or_else(|| "0".to_owned(), |v| v.text().to_owned())
}

/// The number a cell resolves to by inheritance: its saved value, if that reads as a number, and for a cell that holds a formula and no saved value what the formula works
/// out to. `None` for a cell found nowhere, a theme marker, or text.
pub(crate) fn resolved_number(reader: &look::Reader<'_, '_>, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
    reader.held(sheet, addr)?.number()
}

/// Our rule: whether a shape **reached through a group** draws nothing of a family, its `pattern` cell (`LinePattern`, `FillPattern`) reading 0. A command that is put on a group
/// leaves such a member as it is for the pattern: a colour, a pattern or a gradient put on a figure does not turn on a line or a fill that a member of it was made without (the box of a name, the
/// frame of a text), where the same colour put on the member itself does. So does one that guards its pattern ([`guards`]).
pub(crate) fn keeps_none(reader: &look::Reader<'_, '_>, sheet: &SheetRef, through_group: bool, pattern: &str) -> bool {
    through_group
        && !(pattern == "FillPattern" && open_body::is_open_part(&reader.res, sheet))
        && (resolved_number(reader, sheet, &CellAddr::direct(pattern)) == Some(0.0) || guards(reader, sheet, pattern))
}

/// Whether the shape's `pattern` cell, its own or its master's, is a `GUARD`: the pattern is a part of the figure (the dotted leader of a BPMN note), and a format put on its group passes it over.
pub(crate) fn guards(reader: &look::Reader<'_, '_>, sheet: &SheetRef, pattern: &str) -> bool {
    reader.res.resolve(sheet, &CellAddr::direct(pattern)).and_then(|found| found.formula.cell).is_some_and(Cell::is_guarded)
}

/// Our rule: whether a shape reached through a group **is filled with its own line colour**: its `FillForegnd` is the formula `LineColor`, as the dark markers of the
/// notation stencils are (a throwing event's marker, a send task's envelope: as dark as their outline). The fill commands leave such a member's fill to its line, which the line commands reach.
pub(crate) fn fill_is_line(reader: &look::Reader<'_, '_>, sheet: &SheetRef, through_group: bool) -> bool {
    through_group
        && reader
            .res
            .resolve(sheet, &CellAddr::direct("FillForegnd"))
            .and_then(|found| found.formula.cell)
            .and_then(|cell| cell.formula.text())
            .is_some_and(|formula| formula.trim().eq_ignore_ascii_case("LineColor"))
}
