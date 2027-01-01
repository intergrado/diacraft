//! What a drop writes on the instance's top-level shape, besides its pin.

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Owner, ShapeRef, Sheet, SheetRef, Value};
use diacraft_formula::{Call, Expr, Formula, Number};
use diacraft_units::Measure;

use crate::draw::MAX_COORD;
use crate::draw::worked::Worked;

use super::Scaling;

/// A factor this near to 1 is 1: a shape that comes back to the size of its master says so.
pub(crate) const SAME_FACTOR: f64 = 1.0e-9;

/// What a drop writes on the instance's top-level shape, besides its pin.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Writes {
    /// *r*, when the drop is beyond the range: what the size cells are taken times.
    pub factor: Option<f64>,
    /// `DropOnPageScale` as written: what the master's shape holds times *r* ([`factor_written`]).
    pub written: Option<f64>,
    /// `Width` and `Height` as scaled: a length with all its digits, or the master's `BOUND` with its lengths scaled.
    pub sizes: Vec<(&'static str, Cell)>,
    /// Words for a ratio that was left unused.
    pub note: Option<String>,
    /// The page's drawing scale is not the master's, within the range or beyond it: what measures words or reads the page is worked out again. Only for [`Follow::Page`].
    pub other_scale: bool,
}

/// Whether a drop follows the page's drawing scale. Every drop of a master does ([`Follow::Page`]); the trial instance Change Shape makes of the master it swaps to
/// ([`Follow::Never`]) is not a drop on a page: the shape it changes is already there and keeps the size it has. A command that drops many shapes follows the page too and leaves what reads
/// their cells to the one settle it makes for them all ([`Follow::Unsettled`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    Page,
    Never,
    Unsettled,
}

/// A size that a drop beyond the range scales, `Width` or `Height`, and the cell it writes for it: none where the size is a `BOUND` that follows by itself.
pub(crate) type ScaledSize = (&'static str, Option<Cell>);

impl Writes {
    /// What dropping master `master` on page `page`, whose one top-level shape is the first that is not deleted, writes. Nothing for [`Follow::Never`].
    pub(crate) fn of_shape(doc: &Document, page: u32, master: u32, follow: Follow) -> Writes {
        if follow == Follow::Never {
            return Writes::default();
        }
        let (scaling, differs) = Scaling::read_dropped(doc, page, master);
        let other_scale = differs && follow == Follow::Page;
        if !scaling.beyond() {
            return Writes { note: scaling.note().map(str::to_owned), other_scale, ..Writes::default() };
        }
        let Some(m) = doc.master(master) else { return Writes::default() };
        let Some(top) = m.shapes.iter().position(|s| !s.del).and_then(|at| u32::try_from(at).ok()) else { return Writes::default() };
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(master), top));
        let worked = Worked::new(doc);
        let one_d = ["BeginX", "BeginY", "EndX", "EndY"]
            .iter()
            .all(|n| worked.resolver().resolve(&sheet, &CellAddr::direct(n)).is_some_and(|f| f.formula.cell.is_some() || f.value.cell.is_some()));
        match size_cells(&worked, &sheet, &scaling, one_d) {
            Some(sizes) => {
                let sizes = sizes.into_iter().filter_map(|(name, cell)| cell.map(|cell| (name, cell))).collect();
                let factor = scaling.factor();
                Writes { factor, written: factor.and_then(|ratio| factor_written(&worked, &sheet, ratio)), sizes, note: None, other_scale }
            }
            None => Writes { note: scaling.too_big().note().map(str::to_owned), other_scale, ..Writes::default() },
        }
    }

    /// Puts the cells in `sheet`: `DropOnPageScale` and the sizes. Nothing for a drop that is not beyond the range.
    pub(crate) fn put(&self, sheet: &mut Sheet) {
        if let Some(factor) = self.written {
            sheet.cells.insert(CellName::new("DropOnPageScale"), factor_cell(factor));
        }
        for (name, cell) in &self.sizes {
            sheet.cells.insert(CellName::new(name), cell.clone());
        }
    }

    /// The names of the cells written.
    pub(crate) fn names(&self) -> Vec<&'static str> {
        self.written.map(|_| "DropOnPageScale").into_iter().chain(self.sizes.iter().map(|(name, _)| *name)).collect()
    }
}

/// The sizes a drop beyond the range scales on the master's shape at `sheet` and the cells it writes for them, each the master's value times *r*: `Width` and `Height`, none
/// where a `GUARD` protects the cell (it stays inherited), none where the shape's lock keeps a size that holds a formula (`LockWidth`, `LockHeight`, as a resize keeps it), and for a
/// one-dimensional shape (`one_d`) none where the cell holds a formula (a `Width` that is a formula of the ends follows them). `None` when a value would not be a usable number
/// ([`Scaling::scale`]). A size that is a `BOUND` keeps its formula ([`scaled_bound`]). Empty for a drop that is not beyond the range.
pub(crate) fn size_cells(worked: &Worked<'_>, sheet: &SheetRef, scaling: &Scaling, one_d: bool) -> Option<Vec<ScaledSize>> {
    let mut out = Vec::new();
    if !scaling.beyond() {
        return Some(out);
    }
    let locked = |lock: &str| worked.number_named(sheet, lock).is_some_and(|n| n != 0.0);
    for (name, lock) in [("Width", "LockWidth"), ("Height", "LockHeight")] {
        let Some(found) = worked.resolver().resolve(sheet, &CellAddr::direct(name)) else { continue };
        let formula = found.formula.cell;
        if formula.is_some_and(Cell::is_guarded) {
            continue;
        }
        if one_d && formula.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_))) {
            continue;
        }
        // A size the shape's lock keeps and that holds a formula (the height of a group of compartments is the sum of theirs) is kept, as a resize keeps it.
        if locked(lock) && formula.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit)) {
            continue;
        }
        // The master's size, as the picture reads it: a size that is a formula and no saved value is what the formula works out to.
        let Some(value) = worked.number_of(sheet, &CellAddr::direct(name), &found).filter(|n| n.is_finite()) else { continue };
        let scaled = scaling.scale(value)?;
        let Some((held, call)) = formula.and_then(bound_of) else {
            out.push((name, Some(exact_length(scaled))));
            continue;
        };
        let unit = formula.and_then(|master| master.unit.as_deref()).unwrap_or("IN");
        out.push((name, scaled_bound(held, call, scaling)?.map(|cell| cell.with_unit(unit))));
    }
    Some(out)
}

