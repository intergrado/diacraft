//! `process.document`, `process.document_set` and `process.document_options`: the documentation of a drawing's processes written as a web page, a PDF or a Word document, and
//! the choices of it that the drawing keeps (`docs/commands/diagrams.md`, "Process documentation").

mod kind;
mod write;

use std::path::Path;

use serde_json::{Map, Value, json};

use self::kind::Kind;
use crate::Session;
use crate::cmd::file::{is_the_open_drawing, skipped_json};
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document, required_text};
use crate::error::{Result, bad, failed};
use crate::file::{save_target, write_target};
use crate::process_doc::{self, Options, WRITES_WORD, Words, file_endings};
use crate::webpage::MAX_PAGE_LIST;

/// The name of the undo step of [`set`].
const STEP: &str = crate::step!("Process Document Options");

/// The choices that are parameters of the command and of `process.document_set`, by their keys.
const CHOICES: [&str; 12] = [
    "title",
    "subtitle",
    "pages",
    "kinds",
    "order",
    "landscape",
    "annotations",
    "black_and_white",
    "unused_resources",
    "contents",
    "shape_data",
    "paper",
];

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "process.document",
            "Process Document",
            ["Process", "Export"],
            None,
            "path: text, the file to write, whose ending gives the type: .html or .htm for a web page, .pdf for a PDF and .docx for a Word document, which the browser version does \
             not write, in any letter case. Another type is refused before anything is read, so is the drawing's own file, and the file is written whole or not at all; title: text of at most 500 characters, optional. Without it the choice the drawing keeps \
             is used, else the document's title, else the drawing's name; subtitle: text of at most 500 characters, optional. Without it the kept choice, else the document's subject; \
             pages: text, optional. `all` for every foreground page, or an array of page ids. Without it the kept choice, else every foreground page with a BPMN element; kinds: array, \
             optional. Any of activities, gateways, events and data (default all four); order: text, optional. flow (the default), name or drawing; landscape: true or false, optional. \
             The pictures on landscape sheets (default true); annotations: true or false, optional. Text annotations told and drawn (default true); black_and_white: true or false, \
             optional. Pictures in greys (default false); unused_resources: true or false, optional. Resources that no activity names are told too (default true); contents: true or \
             false, optional. A table of contents (default true); shape_data: true or false, optional. The other Shape Data rows of each element (default true); paper: text, \
             optional. a4 or letter, by default by the drawing's units; words: object, optional. The report's own words by key, for another language (`process.document_options` lists \
             the keys and their English); saved: true or false, optional. false leaves the choices kept in the drawing aside. Answers {path, format, bytes, pages: [{id, name, \
             elements}], elements, resources, sheets, links_dropped, documentation_plain, skipped}, where sheets is null for a web page and a Word document. It changes nothing in the \
             drawing and records no undo step",
            has_document,
            document
        ),
        cmd!(
            "process.document_set",
            "Set Process Document Options",
            ["Process", "Export"],
            None,
            "title: text of at most 500 characters or null, optional; subtitle: text of at most 500 characters or null, optional; pages: text, optional. `all`, an array of page ids \
             or null; kinds: array or null, optional. Any of activities, gateways, events and data; order: text or null, optional. flow, name or drawing; landscape: true or false or \
             null, optional; annotations: true or false or null, optional; black_and_white: true or false or null, optional; unused_resources: true or false or null, optional; \
             contents: true or false or null, optional; shape_data: true or false or null, optional; paper: text or null, optional. a4 or letter. Keeps the choices given in the \
             drawing, in one undo step when they differ from the kept ones. null puts a choice back to its default, and a choice left out stays as it is. Answers {changed, saved}",
            has_document,
            set
        ),
        cmd!(
            query "process.document_options",
            "Read Process Document Options",
            ["Process", "Export"],
            None,
            "none",
            has_document,
            options
        ),
    ]
}

/// Makes each choice that `p` gives in `into`; `null` takes one back.
fn take_choices(doc: &diacraft_doc::Document, p: &Value, into: &mut Options, cmd: &str) -> Result<()> {
    if p.get("pages").and_then(Value::as_array).is_some_and(|pages| pages.len() > MAX_PAGE_LIST) {
        return Err(bad(cmd, format!("`pages` names more than {MAX_PAGE_LIST} pages")));
    }
    for choice in CHOICES {
        if let Some(value) = p.get(choice) {
            into.take(doc, choice, value).map_err(|e| e.into_engine(cmd))?;
        }
    }
    Ok(())
}

