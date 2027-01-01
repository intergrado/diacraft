//! The groups with nothing in them: a `draw:g` that holds no shape at any depth says no place on the page. One whose entry in DiaCraft's document file holds its frame is a group of the drawing;
//! any other, which only another program writes, is no shape, and its element stays in the file as it is.

use std::collections::HashMap;

use diacraft_container::xml::El;

use super::{Met, Numbered, Scope};
use crate::ext::docfile::{GroupEntry, PageGroups};
use crate::read::Reader;

/// The class such a group is counted under among what the drawing does not hold.
const CLASS: &str = "empty_group";

/// Says of each element whether it stands on the page, and leaves out the groups with nothing in them that no entry places, with what is in them: they are no groups of the drawing, so the number of a group among those of
/// its name (`names`: how many there are) counts none of them, as the save that wrote the entries counted. The entry of such a group is looked for by the number the group would have.
pub(super) fn settle<'t>(order: &mut [Met<'t>], names: &mut HashMap<&'t str, u32>, groups: &PageGroups) {
    // A member comes after its group, so from the last to the first each element is settled before its group is asked.
    for at in (0..order.len()).rev() {
        if let Some(parent) = order.get(at).filter(|met| met.stands).and_then(|met| met.parent)
            && let Some(group) = order.get_mut(parent)
        {
            group.stands = true;
        }
    }
    if order.iter().all(|met| met.stands) {
        return;
    }
    let mut standing: HashMap<&str, u32> = HashMap::new();
    for (name, _) in order.iter().filter(|met| met.stands).filter_map(|met| met.group) {
        *standing.entry(name).or_insert(0) += 1;
    }
    names.clear();
    for at in 0..order.len() {
        let Some(met) = order.get(at) else { continue };
        let Some((name, _)) = met.group else { continue };
        let number = names.get(name).copied().unwrap_or(0).saturating_add(1);
        let alone = number == 1 && !standing.contains_key(name);
        let inside = met.parent.and_then(|group| order.get(group)).is_none_or(|group| group.modelled);
        let held = met.stands || (inside && holds_the_frame(groups, name, number, alone));
        if held {
            names.insert(name, number);
        }
        if let Some(met) = order.get_mut(at) {
            met.group = held.then_some((name, number));
            met.modelled = held;
        }
    }
}

/// Whether an entry of `groups` holds the frame of the group called `name`, the `number`th of its name; `alone` is whether it may be the one group that an entry finds by the name alone.
fn holds_the_frame(groups: &PageGroups, name: &str, number: u32, alone: bool) -> bool {
    if groups.is_empty() {
        return false;
    }
    let by_number = groups.get(&(name.to_owned(), Some(number)));
    by_number.or_else(|| groups.get(&(name.to_owned(), None)).filter(|_| alone)).is_some_and(GroupEntry::holds_the_frame)
}

/// Takes the numbers of a frame out of the entry of each group that stands on the page: the entry was written for a group with nothing in it, and another program put a shape in it since. The markup says where it is.
pub(super) fn drop_stale_frames(r: &mut Reader, order: &[Met<'_>], groups: &mut PageGroups) {
    for met in order.iter().filter(|met| met.stands) {
        let Some((name, _)) = met.group else { continue };
        if !met.bound.get_mut(groups, name).is_some_and(GroupEntry::drop_the_frame) {
            continue;
        }
        r.report.carry.stale = r.report.carry.stale.saturating_add(1);
        r.warn_counted("diacraft_group_frame_stale", 1, || {
            "DiaCraft's frame of a group is left out where another program moved, resized, added or took away a member of the group: the group is read as the box of its members".to_owned()
        });
    }
}

/// Whether an element of the page is a group that is no shape of the drawing ([`settle`]), which the read leaves ([`leave`]).
pub(super) fn is_left(numbered: &Numbered) -> bool {
    numbered.ordinal != 0 && !numbered.modelled && numbered.face.is_none()
}

/// Leaves the element `el` of a group that is no shape of the drawing as it is, with the groups inside it, each counted.
pub(super) fn leave(r: &mut Reader, el: &El, sc: &mut Scope<'_, '_>) {
    let mut stack: Vec<&El> = vec![el];
    let mut left = 0u64;
    while let Some(el) = stack.pop() {
        if let Some(met) = sc.numbers.get(&(el as *const El as usize)) {
            sc.index.note_marker(met.ordinal);
            left = left.saturating_add(1);
        }
        let inside = stack.len();
        stack.extend(el.elements());
        stack[inside..].reverse();
    }
    r.not_kept(CLASS, left);
}
