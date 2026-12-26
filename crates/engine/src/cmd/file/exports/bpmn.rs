//! **Save As, Save and Export of BPMN files**: the pages of the drawing written from the model by [`crate::bpmnfile::write`], with the
//! summary of what the file cannot hold in the answer's `written`.
//!
//! The routing is `cmd/file.rs`'s, as a draw.io file's is. A save writes every page that holds an element, and an export the pages chosen, as a copy. The file is written whole from the
//! drawing: the session keeps no byte of it. While the last save left out something a person drew, the drawing stays unsaved, so that closing it asks. A save or an export that would take
//! from a fuller BPMN file of the same model asks first ([`crate::bpmnfile::replaced`]).

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::webpage::{Asked as PagesAsked, pages_asked};
use crate::across::{Carried, Options};
use crate::bpmnfile::replaced;
use crate::bpmnfile::write::{self, Choice, Pages};
use crate::bpmnfile::written::Class;
use crate::cmd::file::{Made, Settle, Target, Why, Writer, is_the_open_drawing};
use crate::cmd::params::optional_bool;
use crate::error::{NotMade, bad, failed, macros_not_allowed, removes_unread};
use crate::file::{BPMN_SAVE_TYPE, BpmnState, FileFormat, OpenFile, write_target};
use crate::session::Restamp;
use crate::session::saving::{SaveInputs, SavedFile};
use crate::{Result, Session};

/// Why a drawing with a macro project is not saved as a BPMN file, as it is not saved as a draw.io file.
const NO_MACROS: &str = crate::said!(
    "this file holds a macro project, which a .bpmn file cannot hold; save it as a type that allows macros (.vsdm, .vssm or .vstm) to keep it, or choose to leave \
                         the macros out of the new file"
);

/// Why a save is refused that names pages.
// i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
const EVERY_PAGE: &str = "a BPMN save holds every page: file.export writes the pages you choose";

/// What a save asks for: whether it is a Save As (the name says the type), the choice of the simulation, whether it replaces a fuller file, what it was asked to leave out, and the modified time it records.
pub(in crate::cmd::file) struct Asked {
    pub by_extension: bool,
    pub simulation: Option<bool>,
    pub drop_unread: bool,
    pub options: Options,
    pub time: Option<Arc<str>>,
}

/// Refuses the pages that `p`, the parameters of a Save As to `path`, names: a save holds every page, and `pages` is for an export.
pub(in crate::cmd::file) fn check_save_pages(cmd: &str, p: &Value, path: &Path) -> Result<()> {
    let given = |key: &str| p.get(key).is_some_and(|value| !value.is_null());
    if Target::of_path(path) == Target::Bpmn && (given("page") || given("pages")) {
        return Err(bad(cmd, EVERY_PAGE));
    }
    if given("pages") {
        return Err(bad(cmd, "`pages` is for file.export: a save holds every page of the drawing"));
    }
    Ok(())
}

/// **The first half of a save as a BPMN file**, as the other makers of `save_plan::make` are: the file made in memory, of what the save took out of its session.
pub(in crate::cmd::file) fn make(s: &SaveInputs, cmd: &str, path: &Path, target: PathBuf, asked: Asked) -> std::result::Result<Made, NotMade> {
    let doc = Arc::clone(&s.doc);
    let own = own_file(s, asked.by_extension);
    let left_out = own.map(OpenFile::asked).unwrap_or_default().union(asked.options);
    let macros = super::drawio::macro_parts(&doc);
    let simulation = own.and_then(OpenFile::bpmn).map(|state| state.simulation).or(asked.simulation).unwrap_or(true);
    let choice = Choice { pages: Pages::All, simulation, details: true };
    let made = write::make(&doc, &choice).map_err(|problem| problem.into_not_made(cmd))?;
    // A file that is the drawing's own holds what the last save wrote, and what another program did to it since is the changed-file check's to ask.
    let is_own = s.source().is_some_and(|file| file.is_named() && is_the_open_drawing(&target, &[Some(file.target())]));
    if asked.by_extension && !asked.drop_unread && !is_own {
        ask_before_removing(cmd, path, &target, &made, choice.details)?;
    }
    let state = BpmnState { simulation: choice.simulation, lacks_drawn: made.lacks_drawn };
    let mut result = answer(&made, path, choice.details, state.lacks_drawn);
    if let Some(fields) = result.as_object_mut() {
        fields.insert("kind".to_owned(), Value::from("drawing"));
        fields.insert("macros_dropped".to_owned(), Value::from(macros));
        fields.insert("carried".to_owned(), Carried::none().to_json());
        fields.insert("checked".to_owned(), Value::Null);
        fields.insert("warnings".to_owned(), json!([]));
        fields.insert("warning_count".to_owned(), Value::from(0));
    }
    let settle: Settle =
        Box::new(move |file| SavedFile::of(file.with_bpmn(state).with_extension(Some(BPMN_SAVE_TYPE)).with_asked(left_out), Document::clone(&doc)));
    let restamp = (asked.time.is_some() && s.is_as_stamped()).then_some(Restamp::Pending);
    Ok(Made::new(Writer::BpmnModel, FileFormat::Bpmn, result, made.bytes, path, target, settle).records(asked.time, restamp))
}

