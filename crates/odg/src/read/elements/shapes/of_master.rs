//! The elements that stand for members a group leaves to its master (item 5): the group's entry says at which places among its members they are. Each is read as any member, and is no shape of the
//! drawing ([`crate::members::from_master`]).

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::El;

use super::{Met, Scope};
use crate::ext::docfile::PageGroups;

/// Marks the elements of the page that stand for members left to a master, with all that is in them. An element at such a place that does not say it stands for a shape of a master is another program's, and is a member.
pub(super) fn mark(order: &mut [Met<'_>], groups: &PageGroups) {
    if groups.values().all(|entry| entry.from_master.is_empty()) {
        return;
    }
    // How many members of each group, by its place in the order, have been met.
    let mut met_of: HashMap<usize, u32> = HashMap::new();
    let mut places: HashMap<usize, HashSet<u32>> = HashMap::new();
    for at in 0..order.len() {
        let Some(met) = order.get(at).filter(|met| met.modelled) else { continue };
        let entry = met.group.and_then(|(name, _)| met.bound.get(groups, name));
        let of_a_master = met.of_a_master || entry.is_some_and(|entry| entry.master_shape.is_some());
        if let Some(entry) = entry.filter(|entry| !entry.from_master.is_empty()) {
            places.insert(at, entry.from_master.iter().copied().collect());
        }
        let Some(group) = met.parent else { continue };
        let count = met_of.entry(group).or_insert(0);
        let place = *count;
        *count = count.saturating_add(1);
        let inside = order.get(group).is_some_and(|group| group.left_to_master);
        let left = inside || (of_a_master && places.get(&group).is_some_and(|places| places.contains(&place)));
        if let Some(met) = order.get_mut(at) {
            met.left_to_master = left;
        }
    }
}

/// Notes in the index the shape numbered `ordinal`, with the `ID` `id`, that stands for a member left to a master or is in one; `parent` is the element of the group it is in.
pub(super) fn note(sc: &mut Scope<'_, '_>, (ordinal, id): (u32, u32), parent: &El) {
    sc.index.note_of_master(ordinal, id);
    if let Some(group) = sc.numbers.get(&(parent as *const El as usize)).filter(|group| !group.left_to_master) {
        sc.index.leave_to_master(group.id, id);
    }
}
