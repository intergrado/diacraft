//! Where the master pages of `styles.xml` stand after a save.

use std::collections::{HashMap, HashSet};

use super::PagesPlan;
use crate::write::markup::scan::ScanPage;
use crate::write::{WriteError, WriteWork};

/// Where each of `masters`, the master pages of `styles.xml`, is after the save: moved on by the copies and the new master pages that `pages` puts before it, and back by those it takes out before
/// it. Empty when all stay where they are. The place of one taken out is that of the next one that stays.
pub(in crate::write) fn master_places(pages: &PagesPlan, masters: &[ScanPage], work: &mut WriteWork) -> Result<Vec<usize>, WriteError> {
    let copied: Vec<&str> = pages.plans.iter().filter(|plan| plan.split.is_some()).map(|plan| plan.master.as_str()).collect();
    let gone: HashSet<usize> = pages.back.removed.iter().copied().chain(pages.unnamed_masters.iter().map(|(at, _)| *at)).collect();
    let before: Vec<usize> = pages.back.masters.iter().filter_map(|new| new.before).collect();
    if copied.is_empty() && gone.is_empty() && before.is_empty() {
        return Ok(Vec::new());
    }
    work.charge_steps(masters.len().saturating_add(copied.len()).saturating_add(before.len()))?;
    // A copy is put after the master page it is the copy of, and so before the next one.
    let by_name: HashMap<&str, usize> = masters.iter().enumerate().rev().filter_map(|(at, master)| Some((master.name.as_deref()?, at))).collect();
    let after = copied.iter().filter_map(|name| by_name.get(name)).map(|at| at.saturating_add(1));
    let mut put: HashMap<usize, usize> = HashMap::new();
    before.into_iter().chain(after).for_each(|at| *put.entry(at).or_insert(0) += 1);
    let mut next = 0usize;
    let place = |at: usize| {
        let place = next.saturating_add(put.get(&at).copied().unwrap_or(0));
        next = place.saturating_add(usize::from(!gone.contains(&at)));
        place
    };
    Ok((0..masters.len()).map(place).collect())
}
