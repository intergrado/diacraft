//! **`FillGradientEnabled` 0 beside a fixed fill colour** (`docs/commands/format.md`): another program lays the gradient of a theme over the colour otherwise. DiaCraft's own themes leave a fixed
//! colour as it is (`Evaluator::has_a_fixed_fill`), so a drawing may hold the colour alone, and the drawing in the window goes on doing so.
//!
//! A shape that shows a gradient all the same keeps it. **One that paints no fill is given nothing**, for no gradient can lie over it: so the lists of a flowchart with lanes and their masters, which the file
//! alone holds, go on holding the same cells. **The shapes of the masters come first**: an instance has the cell from there, and says nothing itself where its colour is its master's. Where the
//! instance has another colour, or a member of it takes the colour of a group that has another, the master's word may be wrong: a colour that follows the theme then takes the switch that the shape had before, and
//! a fixed one that the master's shape has not gets a 0 of its own. In a drawing with a theme of another program the masters are left alone, since that theme paints its gradient over their colours here too.
//!
//! **A save into the file** gives the cell to a shape that is new to it or was edited, and, once a file that DiaCraft made is another than the drawing, to every shape that asks for it. A cell that the file holds
//! is given back to it, so that a save with no edit writes the same bytes.

use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, CellError, EvalCtx, EvalOptions, Evaluator, Value as Worked, is_the_bare_call};
use diacraft_doc::{
    Cell, CellAddr, Document, FormulaSlot, HeldGroup, Master, Owner, Page, Reading, Resolver, SchemeId, Shape, ShapeList, ShapeRef, SheetRef, Source,
    Theme, Value,
};

use crate::pages::filed::Filed;
use crate::pages::follow::each_shape;
use crate::pages::{AddedCells, is_edited};
use crate::write::is_ours;

/// The most XML items that this pass gives one shape: one cell with its name, its value and its formula.
pub(crate) const MOST_ITEMS_A_SHAPE: u64 = 4;

/// The cell that says whether a fill is a gradient, and the one that holds its colour.
const SWITCH: &str = "FillGradientEnabled";
const COLOUR: &str = "FillForegnd";

/// The cell that says whether a fill is painted, and how.
const PATTERN: &str = "FillPattern";

/// The call that asks the theme for the cell that holds it, and the marker of a value that the theme gives.
const CALL: &str = "THEMEVAL()";
const THEMED: &str = "Themed";

/// Finds the cells for the shapes of one drawing.
struct Giver<'d, 'c, 'g, 'r> {
    res: Resolver<'d>,
    ev: Evaluator<'d, 'c>,
    /// The drawing before its masters got their cells, where one did.
    given: Option<&'g Resolver<'r>>,
    everywhere: bool,
    found: Vec<Work>,
}

/// The cell to give one shape.
type Work = (SheetRef, CellAddr, Cell);

impl Giver<'_, '_, '_, '_> {
    /// The cells for the shapes of one list, which the file holds as `old`.
    fn give(&mut self, owner: Owner, shapes: &ShapeList, old: Option<&ShapeList>) {
        let filed = Filed::of(old);
        each_shape(shapes, |path, shape| {
            // (A cell that a Quick Style gave back to the theme says what the theme says.)
            let says_it = shape.sheet.cell(SWITCH).is_some_and(|cell| cell.formula != FormulaSlot::Inherit && !asks_the_theme(cell));
            if shape.del || says_it || keeps_its_fill(shape) {
                return;
            }
            let at = SheetRef::Shape(ShapeRef { owner, path: path.to_vec() });
            if let Some(cell) = self.wanted(&at, shape, filed.shape(shape.id)) {
                self.found.push((at, CellAddr::direct(SWITCH), cell));
            }
        });
    }

    /// The cell for `shape`, which says nothing of a gradient itself and which the file holds as `old`.
    fn wanted(&mut self, at: &SheetRef, shape: &Shape, old: Option<&Shape>) -> Option<Cell> {
        let said_above = self.is_said_above(at);
        if said_above && self.given.is_some() && !self.ev.has_a_fixed_fill(at) {
            return self.followed(at);
        }
        // The file's own word goes back to it as it is.
        let theirs = old.and_then(|old| old.sheet.cell(SWITCH)).filter(|cell| is_plainly_off(cell));
        let is_as_filed = || !self.everywhere && old.is_some_and(|old| !is_edited(shape, old));
        let stays = theirs.is_none() && (said_above || is_as_filed() || self.paints_no_fill(at));
        if stays || !self.has_a_colour_of_its_own(at) || !self.ev.has_a_fixed_fill(at) || self.is_on(at) {
            return None;
        }
        Some(theirs.cloned().unwrap_or_else(|| Cell::number(0.0)))
    }

