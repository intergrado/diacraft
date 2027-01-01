//! The ids in the markup of the pages that a part is given back.

use super::PartState;
use crate::write::changes::structure;

/// The largest number of an id in the markup of the pages that the part is given back: those that the save gives are above it.
pub(super) fn of_pages(state: &PartState<'_, '_>) -> u64 {
    let doc = state.part_ctx.doc;
    let added = state.part_ctx.added.iter().filter(|_| state.content).map(|page| page.page_at);
    let made = state.part_ctx.plans.back.masters.iter().filter(|_| !state.content).filter_map(|master| master.page_at);
    added.chain(made).filter_map(|at| doc.pages.get(at)).map(|page| structure::highest_id(page)).max().unwrap_or(0)
}
