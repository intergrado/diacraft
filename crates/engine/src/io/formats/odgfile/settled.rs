//! The drawing as the model writer of an `.odg` is given it, with what the file needs and the drawing lacks settled first.

use std::sync::Arc;

use diacraft_doc::Document;

use super::unique_ids;

/// A drawing with an `ID` of its own for each shape ([`unique_ids`]), with no kept marker of another program that is read as another line end than the one shown ([`diacraft_odg::with_ends_as_shown`]), and with
/// the number in each field of a page's number or of the count of the pages that shows a placeholder ([`diacraft_odg::with_page_fields_worked_out`]). The session's drawing becomes this one once the file is
/// written.
pub(crate) struct Settled {
    pub doc: Arc<Document>,
    /// Whether it is another drawing than the one given.
    pub is_changed: bool,
    /// What the save says of the shapes that got an `ID`. A line end is shown as before, and a field shows the number it stands for, so nothing is said of them.
    pub words: Option<String>,
}

impl Settled {
    /// `doc` settled. `Err` for a drawing too deep or too big to go through.
    pub(crate) fn of(doc: Arc<Document>) -> Result<Settled, &'static str> {
        let (mut doc, words) = unique_ids::settled(doc)?;
        let mut is_changed = words.is_some();
        for step in [diacraft_odg::with_ends_as_shown, diacraft_odg::with_page_fields_worked_out] {
            if let Some(settled) = step(&doc) {
                (doc, is_changed) = (Arc::new(settled), true);
            }
        }
        Ok(Settled { doc, is_changed, words })
    }
}
