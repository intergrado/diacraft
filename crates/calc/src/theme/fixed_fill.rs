//! A fill colour that is fixed keeps its shape plain under a theme of DiaCraft's (`docs/commands/themes.md`): **what the first variant of a theme shows, the others show too**.
//!
//! A theme paints its gradient over the colour of a fill, whatever the colour is. So the lists of a theme of DiaCraft's say that a fill is a gradient only for a shape whose colour follows the theme. A
//! theme of another program goes by its lists alone. The answer is given as the cell is read: the drawing holds nothing of it.
//!
//! **A colour is fixed when nothing in it asks the theme**: neither its formula nor a cell that the formula names, however many cells lie between. A member has the colour of its group so, and a sign one
//! of a few by its data. `THEMEVAL("AccentColor",RGB(58,127,192))` asks, though it holds a fixed colour for a page with no theme. What cannot be followed to its end asks too: a cell that is not there, a
//! ring of cells, a formula that finds its cells as it runs, and more than [`MOST_CELLS`] cells.
//!
//! A formula is read once for all the shapes that have it from one master ([`crate::facts::Facts`]). The cells that it names are looked at for each shape, since each shape may hold them itself.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, Formula, FormulaSlot, SheetRef, Source};

use crate::eval::reading::cells::CellKey;
use crate::eval::values::value::Value;
use crate::eval::{Env, Evaluator};
use crate::theme::eval::{Out, Sel, spent};
use crate::theme::names::P;
use crate::theme::readable::{has_ours, ours};

/// The cell that says whether a fill is a gradient.
const SWITCH: &str = "FillGradientEnabled";

/// The cell that holds the colour of a fill.
const COLOUR: &str = "FillForegnd";

/// The functions by which a formula asks the theme.
const ASKS: [&str; 6] = ["THEMEVAL", "THEMEPROP", "THEMECBV", "THEME", "ISTHEMED", "THEMERESTORE"];

/// The most cells that are followed for one colour.
const MOST_CELLS: usize = 48;

/// The cells met on the way from a colour to what it is made of.
#[derive(Default)]
struct Way {
    /// The cells whose formulas are being followed, each named by the one before it.
    open: Vec<CellKey>,
    /// Every cell met.
    met: HashSet<CellKey>,
}

impl<'d> Evaluator<'d, '_> {
    /// Whether the fill is a gradient (`FillGradientEnabled`), by the lists that `sel` answers from: none for a sheet with a fixed colour where the lists are DiaCraft's own.
    pub(super) fn gradient_of_the_fill(&mut self, sel: &Sel<'d>) -> Out<Value> {
        let stays_plain = ours(sel) && self.has_a_fixed_fill(&sel.sheet);
        if self.exhausted() {
            return Err(spent());
        }
        if stays_plain { Ok(Value::num(0.0)) } else { self.fill_property(sel, P::FillGradEnabled) }
    }

    /// **Whether nothing in the fill colour of `sheet` asks the theme**, its own colour, its master's or that of a style sheet. The root style's is no answer: every shape that says nothing of its fill
    /// has it. `false` too once the steps ran out.
    pub fn has_a_fixed_fill(&mut self, sheet: &SheetRef) -> bool {
        if let Some((last, known)) = &self.looks.fixed
            && last == sheet
        {
            return *known;
        }
        let colour = CellAddr::direct(COLOUR);
        let Some(found) = self.res.resolve(sheet, &colour) else { return false };
        let is_the_roots = matches!(found.formula.source, Source::Style { id: 0, .. } | Source::Default);
        let fixed = !is_the_roots && !self.asks_the_theme((sheet.clone(), colour), &mut Way::default());
        if self.exhausted() {
            return false;
        }
        self.looks.fixed = Some((sheet.clone(), fixed));
        fixed
    }

    /// Whether the cell `at`, or a cell that it is made of, asks the theme or cannot be followed.
    fn asks_the_theme(&mut self, at: CellKey, way: &mut Way) -> bool {
        if way.open.contains(&at) {
            return true;
        }
        if way.met.contains(&at) {
            return false;
        }
        if !self.steps(1) || way.met.len() >= MOST_CELLS {
            return true;
        }
        way.met.insert(at.clone());
        let Some(found) = self.res.resolve(&at.0, &at.1) else { return true };
        let Some(cell) = found.formula.cell.or(found.value.cell) else { return true };
        // (A formula says it alone: the marker may still stand beside one that a person typed over the theme's call.)
        let FormulaSlot::Local(formula) = &cell.formula else { return found.reads_theme() };
        let Some(facts) = self.facts_of(formula) else { return true };
        if facts.dynamic || facts.functions.iter().any(|function| ASKS.contains(&function.as_str())) {
            return true;
        }
        let env = Env::new(found.on.clone(), found.rebind.clone());
        way.open.push(at);
        // Each name is a step, also one that the formula repeats: a master may give a long formula to a great many shapes.
        let asks = facts.named().any(|named| !self.steps(1) || self.locate(named, &env).map_or(true, |cell| self.asks_the_theme(cell, way)));
        way.open.pop();
        asks
    }
}

/// Whether the cell is the switch of the fill's gradient.
pub(super) fn is_the_switch(addr: &CellAddr) -> bool {
    addr.section.is_none() && addr.cell.as_str() == SWITCH
}

/// The colour that the formula of the cell `addr` reads without naming it: a formula that asks in a drawing with a theme of DiaCraft's whether the fill is a gradient.
pub(crate) fn colour_behind(doc: &Document, addr: &CellAddr, formula: &Formula) -> Option<CellAddr> {
    let asks = is_the_switch(addr) || formula.source.to_ascii_lowercase().contains(&SWITCH.to_ascii_lowercase());
    (asks && formula.calls("THEMEVAL") && has_ours(doc)).then(|| CellAddr::direct(COLOUR))
}
