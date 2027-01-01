//! **The connectors that a file gives a `draw:line-skew` and no path**: the skew says how far each leg stands from where LibreOffice puts it
//! itself, so the route is LibreOffice's own one with its legs moved.
//!
//! What the ends stand on is what a save works out for the skews it writes ([`ends_of`]). Where that is not known, and for a kind that has no legs, there is no route here and the connector gets
//! DiaCraft's own. A drawing whose connectors have no skew costs one look at the list.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, SheetRef};
use diacraft_odg::{Skew, Unrouted, drawing_inches_per_paper_inch, skewed_route};

use super::super::flatten::{Flat, shown_effects};
use super::super::route_ends::ends_of;
use crate::draw::{GivenRoutes, Reader, find_named};

/// The most memory that what the shapes show of bevels, turns and gradients may take while the routes are worked out.
const MOST_SHOWN: u64 = 64 << 20;

/// How far on the paper, in inches, an end of a connector may be from where the file says it and still be there.
const NEAR: f64 = 0.01;

/// The routes that the skews of the connectors `listed` say, by the place of the page in `doc`.
pub(super) fn skewed_routes(doc: &Document, listed: &[Unrouted]) -> HashMap<usize, GivenRoutes> {
    let mut skews: HashMap<usize, HashMap<u32, &Skew>> = HashMap::new();
    for one in listed {
        if let Some(skew) = &one.skew {
            skews.entry(one.page).or_default().insert(one.id, skew);
        }
    }
    let mut out = HashMap::new();
    if skews.is_empty() {
        return out;
    }
    // A shape with a bevel or a gradient of a theme is painted larger than its cells say.
    let Ok((shown_effects, _)) = shown_effects(doc, MOST_SHOWN) else { return out };
    let ids: HashMap<usize, HashSet<u32>> = skews.iter().map(|(page, skews)| (*page, skews.keys().copied().collect())).collect();
    let ends = ends_of(doc, &ids, &Flat { shown_effects, ..Flat::default() });
    let (reader, per_inch) = (Reader::new(doc), drawing_inches_per_paper_inch(doc));
    for (place, ids) in &ids {
        let (Some(page), Some(skews)) = (doc.pages.get(*place), skews.get(place)) else { continue };
        let Ok(paths) = find_named(doc, page.id, ids) else { continue };
        let height = reader.number(&SheetRef::Page(page.id), "PageHeight");
        let mut routes = GivenRoutes { near: NEAR * per_inch, ..GivenRoutes::default() };
        for (id, skew) in skews {
            let (Some(at), Some(ends)) = (paths.get(id), ends.get(&(page.id, *id))) else { continue };
            let sheet = SheetRef::Shape(at.clone());
            let between = [("BeginX", "BeginY"), ("EndX", "EndY")]
                .map(|(x, y)| reader.parent_to_page(at, (reader.number(&sheet, x), reader.number(&sheet, y))));
            if let Some(route) = skewed_route(&skew.said, (height, per_inch), between, ends, skew.named).filter(|route| route.len() > 1) {
                routes.corners.insert(*id, route);
            }
        }
        out.insert(*place, routes);
    }
    out
}
