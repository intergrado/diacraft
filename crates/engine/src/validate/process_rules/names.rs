//! What has the name of another, and a page that has none.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::rc::Rc;

use diacraft_bpmn::model::Trigger;
use diacraft_doc::{Page, page_name_key};

use super::Compared;
use super::page_read::{PageRead, Process, process_of};
use super::reads::{ProcessReads, Stop};
use crate::solutions::process::graph::{Element, ElementKind};

/// What two names are compared by.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Name(Rc<str>);

impl Name {
    /// The name that `text` is; `None` for a text of blanks. The blanks at either end do not count, nor does the letter case where it does not count between the names of two pages
    /// ([`page_name_key`]).
    pub(super) fn of(text: &str) -> Option<Name> {
        let text = text.trim();
        (!text.is_empty()).then(|| Name(Rc::from(page_name_key(text))))
    }
}

/// The groups of the items that have one name in one scope, by their places among `items`: two or more in each group, the groups in the order of their first. An item with no name is in none.
/// It is one pass, whatever the items hold.
pub(super) fn doubles<S: Eq + Hash>(items: impl IntoIterator<Item = (S, Option<Name>)>) -> Vec<Vec<usize>> {
    let mut group_of: HashMap<(S, Name), usize> = HashMap::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (item, (scope, name)) in items.into_iter().enumerate() {
        let Some(name) = name else { continue };
        let group = *group_of.entry((scope, name)).or_insert(groups.len());
        match groups.get_mut(group) {
            Some(items) => items.push(item),
            None => groups.push(vec![item]),
        }
    }
    groups.retain(|items| items.len() > 1);
    groups
}

/// The shapes of `things`, each given with its scope, that show the name of another in the same scope.
pub(super) fn doubled<S: Copy + Eq + Hash>(reads: &mut ProcessReads<'_>, read: &PageRead, things: &[(S, u32)]) -> Result<Compared, Stop> {
    reads.charge(things.len())?;
    let mut named = Vec::with_capacity(things.len());
    for (scope, shape) in things {
        named.push((*scope, reads.name(read, *shape)?));
    }
    let shapes = |group: Vec<usize>| group.into_iter().filter_map(|at| things.get(at)).map(|(_, shape)| *shape).collect::<Vec<u32>>();
    Ok(read.grouped(doubles(named).into_iter().map(shapes).collect(), things.len()))
}

pub(super) fn page_without_name(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    reads.charge(1)?;
    Ok(on_page(page.name.trim().is_empty()))
}

pub(super) fn of_pages(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    reads.charge(1)?;
    Ok(on_page(reads.doubled_pages()?.contains(&page.id)))
}

/// The pages of the drawing whose name another has, a background page among them.
pub(super) fn doubled_pages(reads: &mut ProcessReads<'_>) -> Result<HashSet<u32>, Stop> {
    let pages = &reads.doc().pages;
    reads.charge(pages.iter().fold(0_usize, |cost, page| cost.saturating_add(1).saturating_add(page.name.len())))?;
    let doubled = doubles(pages.iter().map(|page| ((), Name::of(&page.name))));
    Ok(doubled.into_iter().flatten().filter_map(|at| pages.get(at)).map(|page| page.id).collect())
}

pub(super) fn of_lanes(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    let read = reads.page(page)?;
    let mut lanes: Vec<(usize, u32)> = Vec::new();
    for (pool, frame) in read.graph.pools.iter().enumerate() {
        let of_pool = frame.lanes.iter().filter_map(|lane| read.graph.lanes.get(*lane));
        lanes.extend(of_pool.map(|lane| (pool, lane.shape)));
    }
    doubled(reads, &read, &lanes)
}

pub(super) fn of_phases(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    let read = reads.page(page)?;
    let phases = reads.phases(&read, page)?;
    doubled(reads, &read, &phases)
}

pub(super) fn of_pools(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    let read = reads.page(page)?;
    let groups = reads.doubled_pools()?.get(&page.id).cloned().unwrap_or_default();
    Ok(read.grouped(groups, read.graph.pools.len()))
}

/// The pools of the drawing that show the name of another, by the `ID`s of their pages, those of one name together. A page that cannot be read as a process gives none, and neither does a
/// background page, which no rule looks at.
pub(super) fn doubled_pools(reads: &mut ProcessReads<'_>) -> Result<HashMap<u32, Vec<Vec<u32>>>, Stop> {
    let doc = reads.doc();
    let (mut pools, mut named) = (Vec::new(), Vec::new());
    for page in doc.pages.iter().filter(|page| !page.background) {
        reads.charge(1)?;
        let read = match reads.page(page) {
            Ok(read) => read,
            Err(Stop::NotRead(_)) => continue,
            Err(stop) => return Err(stop),
        };
        for pool in &read.graph.pools {
            named.push(((), reads.name(&read, pool.shape)?));
            pools.push((page.id, pool.shape));
        }
    }
    let mut doubled: HashMap<u32, Vec<Vec<u32>>> = HashMap::new();
    for group in doubles(named) {
        let mut of_page: HashMap<u32, Vec<u32>> = HashMap::new();
        for (page, pool) in group.into_iter().filter_map(|at| pools.get(at)) {
            of_page.entry(*page).or_default().push(*pool);
        }
        for (page, group) in of_page {
            doubled.entry(page).or_default().push(group);
        }
    }
    Ok(doubled)
}

/// The activities, the events and the gateways. **A link event is left out**: it has the name of its partner, by which the two belong together, and looks for the doubled one.
pub(super) fn of_elements(reads: &mut ProcessReads<'_>, page: &Page) -> Result<Compared, Stop> {
    let read = reads.page(page)?;
    let is_link = |element: &Element| matches!(element.kind, ElementKind::Event { trigger: Trigger::Link, .. });
    let named = read.elements().filter(|(_, element)| element.kind.is_flow_object() && !is_link(element));
    let elements: Vec<(Process, u32)> = named.map(|(_, element)| (process_of(element), element.shape)).collect();
    doubled(reads, &read, &elements)
}

/// What a rule about the page itself found.
fn on_page(is_raised: bool) -> Compared {
    Compared { at: is_raised.then_some(None).into_iter().collect(), looked_at: 1, ..Compared::default() }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/validate/process_rules/names/tests.rs"]
mod tests;
