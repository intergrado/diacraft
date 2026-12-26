//! What the steps of a read that follow the pages do to the shapes, done to the shapes of a part.
//!
//! The read does each of these steps to the outlines of the shapes, and charges them there: so what is done here is charged to a reader of its own, and to no one's account.

use diacraft_doc::{Document, Page, ShapeList};

use super::frame::ReadFrame;
use crate::error::OdgError;
use crate::ext::docfile::styleids;
use crate::index::{GivenAlt, MasterLink};
use crate::limits::Limits;
use crate::members::from_master::{self, LeftToMaster};
use crate::read::Reader;
use crate::read::kept::{links, master_alt};

/// What the index of a page says of the shapes of a part.
#[derive(Clone, Copy)]
pub(super) struct Said<'p> {
    /// The links to a master that were left out.
    pub(super) stale: &'p [(u32, MasterLink)],
    /// The shapes whose title or description may be their master's.
    pub(super) given: &'p [GivenAlt],
    /// The shapes that stand for members left to a master.
    pub(super) left: &'p [LeftToMaster],
}

/// Gives `shapes`, of a page of `frame`, what the steps after the pages give them, in the order of those steps ([`crate::read::drawing`]), and holds them to the caps of the model.
pub(super) fn finish(shapes: &mut ShapeList, said: Said<'_>, frame: &ReadFrame, limits: &Limits) -> Result<(), OdgError> {
    let r = &mut Reader::new(limits);
    if let Some(ids) = frame.style_ids() {
        styleids::put_on(r, shapes, ids)?;
    }
    let masters = (&frame.doc.masters, frame.masters());
    if !said.stale.is_empty() {
        links::copies_on(r, shapes, said.stale, masters)?;
    }
    if !said.given.is_empty() {
        master_alt::leave_on(r, shapes, said.given, masters)?;
    }
    from_master::take_out_of(shapes, said.left);
    let mut alone = Document::empty();
    alone.pages.push(std::sync::Arc::new(Page { shapes: shapes.clone(), ..Page::new(0, "") }));
    alone.check_limits().map_err(OdgError::Model)
}
