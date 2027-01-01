//! Pages: add, copy and rename. Deleting and reordering pages, a page's type and background, and the page setup commands are in `page_setup.rs`.

pub(super) mod layer;
pub(super) mod page_setup;
mod picture;
pub(super) mod ruler_grid;
pub(super) mod snap_params;
pub(super) mod snapping;

use diacraft_doc::check_given_page_name;
use serde_json::{Value, json};

use super::params::{optional_bool, optional_whole};
use super::{CommandSpec, from_doc, has_document, optional_text, required_text, required_u32};
use crate::error::{bad, internal};
use crate::undo_label;
use crate::{Result, Session};

pub(super) fn specs() -> Vec<CommandSpec> {
    let mut specs = vec![
        cmd!(
            "page.add",
            "Add Page",
            ["Page"],
            None,
            "name: text, the name of the page added (optional, at most 31 characters, not \"page\" and digits in any case, and not the name of another page, compared without regard to case). Without it the page is called \"Page-N\" for its id N, or for the next N no page is called \
             by, and a background page \"VBackground-N\" for the first N no page is called by); like: whole number, optional. The id of a page whose setup (size, orientation, scale, units, shadow, ruler and grid) the page added copies. When that page is a foreground page, the page \
             added also takes its background page. Without it the page added takes the units, size, orientation, drawing scale and family of the scale of the first page that is not a background, its printer paper with the way the paper is held, and its space between shapes, block size and line spaces, with the usual ones of the page's units for \
             those that page does not have. The size is fixed and Auto Size is off: the page added neither fits its size to its shapes nor grows by itself. Nothing else of that page is taken. A drawing with no such page gets a US Letter \
             page held in landscape; after: whole number, optional. The id of a page that is not a background, which the page added is put right after (default: after the last page that is not a background). A background page has no place among them, so `after` with \
             `background` is refused; background: true or false, optional (default false). With true the page added is a background page, kept with the background pages before the pages that are not backgrounds, and the pages that are not backgrounds name it in Page Setup",
            super::documents::can_edit_pages,
            add
        ),
        cmd!(
            "page.rename",
            "Rename Page",
            ["Page"],
            None,
            "id: whole number, the id of the page to rename; name: text, the name it takes, at most 31 characters, not \"page\" and digits in any case, and not the name of another page, compared without regard to case",
            has_document,
            rename
        ),
        cmd!(
            "page.duplicate",
            "Duplicate Page",
            ["Page"],
            None,
            "id: whole number, optional, the id of the page to copy (default: the first page that is not a background): the copy has its shapes, connections, layers and page cells, and is a background page when the source is. A copy of a page that is not a background is named as an added page is (\"Page-N\") and put right after it. A copy of a background page is named \"Background-N\" (the number of background pages plus one, or the next no page is called by) and put after the last background page",
            super::documents::can_edit_pages,
            duplicate
        ),
    ];
    specs.extend(picture::specs());
    specs
}

/// Adds a page after the others → `{id, name}` of the new page. Without `like` it takes the measure of the first page that is not a background. With `like` the page has the page setup of that page,
/// "Add a page from the page tabs" has it (the new page copies size, orientation, scale, units, shadow offset, ruler and grid from the page on view), and,
/// when that page is a foreground page, its background page. With `after` it is put right after that page, a page that is not a background
/// (a page tab's Insert), and not after the last one. With `background` it is a background page (`draw/page/pages.rs`), put
/// before the pages that are not backgrounds, and it takes no background of its own. The step is "New Page", and a background
/// page's stays "Add background page" (not read).
fn add(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "page.add";
    let name = optional_text(p, "name", ID)?;
    // A name a command gives a page has at most 31 characters (the page setup dialog's Page Properties tab), the background page's too.
    if let Some(name) = name {
        check_given_page_name(name).map_err(|e| from_doc(ID, e))?;
    }
    let like = optional_whole(p, "like", ID)?;
    let after = optional_whole(p, "after", ID)?;
    let background = optional_bool(p, "background", ID)?.unwrap_or(false);
    if after.is_some() && background {
        return Err(bad(ID, "`after` names a place among the pages that are not backgrounds, and a background page has none"));
    }
    s.edit(if background { crate::step!("Add background page") } else { undo_label::NEW_PAGE }, |doc| {
        if let Some(like) = like
            && doc.page(like).is_none()
        {
            return Err(bad(ID, format!("there is no page {like} to copy the setup of")));
        }
        if let Some(after) = after {
            match doc.page(after) {
                None => return Err(bad(ID, format!("there is no page {after} to put the new page after"))),
                Some(page) if page.background => {
                    return Err(bad(ID, format!("page {after} is a background page, and a new page is put after a page that is not one")));
                }
                Some(_) => {}
            }
        }
        // **No two pages have one name**, compared without regard to case: the page is refused a name another has, before anything is changed.
        if let Some(name) = name {
            doc.check_free_page_name(name, None).map_err(|e| from_doc(ID, e))?;
        }
        let id = crate::draw::add_page_like(doc, name, like, after, background).map_err(|e| e.into_engine(ID))?;
        let page = doc.page(id).ok_or_else(|| internal(ID, "the page just added is missing"))?;
        Ok(json!({ "id": page.id, "name": page.name }))
    })
}

/// Puts a copy of a page after it → `{id, name, from}`: the new page's `ID` and name (which also says where the copy goes), and the `ID` of the page it is a copy of.
/// One undo step, "Duplicate Page".
fn duplicate(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "page.duplicate";
    let named = optional_whole(p, "id", ID)?;
    let from = match named {
        Some(id) => id,
        None => {
            let doc = s.document().ok_or_else(|| bad(ID, "no document open"))?;
            doc.first_foreground_page().map(|page| page.id).ok_or_else(|| bad(ID, "the document has no pages"))?
        }
    };
    s.edit(undo_label::DUPLICATE_PAGE, |doc| {
        let before = doc.clone();
        let made = crate::draw::duplicate_page(doc, from).map_err(|e| e.into_engine(ID))?;
        crate::draw::settle_pages(doc, &before).map_err(|e| e.into_engine(ID))?;
        crate::draw::fields::refresh_all_after_edit(doc, &crate::draw::fields::Env::none());
        Ok(json!({ "id": made.id, "name": made.name, "from": from }))
    })
}

/// Renames a page → `{id, name}`.
fn rename(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "page.rename";
    let id = required_u32(p, "id", ID)?;
    let name = required_text(p, "name", ID)?;
    check_given_page_name(name).map_err(|e| from_doc(ID, e))?;
    s.edit("Rename page", |doc| {
        let before = doc.clone();
        // A page that is not there is the first thing to say; then **no other page has the name**, and the page may be given its own name again, in another case too.
        if doc.page(id).is_none() {
            return Err(from_doc(ID, diacraft_doc::DocError::NoSuchPage(id)));
        }
        doc.check_free_page_name(name, Some(id)).map_err(|e| from_doc(ID, e))?;
        doc.rename_page(id, name).map_err(|e| from_doc(ID, e))?;
        crate::draw::settle_pages(doc, &before).map_err(|e| e.into_engine(ID))?;
        crate::draw::fields::refresh_all_after_edit(doc, &crate::draw::fields::Env::none());
        Ok(json!({ "id": id, "name": name }))
    })
}
