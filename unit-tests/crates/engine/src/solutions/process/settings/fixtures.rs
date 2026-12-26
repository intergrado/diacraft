//! Settings of other programs and drawings that hold them, for the tests of what keeps them.

use std::sync::Arc;

use diacraft_bpmn::model::{Of, Part, Settings};
use diacraft_container::xml::{Node, parse, write_element};
use diacraft_doc::{Cell, CellAddr, Document, RawElement, RowKey, Sheet, Value};
use diacraft_sheetxml::passthrough::{raw_element, to_tree};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

/// The nodes that `text` holds.
pub(super) fn nodes(text: &str) -> Vec<Node> {
    parse(format!("<all>{text}</all>").as_bytes()).unwrap().children
}

/// A part `of` an element with the attributes `attributes` and the elements that `content` holds.
pub(super) fn part(of: Of, attributes: &[(&str, &str)], content: &str) -> Part {
    let attributes = attributes.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect();
    Part { attributes, content: nodes(content), ..Part::new(of) }
}

/// Settings of one attribute, `acme:topic`, on the element itself.
pub(super) fn topic(value: &str) -> Settings {
    Settings { parts: vec![part(Of::Element, &[("xmlns:acme", "urn:example:acme"), ("acme:topic", value)], "")], ..Settings::default() }
}

/// The element `el` as text.
pub(super) fn text_of(el: &RawElement) -> String {
    let mut out = Vec::new();
    write_element(&mut out, &to_tree(el)).unwrap();
    String::from_utf8(out).unwrap()
}

pub(super) fn element(text: &str) -> RawElement {
    raw_element(&parse(text.as_bytes()).unwrap())
}

/// DiaCraft's data as text, empty for none.
pub(super) fn data_of(doc: &Document) -> String {
    doc.diacraft.as_deref().map(text_of).unwrap_or_default()
}

/// The text of DiaCraft's data of the version `version` whose `bpmn_settings` element holds `inside`.
pub(super) fn data(version: &str, inside: &str) -> String {
    format!(r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="{version}"><dc:bpmn_settings>{inside}</dc:bpmn_settings></dc:Data>"#)
}

/// An entry of the key `key` that holds `inside`.
pub(super) fn entry(key: &str, inside: &str) -> String {
    format!(r#"<entry xmlns="urn:app.diacraft:extension" key="{key}">{inside}</entry>"#)
}

/// `doc` with DiaCraft's data as the text `data` has it.
pub(super) fn with(mut doc: Document, data: &str) -> Document {
    doc.diacraft = Some(Arc::new(element(data)));
    doc
}

/// Page 0 with the shapes 1 and 2 and the group 3, which holds shape 4, and page 5 with the shape 2.
pub(super) fn drawing() -> Document {
    let shape = ShapeBuilder::new;
    let first = PageBuilder::new().shape(shape(1)).shape(shape(2)).shape(shape(3).group().child(shape(4)));
    DocBuilder::new().page(0, first).page(5, PageBuilder::new().shape(shape(2))).build()
}

/// Puts `cell` in the row `row` of the User-defined Cells of `sheet`.
pub(super) fn put(sheet: &mut Arc<Sheet>, row: &str, cell: Cell) {
    Arc::make_mut(sheet).set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell).unwrap();
}

pub(super) fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}
