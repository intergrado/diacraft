//! What the connectors of a page name the points of its groups by, as the document file keeps it (item 5).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Shape};

use super::elements::Elements;
use super::{Steps, WORDS_STEPS, charge, group_name_counts};
use crate::ShapeIndex;
use crate::write::elements::own;
use crate::write::{GroupGlue, GroupGlues, GroupPoint, GroupPoints, GroupSides, WriteError, WriteWork};

/// What the connectors name the points of the groups by, of what the document file can keep: that of a group that is **named, with a name no other group of its page has**, which is the group a `group`
/// entry is keyed by ([`super::group_entries_of`]). A group whose entry would be found by its place cannot say it (a new entry with no key is refused), so its connectors are numbered by the fixed map as every
/// shape's are. `sides` are the side ids the caller gave the groups, `points` the groups it gave the connection points of, each by the `ID` of the page and of the group, and `held` the file's own
/// index: **a group of the file whose elements are its own points keeps them**, whatever its rows are on. Gives what names the points, and the points of the groups with a key. Each group of a page
/// that has any is a step, counted in the save's.
pub(crate) fn keyed_group_glue(
    doc: &Document,
    (sides, points): (&GroupSides, &GroupPoints),
    held: &ShapeIndex,
    work: &mut WriteWork,
) -> Result<(GroupGlues, GroupPoints), WriteError> {
    let own: HashSet<(u32, u32)> = held.groups_with_own_glue();
    if sides.is_empty() && points.is_empty() && own.is_empty() {
        return Ok(Default::default());
    }
    let mut steps = Steps::new(work.step_cap.saturating_sub(work.steps_used()));
    let pages: HashSet<u32> = sides.keys().chain(points.keys()).chain(&own).map(|(page, _)| *page).collect();
    let mut glue: HashMap<(u32, u32), GroupGlue> = HashMap::new();
    let mut kept: HashMap<(u32, u32), Vec<GroupPoint>> = HashMap::new();
    for page in doc.pages.iter().filter(|p| pages.contains(&p.id)) {
        let totals = group_name_counts(page, &mut steps);
        let mut stack: Vec<&Arc<Shape>> = page.shapes.iter().collect();
        while let Some(shape) = stack.pop() {
            if !steps.take(1) {
                break;
            }
            if !own::is_drawn_group(shape) {
                continue;
            }
            stack.extend(shape.children.iter());
            let name = shape.name_u.as_deref().unwrap_or_default();
            if name.is_empty() || totals.get(name) != Some(&1) {
                continue;
            }
            let at = (page.id, shape.id);
            if own.contains(&at) {
                glue.insert(at, GroupGlue::Own);
            } else if let Some(sides) = sides.get(&at) {
                glue.insert(at, GroupGlue::Sides(*sides));
            }
            if let Some(points) = points.get(&at) {
                kept.insert(at, points.clone());
            }
        }
    }
    let over = steps.over();
    charge(work, &steps)?;
    if over {
        return Err(WriteError::Unsupported(WORDS_STEPS));
    }
    Ok((Arc::new(glue), Arc::new(kept)))
}

/// Whether what the save names the points of the groups by differs from what the file's entries say, by the index the caller holds ([`crate::PageShapes::group_glue`]): the document file is written
/// again then, whatever else of it is the same, so that its entries say what the connectors are numbered by.
pub(super) fn group_glue_differs(doc: &Document, elements: &Elements<'_>, work: &WriteWork) -> bool {
    let at_of: HashMap<u32, usize> = doc.pages.iter().enumerate().map(|(at, page)| (page.id, at)).collect();
    let mut counted: HashMap<usize, usize> = HashMap::new();
    for ((page, group), glue) in work.group_glue.iter() {
        let Some(&at) = at_of.get(page) else { continue };
        if elements.page(at).and_then(|(_, held, _)| held.group_glue().get(group)) != Some(glue) {
            return true;
        }
        *counted.entry(at).or_insert(0) += 1;
    }
    (0..doc.pages.len()).any(|at| elements.page(at).is_some_and(|(_, held, _)| held.group_glue().len() != counted.get(&at).copied().unwrap_or(0)))
}
