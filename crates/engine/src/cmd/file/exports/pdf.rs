//! `file.export` with a `.pdf` name and a choice of pages (`scope`) or of options (`pdf`): the drawing published (`docs/commands/file.md`
//!
//! The command's own half is the parameters and the answer; `diacraft_pdf::publish` writes the file from the sheets the renderer lays out.
//! **An export changes nothing in the drawing**, and no dialog opens. A PDF with neither `scope` nor `pdf` is one page, written as any other
//! picture of a page is.

mod choices;
mod links;
mod pages;

use std::path::Path;

use diacraft_doc::Document;
use diacraft_pdf::{POINTS_PER_INCH, Properties, PublishOptions, PublishPage, TextMode};
use serde_json::{Value, json};

use crate::cmd::file::picture::Picture;
use crate::cmd::file::{export_renderer, optional_text, skipped_json};
use crate::error::{bad, export_failed, failed};
use crate::file::write_target;
use crate::text::shown;
use crate::webpage;
use crate::{Result, Session};
use choices::Choices;

/// The most characters of the name that heads the contents list.
const MAX_NAME_CHARS: usize = 256;

/// Publishes the drawing when `p` asks for a PDF of a choice of pages or of options; `None` when the file is written as any other export
/// writes it.
pub(in crate::cmd::file) fn publish(s: &Session, cmd: &str, p: &Value, target: &Path, text: TextMode) -> Result<Option<Value>> {
    let given = |key: &str| p.get(key).is_some_and(|v| !v.is_null());
    if Picture::of(target) != Some(Picture::Pdf) {
        return match ["pdf", "name", "view", "from", "to"].into_iter().find(|key| given(key)) {
            Some(key) => Err(bad(cmd, format!("`{key}` is for a PDF file"))),
            None => Ok(None),
        };
    }
    let scope = optional_text(p, "scope", cmd)?;
    if !given("pdf") && matches!(scope, None | Some("page" | "content")) {
        // The page or its content as a picture: it takes `shapes` as a picture does and none of what a published file alone takes.
        return match ["name", "view", "from", "to"].into_iter().find(|key| given(key)) {
            Some("name") => Err(bad(cmd, "`name` heads the contents list, which a PDF published with `scope` or `pdf` has")),
            Some(key) => {
                let which = scope.unwrap_or("page");
                Err(bad(cmd, format!("`{key}` is not a param of the scope {which}")))
            }
            None => Ok(None),
        };
    }
    for key in ["dpi", "options", "screen_ppi", "printer_ppi"] {
        if given(key) {
            return Err(bad(cmd, format!("`{key}` is not for a published PDF")));
        }
    }
    let doc = s.document_or(cmd)?;
    let asked = pages::asked(cmd, p, doc, scope)?;
    let choices = Choices::of(p, cmd)?;
    let sheets = pages::sheets(cmd, doc, &asked, choices.background)?;
    let pages = sheets.into_iter().map(|sheet| PublishPage { name: name_of(doc, sheet.page), sheet }).collect::<Vec<_>>();
    let options = options_for(s, cmd, p, doc, &pages, choices, text)?;
    let mut renderer = export_renderer();
    let published = diacraft_pdf::publish(&mut renderer, doc, &pages, &options).map_err(|e| export_failed(cmd, &e, || e.to_string()))?;
    write_target(target, &published.bytes).map_err(|e| failed(cmd, format!("the PDF could not be saved: {e}")))?;
    let listed: Vec<Value> = pages.iter().map(|page| json!({ "id": page.sheet.page, "name": page.name })).collect();
    // The size of the first page in points, as the answer of a picture gives it: the command line reads it.
    let (width, height) = pages.first().map_or((0, 0), |page| (points(page.sheet.width), points(page.sheet.height)));
    let mut answer = json!({
        "format": "pdf",
        "scope": scope.unwrap_or("page"),
        "width": width,
        "height": height,
        "bytes": published.bytes.len(),
        "pages": listed,
        "links_written": published.links_written,
        "links_left_out": published.links_left_out.saturating_add(links::of_the_pages(doc, &pages)),
        "skipped": skipped_json(&published.skipped),
    });
    if let Some(level) = published.archive {
        answer["archive"] = json!(level.name());
    }
    Ok(Some(answer))
}

/// What the PDF writer is asked: the contents list's heading, the links of the shapes drawn and the choices.
fn options_for(s: &Session, cmd: &str, p: &Value, doc: &Document, pages: &[PublishPage], choices: Choices, text: TextMode) -> Result<PublishOptions> {
    let name = optional_text(p, "name", cmd)?.map(str::trim).filter(|name| !name.is_empty());
    let first = pages.first().map(|page| page.name.as_str()).unwrap_or_default();
    let contents = name.map_or_else(|| webpage::default_title(s.path(), doc, first), |name| shown(name, MAX_NAME_CHARS));
    let (links, link_words) = links::of(doc, pages, choices.background);
    Ok(PublishOptions {
        contents,
        properties: choices.properties.then(|| properties_of(doc)),
        links,
        link_words,
        text,
        archive: choices.archive,
        tags: choices.tags,
        all_black: choices.color_as_black,
        smallest: choices.minimum_size,
        ..PublishOptions::default()
    })
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a side of a published page is positive and far below u32::MAX points")]
fn points(inches: f64) -> u32 {
    (inches * POINTS_PER_INCH).round() as u32
}

fn name_of(doc: &Document, page: u32) -> String {
    doc.page(page).map(|page| page.name.to_string()).unwrap_or_default()
}

/// The drawing's title (none while it is the placeholder of a new drawing), subject, keywords and author.
fn properties_of(doc: &Document) -> Properties {
    let text = |value: Option<&str>| value.unwrap_or_default().to_owned();
    let title = doc.title.trim();
    Properties {
        title: if title == "Untitled" { String::new() } else { title.to_owned() },
        subject: text(doc.props.subject.as_deref()),
        keywords: text(doc.props.keywords.as_deref()),
        author: text(doc.props.creator.as_deref()),
    }
}
