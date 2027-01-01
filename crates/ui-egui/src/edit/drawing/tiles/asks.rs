//! What a drag asks the engine of the master it holds: a drop on a copy of a drawing, and the figure a page-sized master draws.

use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::snap::{DropMaster, drop_copy};

use super::PAGE_SIZED_GHOST;
use crate::app::DiacraftApp;
use crate::stencils::{Figure, MasterInfo};

impl DiacraftApp {
    /// Asks the engine something of `master` as `shape.drop` takes it, with the drawing: the built-in master, or the master of the stencil file the session has open. `None` with no drawing, and
    /// for a master that is not there.
    pub(in crate::edit) fn ask_of_master<T>(&self, master: &MasterInfo, ask: impl FnOnce(&Document, DropMaster<'_>) -> Option<T>) -> Option<T> {
        self.ask_of_master_in(self.session.document()?, master, ask)
    }

    /// [`Self::ask_of_master`] with the drawing `doc`, which may be that of a window behind.
    pub(super) fn ask_of_master_in<T>(
        &self,
        doc: &Document,
        master: &MasterInfo,
        ask: impl FnOnce(&Document, DropMaster<'_>) -> Option<T>,
    ) -> Option<T> {
        match &master.stencil {
            None => ask(doc, DropMaster::Stock(diacraft_engine::stencil::find_master(&master.id)?)),
            Some(file) => ask(doc, DropMaster::File { stencil: self.session.stencils().get(file)?, key: &master.id }),
        }
    }

    /// The figure of `master`, a page-sized one, at the size of the square its ghost is held as: the master dropped on a copy of `doc` whose page `page` is that square.
    pub(super) fn square_figure(&self, doc: &Document, page: u32, master: &MasterInfo) -> Option<Arc<Figure>> {
        let middle = (PAGE_SIZED_GHOST / 2.0, PAGE_SIZED_GHOST / 2.0);
        self.ask_of_master_in(doc, master, |doc, made| {
            let (copy, id) = drop_copy(doc, page, made, middle, Some(PAGE_SIZED_GHOST))?;
            crate::stencils::figure_of_shape(&copy, page, id).map(Arc::new)
        })
    }
}
