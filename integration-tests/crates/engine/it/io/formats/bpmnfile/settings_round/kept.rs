//! What each shape, page and resource of a drawing keeps of the settings of other programs, read from the drawing's data by the tests alone.

use std::collections::{BTreeMap, HashMap};

use diacraft_bpmn::model::{Of, Part, Settings, same};
use diacraft_container::xml::parse;
use diacraft_doc::{Document, RawElement, RawNode, RowKey, SectionKey, Sheet};
use diacraft_sheetxml::passthrough::node_to_tree;

use crate::io::formats::bpmnfile::settings::{element, rows};

/// The settings of each holder that has any: `d` the document, `r1` a resource, `p1` a page, and a shape by the id that its element has in the file. A row that names no entry is a fault.
pub(super) fn of(doc: &Document) -> BTreeMap<String, Settings> {
    let mut entries: HashMap<&str, &RawElement> = HashMap::new();
    for entry in element(doc).into_iter().flat_map(elements) {
        entries.entry(entry.attrs.get("key").unwrap()).or_insert(entry);
    }
    let named = rows(doc).into_iter().map(|(holder, key)| {
        let entry = entries.get(key.as_str()).unwrap_or_else(|| panic!("the row of {holder} names no entry"));
        (id_of(doc, &holder).unwrap_or(holder), read(entry))
    });
    named.filter(|(_, settings)| !settings.parts.is_empty()).collect()
}

/// The settings of the entry `entry`, without a part that has none of another program: what the standard says is told elsewhere.
pub(super) fn read(entry: &RawElement) -> Settings {
    let parts = elements(entry).filter(|part| &*part.name == "part").map(|part| {
        let word = part.attrs.get("of").unwrap();
        let of = Of::of_word(word, part.attrs.get("n"), part.attrs.get("kind")).unwrap_or_else(|| panic!("no part is called {word}"));
        let held = |name: &str| elements(part).find(|held| &*held.name == name);
        let attributes = held("attributes").map(|held| held.attrs.iter().map(|(name, value)| (name.to_owned(), value.to_owned())).collect());
        let content = held("content").map(|held| held.children.iter().map(node_to_tree).collect());
        Part { attributes: attributes.unwrap_or_default(), content: content.unwrap_or_default(), ..Part::new(of) }
    });
    Settings { parts: parts.filter(|part| !part.is_empty()).collect(), ..Settings::default() }
}

/// The part whose attributes are `attributes` and whose content is `content`, both as a drawing holds them.
pub(super) fn part(of: Of, attributes: &str, content: &str) -> Part {
    let root = parse(format!("<x {attributes}>{content}</x>").as_bytes()).unwrap();
    Part { attributes: root.attrs, content: root.children, ..Part::new(of) }
}

/// Fails when the holders of `found` or what they keep are not those of `wanted`.
#[track_caller]
pub(super) fn assert_same(found: &BTreeMap<String, Settings>, wanted: &BTreeMap<String, Settings>, what: &str) {
    assert_eq!(found.keys().collect::<Vec<_>>(), wanted.keys().collect::<Vec<_>>(), "{what}: the holders");
    for (holder, settings) in found {
        assert!(same(settings, &wanted[holder]), "{what}: {holder} has {settings:#?}\nand not {:#?}", wanted[holder]);
    }
}

fn elements(el: &RawElement) -> impl Iterator<Item = &RawElement> {
    el.children.iter().filter_map(|node| if let RawNode::Element(held) = node { Some(held) } else { None })
}

/// The id of the element that the shape `holder`, written `p<page>.s<shape>`, shows. `None` for what is no shape, and for one that keeps no id.
fn id_of(doc: &Document, holder: &str) -> Option<String> {
    let (page, shape) = holder.strip_prefix('p')?.split_once(".s")?;
    let (page, shape): (u32, u32) = (page.parse().unwrap(), shape.parse().unwrap());
    let (shape, _) = doc.page(page)?.shapes.walk().find(|(held, _)| held.id == shape)?;
    element_id(&shape.sheet)
}

/// The id of the element that the shape of `sheet` shows, when it keeps one.
pub(super) fn element_id(sheet: &Sheet) -> Option<String> {
    let row = sheet.section(&SectionKey::new("Property", None))?.row(&RowKey::name("BpmnId"))?;
    Some(row.cells.get("Value")?.value.as_ref()?.text().to_owned())
}
