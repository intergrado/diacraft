//! The fields that a file of another format carries for a shape or a page, as the cells they come to.
//!
//! Each field is judged by itself, as `shapedata.define` judges a list of fields: one that the command would refuse is passed over, so that a file from a stranger gives a shape nothing that a
//! person could not. What a field says is a constant in its cell and never a formula.

use std::collections::HashMap;

use diacraft_calc::SetatrefTarget;
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, SheetRef};
use diacraft_units::Unit;

use super::plan::Plan;
use super::queue::Queue;
use super::typed::duration_of;
use super::{Field, FieldSpec, Final, Kind, MAX_FIELDS, read_sheet};
use crate::draw::Problem;

/// A field as a file carries it, with every cell a plain text. A field that the sheet has already is that one, and the cells it leaves out stay.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Carried<'a> {
    pub(crate) name: &'a str,
    pub(crate) label: Option<&'a str>,
    /// The word of its type, as the commands give it.
    pub(crate) kind: Option<&'a str>,
    /// `true` or `false`, a number in `unit`, a date as `YYYY-MM-DDThh:mm:ss`, a duration in days that `unit` says how to show, an amount in the currency `unit`, or any other text.
    pub(crate) value: Option<&'a str>,
    pub(crate) unit: Option<&'a str>,
    pub(crate) format: Option<&'a str>,
    pub(crate) prompt: Option<&'a str>,
    pub(crate) sort_key: Option<&'a str>,
    pub(crate) invisible: Option<bool>,
    pub(crate) ask: Option<bool>,
    pub(crate) calendar: Option<&'a str>,
    pub(crate) lang_id: Option<&'a str>,
}

impl Carried<'_> {
    /// The field as a list of fields gives it, beside the fields `held` of the sheet. `None` when a word of it is none that the commands know.
    fn spec(&self, held: &HashMap<&str, &Field>) -> Option<FieldSpec> {
        let now = held.get(self.name);
        let kind = match self.kind {
            Some(word) => Some(Kind::from_word(word)?),
            None => None,
        };
        let calendar = match self.calendar {
            Some(number) => Some(number.trim().parse().ok()?),
            None => None,
        };
        let name = Some(self.name.to_owned());
        let (row, name) = if now.is_some() { (name, None) } else { (None, name) };
        let owned = |text: Option<&str>| text.map(str::to_owned);
        Some(FieldSpec {
            row,
            name,
            label: owned(self.label),
            kind,
            format: owned(self.format),
            value: self.value.map(|value| self.typed(kind.or(now.map(|now| now.kind)).unwrap_or(Kind::String), value)),
            off_list: false,
            prompt: owned(self.prompt),
            sort_key: owned(self.sort_key),
            invisible: self.invisible,
            ask: self.ask,
            lang_id: owned(self.lang_id),
            calendar,
        })
    }

    /// `value` as a person types it into a field of the kind.
    fn typed(&self, kind: Kind, value: &str) -> String {
        let unit = match kind {
            Kind::Number | Kind::Currency => self.unit.unwrap_or_default(),
            // A duration is in days, whatever it is shown in ([`Carried::shown_in`]).
            Kind::Duration => "d",
            Kind::String | Kind::FixedList | Kind::VariableList | Kind::Boolean | Kind::Date => "",
        };
        if unit.is_empty() || value.is_empty() { value.to_owned() } else { format!("{value} {unit}") }
    }

    /// The unit that a duration is shown in, days when the field names no unit of time.
    fn shown_in(&self) -> &'static str {
        self.unit.and_then(|unit| duration_of(&format!("0 {unit}"))).map_or(Unit::ElapsedDay, |quantity| quantity.unit).code()
    }
}

/// The cells of the sheet `sheet` that `fields` come to. Nothing is written. A sheet has [`MAX_FIELDS`] fields at the most, those it has already counted.
pub(crate) fn cells_of<'a>(
    doc: &Document,
    sheet: &SheetRef,
    fields: impl IntoIterator<Item = Carried<'a>>,
) -> Result<Vec<(CellAddr, Cell)>, Problem> {
    let current = read_sheet(doc, sheet)?;
    let mut plan = Plan::new(&current, current.fields.iter().map(|field| field.row.to_lowercase()).collect(), false);
    let mut count = current.fields.len();
    let mut cells = Vec::new();
    for carried in fields {
        let Some(spec) = carried.spec(&plan.by_row) else { continue };
        if spec.row.is_none() && count >= MAX_FIELDS {
            continue;
        }
        let Some(mut made) = judged(&mut plan, &spec) else { continue };
        if made.field.kind == Kind::Duration
            && let Some(unit) = made.value.as_mut().and_then(|value| value.u.as_mut())
        {
            *unit = carried.shown_in().to_owned();
        }
        count = count.saturating_add(usize::from(made.is_new));
        write(&plan, sheet, &made, &mut cells);
    }
    Ok(cells)
}

/// The field that `spec` makes, `None` for one that a list of fields would be refused for. The name of such a one stays free.
fn judged(plan: &mut Plan<'_>, spec: &FieldSpec) -> Option<Final> {
    let name = spec.name.as_ref().map(|name| name.to_lowercase());
    let was_taken = name.as_ref().is_some_and(|name| plan.taken.contains(name));
    let was_seen = spec.row.as_ref().is_some_and(|row| plan.seen.contains(row));
    // Why a field is refused is for a person who typed it, and nobody did.
    let made = plan.field(spec, 1).ok();
    if made.is_none() {
        if let Some(name) = name.filter(|_| !was_taken) {
            plan.taken.remove(&name);
        }
        if let Some(row) = spec.row.as_ref().filter(|_| !was_seen) {
            plan.seen.remove(row);
        }
    }
    made
}

/// Adds the cells of `made` to `cells`: those the command writes.
fn write(plan: &Plan<'_>, sheet: &SheetRef, made: &Final, cells: &mut Vec<(CellAddr, Cell)>) {
    let mut queue = Queue::default();
    match plan.by_row.get(made.field.row.as_str()) {
        Some(now) if !made.is_new => queue.changed(sheet, made, now, false, SetatrefTarget::Not),
        _ => queue.made(sheet, made),
    }
    // The command puts the unit of a value on its cell once it is written.
    let unit = queue.unit_patches.pop().and_then(|(_, unit)| unit);
    for (_, write) in queue.writes {
        let cell = match write.edit {
            CellEdit::Cell(cell) => cell,
            CellEdit::Value(value) => {
                let cell = Cell::constant(value);
                match unit.as_deref().filter(|_| write.addr.cell.as_str() == "Value") {
                    Some(unit) => cell.with_unit(unit),
                    None => cell,
                }
            }
            _ => continue,
        };
        cells.push((write.addr, cell));
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata/carried/tests.rs"]
mod tests;
