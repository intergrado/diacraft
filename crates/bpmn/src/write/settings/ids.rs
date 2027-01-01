//! The ids that the settings of other programs hold, which nothing that is made for the file gets.

use std::collections::HashSet;

use diacraft_container::xml::{El, Node};

use super::Holders;
use crate::limits::KEEP_LIMITS;
use crate::model::{Part, Root, measure};
use crate::write::details::is_of_model;

/// The values of every `id` and `xml:id` in the settings of `holders`, and in those that stand in a technical detail of one or of `roots`. A setting that is too large to be written is not
/// looked into, and one that many shapes hold is looked into once.
pub(in crate::write) fn ids_in<'a>(holders: &Holders<'a>, roots: &'a [Root]) -> Vec<&'a str> {
    let mut found = Vec::new();
    let mut looked: HashSet<*const Part> = HashSet::new();
    for part in holders.parts().chain(roots.iter().flat_map(|root| &root.settings.parts)) {
        if !looked.insert(std::ptr::from_ref(part)) {
            continue;
        }
        add_attributes(&part.attributes, &mut found);
        for el in part.content.iter().filter_map(small) {
            add_element(el, &mut found);
        }
        for el in part.details.iter().flat_map(|details| &details.children).filter_map(small) {
            add_settings(el, &mut found);
        }
    }
    found
}

/// The element that `node` is, when it is not too large.
fn small(node: &Node) -> Option<&El> {
    if let Node::El(el) = node { measure(node, &KEEP_LIMITS).is_ok().then_some(el) } else { None }
}

/// Adds the ids in the settings that stand in the detail `el`. The ids of the model's own elements in it are kept or given as those of the details are.
fn add_settings<'a>(el: &'a El, found: &mut Vec<&'a str>) {
    if is_of_model(el) && !el.is("extensionElements") {
        el.elements().for_each(|child| add_settings(child, found));
    } else {
        add_element(el, found);
    }
}

/// Adds the ids in `el`, which is no deeper than a setting may be.
fn add_element<'a>(el: &'a El, found: &mut Vec<&'a str>) {
    add_attributes(&el.attrs, found);
    el.elements().for_each(|child| add_element(child, found));
}

fn add_attributes<'a>(attributes: &'a [(String, String)], found: &mut Vec<&'a str>) {
    found.extend(attributes.iter().filter(|(name, _)| name == "id" || name == "xml:id").map(|(_, value)| value.as_str()));
}