    /// The call of the theme, for a shape that had it before its master got a 0: it goes on following the theme. No other formula comes here, for a master under one gets no 0 ([`Giver::is_on`]), so what
    /// is written on a shape is short whatever the sheets above it hold: the call is written anew, without the blanks that may stand around theirs.
    fn followed(&self, at: &SheetRef) -> Option<Cell> {
        let before = self.given?.resolve(at, &CellAddr::direct(SWITCH)).filter(|before| !matches!(before.formula.source, Source::Master(_)))?;
        before.formula.cell.filter(|cell| is_the_bare_call(cell)).map(|_| Cell::with_formula(CALL, Some(Value::from_text(THEMED))))
    }

    /// Whether the fill colour is the shape's to speak for: it holds it, or its master's shape has another kind of colour than it has, or a style sheet of a person's gives it on top of the style that asks the
    /// theme. A fixed colour of the master is the master's to speak for, unless the master's shape paints no fill and says nothing.
    fn has_a_colour_of_its_own(&mut self, at: &SheetRef) -> bool {
        match self.res.resolve(at, &CellAddr::direct(COLOUR)).map(|found| found.formula.source) {
            Some(Source::Local) => true,
            Some(Source::Master(master)) => {
                let master = SheetRef::Shape(master);
                self.paints_no_fill(&master) || !self.ev.has_a_fixed_fill(&master)
            }
            Some(Source::Style { .. }) => {
                let switch = self.res.resolve(at, &CellAddr::direct(SWITCH));
                switch.and_then(|switch| switch.formula.cell).is_some_and(is_the_bare_call)
            }
            _ => false,
        }
    }

    /// Whether the shape paints no fill, by a plain 0 of its own or of its master's: no theme and no other cell changes that.
    fn paints_no_fill(&self, at: &SheetRef) -> bool {
        let found = self.res.resolve(at, &CellAddr::direct(PATTERN));
        found.is_some_and(|found| matches!(found.formula.source, Source::Local | Source::Master(_)) && found.formula.cell.is_some_and(is_plainly_off))
    }

    /// Whether the master of the shape says that its fill is no gradient, and nothing nearer says anything.
    fn is_said_above(&self, at: &SheetRef) -> bool {
        let found = self.res.resolve(at, &CellAddr::direct(SWITCH));
        found.is_some_and(|found| matches!(found.formula.source, Source::Master(_)) && found.formula.cell.is_some_and(is_plainly_off))
    }

    /// Whether the shape shows its fill as a gradient, by what it inherits and by what the theme of its page says. One that cannot be worked out is taken to show one, and so is one that has a formula of its own
    /// kind above it: it is left as it is.
    fn is_on(&mut self, at: &SheetRef) -> bool {
        let addr = CellAddr::direct(SWITCH);
        let Some(found) = self.res.resolve(at, &addr) else { return false };
        if found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)) && !is_the_bare_call(cell)) {
            return true;
        }
        let Some(value) = found.value.cell.and_then(|cell| cell.value.as_ref()) else { return false };
        match value.reading() {
            Reading::Number(n) => n != 0.0,
            Reading::Empty => false,
            Reading::Themed => {
                let asked = CellAddress::new(at.clone(), addr);
                let answer = self.ev.theme_answer(&asked);
                match answer.unwrap_or_else(|| self.ev.evaluate(&asked)) {
                    Worked::Number(n) => n.stored != 0.0,
                    Worked::Bool(on) => on,
                    // With no theme, as on the page of a master, and no such cell in the root style there is no answer.
                    Worked::Error(CellError::Na) => false,
                    _ => true,
                }
            }
            _ => true,
        }
    }
}

