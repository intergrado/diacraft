//! **Export of one page as a Mermaid flowchart**, and the text of a copy: the plain values that `mermaidfile::write` reads from the page, the crate's
//! writer, which reads its own text back before it gives it, and then the file. Nothing touches the file before the text is proved.
//!
//! An export is a copy: no undo step, nothing marked saved and no file given to the drawing. The caller has judged `target` and that it is not the drawing's own file. There is no save of this
//! type: a text holds too little of a drawing to be its file.

use std::path::Path;

use diacraft_doc::{Document, Page};
use diacraft_mermaid::{Error, ErrorKind};
use serde_json::{Value, json};

use crate::cmd::file::Why;
use crate::error::{bad, failed};
use crate::file::write_target;
use crate::mermaidfile::write::{Chart, chart_of};
use crate::{Result, Session};

/// What the answer calls the type and its variant.
const FORMAT: &str = "mermaid";

/// The most characters and links that many pages which show a flowchart allow.
const USUAL_CHARS: usize = 50_000;
const USUAL_LINKS: usize = 500;

/// The class of the note that says a flowchart is longer than many pages allow.
const PAST_USUAL: &str = "mermaid_write_past_usual_limits";

/// The words.
const NOTHING_TO_SHOW: &str = "this page holds no shape that a flowchart can show";

/// **An export of one page as a flowchart**: the page `page`, or the first that is not a background.
pub(in crate::cmd::file) fn export(s: &Session, cmd: &str, p: &Value, (path, target): (&Path, &Path), page: Option<u32>) -> Result<Value> {
    check_choices(cmd, p)?;
    super::drawio::refuse_a_stencil(s, cmd, Why::StencilToMermaid)?;
    let doc = s.document_or(cmd)?;
    let page = page_of(cmd, doc, page)?;
    let (mut chart, text) = flowchart(s, cmd, page.id, None)?;
    chart.written.name = super::drawio::name_of(path);
    let answer = json!({
        "format": FORMAT,
        "variant": FORMAT,
        "page": { "id": page.id, "name": page.name },
        "nodes": chart.nodes,
        "links": chart.page.links.len(),
        "subgraphs": chart.subgraphs,
        "bytes": text.len(),
        "written": chart.written.to_json(),
        "skipped": [],
    });
    write_target(target, text.as_bytes()).map_err(|e| failed(cmd, format!("the flowchart could not be saved: {e}")))?;
    Ok(answer)
}

/// The page `page` of the drawing as a flowchart and its text, or with `only` the shapes named on it and the connectors among them. One with no node is refused.
pub(in crate::cmd) fn flowchart(s: &Session, cmd: &str, page: u32, only: Option<&[u32]>) -> Result<(Chart, String)> {
    let doc = s.document_or(cmd)?;
    let mut chart = chart_of(doc, page, only).map_err(|problem| problem.into_engine(cmd))?;
    if chart.nodes == 0 {
        return Err(failed(cmd, NOTHING_TO_SHOW));
    }
    let text = diacraft_mermaid::write(&chart.page).map_err(|refusal| failed(cmd, words_of(&refusal)))?;
    note_past_usual(&mut chart, &text);
    chart.written.pages = 1;
    chart.written.mermaid = true;
    Ok((chart, text))
}

/// Refuses the choices of a picture or of a package, which a flowchart has no use for.
fn check_choices(cmd: &str, p: &Value) -> Result<()> {
    let given = |key: &str| p.get(key).is_some_and(|value| !value.is_null() && *value != Value::Bool(false));
    let words = [
        ("dpi", "it has no pixels"),
        ("text", "its texts are plain characters"),
        ("transparent", "it has no background"),
        ("compressed", "it is a plain text"),
    ];
    match words.iter().find(|(key, _)| given(key)) {
        Some((key, why)) => Err(bad(cmd, format!("`{key}` is not for a Mermaid flowchart: {why}"))),
        None => Ok(()),
    }
}

/// The page `page` of the drawing, the first that is not a background when `None`.
fn page_of<'d>(cmd: &str, doc: &'d Document, page: Option<u32>) -> Result<&'d Page> {
    match page {
        Some(id) => doc.page(id).ok_or_else(|| bad(cmd, format!("no page has id {id}"))),
        None => doc.first_foreground_page().map(|page| &**page).ok_or_else(|| bad(cmd, "the drawing has no pages")),
    }
}

/// The words a refusal of the writer is told in: a page past a limit says that it is too large, and the others are in the writer's words already.
fn words_of(refusal: &Error) -> String {
    match refusal.kind {
        ErrorKind::TooLarge => format!(crate::said!("this page is too large for a Mermaid flowchart: {why}"), why = refusal.words),
        _ => refusal.to_string(),
    }
}

/// Says once that the text is longer than many pages allow.
fn note_past_usual(chart: &mut Chart, text: &str) {
    if text.chars().count() > USUAL_CHARS || chart.page.links.len() > USUAL_LINKS {
        chart.written.note(PAST_USUAL, || "the page".to_owned());
    }
}
