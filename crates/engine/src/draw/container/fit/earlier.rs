//! The page before the edit that a fit follows: what a container held outside its box already.

use diacraft_doc::Document;

use super::{Cause, stands_out};
use crate::draw::Problem;
use crate::draw::container::page::Page;

/// The page as it was before the edit that a fit follows, read when it is first asked: most fits ask nothing of it.
pub(super) struct Earlier<'a> {
    /// The drawing before the edit: `None` where a person asked for the fit, and for a page the edit made.
    doc: Option<&'a Document>,
    page: u32,
    read: Option<Page<'a>>,
}

impl<'a> Earlier<'a> {
    pub(super) fn of(cause: Cause<'a>, page: u32) -> Earlier<'a> {
        let doc = match cause {
            Cause::Asked => None,
            Cause::Edit(before) => Some(before).filter(|doc| doc.page(page).is_some()),
        };
        Earlier { doc, page, read: None }
    }

    /// Whether a member of the container `id` stood outside its box, wholly or in part, before the edit.
    pub(super) fn stood_out(&mut self, id: u32) -> Result<bool, Problem> {
        let Some(doc) = self.doc else { return Ok(false) };
        let page = match &mut self.read {
            Some(page) => page,
            slot => slot.insert(Page::read(doc, self.page)?),
        };
        stands_out(page, id)
    }
}
