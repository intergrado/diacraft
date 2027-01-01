//! The pages that changed their place, by the order in which a person sees them: the foreground pages and then the background pages, as the page tabs show them,
//! and not the order in which the document keeps them.

use std::collections::HashSet;

use diacraft_doc::Document;

use super::longest_increasing;

/// The place of each page of `doc`, by its index, counting from 0 in the order of the tabs ([`Document::numbered_pages`]).
pub(super) fn tab_places(doc: &Document) -> Vec<usize> {
    let (back, front): (Vec<usize>, Vec<usize>) = (0..doc.pages.len()).partition(|at| doc.pages.get(*at).is_some_and(|page| page.background));
    let mut places = vec![0; doc.pages.len()];
    for (place, at) in front.into_iter().chain(back).enumerate() {
        if let Some(slot) = places.get_mut(at) {
            *slot = place;
        }
    }
    places
}

/// The older pages (by index in the older drawing) that are paired and are not where the rest keep their order.
pub(super) fn moved_pages(old_to_new: &[Option<usize>], old_places: &[usize], new_places: &[usize]) -> HashSet<usize> {
    // The paired pages as (place of the older, place of the newer, index of the older), in the older order.
    let mut paired: Vec<(usize, usize, usize)> =
        old_to_new.iter().enumerate().filter_map(|(o, n)| Some((*old_places.get(o)?, *new_places.get((*n)?)?, o))).collect();
    paired.sort_unstable();
    // Rank the newer places among the paired, so that a page added or removed moves none of the others.
    let mut by_new: Vec<usize> = paired.iter().map(|(_, n, _)| *n).collect();
    by_new.sort_unstable();
    let seq: Vec<usize> = paired.iter().map(|(_, n, _)| by_new.partition_point(|x| x < n)).collect();
    let keep = longest_increasing(&seq);
    paired.iter().zip(keep).filter(|(_, kept)| !kept).map(|((_, _, o), _)| *o).collect()
}