/// The BPMN file a Save writes again; `None` for a Save As, and for a drawing that stands on another file.
fn own_file(s: &SaveInputs, by_extension: bool) -> Option<&OpenFile> {
    s.source().filter(|file| !by_extension && file.format() == Some(FileFormat::Bpmn))
}

/// Refuses the save of a drawing that holds a macro project, as a save as a draw.io file does: before anything is made.
pub(in crate::cmd::file) fn refuse_macros(s: &SaveInputs, cmd: &str, by_extension: bool, options: Options) -> Result<()> {
    let left_out = own_file(s, by_extension).map(OpenFile::asked).unwrap_or_default().union(options);
    if super::drawio::macro_parts(s.document()) > 0 && !left_out.drop_macros {
        return Err(macros_not_allowed(cmd, format!("the drawing could not be saved: {NO_MACROS}")));
    }
    Ok(())
}

/// **An export of pages as a BPMN file**: a copy, so no undo step, nothing marked saved and no file given to the drawing. The caller has judged `target` and that it is not
/// the drawing's own file.
pub(in crate::cmd::file) fn export(s: &Session, cmd: &str, p: &Value, (path, target): (&Path, &Path)) -> Result<Value> {
    check_export_choices(cmd, p)?;
    super::drawio::refuse_a_stencil(s, cmd, Why::StencilToBpmn)?;
    let doc = s.document_or(cmd)?;
    let choice = Choice {
        pages: chosen(cmd, p, doc)?,
        simulation: optional_bool(p, "simulation", cmd)?.unwrap_or(true),
        details: optional_bool(p, "details", cmd)?.unwrap_or(true),
    };
    let mut made = write::make(doc, &choice).map_err(|problem| problem.into_engine(cmd))?;
    if super::drawio::macro_parts(doc) > 0 {
        made.told.add(Class::MacrosLeftOut, "");
    }
    let mut result = answer(&made, path, choice.details, s.is_dirty());
    if !optional_bool(p, "drop_unread", cmd)?.unwrap_or(false) {
        ask_before_removing(cmd, path, target, &made, choice.details)?;
    }
    write_target(target, &made.bytes).map_err(|e| failed(cmd, format!("the process model could not be saved: {e}")))?;
    if let Some(fields) = result.as_object_mut() {
        fields.insert("skipped".to_owned(), json!([]));
    }
    Ok(result)
}

/// Refuses to replace the file at `target`, called as `path` is, while it holds what the file of `made` lacks. The read costs what an open costs, once a save.
fn ask_before_removing(cmd: &str, path: &Path, target: &Path, made: &write::Made, details: bool) -> Result<()> {
    let lines = replaced::removed(target, &made.ids, &made.read, details);
    if lines.is_empty() {
        return Ok(());
    }
    let heading = replaced::heading(&super::drawio::name_of(path));
    let words = replaced::refusal(&heading, &lines);
    Err(removes_unread(cmd, words, heading, lines))
}

/// What a save and an export answer alike.
fn answer(made: &write::Made, path: &Path, details: bool, dirty: bool) -> Value {
    let written = made.told.written(super::drawio::name_of(path), made.pages.len(), details);
    let pages: Vec<Value> = made.pages.iter().map(|(id, name)| json!({ "id": id, "name": name.as_ref() })).collect();
    json!({
        "format": FileFormat::Bpmn.word(),
        "variant": BPMN_SAVE_TYPE,
        "pages": pages,
        "elements": made.elements,
        "flows": made.flows,
        "bytes": made.bytes.len(),
        "written": written.to_json(),
        "dirty": dirty,
    })
}

/// The pages `page` or `pages` asks for, in the order of the tabs. A page that is not in the drawing, or is a background page, is refused.
fn chosen(cmd: &str, p: &Value, doc: &Document) -> Result<Pages> {
    let ids = match pages_asked(p, cmd, crate::webpage::MAX_PAGE_LIST)? {
        PagesAsked::All => return Ok(Pages::All),
        PagesAsked::Ids(ids) => ids,
    };
    for id in &ids {
        let page = doc.page(*id).ok_or_else(|| bad(cmd, format!("no page has id {id}")))?;
        if page.background {
            return Err(bad(cmd, format!("page {id} is a background page: a process model holds no background page")));
        }
    }
    let ids: HashSet<u32> = ids.into_iter().collect();
    Ok(Pages::These(doc.pages.iter().filter(|page| ids.contains(&page.id)).map(|page| page.id).collect()))
}

/// Refuses the choices of an export that a BPMN file has no use for.
fn check_export_choices(cmd: &str, p: &Value) -> Result<()> {
    let given = |key: &str| p.get(key).is_some_and(|value| !value.is_null() && *value != Value::Bool(false));
    match ["dpi", "text", "transparent", "compressed", "title"].into_iter().find(|key| given(key)) {
        Some(key) => Err(bad(cmd, format!("`{key}` is not for a BPMN file: it holds the model and the places of its shapes, not a picture of them"))),
        None => Ok(()),
    }
}
