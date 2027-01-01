//! What happens to the joins of a page after an edit: a part that was moved or turned by itself lets go of the one that holds it, and so does one whose holder went or
//! whose joined end looks at the reader or away now. A join whose ends look another way, after a flip, Swap Sides or a change of view, is written again, so that the parts still meet.

use diacraft_doc::{Document, Shape, ShapeRef, SheetRef};

use super::changed::Changed;
use super::join::held_by;
use super::parts::{HELD, Hold, Part, Parts, formula, join_end, named, names_one};
use super::take::CellChange;
use super::{frames, let_go};
use crate::draw::{Problem, Reader, page_index, settle, units_per_inch, write_cells};

/// How far apart two ends that meet may be, in inches on paper: the noise of moving both.
const MEETING: f64 = 1e-4;

/// Follows the edit that made `after` of `before`, in its undo step.
pub(in crate::stencil::hooks) fn follow(after: &mut Document, before: &Document) -> Result<(), Problem> {
    let pages: Vec<u32> = after.pages.iter().map(|page| page.id).collect();
    for page in pages {
        let changed = Changed::between(before, after, page);
        frames::give_back(after, before, page, &changed)?;
        if changed.asks() {
            follow_page(after, page, &changed)?;
        }
    }
    Ok(())
}

fn follow_page(after: &mut Document, page: u32, changed: &Changed) -> Result<(), Problem> {
    let mut also: Vec<u32> = changed.written.keys().copied().collect();
    also.sort_unstable();
    let parts = Parts::read(after, page, &also);
    let (mut writes, mut ids): (Vec<CellChange>, Vec<u32>) = (Vec::new(), Vec::new());
    {
        let reader = Reader::new(after);
        for part in parts.all() {
            let Some(shape) = after.shape(&part.at).filter(|shape| join_end(shape).is_some()) else { continue };
            let made = after_edit(&reader, &parts, (part, shape), page, changed);
            if !made.is_empty() {
                ids.push(part.id);
                writes.extend(made);
            }
        }
        // A part in a group is none: one that was put into a group lets go where the group put it.
        for (id, was) in &changed.gone {
            let Some(at) = page_index::find_shape(after, page, *id).filter(|at| at.path.len() > 1) else { continue };
            if let Some(shape) = after.shape(&at).filter(|shape| join_end(shape).is_some()) {
                let by = named(&was.shape).map(|hold| hold.by).unwrap_or_default();
                ids.push(*id);
                writes.extend(let_go::writes(&SheetRef::Shape(at.clone()), shape, None, by));
            }
        }
    }
    if writes.is_empty() {
        return Ok(());
    }
    ids.sort_unstable();
    let edited = after.clone();
    write_cells(after, writes)?;
    settle(after, &edited, page, &ids, &[])
}

/// What the edit asks of a part that says it is held: the cells that hold it again, those that let it go, or none.
fn after_edit(reader: &Reader<'_>, parts: &Parts, (part, shape): (&Part, &Shape), page: u32, changed: &Changed) -> Vec<CellChange> {
    let was = changed.written.get(&part.id).and_then(Option::as_ref);
    let (says, said) = (named(shape), was.and_then(|was| named(&was.shape)));
    let went = |hold: Option<Hold>| hold.is_some_and(|hold| changed.gone.contains_key(&hold.by));
    let turned = changed.turned.contains(&part.id) || says.is_some_and(|hold| changed.turned.contains(&hold.by));
    if !(turned || changed.loose.contains(&part.id) || went(says) || went(said)) {
        return Vec::new();
    }
    let near = MEETING * units_per_inch(reader.doc(), page);
    let sheet = SheetRef::Shape(part.at.clone());
    let again = still_held(parts, part, (says, said), shape, changed, near).and_then(|hold| {
        let by: &ShapeRef = &parts.get(hold.by)?.at;
        held_by(reader, (&part.at, hold.own, false), (hold.by, by, hold.end))
    });
    if let Some(cells) = again {
        // A join that is as it was is not written, nor is a cell that a person protects.
        let guarded = HELD.iter().any(|name| shape.sheet.cell(name).is_some_and(diacraft_doc::Cell::is_guarded));
        let same = cells.iter().zip(HELD).all(|((_, _, edit), name)| match edit {
            diacraft_doc::CellEdit::Cell(cell) => cell.formula.text() == formula(shape, name),
            _ => false,
        });
        return if guarded || same { Vec::new() } else { cells };
    }
    let by = says.or(said).map(|hold| hold.by).or_else(|| names_one(shape)).unwrap_or_default();
    let_go::writes(&sheet, shape, was.map(|was| &*was.shape), by)
}

/// The hold that a part keeps through an edit; `None` for one that lets go.
///
/// * One whose cells all name its holder still keeps it, and one that was flipped is held as it was, as long as both ends have a direction.
/// * One whose place or turn the edit wrote is held only when the edit wrote its holder too and the two still meet and look at each other: they were moved or turned together, or are
///   copies made together.
fn still_held(parts: &Parts, part: &Part, (says, said): (Option<Hold>, Option<Hold>), shape: &Shape, changed: &Changed, near: f64) -> Option<Hold> {
    let was = changed.written.get(&part.id).and_then(Option::as_ref);
    let flipped = was.is_some_and(|was| flips(&was.shape) != flips(shape));
    if let Some(hold) = says.or(said.filter(|_| flipped)) {
        let looks = |id: u32, number: u32| parts.end((id, number)).is_some_and(|end| end.direction.is_some());
        return (looks(part.id, hold.own) && looks(hold.by, hold.end)).then_some(hold);
    }
    let (own, by) = (join_end(shape)?, said.map(|hold| hold.by).or_else(|| names_one(shape))?);
    if !changed.written.contains_key(&by) || by == part.id {
        return None;
    }
    let (place, way) = parts.end((part.id, own)).and_then(|end| Some((end.place, end.direction?)))?;
    let meets = |end: &&super::parts::End| {
        let far = (end.place.0 - place.0).hypot(end.place.1 - place.1);
        far <= near && end.direction.is_some_and(|other| way.0 * other.0 + way.1 * other.1 < -1.0 + 1e-6)
    };
    parts.get(by)?.ends.iter().find(meets).map(|end| Hold { own, by, end: end.number })
}

/// Whether a shape is flipped across and up.
fn flips(shape: &Shape) -> [bool; 2] {
    ["FlipX", "FlipY"].map(|name| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|flip| flip != 0.0))
}
