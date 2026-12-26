//! The switch of the handwritten labels: `page.handwriting`.
//!
//! It marks pages and writes no cell of a shape, so the old look is back when it is turned off. The renderer reads the mark (`diacraft_render::is_handwritten`).

use diacraft_render::is_handwritten;
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::optional_bool;
use crate::cmd::theme::target_pages;
use crate::cmd::{CommandSpec, has_document};
use crate::draw::handwriting::{Reach, set_handwritten};
use crate::error::{Result, bad};
use crate::session::DocKind;

const ID: &str = "page.handwriting";
const LABEL: &str = "Handwritten Labels";

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "page.handwriting",
        "Handwritten Labels",
        ["Design", "Hand-Drawn"],
        None,
        "on: boolean, true draws the words of the pages by hand, in the handwriting face DiaCraft carries, and false draws them in their own faces again. A label smaller than 10 points is \
         drawn at 10. No cell of a shape is written, so TEXTWIDTH and TEXTHEIGHT give what they gave. Words on the ground of a page design and on the Sketch Paper keep their face, and so do \
         letters the handwriting face does not have. The mark is the User row DiaCraftHandwriting of the page or of the document, 1 or 0. The call is one undo step, and none when nothing \
         changes. Answers {on, scope, pages, changed_pages}, the pages asked for and those whose look the call changed; \
         scope: text, optional, page (the default) or all. With all, the mark is on the document, every page follows it, and so does a page added later; \
         page: whole number, optional. The id of the page (default: the first page that is not a background page). A background page has a mark of its own",
        has_pages,
        page_handwriting
    )]
}

/// `enabled` of the switch: the words of a master keep their face in its own window, and a stencil has no page.
fn has_pages(s: &Session) -> std::result::Result<(), String> {
    has_document(s)?;
    match s.active_kind() {
        DocKind::Drawing => Ok(()),
        DocKind::Stencil => Err("A stencil has no page to write by hand: turn Handwritten Labels on in the drawing.".to_owned()),
        DocKind::Master => Err("A master keeps its own faces in its window: turn Handwritten Labels on in the drawing.".to_owned()),
    }
}

fn page_handwriting(s: &mut Session, p: &Value) -> Result<Value> {
    let on = optional_bool(p, "on", ID)?.ok_or_else(|| bad(ID, "`on` is required: true or false"))?;
    let (pages, scope) = target_pages(s, p, ID)?;
    let reach = match (scope, pages.as_slice()) {
        ("page", [page]) => Reach::Page(*page),
        _ => Reach::Drawing,
    };
    s.edit_if(LABEL, |doc| {
        let before: Vec<bool> = pages.iter().map(|page| is_handwritten(doc, *page)).collect();
        let changed = set_handwritten(doc, reach, on).map_err(|problem| problem.into_engine(ID))?;
        let changed_pages: Vec<u32> =
            pages.iter().zip(before).filter(|(page, was)| is_handwritten(doc, **page) != *was).map(|(page, _)| *page).collect();
        Ok((json!({"on": on, "scope": scope, "pages": pages, "changed_pages": changed_pages}), changed))
    })
}