/// The drawing `doc` with the cell on each shape that asks for it, or `None` when none does. `held` is the drawing the file reads as, for a save into it.
pub(super) fn own_fills(doc: &Document, held: Option<&Document>, added: &mut AddedCells) -> Option<Document> {
    let everywhere = held.is_none_or(|held| is_ours(held) && differ(doc, held));
    let of_masters = if doc.themes.iter().all(|theme| leaves_fixed_colours(theme)) { of_masters(doc, held, everywhere) } else { Vec::new() };
    let masters = added.set_all(doc, of_masters);
    let so_far = masters.as_ref().unwrap_or(doc);
    let given = masters.is_some().then(|| Resolver::new(doc));
    let pages = added.set_all(so_far, of_pages(so_far, held, everywhere, given.as_ref()));
    pages.or(masters)
}

fn of_masters(doc: &Document, held: Option<&Document>, everywhere: bool) -> Vec<Work> {
    let mut ctx = context();
    let mut giver = Giver { res: Resolver::new(doc), ev: Evaluator::new(doc, &mut ctx), given: None, everywhere, found: Vec::new() };
    for master in doc.masters.iter() {
        let old = held.and_then(|held| held.master(master.id));
        // Of two masters of one number the first counts. One that the file holds as it is gets nothing alone.
        let is_first = giver.res.master(master.id).is_some_and(|first| Arc::ptr_eq(first, master));
        if is_first && (everywhere || !old.is_some_and(|old| Arc::ptr_eq(old, master))) {
            giver.give(Owner::Master(master.id), &master.shapes, old.map(|old| &old.shapes));
        }
    }
    giver.found
}

/// The cells for the shapes on the pages. `given` is the drawing before its masters got theirs, where one did.
fn of_pages(doc: &Document, held: Option<&Document>, everywhere: bool, given: Option<&Resolver<'_>>) -> Vec<Work> {
    let mut ctx = context();
    let mut giver = Giver { res: Resolver::new(doc), ev: Evaluator::new(doc, &mut ctx), given, everywhere, found: Vec::new() };
    for page in doc.pages.iter() {
        let old = held.and_then(|held| held.page(page.id));
        let is_first = giver.res.page(page.id).is_some_and(|first| Arc::ptr_eq(first, page));
        if is_first && (everywhere || given.is_some() || !old.is_some_and(|old| std::ptr::eq(old, Arc::as_ptr(page)))) {
            giver.give(Owner::Page(page.id), &page.shapes, old.map(|old| &old.shapes));
        }
    }
    giver.found
}

fn context() -> EvalCtx {
    EvalCtx::new(EvalOptions::default(), Budget::default())
}

/// Whether the drawing is not as the file has it.
fn differ(doc: &Document, held: &Document) -> bool {
    let same_page = |(now, old): (&Arc<Page>, &Arc<Page>)| Arc::ptr_eq(now, old) || now == old;
    let same_master = |(now, old): (&Arc<Master>, &Arc<Master>)| Arc::ptr_eq(now, old) || now == old;
    doc.pages.len() != held.pages.len()
        || doc.masters.len() != held.masters.len()
        || !doc.pages.iter().zip(held.pages.iter()).all(same_page)
        || !doc.masters.iter().zip(held.masters.iter()).all(same_master)
}

/// Whether `theme` is one of DiaCraft's own, which paints no gradient over a fixed colour.
fn leaves_fixed_colours(theme: &Theme) -> bool {
    [&theme.effect_scheme_id, &theme.connector_scheme_id].into_iter().all(|id| id.as_ref().is_some_and(SchemeId::is_ours))
}

/// Whether the shape keeps a fill of an `.odg` that says more than the cells do, as the name of a gradient beside a solid fill. It is good as long as the switch is what it was
/// ([`diacraft_doc::fill_style_stamp`]), so the shape goes without the cell.
fn keeps_its_fill(shape: &Shape) -> bool {
    shape.ext.get().is_some_and(|data| data.odf.held.iter().any(|held| held.group == HeldGroup::Fill))
}

/// Whether the cell is the theme's call, with the marker beside it or no value.
fn asks_the_theme(cell: &Cell) -> bool {
    is_the_bare_call(cell) && cell.value.as_ref().is_none_or(Value::is_themed)
}

/// Whether the cell is a 0 and no formula.
fn is_plainly_off(cell: &Cell) -> bool {
    cell.formula == FormulaSlot::Absent && cell.value.as_ref().and_then(Value::number) == Some(0.0)
}
