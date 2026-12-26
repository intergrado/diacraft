//! The names of the entries of an object, as numbers them, and the markup of a shape with others in their places, or without the ids of the one it was copied from.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::package::OBJECT_ELEMENTS;
use diacraft_doc::{Document, Media, Passthrough, Placed, RawAttrs, RawElement, RawNode, Shape, local_name};

use crate::unshown::spellings;

/// The folder of the pictures that stand for objects.
const REPLACEMENTS: &str = "ObjectReplacements/";

/// The attributes that name one element of a file, and the one of a list that goes on with the numbers of another.
const IDS: [&str; 3] = ["xml:id", "draw:id", "text:id"];
const GOES_ON: &str = "text:continue-list";

/// The parts of a name of the form `Object 3` or `ObjectReplacements/Object 3`, as R22 numbers them: the folder it is in, the number, and what follows (the name of an entry in the object's folder).
pub(super) fn numbered(name: &str) -> Option<(&'static str, u64, &str)> {
    let (folder, rest) = name.strip_prefix(REPLACEMENTS).map_or(("", name), |rest| (REPLACEMENTS, rest));
    let rest = rest.strip_prefix("Object ")?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (number, rest) = rest.split_at_checked(digits)?;
    (rest.is_empty() || rest.starts_with('/')).then_some((folder, number.parse().ok()?, rest))
}

/// The number of the object that the entry `name` is of, or that it stands for.
pub(super) fn number_of(name: &str) -> Option<u64> {
    numbered(name).map(|(_, number, _)| number)
}

/// The numbers of the objects that the shapes of `doc` named when it was read. One that leads to no entry is in use too: an entry under it would give its frame another object.
pub(super) fn numbers_said(doc: &Document) -> impl Iterator<Item = u64> {
    let said = doc.named_leads.entries().into_iter().flat_map(|noted| noted.all());
    said.flat_map(spellings).filter_map(|name| number_of(&name))
}

/// The name that the entry `name` is to have: its own among `new_names`, or that of the folder it is in and what follows. `None` for one that keeps its name.
pub(super) fn new_name(name: &str, new_names: &HashMap<String, String>) -> Option<String> {
    if let Some(new) = new_names.get(name) {
        return Some(new.clone());
    }
    name.rmatch_indices('/').find_map(|(at, _)| {
        let (folder, rest) = name.split_at_checked(at)?;
        new_names.get(folder).map(|new| format!("{new}{rest}"))
    })
}

/// `shape` with the names of `new_names` in the children of its frame and on its picture.
pub(super) fn renamed(shape: &Shape, new_names: &HashMap<String, String>) -> Shape {
    let mut out = shape.clone();
    let kept = &mut out.ext.make_mut().odf.kept.kept;
    let nodes = kept.iter().map(|placed| Placed { after: placed.after, node: renamed_node(&placed.node, new_names) }).collect();
    *kept = Passthrough::from_nodes(nodes);
    if let Some(foreign) = out.foreign.as_mut()
        && let Some(picture) = foreign.picture.clone()
        && let Some(new) = new_names.get(&*picture.part)
    {
        Arc::make_mut(foreign).picture = Some(Arc::new(Media { part: Arc::from(new.as_str()), ..Media::clone(&picture) }));
    }
    out
}

/// `node` with the names of `new_names` in the references of its elements. (A shape's markup is no deeper than [`entry_names_of`] walks.)
fn renamed_node(node: &RawNode, new_names: &HashMap<String, String>) -> RawNode {
    let RawNode::Element(element) = node else { return node.clone() };
    let href = |name: &str, value: &str| if local_name(name) == "href" { renamed_href(value, new_names) } else { None };
    let attrs = if element.attrs.iter().any(|(name, value)| href(name, value).is_some()) {
        RawAttrs::from_pairs(element.attrs.iter().map(|(name, value)| (name.to_owned(), href(name, value).unwrap_or_else(|| value.to_owned()))))
    } else {
        element.attrs.clone()
    };
    let children = element.children.iter().map(|child| renamed_node(child, new_names)).collect();
    RawNode::Element(RawElement { name: Arc::clone(&element.name), attrs, children })
}

