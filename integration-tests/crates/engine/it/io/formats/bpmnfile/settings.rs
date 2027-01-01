//! What a drawing keeps of the settings that other programs have in a BPMN file: through every command that changes the drawing,
//! through Undo and Redo, and through every kind of file.

mod changes;
pub(super) mod files;
pub(crate) mod opening;
mod saving;

use diacraft_container::Work;
use diacraft_container::xml::{parse, write_element};
use diacraft_container::zip::Archive;
use diacraft_doc::{Cell, CellAddr, Document, RawElement, RawNode, RowKey, SectionKey, Sheet, Value};
use diacraft_engine::Session;
use diacraft_sheetxml::passthrough::{raw_element, to_tree};
use serde_json::{Value as Json, json};
use std::sync::Arc;

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::run;
use crate::support::activities::drawing;
use crate::support::native_common::{Dir, opened};

pub(super) const ROW: &str = "bpmn_settings";

/// What a setting of the tests says that nobody else may read.
pub(super) const SECRET: &str = "s3cret";

/// A file of each kind that is an archive.
pub(super) const NAMES: [&str; 3] = ["a.vsdx", "a.odg", "a.diacraft"];

/// An entry of the key `key` in the form, with [`SECRET`] and the key in it.
fn entry(key: &str) -> String {
    format!(
        concat!(
            r#"<entry xmlns="urn:app.diacraft:extension" key="{0}"><part of="element"><attributes xmlns:acme="urn:example:acme" acme:topic="{0}"/>"#,
            r#"<content><acme:input xmlns:acme="urn:example:acme" name="token">{1} {0}</acme:input><!-- by {0} --></content></part></entry>"#
        ),
        key, SECRET
    )
}

