//! Copy as Mermaid and Copy Page as Mermaid: a page, or the shapes named, as the text of a flowchart, which the window puts on the system clipboard.
//! The document and the session's own copy are not changed, and neither call is an undo step.

use serde_json::{Value, json};

use super::names_nothing;
use crate::Session;
use crate::cmd::params::{page_or_first, required_ids, target_page};
use crate::cmd::{CommandSpec, has_document};
use crate::error::{Result, bad};

/// The labels of the two copies, of the shapes selected and of the page, in one place as [`super::COPY_DRAWIO_LABEL`] is.
pub const COPY_MERMAID_LABEL: &str = "Copy as Mermaid";
pub const COPY_PAGE_MERMAID_LABEL: &str = "Copy Page as Mermaid";

pub(super) fn specs() -> [CommandSpec; 2] {
    [
        cmd!(
            "edit.copy_mermaid",
            COPY_MERMAID_LABEL,
            ["Home", "Clipboard"],
            None,
            "ids: array of whole numbers, the shapes to copy, with everything inside them and what a container among them holds. The connectors between them come too. With none the copy is \
             refused, as nothing is selected; page: whole number, optional, the id of the page (default: the first page holding all the shapes). The answer's text is the shapes as a Mermaid \
             flowchart, nodes and links how many of each it holds, and notes what could not be kept, in sentences. A selection that gives no node is refused. The window puts the text on \
             the system clipboard, and the session's own copy is left as it was",
            has_document,
            copy_selection
        ),
        cmd!(
            "edit.copy_page_mermaid",
            COPY_PAGE_MERMAID_LABEL,
            ["Home", "Clipboard"],
            None,
            "page: whole number, optional, the id of the page to copy whole, as file.export writes it into a .mmd file (default: the first page that is not a background). A page that gives \
             no node is refused. The answer is that of edit.copy_mermaid",
            has_document,
            copy_page
        ),
    ]
}

/// The shapes named and the connectors among them → `{page, copied, nodes, links, bytes, text, written, notes}`. It never falls back to the page: [`copy_page`] is the copy of one.
fn copy_selection(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.copy_mermaid";
    if names_nothing(p) {
        return Err(bad(ID, "nothing is selected"));
    }
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    answer(s, ID, page, Some(&ids))
}

/// [`copy_selection`] of every shape of a page.
fn copy_page(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "edit.copy_page_mermaid";
    let page = page_or_first(s, p, ID)?;
    answer(s, ID, page, None)
}

fn answer(s: &mut Session, cmd: &str, page: u32, only: Option<&[u32]>) -> Result<Value> {
    let (chart, text) = crate::cmd::file::flowchart(s, cmd, page, only)?;
    s.clipboard_handed_over();
    let links = chart.page.links.len();
    Ok(json!({
        "page": page,
        "copied": only.map_or(chart.nodes + chart.subgraphs + links, <[u32]>::len),
        "nodes": chart.nodes,
        "links": links,
        "bytes": text.len(),
        "text": text,
        "written": chart.written.to_json(),
        "notes": crate::drawiofile::written::copied_words(&chart.written),
    }))
}
