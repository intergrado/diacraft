//! A paste of a drawing that another program's data was read into: the shapes of its first page, as a copy of another drawing's. The diagram,
//! the scene and the Mermaid diagrams read their data each their own way and paste it here.

use std::sync::Arc;

use diacraft_doc::Document;

use super::{Content, External, Read};

/// The shapes of the first page of `doc` as content for a paste, with `notes` of what the read changed; `what` names the data in words ("diagram", "scene", "flowchart", "sequence diagram").
/// The other pages are named in a note. A drawing with no shapes is nothing to paste.
pub(super) fn shapes(doc: &Document, mut notes: Vec<String>, what: &str) -> Result<Read, String> {
    let Some(page) = doc.first_foreground_page().map(|page| page.id) else { return Ok(Read::Nothing(None)) };
    let others = doc.pages.iter().filter(|p| !p.background && p.id != page).count();
    if others > 0 {
        let s = if others == 1 { "" } else { "s" };
        notes.push(format!(
            "Only the first page of the {what} was pasted; {others} other page{s} {} left out.",
            if others == 1 { "was" } else { "were" }
        ));
    }
    let ids = crate::draw::page_shapes(doc, page).map_err(|problem| problem.message)?;
    if ids.is_empty() {
        return Ok(Read::Nothing(Some(format!("the {what} on the clipboard holds no shapes"))));
    }
    let refused = |why: String| format!("the {what} on the clipboard cannot be pasted: {why}");
    let copy = crate::draw::copy_shapes(doc, page, &ids).map_err(|problem| refused(problem.message))?;
    let fragment = copy.to_fragment().map_err(|problem| refused(problem.message))?;
    Ok(Read::Content(Box::new(External { content: Content::Shapes(Arc::from(fragment)), notes, formats: Vec::new() })))
}