/// `process.document`: the report of the drawing's processes written as one file, whole or not at all. It changes nothing in the drawing.
fn document(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.document";
    if s.in_group() {
        return Err(failed(ID, format!("`{ID}` cannot run inside a batch or other undo group")));
    }
    let text = required_text(p, "path", ID)?;
    let path = Path::new(text);
    // The type is judged before anything is read.
    let kind = Kind::of(path).ok_or_else(|| bad(ID, Kind::refusal(path, WRITES_WORD)))?;
    let use_saved = optional_bool(p, "saved", ID)?.unwrap_or(true);
    let words = match p.get("words") {
        None | Some(Value::Null) => Words::default(),
        Some(words) => Words::with(words).map_err(|e| e.into_engine(ID))?,
    };
    let doc = s.document_or(ID)?;
    let mut given = Options::default();
    take_choices(doc, p, &mut given, ID)?;
    // The file that would be written, judged before it is read: a link is refused unless it leads to the drawing's own file, and then the drawing is.
    let target = save_target(path, s.path().or(s.drawing_path())).map_err(|e| failed(ID, format!("the process document could not be saved: {e}")))?;
    if Kind::of(&target).is_none() {
        return Err(bad(ID, Kind::refusal(&target, WRITES_WORD)));
    }
    if is_the_open_drawing(&target, &[s.path(), s.drawing_path()]) {
        return Err(failed(ID, "the process document could not be saved: that is the drawing's own file, which an export never writes"));
    }
    let saved = if use_saved { Options::saved(doc) } else { Options::default() };
    let chosen = given.over(saved);
    let pictured = crate::picture_standin::for_output(doc, None);
    let made = process_doc::build(&pictured, s.path(), &chosen, &words).map_err(|e| e.into_engine(ID))?;
    let written = write::file(ID, &pictured, &made, kind, &chosen)?;
    write_target(&target, &written.bytes).map_err(|e| failed(ID, format!("the process document could not be saved: {e}")))?;
    let counts = &made.counts;
    let links_dropped = counts.links_dropped.saturating_add(u32::try_from(written.links_dropped).unwrap_or(u32::MAX));
    let pages: Vec<Value> = counts.pages.iter().map(|page| json!({"id": page.id, "name": page.name, "elements": page.elements})).collect();
    Ok(json!({
        "path": text,
        "format": kind.name(),
        "bytes": written.bytes.len(),
        "pages": pages,
        "elements": counts.elements,
        "resources": counts.resources,
        "sheets": written.sheets,
        "links_dropped": links_dropped,
        "documentation_plain": counts.documentation_plain,
        "skipped": skipped_json(&written.skipped),
    }))
}

/// `process.document_set`: keeps the choices given in the drawing, in one step when they differ from the kept ones.
fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.document_set";
    let doc = s.document_or(ID)?;
    let mut chosen = Options::saved(doc);
    take_choices(doc, p, &mut chosen, ID)?;
    let changed = s.edit_if(STEP, |doc| {
        let changed = chosen.write(doc).map_err(|e| e.into_engine(ID))?;
        Ok((changed, changed))
    })?;
    Ok(json!({"changed": changed, "saved": chosen.to_json()}))
}

/// `process.document_options`: what a card opens with and a program reads first. → `{options, saved, defaults, pages: [{id, name, bpmn, elements}], words, types}`.
fn options(s: &mut Session, _: &Value) -> Result<Value> {
    const ID: &str = "process.document_options";
    let path = s.path();
    let doc = s.document_or(ID)?;
    let saved = Options::saved(doc);
    let used = process_doc::resolved(doc, path, saved.clone().over(Options::defaults(doc)));
    let defaults = process_doc::resolved(doc, path, Options::defaults(doc));
    let pages: Vec<Value> = process_doc::listed_pages(doc)
        .into_iter()
        .map(|page| json!({"id": page.id, "name": page.name, "bpmn": page.bpmn, "elements": page.elements}))
        .collect();
    let words: Map<String, Value> = Words::keys().map(|(key, english)| (key.to_owned(), Value::from(english))).collect();
    let mut types: Vec<&str> = file_endings().map(|(_, word)| word).collect();
    types.dedup();
    Ok(json!({"options": used.to_json(), "saved": saved.to_json(), "defaults": defaults.to_json(), "pages": pages, "words": words, "types": types}))
}
