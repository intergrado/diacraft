//! The page made for a shape to lead to: set up like the overview, with no layers, after the last of the pages that are not backgrounds or right after a page named.

use diacraft_doc::{Document, SheetRef};

use crate::draw::Problem;
use crate::draw::page::page_add::add_page_like;

/// Adds the page and gives its id and name: named `name`, or as an added page is named, after the last page that is not a background, with the setup and the background page of
/// the page `overview` and none of its layers. The caller has checked that `name` is free.
pub(crate) fn new_page(doc: &mut Document, overview: u32, name: Option<&str>) -> Result<(u32, String), Problem> {
    new_page_after(doc, overview, name, None)
}

/// [`new_page`] put right after the page `after`, which is not a background, instead of after the last page.
pub(crate) fn new_page_after(doc: &mut Document, overview: u32, name: Option<&str>, after: Option<u32>) -> Result<(u32, String), Problem> {
    let id = add_page_like(doc, name, Some(overview), after, false)?;
    let missing = || Problem::failed("the page just added is missing");
    doc.counted_mut(&SheetRef::Page(id)).ok_or_else(missing)?.retain_sections(|section| section.name.as_str() != "Layer");
    let name = doc.page(id).ok_or_else(missing)?.name.to_string();
    Ok((id, name))
}