/// The reference `href` with the new name of the entry it leads to, in the form it had (a `./` before it and a slash after it); `None` for one that keeps its name.
fn renamed_href(href: &str, new_names: &HashMap<String, String>) -> Option<String> {
    let new = spellings(href).iter().find_map(|name| new_name(name, new_names))?;
    let (before, after) = (if href.starts_with("./") { "./" } else { "" }, if href.ends_with('/') { "/" } else { "" });
    Some(format!("{before}{}{after}", new.replace('%', "%25")))
}

/// The names that the elements of objects in the frame `shape` say, as an entry spells them: the folder of a document, or the file of an OLE object.
pub(super) fn objects_said_by(shape: &Shape) -> Vec<String> {
    let kept = shape.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter());
    let elements = kept.filter_map(|placed| match &placed.node {
        RawNode::Element(element) if OBJECT_ELEMENTS.contains(&local_name(&element.name)) => Some(element),
        _ => None,
    });
    let hrefs = elements.flat_map(|element| element.attrs.iter()).filter(|(name, _)| local_name(name) == "href");
    hrefs.flat_map(|(_, href)| spellings(href)).collect()
}

/// `shape` without the ids in the children of its frame, which name the elements it was copied from; `None` for one that has none. A list that goes on with the numbers of one of them starts anew.
pub(super) fn without_ids(shape: &Shape) -> Option<Shape> {
    let kept = &shape.ext.get()?.odf.kept.kept;
    let mut ids: Vec<&str> = Vec::new();
    for placed in kept.iter() {
        ids_of(&placed.node, &mut ids);
    }
    if ids.is_empty() {
        return None;
    }
    let nodes = kept.iter().map(|placed| Placed { after: placed.after, node: node_without(&placed.node, &ids) }).collect();
    let mut out = shape.clone();
    out.ext.make_mut().odf.kept.kept = Passthrough::from_nodes(nodes);
    Some(out)
}

/// How many elements and attributes the children of the frame `shape` have, which a copy of the markup makes again.
pub(super) fn size_of_markup(shape: &Shape) -> usize {
    fn size(node: &RawNode) -> usize {
        let RawNode::Element(element) = node else { return 1 };
        element.children.iter().map(size).fold(element.attrs.len().saturating_add(1), usize::saturating_add)
    }
    shape.ext.get().map_or(0, |data| data.odf.kept.kept.iter().map(|placed| size(&placed.node)).fold(0, usize::saturating_add))
}

/// Puts the ids that `node` and the elements in it have into `out`. (A shape's markup is no deeper than [`entry_names_of`](diacraft_doc::package::entry_names_of) walks.)
pub(super) fn ids_of<'n>(node: &'n RawNode, out: &mut Vec<&'n str>) {
    let RawNode::Element(element) = node else { return };
    out.extend(element.attrs.iter().filter(|(name, _)| IDS.contains(name)).map(|(_, id)| id));
    for child in &element.children {
        ids_of(child, out);
    }
}

fn node_without(node: &RawNode, ids: &[&str]) -> RawNode {
    let RawNode::Element(element) = node else { return node.clone() };
    let stays = |(name, value): &(&str, &str)| !(IDS.contains(name) || (*name == GOES_ON && ids.contains(value)));
    let attrs =
        if element.attrs.iter().all(|attr| stays(&attr)) { element.attrs.clone() } else { RawAttrs::from_pairs(element.attrs.iter().filter(stays)) };
    let children = element.children.iter().map(|child| node_without(child, ids)).collect();
    RawNode::Element(RawElement { name: Arc::clone(&element.name), attrs, children })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/bookkeeping/came_back/names/tests.rs"]
mod tests;
