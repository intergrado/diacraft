//! **The routes of a file that is read in parts.** The check after a save holds a few shapes of a very large file at a time, and no whole page that could be routed. A connector that the file holds no
//! path of takes the route of the drawing that was saved there: the open of the file makes that route again from the same ends, and the file has nothing of it that could be compared. One that was routed
//! since the open has a path in its file, unless the save said that it has none: where the file lacks it, the connector keeps the straight line of the reader, and the check tells of it.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Shape, ShapeList};
use diacraft_odg::{ShapesPart, Unrouted};

use super::{glued_ends, take_route};
use crate::draw;

/// The connectors of a saved drawing whose route the parts of its file take, by the place of their page and by their `ID`.
pub(crate) struct RoutesSaved<'d>(HashMap<usize, Routes<'d>>);

/// The connectors of one page, by their `ID`, each with which of its ends are glued, the begin first.
type Routes<'d> = HashMap<u32, (&'d Shape, [bool; 2])>;

impl<'d> RoutesSaved<'d> {
    /// Those of `saved` among `unrouted`, the connectors that its file holds no path of. `told` says of the `ID`s of a page and of a shape whether the save said that the path is not in the file.
    pub(crate) fn of(saved: &'d Document, unrouted: &[Unrouted], told: impl Fn(u32, u32) -> bool) -> RoutesSaved<'d> {
        let mut listed: HashMap<usize, HashSet<u32>> = HashMap::new();
        for one in unrouted {
            listed.entry(one.page).or_default().insert(one.id);
        }
        let of_page = |(at, ids): (usize, HashSet<u32>)| -> Option<(usize, Routes<'d>)> {
            let page = saved.pages.get(at)?;
            let places = draw::find_named(saved, page.id, &ids).ok()?;
            let shapes = places.iter().filter_map(|(id, place)| Some((*id, &**saved.shape(place)?)));
            let glued = glued_ends(page);
            let ends = |id: u32| glued.get(&id).copied().unwrap_or_default();
            let kept = shapes.filter(|(id, shape)| diacraft_odg::has_no_path(shape) || told(page.id, *id));
            Some((at, kept.map(|(id, shape)| (id, (shape, ends(id)))).collect()))
        };
        RoutesSaved(listed.into_iter().filter_map(of_page).collect())
    }

    /// Gives the connectors of `part` their routes, and the record that the open of the file puts beside each.
    pub(crate) fn give(&self, part: &mut ShapesPart) {
        if let Some(routes) = self.0.get(&part.page).filter(|routes| !routes.is_empty()) {
            let shapes = routed(&part.shapes, routes, 1);
            put(&mut part.shapes, shapes);
        }
    }
}

/// The shapes of `list` that are a connector of `routes` or hold one, each with its place and with the routes. The depth is the model's own, which the reader holds a file to.
fn routed(list: &ShapeList, routes: &Routes<'_>, depth: usize) -> Vec<(usize, Arc<Shape>)> {
    let mut out = Vec::new();
    for (at, shape) in list.iter().enumerate() {
        let members = if depth < MAX_SHAPE_DEPTH { routed(&shape.children, routes, depth.saturating_add(1)) } else { Vec::new() };
        let route = routes.get(&shape.id);
        if route.is_none() && members.is_empty() {
            continue;
        }
        let mut shape = Shape::clone(shape);
        put(&mut shape.children, members);
        if let Some((from, glued)) = route {
            take_route(from, &mut shape, *glued);
        }
        out.push((at, Arc::new(shape)));
    }
    out
}

/// Puts each of `shapes` at its place in `list`.
fn put(list: &mut ShapeList, shapes: Vec<(usize, Arc<Shape>)>) {
    for (at, shape) in shapes {
        if let Some(slot) = list.get_mut(at) {
            *slot = shape;
        }
    }
}
