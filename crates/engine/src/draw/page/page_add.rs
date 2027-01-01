//! Adding a page the way `page.add` does: named, placed, set up like another page and settled.

use diacraft_doc::Document;

use super::page_setup::{take_measure, take_spaces};
use crate::draw::Problem;

/// Adds a page and gives its id: named `name`, or as [`Document::add_page`] names one, put right after the page `after`, with the setup of the page `like` and, when neither is a
/// background, its background page. Without `like` it takes the measure of the first page that is not a background ([`take_measure`]) and its spacing
/// cells ([`take_spaces`]). The caller has checked that `name` is free and
/// that the pages named are there.
pub(crate) fn add_page_like(doc: &mut Document, name: Option<&str>, like: Option<u32>, after: Option<u32>, background: bool) -> Result<u32, Problem> {
    let before = doc.clone();
    // Looked for before the page is added: a drawing that had no page that is not a background has none to give a measure.
    let measured = doc.pages.iter().find(|page| !page.background).map(|page| page.id);
    let id = if background {
        crate::draw::add_background_page(doc, name)?
    } else {
        // Without a name the page is called as `Document::add_page` calls it: `Page-N` for its `ID` N, or for the next number no page has the name of. A drawing read from an `.odg`
        // numbers its pages from 0, so the second page's `ID` 1 would name it `Page-1` beside the first, and two pages of one name cannot be saved in an `.odg` (`draw:name` is unique among pages).
        doc.add_page(name)?
    };
    if let Some(after) = after {
        crate::draw::put_page_after(doc, id, after)?;
    }
    if like.is_none()
        && let Some(from) = measured
    {
        take_measure(doc, from, id)?;
        take_spaces(doc, from, id)?;
    }
    if let Some(like) = like {
        crate::draw::copy_setup(doc, like, id)?;
        // A new foreground page takes the background page of the foreground page it is made like: a page on view with none gives none, and
        // a background page takes none of its own.
        if !background && let Some(back) = doc.page(like).filter(|page| !page.background).and_then(|page| page.back_page) {
            crate::draw::set_background(doc, id, Some(back))?;
        }
    }
    // The cells that name the new page, or read the list of pages, are worked out, and a field that shows a page's name, its number or the count of pages is
    // worked out again.
    crate::draw::settle_pages(doc, &before)?;
    crate::draw::fields::refresh_all_after_edit(doc, &crate::draw::fields::Env::none());
    Ok(id)
}
