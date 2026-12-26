//! The routes that the file holds of the connectors of a page whose rows are others: a save kept the path beside them, in this session or in one before.

use std::collections::HashMap;
use std::sync::Arc;

use super::PageShapes;
use crate::index::FileRoute;

/// The numbers of a [`FileRoute`] as bits, by which two entries are the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct KeptRoute {
    pub(super) corners: Vec<(u64, u64)>,
    pub(super) jumps: Vec<(u64, u64)>,
}

impl KeptRoute {
    fn of(route: FileRoute) -> KeptRoute {
        let bits = |points: Vec<(f64, f64)>| points.into_iter().map(|(x, y)| (x.to_bits(), y.to_bits())).collect();
        KeptRoute { corners: bits(route.corners), jumps: bits(route.jumps) }
    }
}

impl PageShapes {
    /// Notes the route that the file's path draws of the connector `id`, which was read with rows of DiaCraft's data that have a line jump.
    pub(crate) fn note_file_route(&mut self, id: u32, route: FileRoute) {
        Arc::make_mut(&mut self.kept_routes).insert(id, KeptRoute::of(route));
    }

    /// The route the file holds of the connector `id`, where a save kept it (the field's note): `None` when no save did.
    pub(crate) fn kept_route(&self, id: u32) -> Option<FileRoute> {
        let points = |bits: &[(u64, u64)]| bits.iter().map(|(x, y)| (f64::from_bits(*x), f64::from_bits(*y))).collect();
        self.kept_routes.get(&id).map(|kept| FileRoute { corners: points(&kept.corners), jumps: points(&kept.jumps) })
    }

    /// The `ID`s of the connectors whose route a save kept, in no order.
    pub fn kept_route_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.kept_routes.keys().copied()
    }

    /// These shapes, with `routes` as the routes the file holds of the connectors a save kept.
    pub(crate) fn with_kept_routes(mut self, routes: HashMap<u32, FileRoute>) -> PageShapes {
        self.kept_routes = Arc::new(routes.into_iter().map(|(id, route)| (id, KeptRoute::of(route))).collect());
        self
    }
}
