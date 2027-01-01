//! Paste as Hyperlink's side of the engine (`draw/data/links/pasted.rs`): the address the window read off the system clipboard becomes one link, on each
//! of the shapes named or on the page itself, as one undo step. No shape is made.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_whole, page_for, page_or_first, required_ids};
use crate::cmd::shape::protect::note;
use crate::cmd::{CommandSpec, has_document, optional_text, required_text};
use crate::draw::links::{LinkSpec, PastedLink, paste_link};
use crate::error::{Result, bad};

pub(super) fn spec() -> CommandSpec {
    cmd!(
        "edit.paste_hyperlink",
        "Paste as Hyperlink",
        ["Home", "Clipboard"],
        None,
        "address: text, the link's address, as hyperlink.set takes one (a web, FTP or mail address, a file or a path). The window gives the path of the first file copied in the file \
         manager, the address the clipboard's text is, or the file of the drawing the shapes on it were copied from. Nothing is opened, and no file is looked at; \
         description: text, optional, the link's description (default: the address); \
         ids: array of whole numbers, optional, the shapes of one page that get the link, each after the links it has. Without ids the link is the page's own, a row of the Hyperlink \
         section of the page's sheet; \
         page: whole number, optional. The id of the page (default: the first page with all the shapes, and without ids the first page that is not a background). No shape is made. Answers \
         {page, on, ids, added}: on is page or shapes, ids the shapes that got the link, and link, for a page, the name of the row, as hyperlink.list with the page and no id lists it. A shape \
         on a locked layer gets none and is listed in locked, with says, the words of why. A call of only such shapes is refused in those words. One \
         undo step",
        has_document,
        paste_hyperlink
    )
}

/// Puts one link to `address` on the shapes named, or on the page itself → `{page, on, ids, added, link?, locked?, says?}`, as one undo step.
fn paste_hyperlink(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.paste_hyperlink";
    let address = required_text(p, "address", ID)?;
    if address.trim().is_empty() {
        return Err(bad(ID, "`address` must not be empty"));
    }
    let description = optional_text(p, "description", ID)?.filter(|d| !d.trim().is_empty()).unwrap_or(address);
    let spec = LinkSpec { address: Some(address.to_owned()), description: Some(description.to_owned()), ..LinkSpec::default() };
    let ids = if p.get("ids").is_none_or(Value::is_null) { Vec::new() } else { required_ids(p, "ids", ID)? };
    let page = if ids.is_empty() { page_or_first(s, p, ID)? } else { page_for(s.document_or(ID)?, optional_whole(p, "page", ID)?, &ids, ID)? };
    let pasted = s.edit("Paste as Hyperlink", |doc| paste_link(doc, page, &ids, spec).map_err(|problem| problem.into_engine(ID)))?;
    Ok(match pasted {
        PastedLink::Page { row } => json!({ "page": page, "on": "page", "ids": [], "added": 1, "link": row }),
        PastedLink::Shapes { linked, passed } => {
            let mut out = json!({ "page": page, "on": "shapes", "ids": linked, "added": linked.len() });
            note(&passed, "changed", &mut out);
            out
        }
    })
}
