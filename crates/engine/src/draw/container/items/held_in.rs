//! The containers a classifier stands in, which are fitted once it was laid out.

use diacraft_doc::Document;

use super::super::fit::{Cause, refit};
use super::Lens;
use crate::draw::Problem;
use crate::draw::ties::IN_CONTAINER;

/// The containers that hold a classifier, and the drawing before the classifier is laid out: it may be a different size after. A classifier in no container costs no read of the page.
pub(super) struct HeldIn {
    holders: Vec<u32>,
    before: Option<Document>,
}

impl HeldIn {
    pub(super) fn read(doc: &Document, page: u32, list: u32) -> Result<HeldIn, Problem> {
        let holders = Lens::new(doc, page).ties(list)?.ids(IN_CONTAINER);
        let before = (!holders.is_empty()).then(|| doc.clone());
        Ok(HeldIn { holders, before })
    }

    /// Fits the containers to the classifier as it is.
    pub(super) fn fit(&self, doc: &mut Document, page: u32) -> Result<(), Problem> {
        if let Some(before) = &self.before {
            refit(doc, page, &self.holders, Cause::Edit(before))?;
        }
        Ok(())
    }
}
