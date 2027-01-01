//! The page layouts that are not edited where they are under a page that changes its size.

use std::collections::{HashMap, HashSet};

use crate::read::MasterInfo;
use crate::write::markup::scan::Scan;
use crate::write::splice::styles::backgrounds::BackPlan;

/// The page layouts that no page planned here has edited where they are: those that the master pages of background pages name in the file, those that the plan `back` gives to the master pages it
/// makes or to one of the file, and those of the master pages of the file that it puts pages on.
pub(super) fn backing_layouts<'a>(
    masters: &'a [MasterInfo],
    back: &'a BackPlan,
    (styles, by_name): (&'a Scan, &HashMap<&str, usize>),
) -> HashSet<&'a str> {
    let held = masters.iter().filter(|m| m.page.is_some() || m.copy_of.is_some()).filter_map(|m| m.layout.as_deref());
    let given = back.masters.iter().map(|m| &m.layout).chain(back.relayout.iter().map(|(_, layout)| layout)).map(String::as_str);
    let named = back.pages.iter().map(|(_, name)| name).chain(back.added.values());
    let named = named.filter_map(|name| styles.pages.get(*by_name.get(name.as_str())?)?.layout.as_deref());
    held.chain(given).chain(named).collect()
}
