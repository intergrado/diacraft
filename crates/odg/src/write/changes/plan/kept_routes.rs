//! The routes the file holds of the connectors whose path a save kept.

use std::collections::{HashMap, HashSet};

use super::super::compare::PageDiff;
use crate::index::{FileRoute, PageShapes};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;

/// The routes the file holds of the connectors whose path the save kept, for the index to carry: the ones this save kept (`ShapeDiff::file_route`),
/// and the ones an earlier save kept that this save did not route again (a connector it did route has a route written, which is the file's, or kept, which is in the first).
/// A route that could not be written for its numbers (`route::text`, past a trillion hundredths of a millimetre) is the note's and has no entry: a model whose route is that
/// far off the page is compared with the baseline, as before. What is kept is charged to the memory a save may hold, as everything the index keeps is.
pub(super) fn kept_routes(
    ed: &mut Editor<'_, '_>,
    diff: &PageDiff,
    held: &PageShapes,
    shapes: &PageShapes,
) -> Result<HashMap<u32, FileRoute>, WriteError> {
    let out = collect_kept(diff, held, |id| shapes.ordinal(id).is_some());
    ed.work.hold(kept_bytes(&out), "memory for the routes a save kept")?;
    Ok(out)
}

/// The bytes the routes `kept` hold ([`FileRoute::bytes`]).
pub(super) fn kept_bytes(kept: &HashMap<u32, FileRoute>) -> u64 {
    kept.values().fold(0u64, |sum, route| sum.saturating_add(route.bytes()))
}

/// [`kept_routes`] without the charge: `modelled` says whether a connector is still in the model. **An entry carried is carried as it is**, across a change of the page's
/// height too: the corners are measured from the page's bottom, and the save shifts the file's path by what the page grew (`apply_shape`), so the path the file
/// holds is at the same corners in the page as the save leaves it. (Were the path to stay, the page's growth would raise the entry.)
pub(super) fn collect_kept(diff: &PageDiff, held: &PageShapes, modelled: impl Fn(u32) -> bool) -> HashMap<u32, FileRoute> {
    let changes = &diff.shapes;
    let routed: HashSet<u32> = changes.iter().filter(|c| c.route.is_some()).map(|c| c.id).collect();
    let mut out: HashMap<u32, FileRoute> = HashMap::new();
    for id in held.kept_route_ids() {
        if !routed.contains(&id)
            && modelled(id)
            && let Some(route) = held.kept_route(id)
        {
            out.insert(id, route);
        }
    }
    for change in changes {
        if let Some(route) = &change.file_route {
            out.insert(change.id, route.clone());
        }
    }
    out
}
