//! The members of a position that a person locked against deletion: a member whose `LockDelete` is on while the master shape it stands for has it off, or that stands for none. A
//! lock a master gives (the band of the ten families) is no lock a person set, so it bars nothing.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use crate::draw::protect::{self, Lock, MAX_LOOKED_INSIDE, Passed, Why};
use crate::draw::{MAX_GROUP_DEPTH, Problem, Reader};

/// The positions of `positions` (each its `ID` and place) that hold a member a person locked, each with the first such member met, to any depth. Every shape looked at is charged
/// to one budget of [`MAX_LOOKED_INSIDE`]; a look that runs out before it has seen every shape refuses in words, so no position is taken for free of locked members.
pub(super) fn holding_locked(doc: &Document, positions: &[(u32, ShapeRef)]) -> Result<Vec<Passed>, Problem> {
    let reader = Reader::new(doc);
    let mut budget = MAX_LOOKED_INSIDE;
    let mut holding = Vec::new();
    for (id, at) in positions {
        if let Some(member) = first_locked(doc, &reader, at, &mut budget)? {
            holding.push(Passed { id: *id, name: protect::name_of(doc, at, *id), why: Why::Holds { member, lock: Lock::Delete } });
        }
    }
    Ok(holding)
}

/// The name of the first member below `at` that a person locked against deletion.
fn first_locked(doc: &Document, reader: &Reader<'_>, at: &ShapeRef, budget: &mut usize) -> Result<Option<String>, Problem> {
    let mut stack = members_of(doc, at);
    while let Some(member) = stack.pop() {
        let Some(shape) = doc.shape(&member).filter(|shape| !shape.del) else { continue };
        *budget = budget.checked_sub(1).ok_or_else(protect::too_many_in_look)?;
        if protect::is_on(reader, &SheetRef::Shape(member.clone()), Lock::Delete) && !master_locks(reader, &member) {
            return Ok(Some(protect::name_of(doc, &member, shape.id)));
        }
        if member.path.len() < MAX_GROUP_DEPTH {
            stack.extend(members_of(doc, &member));
        }
    }
    Ok(None)
}

/// The places of the members of the shape at `at`, the first of them last, so that a stack pops them in their order.
fn members_of(doc: &Document, at: &ShapeRef) -> Vec<ShapeRef> {
    let count = doc.shape(at).map_or(0, |shape| shape.children.len());
    (0..count).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| at.child(i)).collect()
}

/// Whether the master shape the member at `at` stands for is itself locked against deletion.
fn master_locks(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    matches!(reader.resolver().master_step(at), Ok(Some(step)) if protect::is_on(reader, &SheetRef::Shape(step.shape.clone()), Lock::Delete))
}
