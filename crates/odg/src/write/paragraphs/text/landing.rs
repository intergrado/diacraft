//! The phases of carrying the zero-width elements of a text edit over to the new paragraphs.

use std::collections::HashMap;

use crate::write::elements::frame::Editor;
use crate::write::paragraphs::runs::Step;
use crate::write::paragraphs::zero::{self, Landed, Zero};
use crate::write::{SaveNote, WriteError, WriteWork};

use super::{EditPlan, TextEdit};

/// Carries the elements over to where the new text has them, block by block, giving what landed, the fields whose characters changed, and how many links the new text has no place for.
pub(super) fn land_blocks(
    edit: &TextEdit,
    plans: &[Option<EditPlan>],
    anchors: &HashMap<usize, Vec<Zero>>,
    work: &mut WriteWork,
) -> Result<(Vec<Landed>, Vec<&'static str>, usize), WriteError> {
    let steps = &edit.steps;
    // A paragraph the plan keeps, or edits in place, and its number in the file.
    let boundary = |k: usize| -> Option<usize> {
        match (steps.get(k)?, plans.get(k)) {
            (Step::Keep { old, .. }, _) => Some(*old),
            (Step::Edit { old, .. }, Some(Some(EditPlan::InPlace { .. }))) => Some(*old),
            _ => None,
        }
    };
    // Where the drawing says where the links of the text stand, and the file has each where the text at the last save does, no rule is asked.
    let followed = edit.links.as_ref().filter(|links| links.know(anchors));
    let mut landed: Vec<Landed> = Vec::new();
    let mut plain: Vec<&'static str> = Vec::new();
    let (mut k, mut before, mut lost) = (0usize, None, 0usize);
    while k < steps.len() {
        if let Some(old) = boundary(k) {
            before = Some(old);
            k += 1;
            continue;
        }
        // The block: the steps up to the next paragraph kept, and whether it takes out or rewrites a paragraph that holds an element.
        let mut end = k;
        let mut holds = false;
        while end < steps.len() && boundary(end).is_none() {
            if let Some(Step::Edit { old, .. } | Step::Remove { old }) = steps.get(end) {
                holds |= anchors.contains_key(old);
            }
            work.order_steps = work.order_steps.saturating_add(1);
            end += 1;
        }
        if holds {
            let mut old_side: Vec<(usize, &str)> = Vec::new();
            let mut new_side: Vec<(usize, &str)> = Vec::new();
            let mut old_fields: Vec<&[zero::FieldAt]> = Vec::new();
            let mut new_fields: Vec<&[zero::FieldAt]> = Vec::new();
            // A block of steps that is not in the plan is a fault, and not a block with no paragraph in it: the elements of its paragraphs would be lost.
            let block_steps = steps.get(k..end).ok_or(WriteError::Mismatch("a block of the plan that is not in the plan"))?;
            for step in block_steps {
                if let Step::Edit { old, .. } | Step::Remove { old } = *step {
                    old_side.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: old as u64 })?;
                    old_fields.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: old as u64 })?;
                    old_side.push((old, edit.old.get(old).map_or("", |v| v.chars.as_str())));
                    old_fields.push(edit.old.get(old).map_or(&[], |v| v.fields.as_slice()));
                }
                if let Step::Edit { new, .. } | Step::Insert { new } = *step {
                    new_side.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: new as u64 })?;
                    new_fields.try_reserve(1).map_err(|_| WriteError::Limit { what: zero::MEMORY_WORDS, max: new as u64 })?;
                    new_side.push((new, edit.new.get(new).map_or("", |v| v.chars.as_str())));
                    new_fields.push(edit.new.get(new).map_or(&[], |v| v.fields.as_slice()));
                }
            }
            let after = boundary(end);
            let block = zero::Block { old: &old_side, new: &new_side, old_fields: &old_fields, new_fields: &new_fields, before, after };
            let mut compared = 0u64;
            let held = zero::links::held_bytes(&block, anchors);
            work.hold(held, zero::MEMORY_WORDS)?;
            let left_out = match followed {
                Some(_) => zero::land_but_links(&block, anchors, &mut compared, &mut landed, &mut plain).map(|()| 0),
                None => zero::land(&block, anchors, &mut compared, &mut landed, &mut plain),
            };
            lost = lost.saturating_add(left_out.map_err(WriteError::Unsupported)?);
            work.release(held);
            work.zero_steps = work.zero_steps.saturating_add(compared);
        }
        k = end;
    }
    if let Some(links) = followed {
        let written = steps.iter().enumerate().filter(|(k, _)| boundary(*k).is_none()).map(|(_, step)| *step);
        let mut looked_at = 0u64;
        let without_tags = links.land(written, anchors, &mut looked_at, &mut landed).map_err(WriteError::Unsupported)?;
        work.zero_steps = work.zero_steps.saturating_add(looked_at);
        lost = links.lost.saturating_add(without_tags);
        work.hold((links.back.len() as u64).saturating_mul(2).saturating_mul(zero::ELEMENT_BYTES), zero::MEMORY_WORDS)?;
    } else if let Some(links) = &edit.links {
        lost = lost.saturating_add(links.back.len());
    }
    Ok((landed, plain, lost))
}

/// One note for each kind of field the shape had written as plain text, and not one for each field.
pub(super) fn note_fields(ed: &mut Editor<'_, '_>, plain: Vec<&'static str>, who: (usize, u32)) -> Result<(), WriteError> {
    // One note for each kind of field the shape had written as plain text, and not one for each field: a text can hold a million of them, and the note says the
    // same for all. The kinds are the standard's names for a field (the table of `zero::FIELDS`), so a shape has at most
    // that many notes.
    let mut said: Vec<&'static str> = Vec::new();
    for element in plain {
        if said.contains(&element) {
            continue;
        }
        said.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the notes of a save", max: 0 })?;
        said.push(element);
        ed.notes.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the notes of a save", max: 0 })?;
        ed.notes.push(SaveNote::FieldWritten { page: who.0, shape: who.1, element });
    }
    Ok(())
}
