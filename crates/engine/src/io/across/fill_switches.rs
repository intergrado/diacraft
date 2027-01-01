//! The switch of a fill's gradient in a comparison. A save writes it off beside a fixed fill colour, for other programs, and gives the theme's call back to an instance that follows the theme
//! (`docs/commands/format.md`). A drawing that was opened from the file holds both, and the drawing that was saved does not. That is no change that anybody made.

use diacraft_calc::{Budget, CellAddress, CellError, EvalCtx, EvalOptions, Evaluator, Value as Worked, is_the_bare_call};
use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Resolver, Shape, SheetRef, Value};

use super::paired::{Paired, unlike};

/// The cell that says whether a fill is a gradient.
const SWITCH: &str = "FillGradientEnabled";

/// `doc` without the switches that a save gave it, where `other` has the shape without: each such shape has what it has there. `None` when there is no such shape.
pub(super) fn without_those_given(doc: &Document, other: &Document) -> Option<Document> {
    let found = unlike(doc, other, &|here, there| own(here).is_some_and(|cell| own(there) != Some(cell)));
    if found.is_empty() {
        return None;
    }
    let [mut here, mut there] = [(); 2].map(|()| EvalCtx::new(EvalOptions::default(), Budget::default()));
    let (mut here, mut there) = (Evaluator::new(doc, &mut here), Evaluator::new(other, &mut there));
    let above = Resolver::new(other);
    let mut out: Option<Document> = None;
    for one in found.iter().filter(|one| is_given(one, &mut here, &mut there, &above)) {
        let bare = out.get_or_insert_with(|| doc.clone());
        let Some(mut sheet) = bare.counted_mut(&SheetRef::Shape(one.at.clone())) else { continue };
        let addr = CellAddr::direct(SWITCH);
        if let Some(cell) = one.there.sheet.cell(SWITCH) {
            // (The cell is there to be changed, so this is not refused for room.)
            let _ = sheet.set_cell(&addr, cell.clone());
        } else {
            sheet.remove_cell(&addr);
        }
    }
    out
}

/// What the shape says of its switch itself.
fn own(shape: &Shape) -> Option<&Cell> {
    shape.sheet.cell(SWITCH).filter(|cell| cell.formula != FormulaSlot::Inherit)
}

/// Whether a save may have given the shape its switch: the other drawing says nothing itself, or leaves it to the theme, and the shape shows the same in both. A 0 stands beside a colour that is fixed in both,
/// where the other shows no gradient; the theme's call stands where the shape of the other has it from above.
fn is_given(one: &Paired<'_>, here: &mut Evaluator<'_, '_>, there: &mut Evaluator<'_, '_>, above: &Resolver<'_>) -> bool {
    let (Some(cell), theirs) = (own(one.here), own(one.there)) else { return false };
    if theirs.is_some_and(|theirs| !is_the_bare_call(theirs)) {
        return false;
    }
    let (at, there_at) = (SheetRef::Shape(one.at.clone()), SheetRef::Shape(one.there_at.clone()));
    if is_the_bare_call(cell) {
        let found = above.resolve(&there_at, &CellAddr::direct(SWITCH));
        return found.and_then(|found| found.formula.cell).is_some_and(is_the_bare_call);
    }
    let is_off = cell.formula == FormulaSlot::Absent && cell.value.as_ref().and_then(Value::number) == Some(0.0);
    is_off && here.has_a_fixed_fill(&at) && there.has_a_fixed_fill(&there_at) && shows_none(there, there_at)
}

/// Whether the shape at `at` shows no gradient by what it has from above. (With no theme and no such cell in the root style there is no answer.)
fn shows_none(ev: &mut Evaluator<'_, '_>, at: SheetRef) -> bool {
    let asked = CellAddress::new(at, CellAddr::direct(SWITCH));
    let answer = ev.theme_answer(&asked);
    match answer.unwrap_or_else(|| ev.evaluate(&asked)) {
        Worked::Number(n) => n.stored == 0.0,
        Worked::Bool(on) => !on,
        Worked::Error(CellError::Na) => true,
        _ => false,
    }
}
