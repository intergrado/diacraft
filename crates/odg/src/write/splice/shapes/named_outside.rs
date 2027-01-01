//! The shapes that something outside them names, by page: a comment, a link of a data set and an issue of Check Diagram.
//!
//! The reader numbers a page's shapes by their place, so a save that moves places gives such a shape its `ID`. Grouped once a save, each comment,
//! link and issue a counted step.

use std::collections::HashMap;

use diacraft_doc::Document;

use super::super::super::{WriteError, WriteWork};

/// The `ID`s that are named, by the page's `ID`.
#[derive(Debug, Default)]
pub(crate) struct NamedOutside {
    comments: HashMap<u32, Vec<u32>>,
    data: HashMap<u32, Vec<u32>>,
}

impl NamedOutside {
    /// What the comments, data links and issues of `doc` name, by page.
    pub(crate) fn of(doc: &Document, work: &mut WriteWork) -> Result<NamedOutside, WriteError> {
        let mut out = NamedOutside::default();
        work.charge_steps(doc.comments.len().saturating_add(doc.validation.issues.len()))?;
        for c in doc.comments.iter() {
            if let Some(shape) = c.shape {
                out.comments.entry(c.page).or_default().push(shape);
            }
        }
        for issue in &doc.validation.issues {
            if let (Some(page), Some(shape)) = (issue.page, issue.shape) {
                out.data.entry(page).or_default().push(shape);
            }
        }
        for set in doc.data_sets.iter() {
            work.charge_steps(set.link_count())?;
            for link in set.links() {
                out.data.entry(link.page).or_default().push(link.shape);
            }
        }
        Ok(out)
    }

    /// The shapes of the page `page` that a comment is on.
    pub(crate) fn comments(&self, page: u32) -> &[u32] {
        self.comments.get(&page).map_or(&[], Vec::as_slice)
    }

    /// The shapes of the page `page` that a data link or an issue names.
    pub(crate) fn data(&self, page: u32) -> &[u32] {
        self.data.get(&page).map_or(&[], Vec::as_slice)
    }
}
