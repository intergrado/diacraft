//! What read a row that goes takes the formula that the row's cell held, in the place of the reference, and its number only where that formula cannot stand there.

use std::collections::{HashMap, HashSet};

use diacraft_calc::Locator;
use diacraft_doc::{Cell, CellAddr, FormulaSlot, Sheet, SheetRef};
use diacraft_formula::{Expr, parse, print, reference_spans};

use super::{Node, node_of};
use crate::draw::remap::{cells, frozen};
use crate::stencil::number_text;

/// Calls that mean the cell they are in and no other: a formula with one is not written into another cell.
const OF_ITS_CELL: [&str; 7] = ["SETATREF", "BOUND", "SETF", "DEPENDSON", "GETREF", "GETVAL", "DEFAULT"];

/// The most bytes of the formula that takes the place of one reference: past it the number does.
const MOST_TEXT: usize = 4_096;

/// The most bytes of formulas written for one shape: past them each further cell takes its number.
const MOST_IN_ALL: usize = 4 * 1024 * 1024;

/// The most rows of a handle's formula that read a row that goes, one through the next, that are followed: past it the number stands.
const MOST_DEEP: usize = 16;

/// Writes the references to rows that go out of the cells of one sheet.
pub(super) struct Writer<'s, 'd, 'c> {
    pub(super) sheet: &'s Sheet,
    pub(super) at: SheetRef,
    pub(super) gone: HashSet<Node>,
    pub(super) locator: Locator<'d, 'c>,
    /// What stands for each cell of a row that goes, once it is worked out: the cells of a circle stand for their numbers.
    pub(super) known: HashMap<CellAddr, Option<(String, bool)>>,
    /// The bytes of the formulas written so far.
    pub(super) spent: usize,
}

impl Writer<'_, '_, '_> {
    /// The cell `addr` of a row that goes, when the reference `of` in a formula of the sheet names one.
    fn goes(&mut self, of: &diacraft_formula::CellRef) -> Option<CellAddr> {
        let (on, addr) = self.locator.locate(&self.at, of)?;
        (on == self.at && node_of(&addr).is_some_and(|node| self.gone.contains(&node))).then_some(addr)
    }

    /// The formula `source` with each reference to a row that goes written as what stands for it; `None` when that cannot be done, or would be longer than [`MOST_TEXT`].
    fn written(&mut self, source: &str, deep: usize) -> Option<String> {
        let mut out = String::new();
        let mut copied = 0;
        for span in reference_spans(source).ok()? {
            let Some(addr) = self.goes(&span.reference) else { continue };
            let (text, atom) = self.stands_for(&addr, deep)?;
            // Between brackets or commas nothing can take a part of it away.
            let before = source.get(..span.start)?.trim_end();
            let after = source.get(span.end..)?.trim_start();
            let alone = (before.is_empty() || before.ends_with(['(', ','])) && (after.is_empty() || after.starts_with([')', ',']));
            let (open, close) = if atom || alone { ("", "") } else { ("(", ")") };
            // The length is held while the text is put together: a formula may name a long row a great many times.
            let kept = source.get(copied..span.start)?;
            let parts = [kept, open, &text, close];
            if parts.iter().map(|part| part.len()).sum::<usize>() > MOST_TEXT.saturating_sub(out.len()) {
                return None;
            }
            out.extend(parts);
            copied = span.end;
        }
        let rest = source.get(copied..)?;
        if rest.len() > MOST_TEXT.saturating_sub(out.len()) {
            return None;
        }
        out.push_str(rest);
        Some(out)
    }

    /// What stands for the cell `addr` of a row that goes, and whether it needs no brackets anywhere: the formula it holds where that can stand in another cell, else its number.
    fn stands_for(&mut self, addr: &CellAddr, deep: usize) -> Option<(String, bool)> {
        if let Some(known) = self.known.get(addr) {
            return known.clone();
        }
        let sheet = self.sheet;
        let cell = cells(sheet).into_iter().find(|(at, _)| at == addr).map(|(_, cell)| cell)?;
        let number = number_of(cell, addr).map(with_its_shape);
        // While it is worked out, a circle that comes back here takes the number.
        self.known.insert(addr.clone(), number.clone());
        let formula = match &cell.formula {
            FormulaSlot::Local(formula) if deep < MOST_DEEP => formula.ast.as_ref().ok().filter(|ast| !ast.calls_any(&OF_ITS_CELL)).and_then(|ast| {
                let own = match ast {
                    // A guard is the row's own: what it guards is what another cell takes.
                    Expr::Call(call) if call.is("GUARD") && call.args.len() == 1 => print(call.args.first()?.as_ref()?),
                    _ => formula.source.trim_start_matches('=').to_owned(),
                };
                self.written(&own, deep + 1).map(with_its_shape)
            }),
            _ => None,
        };
        let stands = formula.or(number);
        self.known.insert(addr.clone(), stands.clone());
        stands
    }

    /// The cell `cell`, whose formula reads a row that goes, as it is from now on; `None` for one that reads none.
    pub(super) fn cell(&mut self, cell: &Cell) -> Option<Cell> {
        let FormulaSlot::Local(formula) = &cell.formula else { return None };
        let spans = reference_spans(&formula.source).ok()?;
        if !spans.iter().any(|span| self.goes(&span.reference).is_some()) {
            return None;
        }
        let takes_a_place = self.spent < MOST_IN_ALL && formula.ast.as_ref().is_ok_and(|ast| !ast.calls_any(&OF_ITS_CELL));
        let text = takes_a_place.then(|| self.written(&formula.source, 0)).flatten();
        self.spent = self.spent.saturating_add(text.as_ref().map_or(0, String::len));
        let written = text.map(|text| Cell::with_formula(&text, None).formula);
        match written {
            Some(FormulaSlot::Local(written)) if written.is_parsed() => {
                Some(Cell { formula: FormulaSlot::Local(written), error: None, ..cell.clone() })
            }
            _ => frozen(cell),
        }
    }
}

/// `text` with whether it is one thing, which no operator round it can take a part of: a number, a name or a call.
fn with_its_shape(text: String) -> (String, bool) {
    let atom = matches!(parse(&text).ast, Ok(Expr::Number(_) | Expr::Ref(_) | Expr::Call(_) | Expr::Bool(_) | Expr::Str(_)));
    (text, atom)
}

/// The number the cell `addr` of a handle's row holds, as a formula writes it: a place is in inches.
fn number_of(cell: &Cell, addr: &CellAddr) -> Option<String> {
    let number: f64 = cell.value.as_ref()?.text().parse().ok()?;
    let length = ["X", "Y", "XDyn", "YDyn"].contains(&addr.cell.as_str());
    Some(if length { format!("{} in", number_text(number)) } else { number_text(number) })
}
