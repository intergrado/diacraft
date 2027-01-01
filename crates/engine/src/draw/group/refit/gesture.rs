//! What a member holds of its group after a person moved or sized it by hand: a drag, an arrow key, a handle and the Arrange commands write numbers in the cells they change, and each of
//! those that was a share of the group's size is one again, with a new factor. So is one whose formula read the group's size, the member's own or its master's. A number that was
//! typed for a cell stands in that cell.
//!
//! It is done inside the edit, on what the edit made, and before the groups are refitted ([`super::refit_groups`]), which goes by the shares it finds.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Owner, Page, ShapeRef, SheetRef};

use super::{Candidate, compare, phases, walk};
use crate::draw::Problem;
use crate::draw::data_graphic::is_member;
use crate::draw::nested::{Part, Tie, keep_ties, retie, share_again, ties_to};

/// The cells that were given a number by name: the cells `cells` of the shapes `ids`.
struct Typed<'a> {
    ids: HashSet<u32>,
    cells: &'a [&'a str],
}

impl Typed<'_> {
    /// Whether the cell of `tie`, one of the shape `id`, is such a cell.
    fn holds(&self, id: u32, tie: &Tie) -> bool {
        self.ids.contains(&id) && self.cells.iter().any(|name| tie.is_cell(name))
    }
}

/// Writes the shares again that an edit of page `page` wrote numbers over: `before` is the document as it was and `doc` the document the edit made. Only a cell that was a share of its group's size, or
/// whose formula read it, is one again, and it keeps the number the edit gave it. A member that holds numbers keeps numbers, and so do a cell that held a formula that reads no size of the group
/// and an item of a data graphic.
pub(crate) fn tie_again(doc: &mut Document, before: &Document, page: u32) -> Result<(), Problem> {
    tie_again_but(doc, before, page, &[], &[])
}

/// [`tie_again`] after an edit that was given numbers for the cells `cells` of the shapes `ids`: those stand, and what went along with them (another cell, another shape) is a share again.
pub(crate) fn tie_again_but(doc: &mut Document, before: &Document, page: u32, ids: &[u32], cells: &[&str]) -> Result<(), Problem> {
    let page_of = |doc: &Document| -> Option<Arc<Page>> { doc.pages.iter().find(|p| p.id == page).cloned() };
    let (Some(old), Some(new)) = (page_of(before), page_of(doc)) else { return Ok(()) };
    let typed = Typed { ids: ids.iter().copied().collect(), cells };
    let mut done = Ok(());
    let mut visit = |group: &Candidate| {
        if done.is_ok() {
            done = tie_members(doc, before, page, group, &typed);
        }
    };
    walk(&old.shapes, &new.shapes, &mut Vec::new(), &mut Vec::new(), 0, &mut visit);
    done
}

/// [`tie_again_but`] for the members of one group.
fn tie_members(doc: &mut Document, before: &Document, page: u32, group: &Candidate, typed: &Typed<'_>) -> Result<(), Problem> {
    let owner = Owner::Page(page);
    let was_at = ShapeRef { owner, path: group.was.clone() };
    let at = ShapeRef { owner, path: group.now.clone() };
    let (Some(was), Some(now)) = (before.shape(&was_at), doc.shape(&at)) else { return Ok(()) };
    let Some(difference) = compare(&was.children, &now.children) else { return Ok(()) };
    let group_id = now.id;
    let mut replaced: Vec<(Tie, Tie)> = Vec::new();
    let mut parts: Vec<(u32, Part)> = Vec::new();
    for (n, o) in difference.changed {
        let (Some(member), Ok(n), Ok(o)) = (now.children.get(n), u32::try_from(n), u32::try_from(o)) else { continue };
        // An item of a data graphic is placed by its graphic, which knows one that a person moved by the number in its pin.
        if is_member(doc, member) {
            continue;
        }
        let here = at.child(n);
        parts.push((member.id, Part { group: group_id, group_was: was_at.clone(), was: was_at.child(o), now: here.clone() }));
        for tie in ties_to(before, group_id, &[was_at.child(o)]) {
            if typed.holds(member.id, &tie) {
                continue;
            }
            if let Some(now) = tie.replaced_by_a_number(doc, &here) {
                replaced.push((tie, now));
            }
        }
    }
    let extent = phases::held_size(doc, &SheetRef::Shape(at.clone()));
    if !replaced.is_empty() {
        if extent == phases::held_size(before, &SheetRef::Shape(was_at.clone())) {
            // A cell that no share can reach (a group of no extent along its axis) is left with its number: the place the person gave is worth more than the tie.
            keep_ties(doc, before, group_id, &replaced, extent)?;
        } else {
            let ties: Vec<Tie> = replaced.into_iter().map(|(_, now)| now).collect();
            retie(doc, group_id, &ties, extent)?;
        }
    }
    for (id, part) in parts {
        share_again(doc, before, &part, extent, &|name| typed.ids.contains(&id) && typed.cells.contains(&name))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/group/refit/gesture/tests.rs"]
mod tests;
