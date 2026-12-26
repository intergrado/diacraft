//! The trigger that a change of a BPMN event's type took away, kept to be given back in a `User` row of DiaCraft's own on the event.

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef};

use super::TriggerPair;
use super::read_row::{held, held_in};
use crate::draw::actions::Local;
use crate::draw::conn_marker::remove_user_row;
use crate::draw::{Problem, require_shape, shape_mut};

/// The `User` row that keeps the trigger.
const KEPT_ROW: &str = "DiaCraftKeptTrigger";

/// What a step does to the trigger that an event keeps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Keep {
    #[default]
    AsItIs,
    /// The event keeps this word.
    Word(String),
    /// The kept word goes: a trigger was chosen, or the kept one came back.
    Nothing,
}

/// The trigger that the shape at `sheet` keeps.
pub(crate) fn kept(doc: &Document, sheet: &SheetRef) -> Option<String> {
    held_in(doc, sheet, "User", KEPT_ROW).map(|row| row.word).filter(|word| !word.trim().is_empty())
}

/// Does what `keep` says to the kept trigger of the shape at `at`, which is on a page. → whether the drawing changed.
pub(crate) fn keep(doc: &mut Document, at: &ShapeRef, keep: &Keep) -> Result<bool, Problem> {
    let word = match keep {
        Keep::AsItIs => return Ok(false),
        Keep::Word(word) => Some(word.as_str()),
        Keep::Nothing => None,
    };
    let sheet = SheetRef::Shape(at.clone());
    if kept(doc, &sheet).as_deref() == word {
        return Ok(false);
    }
    write(doc, at, word)?;
    // A row that the master gives shows again when the shape's own is gone: an empty one of the shape's holds it off.
    if word.is_none() && kept(doc, &sheet).is_some() {
        write(doc, at, Some(""))?;
    }
    Ok(true)
}

/// Takes the kept trigger of the shape `id` of `page` away where a choice in `cell` is a trigger.
pub(crate) fn choice_forgets(doc: &mut Document, page: u32, id: u32, cell: Local) -> Result<(), Problem> {
    if cell == Local::Prop(TriggerPair::GENERAL) {
        let at = require_shape(doc, page, id)?;
        keep(doc, &at, &Keep::Nothing)?;
    }
    Ok(())
}

/// Takes the kept trigger from a shape that Change Shape made into something else than an event: `master` is the one shape of the new master.
pub(crate) fn forget_unless_event(doc: &mut Document, at: &ShapeRef, master: Option<&SheetRef>) -> Result<(), Problem> {
    if master.is_none_or(|sheet| held(doc, sheet, TriggerPair::TYPE).is_none()) {
        keep(doc, at, &Keep::Nothing)?;
    }
    Ok(())
}

/// Writes the shape's own row with `word`, or takes the row away for `None`.
fn write(doc: &mut Document, at: &ShapeRef, word: Option<&str>) -> Result<(), Problem> {
    let Owner::Page(page) = at.owner else { return Err(Problem::failed("a trigger is kept on a shape of a page")) };
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut counted = shape.counted_sheet();
    match word {
        Some(word) => {
            let addr = CellAddr::in_row("User", None, RowKey::name(KEPT_ROW), "Value");
            counted.set_cell(&addr, Cell::text_constant(word).with_unit("STR"))?;
        }
        None => remove_user_row(&mut counted, KEPT_ROW),
    }
    Ok(())
}
