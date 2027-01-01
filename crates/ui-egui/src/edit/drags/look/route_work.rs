//! The routes that a release would give, to be worked out beside the window.

use std::collections::HashMap;

use diacraft_engine::doc::Document;
use diacraft_engine::draw::{ConnectorPath, dragged_paths};

use crate::canvas::preview_worker::{Made, Work};
use crate::edit::geom::P;

/// The routes that the connectors `connectors` would have with the shapes `ids` moved by `by`: what the release gives them.
pub(super) struct RouteWork {
    pub(super) doc: Document,
    pub(super) page: u32,
    pub(super) ids: Vec<u32>,
    pub(super) by: P,
    pub(super) connectors: Vec<u32>,
}

impl Work for RouteWork {
    type Output = HashMap<u32, ConnectorPath>;

    fn make(self) -> Made<Self::Output> {
        Ok(dragged_paths(&self.doc, self.page, &self.ids, self.by, &self.connectors).into_iter().collect())
    }
}
