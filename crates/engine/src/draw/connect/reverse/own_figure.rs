//! Which one-dimensional shapes have a figure of their own: a place of a path, the shape's own or its master's, is worked out from a handle, the data or the text of a
//! shape. A path written as numbers would leave such a handle with nothing to move, so Reverse Ends turns the shape over whole and writes no row of it.

use std::collections::HashMap;

use diacraft_doc::{EffectiveRow, FormulaSlot, Section, Shape, ShapeRef, SheetRef};
use diacraft_formula::{CellRef, Expr};

use super::MAX_REVERSE_ROWS;
use crate::draw::connectors::block;
use crate::draw::read::Reader;

/// The sections whose cells make a figure a shape's own, when a place of its path reads one.
const OWN: [&str; 5] = ["Controls", "User", "Prop", "Scratch", "Char"];

/// The cells of a row that say a place.
const PLACES: [&str; 7] = ["X", "Y", "A", "B", "C", "D", "E"];

/// The most `Geometry` sections of a shape that are looked at. A shape of more is reversed as a drawing is.
const MAX_SECTIONS: usize = 256;

/// The answers of one call: what the masters met so far draw, each told once, and the rows that the call may still read for them.
pub(super) struct OwnFigures {
    masters: HashMap<ShapeRef, bool>,
    rows_left: usize,
}

/// What the rows that a shape holds itself say of its paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    /// A place is worked out from a cell of [`OWN`].
    Own,
    /// No row says a place of its own: the master's rows are the shape's.
    Nothing,
    /// Some places are the shape's own, and none of them reads a cell of [`OWN`].
    Other,
}

impl OwnFigures {
    pub(super) fn new() -> OwnFigures {
        OwnFigures { masters: HashMap::new(), rows_left: MAX_REVERSE_ROWS }
    }

    /// Whether `shape`, which is at `at`, has a figure of its own. A connector that is routed has none, and neither has one drawn as a wide arrow: their rows are the route.
    pub(super) fn holds(&mut self, reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) -> bool {
        let sheet = SheetRef::Shape(at.clone());
        if reader.is_routed(&sheet) || block::block_of(reader, &sheet).is_some() {
            return false;
        }
        match self.held(shape) {
            Held::Own => true,
            Held::Nothing => self.master_draws(reader, at),
            // Rows of the shape stand over some of its master's: what is left of the master's figure is read as a whole.
            Held::Other => self.master_draws(reader, at) && self.sheet_draws(reader, &sheet),
        }
    }

    fn held(&mut self, shape: &Shape) -> Held {
        let mut out = Held::Nothing;
        for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").take(MAX_SECTIONS) {
            if section.rows.len() > self.rows_left {
                return Held::Other;
            }
            self.rows_left -= section.rows.len();
            match held_in(section) {
                Held::Own => return Held::Own,
                Held::Other => out = Held::Other,
                Held::Nothing => {}
            }
        }
        out
    }

    /// Whether the master of the shape at `at` draws a figure of its own.
    fn master_draws(&mut self, reader: &Reader<'_>, at: &ShapeRef) -> bool {
        let Some(step) = reader.resolver().master_step(at).ok().flatten() else { return false };
        if let Some(known) = self.masters.get(&step.shape) {
            return *known;
        }
        let draws = self.sheet_draws(reader, &SheetRef::Shape(step.shape.clone()));
        self.masters.insert(step.shape, draws);
        draws
    }

    /// Whether a path of `sheet`, inherited rows included, has a place that reads a cell of [`OWN`].
    fn sheet_draws(&mut self, reader: &Reader<'_>, sheet: &SheetRef) -> bool {
        let Some(Ok(keys)) = reader.resolver().effective_sections_within(sheet, "Geometry", MAX_SECTIONS) else { return false };
        for key in keys {
            // A read is charged for the rows that it walks: a row that was taken away costs as much as one that is drawn.
            let held = reader.resolver().rows_held(sheet, &key).unwrap_or(0);
            let Some(Ok(rows)) = reader.resolver().effective_rows_within(sheet, &key, self.rows_left) else { return false };
            self.rows_left = self.rows_left.saturating_sub(held);
            if !rows.first().is_some_and(follows_the_route) && rows.iter().any(places_read_own_cells) {
                return true;
            }
        }
        false
    }
}

/// What the rows of one `Geometry` section that a shape holds itself say of its path.
fn held_in(section: &Section) -> Held {
    let first = section.rows.first().into_iter().flat_map(|row| row.cells.iter());
    if first.filter_map(|(_, cell)| parsed(&cell.formula)).any(|expr| any_reference(expr, names_the_first_path)) {
        return Held::Other;
    }
    let mut out = if section.del || section.rows.iter().any(|row| row.del) { Held::Other } else { Held::Nothing };
    for (_, cell) in section.rows.iter().flat_map(|row| row.cells.iter()).filter(|(name, _)| PLACES.contains(&name.as_str())) {
        if parsed(&cell.formula).is_some_and(|expr| any_reference(expr, names_an_own_cell)) {
            return Held::Own;
        }
        if !matches!(cell.formula, FormulaSlot::Inherit) {
            out = Held::Other;
        }
    }
    out
}

/// The tree of a cell's own formula, none where it has no formula or one that does not parse.
fn parsed(slot: &FormulaSlot) -> Option<&Expr> {
    if let FormulaSlot::Local(formula) = slot { formula.ast.as_ref().ok() } else { None }
}

/// The parsed formulas of the cells of `row`, each with the name of its cell.
fn formulas<'r>(row: &'r EffectiveRow<'_>) -> impl Iterator<Item = (&'r str, &'r Expr)> {
    row.cells.iter().filter_map(|(name, found)| Some((name.as_str(), parsed(&found.formula.cell?.formula)?)))
}

/// Whether `row`, the first of its section, reads the path of the first section: the section is drawn along the route.
fn follows_the_route(row: &EffectiveRow<'_>) -> bool {
    formulas(row).any(|(_, expr)| any_reference(expr, names_the_first_path))
}

fn places_read_own_cells(row: &EffectiveRow<'_>) -> bool {
    formulas(row).any(|(name, expr)| PLACES.contains(&name) && any_reference(expr, names_an_own_cell))
}

/// Whether a reference is to a cell of [`OWN`], of the shape itself or of another: `Controls.Row_1`, `Sheet.5!Prop.Cost`.
fn names_an_own_cell(cell: &CellRef) -> bool {
    matches!(cell.path.as_slice(), [section, _, ..] if OWN.iter().any(|name| section.name.eq_ignore_ascii_case(name)))
}

/// Whether a reference is `Geometry1.Path`.
fn names_the_first_path(cell: &CellRef) -> bool {
    matches!(cell.path.as_slice(), [section, path] if section.name.eq_ignore_ascii_case("Geometry1") && path.name.eq_ignore_ascii_case("Path"))
}

/// Whether a reference in `expr`, at any depth of its calls, is one that `wanted` takes. The walk keeps its own stack, so it is as long as the formula and no deeper than a call.
fn any_reference(expr: &Expr, wanted: impl Fn(&CellRef) -> bool) -> bool {
    let mut stack = vec![expr];
    while let Some(next) = stack.pop() {
        match next {
            Expr::Ref(cell) if wanted(cell) => return true,
            Expr::Call(call) => stack.extend(call.args.iter().flatten()),
            Expr::Unary(_, inner) | Expr::Percent(inner) => stack.push(inner),
            Expr::Binary(_, a, b) => stack.extend([&**a, &**b]),
            _ => {}
        }
    }
    false
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/reverse/own_figure/tests.rs"]
mod tests;
