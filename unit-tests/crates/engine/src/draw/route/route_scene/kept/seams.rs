//! Setters of the scenes a session keeps that the tests use.

use crate::test_support::RouteCap;

use super::{KeptScenes, lock};

impl KeptScenes {
    /// Lowers `cap` to `to` for every scene used from now on.
    pub(crate) fn lower_cap(&self, cap: RouteCap, to: usize) {
        let mut kept = lock(&self.0);
        let caps = &mut kept.caps;
        match cap {
            RouteCap::Shapes => caps.shapes = to,
            RouteCap::Lines => caps.lines = to,
            RouteCap::RouteRows => caps.route_rows = to,
            RouteCap::RowsEach => caps.rows_each = to,
            RouteCap::ConnectRows => caps.connect_rows = to,
        }
    }
}
