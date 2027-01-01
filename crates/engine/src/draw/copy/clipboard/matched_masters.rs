//! The masters that the shapes of a copy use, matched with the drawing's own, or put back.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Master};

use crate::draw::Problem;
use crate::stencil::store::bring::unique_id_for;
use crate::stencil::store::taken_names::TakenNames;
use crate::stencil::{Identities, Lasting, Way, find_same_master};

/// The masters a paste uses, by the `ID` they had on the clipboard: the document's own master with that `ID` when it is the same master ([`Lasting`]), also one that a person changed since, else the one
/// that is the same for a paste of another drawing's shapes ([`find_same_master`]), else the clipboard's put back (under its `ID` when that is free). Never a second copy of a master the
/// document has.
/// → the map, and how many references a master put back had to parts its file had for it and the drawing's package does not (`stencil::refs::leave_package_for_another`), which were left out.
pub(super) fn ensure_masters(doc: &mut Document, held: &[Arc<Master>]) -> Result<(HashMap<u32, u32>, usize), Problem> {
    let mut map: HashMap<u32, u32> = HashMap::new();
    let mut left_out = 0_usize;
    if held.is_empty() {
        return Ok((map, left_out));
    }
    // The document's masters by their `ID`, listed once (the first of an `ID` is the one a search would find): a scan of them for each master held is the product of the two, which a
    // document of tens of thousands of masters and a copy that uses thousands of them makes large. Only a master that is gone is looked for in another way.
    let mut by_id: HashMap<u32, Arc<Master>> = HashMap::with_capacity(doc.masters.len());
    let mut highest = 0_u32;
    for d in doc.masters.iter() {
        by_id.entry(d.id).or_insert_with(|| Arc::clone(d));
        highest = highest.max(d.id);
    }
    let identities = Identities::of(held.iter().map(|m| &**m));
    let mut taken: Option<TakenNames> = None;
    for m in held {
        if by_id.get(&m.id).is_some_and(|d| Arc::ptr_eq(d, m) || Lasting::is_still(d, m)) {
            map.insert(m.id, m.id);
        } else if let Some(found) = find_same_master(doc, m, identities.of_one(m), Way::Pasted) {
            map.insert(m.id, found);
        } else {
            let id = if by_id.contains_key(&m.id) { highest.checked_add(1).ok_or_else(|| Problem::failed("no master ids are left"))? } else { m.id };
            let mut again = (**m).clone();
            again.id = id;
            // A master put back names no part of the package it was read from: the drawing's package gives it its own (two masters never name one part), with no rows, so a reference among
            // what it keeps beside its shapes would lead nowhere and is left out (the one step a master that leaves its package takes, shared with a bring).
            left_out = left_out.saturating_add(crate::stencil::refs::leave_package_for_another(&mut again));
            // One put back takes a free name, as a master of another drawing does, and a `UniqueID` that no other has.
            taken.get_or_insert_with(|| TakenNames::for_arrivals(doc)).take(&mut again);
            again.unique_id = unique_id_for(doc, again.unique_id.as_deref());
            let again = Arc::new(again);
            doc.add_master((*again).clone())?;
            by_id.insert(id, again);
            highest = highest.max(id);
            map.insert(m.id, id);
        }
    }
    Ok((map, left_out))
}