/// DiaCraft's data whose `bpmn_settings` element holds `inside`.
pub(super) fn data(inside: &str) -> String {
    format!(r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="1"><dc:bpmn_settings>{inside}</dc:bpmn_settings></dc:Data>"#)
}

/// The element of the entries in the data of `doc`.
pub(super) fn element(doc: &Document) -> Option<&RawElement> {
    doc.diacraft_child_as_given("bpmn_settings")
}

/// That element as text, empty for none.
pub(super) fn text(doc: &Document) -> String {
    let mut out = Vec::new();
    if let Some(element) = element(doc) {
        write_element(&mut out, &to_tree(element)).unwrap();
    }
    String::from_utf8(out).unwrap()
}

/// The keys of the entries of `doc`, in their order.
pub(super) fn keys(doc: &Document) -> Vec<String> {
    let entries = element(doc).into_iter().flat_map(|element| element.children.iter());
    entries.filter_map(|node| if let RawNode::Element(entry) = node { entry.attrs.get("key").map(str::to_owned) } else { None }).collect()
}

/// What the row `row` of the User-defined Cells that `sheet` has of its own says, a constant text alone.
pub(super) fn row_of(sheet: &Sheet, row: &str) -> Option<String> {
    let section = sheet.section(&SectionKey::new("User", None)).filter(|section| !section.del)?;
    let row = section.row(&RowKey::name(row)).filter(|row| !row.del)?;
    Some(row.cells.get("Value")?.value.as_ref()?.text().to_owned())
}

/// The key in the row of the shape `id` of page `page`.
pub(super) fn key(doc: &Document, page: u32, id: u32) -> Option<String> {
    let (shape, _) = doc.page(page)?.shapes.walk().find(|(shape, _)| shape.id == id)?;
    row_of(&shape.sheet, ROW)
}

/// Every row that names an entry: `d` for the document, `r<n>` for a resource, `p<page>` for a page and `p<page>.s<shape>` for a shape, each with its key.
pub(super) fn rows(doc: &Document) -> Vec<(String, String)> {
    let mut all: Vec<(String, Option<String>)> = vec![("d".to_owned(), row_of(&doc.sheet, ROW))];
    all.extend((1..9).map(|n| (format!("r{n}"), row_of(&doc.sheet, &format!("BpmnResource_{n}_Settings")))));
    for page in doc.pages.iter() {
        all.push((format!("p{}", page.id), row_of(&page.sheet, ROW)));
        all.extend(page.shapes.walk().map(|(shape, _)| (format!("p{}.s{}", page.id, shape.id), row_of(&shape.sheet, ROW))));
    }
    all.into_iter().filter_map(|(holder, key)| Some((holder, key?))).collect()
}

/// Makes the entries `entries` what the drawing holds, in a step of its own.
fn hold(s: &mut Session, entries: &[&str]) {
    let inside: String = entries.iter().map(|key| entry(key)).collect();
    let data = raw_element(&parse(data(&inside).as_bytes()).unwrap());
    let Some(RawNode::Element(settings)) = data.children.into_iter().next() else { panic!("no element") };
    s.edit("test: entries", |doc| {
        assert!(doc.set_diacraft_child_as_given("bpmn_settings", Some(settings.children)));
        Ok(())
    })
    .unwrap();
}

pub(super) fn put(sheet: &mut Arc<Sheet>, row: &str, key: &str) {
    let sheet = Arc::make_mut(sheet);
    for (cell, text) in [("Value", key), ("Prompt", "Settings of another program, kept for BPMN files")] {
        let addr = CellAddr::in_row("User", None, RowKey::name(row), cell);
        sheet.set_cell(&addr, Cell::constant(Value::from_text(text)).with_unit("STR")).unwrap();
    }
}

/// Gives the shape `id`, which is directly on the first page that has one, the row that names the entry `key`, in a step of its own.
fn name(s: &mut Session, id: u32, key: &str) {
    s.edit("test: a row", |doc| {
        let at = doc.pages.iter().position(|page| page.shapes.iter().any(|shape| shape.id == id)).unwrap();
        let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
        let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
        put(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet, ROW, key);
        Ok(())
    })
    .unwrap();
}

fn number(value: &Json) -> u32 {
    u32::try_from(value.as_u64().unwrap_or_else(|| panic!("not a number: {value}"))).unwrap()
}

/// The `ids` of an answer.
fn ids(answer: &Json) -> Vec<u32> {
    answer["ids"].as_array().unwrap_or_else(|| panic!("{answer}")).iter().map(number).collect()
}

/// A new drawing with a task on page 1 that has the entry `t`. → its number.
fn with_a_task() -> (Session, u32) {
    let mut s = crate::blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 4.0);
    hold(&mut s, &["t"]);
    name(&mut s, task, "t");
    (s, task)
}

/// A new drawing with a resource and a task on page 1. The document has the entry `d`, the resource `r`, the page `p` and the task `t`. → the number of the task.
fn with_every_holder() -> (Session, u32) {
    let mut s = drawing(&["Clerk"]);
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 4.0);
    hold(&mut s, &["d", "r", "p", "t"]);
    name(&mut s, task, "t");
    s.edit("test: rows", |doc| {
        put(&mut doc.sheet, ROW, "d");
        put(&mut doc.sheet, "BpmnResource_1_Settings", "r");
        put(&mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).sheet, ROW, "p");
        Ok(())
    })
    .unwrap();
    assert_eq!(rows(doc(&s)).len(), 4);
    (s, task)
}

/// The entries of the archive `name` of `dir`, unpacked, that hold `text`.
fn holding(dir: &Dir, name: &str, text: &str) -> Vec<String> {
    let bytes = dir.read(name);
    let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    let names: Vec<String> = archive.entries().iter().map(|entry| entry.name.clone()).collect();
    let mut found = Vec::new();
    for (at, name) in names.into_iter().enumerate() {
        let data = archive.inflate(at, &mut Work::default()).unwrap();
        if data.windows(text.len()).any(|window| window == text.as_bytes()) {
            found.push(name);
        }
    }
    found
}
