//! `bpmn.process` and `bpmn.process_set`: the description, version and author of a page's process, read and written as a whole.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::page_or_first;
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::error::Result;
use crate::solutions::process::{bpmn_page, properties};

/// The name of the step of `bpmn.process_set`.
const STEP: &str = "Process Properties";

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "bpmn.process",
            "Process Properties",
            ["Process", "BPMN"],
            None,
            "page: whole number, optional, the id of the page (default: the first page that is not a background). Reads the description, version and author of the page's process and changes nothing. Answers {page, name, description, \
             version, author, held, bpmn}. A value that the page does not give is empty, held is false for a page with none of the three rows, and bpmn is true for a BPMN page",
            has_document,
            read
        ),
        cmd!(
            "bpmn.process_set",
            "Process Properties",
            ["Process", "BPMN"],
            None,
            "page: whole number, optional, the id of the page (default: the first page that is not a background); description: text, optional, at most 32,768 characters, in lines; version: text, optional, one line of at most 255 characters; \
             author: text, optional, one line of at most 255 characters. Changes the values that are named, in one step Process Properties, and an empty value clears one. The first change makes the three rows of the page's Shape Data \
             together. A call that changes nothing makes no step. Answers as bpmn.process does",
            has_document,
            set
        ),
    ]
}

fn read(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "bpmn.process";
    let page = page_or_first(s, p, ID)?;
    answer(s, page, ID)
}

fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "bpmn.process_set";
    let page = page_or_first(s, p, ID)?;
    let given = |key: &str| optional_text(p, key, ID).map(|text| text.map(str::to_owned));
    let changes = properties::Changes { description: given("description")?, version: given("version")?, author: given("author")? };
    s.edit_if(STEP, |doc| {
        let changed = properties::write(doc, page, &changes).map_err(|e| e.into_engine(ID))?;
        Ok((changed, changed))
    })?;
    answer(s, page, ID)
}

fn answer(s: &Session, page: u32, cmd: &str) -> Result<Value> {
    let doc = s.document_or(cmd)?;
    let held = properties::read(doc, page).map_err(|e| e.into_engine(cmd))?;
    let name = doc.page(page).map(|page| &*page.name);
    Ok(json!({
        "page": page,
        "name": name,
        "description": held.description,
        "version": held.version,
        "author": held.author,
        "held": held.held,
        "bpmn": bpmn_page::is_bpmn_page(doc, page),
    }))
}
