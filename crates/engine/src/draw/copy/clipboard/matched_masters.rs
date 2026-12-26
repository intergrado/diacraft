//! The masters that the shapes of a copy use, matched with the drawing's own, or put back.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Master};

use crate::draw::Problem;
use crate::stencil::store::taken_names::{TakenNames, is_copy_name};

/// The masters a paste uses, by the `ID` they had on the clipboard: the document's own master with that `ID` when it is the same master (same
/// `UniqueID`, or the same built-in `BaseID`, or the very same one), else a master of the document with the same `UniqueID` or the same built-in `BaseID`, else the clipboard's put back (under its `ID` when that is
/// free). Never a second copy of a master the document has.
/// → the map, and how many references a master put back had to parts its file had for it and the drawing's package does not (`stencil::refs::leave_package_for_another`), which were left out.
pub(super) fn ensure_masters(doc: &mut Document, held: &[Arc<Master>]) -> Result<(HashMap<u32, u32>, usize), Problem> {
    let mut map: HashMap<u32, u32> = HashMap::new();
    let mut left_out = 0_usize;
    if held.is_empty() {
        return Ok((map, left_out));
    }
    // The document's masters, listed once (the first of an `ID` or a `UniqueID` is the one a search would find): a scan of them for each master held
    // is the product of the two, which a document of tens of thousands of masters and a copy that uses thousands of them makes large.
    let mut by_id: HashMap<u32, Arc<Master>> = HashMap::with_capacity(doc.masters.len());
    let mut by_unique: HashMap<Arc<str>, u32> = HashMap::new();
    let mut by_base: HashMap<String, u32> = HashMap::new();
    let mut highest = 0_u32;
    for d in doc.masters.iter() {
        by_id.entry(d.id).or_insert_with(|| Arc::clone(d));
        if let Some(unique) = &d.unique_id {
            by_unique.entry(Arc::clone(unique)).or_insert(d.id);
        }
        if let Some(base) = built_in_key(d) {
            by_base.entry(base).or_insert(d.id);
        }
        highest = highest.max(d.id);
    }
    let mut taken: Option<TakenNames> = None;
    for m in held {
        let held_base = built_in_key(m);
        let same = |d: &Arc<Master>| match (&d.unique_id, &m.unique_id) {
            (Some(a), Some(b)) if a == b => true,
            (None, None) => is_copy_name(d.name_u.as_deref(), m.name_u.as_deref()),
            _ => held_base.is_some() && built_in_key(d) == held_base,
        };
        if by_id.get(&m.id).is_some_and(|d| Arc::ptr_eq(d, m) || same(d)) {
            map.insert(m.id, m.id);
        } else if let Some(found) =
            m.unique_id.as_ref().and_then(|unique| by_unique.get(unique)).or_else(|| held_base.as_ref().and_then(|base| by_base.get(base)))
        {
            map.insert(m.id, *found);
        } else {
            let id = if by_id.contains_key(&m.id) { highest.checked_add(1).ok_or_else(|| Problem::failed("no master ids are left"))? } else { m.id };
            let mut again = (**m).clone();
            again.id = id;
            // A master put back names no part of the package it was read from: the drawing's package gives it its own (two masters never name one part), with no rows, so a reference among
            // what it keeps beside its shapes would lead nowhere and is left out (the one step a master that leaves its package takes, shared with a bring).
            left_out = left_out.saturating_add(crate::stencil::refs::leave_package_for_another(&mut again));
            // One put back takes a free name, as a master of another drawing does.
            taken.get_or_insert_with(|| TakenNames::for_arrivals(doc)).take(&mut again);
            let again = Arc::new(again);
            doc.add_master((*again).clone())?;
            by_id.insert(id, Arc::clone(&again));
            if let Some(unique) = &again.unique_id {
                by_unique.entry(Arc::clone(unique)).or_insert(id);
            }
            if let Some(base) = built_in_key(&again) {
                by_base.entry(base).or_insert(id);
            }
            highest = highest.max(id);
            map.insert(m.id, id);
        }
    }
    Ok((map, left_out))
}

/// The key a built-in master is known by in every build: its `BaseID`, in capitals, when it is the `BaseID` of a master of the built-in stencils (`stencil::is_builtin_guid`). A master of a file, whose
/// `BaseID` may be on masters that differ (copies keep it), has none: it is matched by its `UniqueID` alone.
fn built_in_key(m: &Master) -> Option<String> {
    let base = m.raw.get("BaseID")?;
    crate::stencil::is_builtin_guid(base).then(|| base.trim().to_ascii_uppercase())
}
