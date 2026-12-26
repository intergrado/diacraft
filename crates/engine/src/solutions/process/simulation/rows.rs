//! What the Shape Data of the shapes and the drawing's list of resources say to a run.

use diacraft_bpsim::MAX_COST;
use diacraft_calc::{Value, decode};
use diacraft_doc::Document;
use diacraft_sim::{Distribution, TimeUnit, Timing};
use diacraft_units::{Measure, Unit};

use crate::draw::shapedata::{self, Field};
use crate::sheetview::tidy;
use crate::solutions::process::resources::List;

/// The row of an activity's processing time.
pub(crate) const TIME: &str = "BpmnProcessingTime";
/// The row of an activity's fixed cost.
pub(crate) const COST: &str = "BpmnFixedCost";
/// The row of a sequence flow's probability, in percent.
pub(crate) const PROBABILITY: &str = "BpmnProbability";
/// The row that names who does the work of an activity.
const RESPONSIBLE: &str = "BpmnResponsible";

/// The most names that one row holds.
const MOST_NAMES: usize = 32;

/// What a row says.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Said<T> {
    /// The row is not there or is empty.
    #[default]
    Nothing,
    Value(T),
    /// It holds what no run reads, for this reason.
    Unread(&'static str),
}

/// The rows of one shape that a run reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ShapeRows {
    pub(crate) time: Said<Timing>,
    pub(crate) cost: Said<f64>,
    /// From 0 to 1.
    pub(crate) probability: Said<f64>,
    pub(crate) responsible: Vec<String>,
    /// Whether the row of the responsible picks its name by the place it has in a list and gives none: it names an item that the list does not have.
    pub(crate) unfound: bool,
}

/// The rows of the shape `shape` of the page `page`, read once. `base` is the unit of a time that is a plain number. A shape whose rows are refused has none.
pub(crate) fn read(doc: &Document, page: u32, shape: u32, base: TimeUnit) -> ShapeRows {
    let listed = crate::draw::require_shape_indexed(doc, page, shape).and_then(|at| shapedata::read_at(doc, &at));
    let Ok(listed) = listed else { return ShapeRows::default() };
    let find = |row: &str| listed.fields.iter().find(|field| field.row.eq_ignore_ascii_case(row));
    let responsible = find(RESPONSIBLE);
    let names = responsible.map_or_else(Vec::new, |field| names_in(&field.value));
    let unfound = names.is_empty() && responsible.is_some_and(|field| field.formula.as_deref().is_some_and(picks_by_place));
    ShapeRows {
        time: find(TIME).map_or(Said::Nothing, |field| time(field, base)),
        cost: find(COST).map_or(Said::Nothing, cost),
        probability: find(PROBABILITY).map_or(Said::Nothing, probability),
        responsible: names,
        unfound,
    }
}

/// Whether the formula picks a name of a list by its place, as a file of another program writes a row of a resource.
fn picks_by_place(formula: &str) -> bool {
    formula.to_ascii_uppercase().contains("INDEX(")
}

/// The numbers and names of the drawing's resources, in the order of its list. A name with no number is no resource of a run.
pub(crate) fn resources(doc: &Document) -> Vec<(u32, String)> {
    List::read(doc).items.into_iter().filter(|resource| resource.has_row).map(|resource| (resource.number, resource.name)).collect()
}

/// The names that a joined row holds, blanks left out.
fn names_in(value: &str) -> Vec<String> {
    value.split(';').map(str::trim).filter(|name| !name.is_empty()).take(MOST_NAMES).map(str::to_owned).collect()
}

/// A time with an elapsed-time unit is that time, without the noise of the change from days, which the cell holds: 10 minutes are 10. A plain number is in `base`.
fn time(field: &Field, base: TimeUnit) -> Said<Timing> {
    const NO_TIME: &str = crate::said!("The row holds no time from 0 to 36,500 days.");
    if field.value.trim().is_empty() {
        return Said::Nothing;
    }
    let Value::Number(quantity) = decode(&field.value, field.unit.as_deref(), None) else { return Said::Unread(NO_TIME) };
    let (value, unit) = match quantity.unit {
        Unit::Unitless => (quantity.stored, base),
        Unit::ElapsedHour => (tidy(quantity.shown()), TimeUnit::Hour),
        Unit::ElapsedMinute => (tidy(quantity.shown()), TimeUnit::Minute),
        Unit::ElapsedSecond => (tidy(quantity.shown()), TimeUnit::Second),
        _ if quantity.unit.measure() == Measure::Duration => (quantity.stored, TimeUnit::Day),
        _ => return Said::Unread(NO_TIME),
    };
    let timing = Timing { draw: Distribution::Constant(value), unit };
    if timing.fault().is_some() { Said::Unread(NO_TIME) } else { Said::Value(timing) }
}

/// A number, or an amount of a currency.
fn cost(field: &Field) -> Said<f64> {
    const NO_COST: &str = crate::said!("The row holds no cost of 0 or more.");
    if field.value.trim().is_empty() {
        return Said::Nothing;
    }
    let amount = match decode(&field.value, field.unit.as_deref(), None) {
        Value::Number(quantity) if quantity.unit == Unit::Unitless => quantity.stored,
        Value::Currency { amount, .. } => amount,
        _ => return Said::Unread(NO_COST),
    };
    if (0.0..=MAX_COST).contains(&amount) { Said::Value(amount) } else { Said::Unread(NO_COST) }
}

/// A number from 0 to 100. One in the unit percent is read by what it shows, so 40% is 40.
fn probability(field: &Field) -> Said<f64> {
    const NO_SHARE: &str = crate::said!("The row holds no number from 0 to 100.");
    if field.value.trim().is_empty() {
        return Said::Nothing;
    }
    let share = match decode(&field.value, field.unit.as_deref(), None) {
        Value::Number(quantity) if quantity.unit == Unit::Percent => quantity.stored,
        Value::Number(quantity) if quantity.unit == Unit::Unitless => quantity.stored / 100.0,
        _ => return Said::Unread(NO_SHARE),
    };
    if (0.0..=1.0).contains(&share) { Said::Value(share) } else { Said::Unread(NO_SHARE) }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/rows/tests.rs"]
mod tests;
