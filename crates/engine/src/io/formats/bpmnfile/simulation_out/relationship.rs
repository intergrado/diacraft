//! The `relationship` that holds the `BPSimData`, with the namespace declarations that its content needs.

use std::collections::BTreeSet;

use diacraft_bpsim::Simulation;
use diacraft_container::xml::{El, Node};
use diacraft_doc::{Document, RawElement, RawNode, local_name};
use diacraft_sheetxml::passthrough::to_tree;

/// The element for the simulation, `None` when it holds no `BPSimData`.
pub(super) fn element(doc: &Document, simulation: Simulation, id: &str, definitions: &str) -> Option<El> {
    let mut data = to_tree(&simulation.into_data()?);
    declare(doc, &mut data);
    let el = |name: &str, children| El { name: name.to_owned(), attrs: Vec::new(), children };
    let end = |name: &str| Node::El(el(name, vec![Node::Text(definitions.to_owned())]));
    let mut relationship =
        el("bpmn:relationship", vec![Node::El(el("bpmn:extensionElements", vec![Node::El(data)])), end("bpmn:source"), end("bpmn:target")]);
    relationship.set_attr("id", id);
    relationship.set_attr("type", "BPSimData");
    Some(relationship)
}

/// Declares on `data` every prefix that it uses and that the drawing declares around it. The file declares other things for some of them.
fn declare(doc: &Document, data: &mut El) {
    for prefix in prefixes(data) {
        let name = if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") };
        if data.attr(&name).is_some() {
            continue;
        }
        match declared(doc, &name) {
            Some(uri) => data.set_attr(&name, &uri),
            // A name with no prefix and no namespace must not fall into that of the file.
            None if prefix.is_empty() => data.set_attr(&name, ""),
            None => {}
        }
    }
}

/// What the drawing declares by the attribute `name` around its `BPSimData`: on the `simulation` element, else on the data itself.
fn declared(doc: &Document, name: &str) -> Option<String> {
    let data = doc.diacraft.as_deref()?;
    let simulation = data.children.iter().find_map(|node| match node {
        RawNode::Element(el) if local_name(&el.name) == "simulation" => Some(el),
        _ => None,
    });
    let of = |el: &RawElement| el.attrs.get(name).map(str::to_owned);
    simulation.and_then(of).or_else(|| of(data))
}

/// The prefixes of the names of the elements and attributes in `data`, of a type that an `xsi:type` names, the empty one for an element without one.
fn prefixes(data: &El) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut open = vec![data];
    while let Some(el) = open.pop() {
        found.insert(el.prefix().to_owned());
        for (name, value) in &el.attrs {
            let Some((prefix, _)) = name.split_once(':') else { continue };
            if matches!(prefix, "xmlns" | "xml") {
                continue;
            }
            found.insert(prefix.to_owned());
            if name == "xsi:type"
                && let Some((used, _)) = value.trim().split_once(':')
                && !used.is_empty()
            {
                found.insert(used.to_owned());
            }
        }
        open.extend(el.elements());
    }
    found
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/simulation_out/relationship/tests.rs"]
mod tests;