/// The formula and the call of a cell whose formula is a `BOUND`, which keeps itself and passes a written number on.
fn bound_of(cell: &Cell) -> Option<(&Formula, &Call)> {
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    match &formula.ast {
        Ok(Expr::Call(call)) if call.qualifiers.is_empty() && call.is("BOUND") => Some((formula, call)),
        _ => None,
    }
}

/// The `BOUND` of a size on a page of another scale: the formula stays, and the lengths written out in it are taken times *r* as the size is: the number it holds (its
/// first argument, which a resize writes) and its limits. A formula that reads `DropOnPageScale` says its limits itself, and what a formula works out follows by what it reads. → `None` where a
/// length would be no usable number, `Some(None)` where there is nothing to write.
fn scaled_bound(formula: &Formula, call: &Call, scaling: &Scaling) -> Option<Option<Cell>> {
    let own_limits = formula.source.contains("DropOnPageScale");
    let mut scaled = call.clone();
    for (at, argument) in scaled.args.iter_mut().enumerate() {
        // The second and third arguments say the kind of the bound and whether it is off.
        if (at == 0 || at >= 3 && !own_limits)
            && let Some(Expr::Number(number)) = argument
        {
            *number = times(number, scaling.ratio)?;
        }
    }
    if scaled.args == call.args {
        return Some(None);
    }
    let text = diacraft_formula::print(&Expr::Call(Box::new(scaled)));
    (text.len() <= diacraft_formula::MAX_SOURCE_BYTES).then(|| Some(Cell::with_formula(&text, None)))
}

/// A length written in a formula, `ratio` times as long, and any other number (an angle, a percentage) as it is. `None` where the product is no number.
fn times(number: &Number, ratio: f64) -> Option<Number> {
    let by = |value: f64| Some(value * ratio).filter(|scaled| scaled.is_finite());
    let mut out = *number;
    match &mut out {
        Number::Measured { value, unit, power: None } if matches!(unit.measure(), Measure::Length | Measure::None) => *value = by(*value)?,
        Number::Implicit { value, unit, .. } if unit.measure() == Measure::Length => *value = by(*value)?,
        Number::FeetInches { feet, inches } => (*feet, *inches) = (by(*feet)?, by(*inches)?),
        Number::CiceroDidot { ciceros, didots } => (*ciceros, *didots) = (by(*ciceros)?, by(*didots)?),
        Number::PicaPoints { picas, points } => (*picas, *points) = (by(*picas)?, by(*points)?),
        _ => {}
    }
    Some(out)
}

/// A length written with all its digits, in inches: the scaled `Width` over the master's is then the factor, to the last place.
pub(crate) fn exact_length(value: f64) -> Cell {
    Cell::constant(Value::from_number(value).unwrap_or_else(|| Value::from_text("0"))).with_unit("IN")
}

/// The `DropOnPageScale` that a drop or a paste beyond the range writes on the shape at `sheet`: what it holds (1 for none) times `ratio`, a formula
/// counting as its value. `None` where a `GUARD` protects the cell: it stays inherited.
pub(crate) fn factor_written(worked: &Worked<'_>, sheet: &SheetRef, ratio: f64) -> Option<f64> {
    let guarded =
        worked.resolver().resolve(sheet, &CellAddr::direct("DropOnPageScale")).and_then(|found| found.formula.cell).is_some_and(Cell::is_guarded);
    if guarded {
        return None;
    }
    let held = worked.number_named(sheet, "DropOnPageScale").filter(|factor| factor.is_finite() && *factor > 0.0).unwrap_or(1.0);
    Some(factor_after(held, ratio))
}

/// The `DropOnPageScale` of a shape that read `held` once it is taken times `ratio` more: how many times the size of its master it is. The ratio alone where the product is no usable number.
pub(crate) fn factor_after(held: f64, ratio: f64) -> f64 {
    let factor = held * ratio;
    if !(factor.is_finite() && factor > 0.0 && factor <= MAX_COORD) {
        return ratio;
    }
    if (factor - 1.0).abs() <= SAME_FACTOR { 1.0 } else { factor }
}

/// The `DropOnPageScale` cell: a plain value with all its digits and no unit.
pub(crate) fn factor_cell(ratio: f64) -> Cell {
    Cell::constant(Value::from_number(ratio).unwrap_or_else(|| Value::from_text("1")))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/drop_scale/writes/tests.rs"]
mod tests;
