//! What the check reads of a shape's kept markup: the elements of an embedded object, the class a loss is told in and the words of its trace.

use std::collections::HashMap;

use super::super::super::class::Class;
use super::super::cut;

/// How many elements of an embedded object a shape's kept markup holds.
pub(super) fn object_elements(kept: &diacraft_doc::Kept) -> usize {
    kept.kept
        .iter()
        .filter(|placed| matches!(&placed.node, diacraft_doc::RawNode::Element(e) if &*e.name == "draw:object" || &*e.name == "draw:object-ole"))
        .count()
}

/// The kept markup of a shape without the elements of an embedded object.
pub(super) fn without_object_elements(kept: &diacraft_doc::Kept) -> diacraft_doc::Kept {
    let nodes: Vec<diacraft_doc::Placed> = kept
        .kept
        .iter()
        .filter(|placed| !matches!(&placed.node, diacraft_doc::RawNode::Element(e) if &*e.name == "draw:object" || &*e.name == "draw:object-ole"))
        .cloned()
        .collect();
    diacraft_doc::Kept { raw: kept.raw.clone(), kept: diacraft_doc::Passthrough::from_nodes(nodes) }
}

/// The class a shape's kept markup that did not come back is told in: the outline and the glue points are geometry and connections, the rest is kept data.
pub(super) fn kept_class(before: &diacraft_doc::Kept, after: &diacraft_doc::Kept) -> Class {
    let names = |kept: &diacraft_doc::Kept| -> Vec<String> {
        kept.kept
            .iter()
            .filter_map(|placed| match &placed.node {
                diacraft_doc::RawNode::Element(e) => Some(e.name.to_string()),
                _ => None,
            })
            .collect()
    };
    let (wanted, found) = (names(before), names(after));
    let missing = |what: &str| wanted.iter().filter(|n| n.contains(what)).count() > found.iter().filter(|n| n.contains(what)).count();
    if missing("enhanced-geometry") {
        Class::Geometry
    } else if missing("glue-point") {
        Class::Connections
    } else {
        Class::KeptData
    }
}

/// What of a shape's kept markup is not in the file's, for the trace: the attributes whose value is not there, and the names of the elements of which the file holds fewer, at most eight of each.
pub(super) fn missing_kept(before: &diacraft_doc::Kept, after: &diacraft_doc::Kept) -> String {
    let attrs: Vec<String> = before.raw.iter().filter(|(n, v)| after.raw.get(n) != Some(*v)).map(|(n, _)| cut(n)).take(8).collect();
    let names = |kept: &diacraft_doc::Kept| -> HashMap<String, usize> {
        let mut out: HashMap<String, usize> = HashMap::new();
        for placed in kept.kept.iter() {
            let name = match &placed.node {
                diacraft_doc::RawNode::Element(e) => e.name.to_string(),
                diacraft_doc::RawNode::Text(_) => "text".to_owned(),
                _ => "other node".to_owned(),
            };
            *out.entry(name).or_insert(0) += 1;
        }
        out
    };
    let (wanted, found) = (names(before), names(after));
    let mut elements: Vec<String> = wanted.iter().filter(|(n, k)| found.get(*n).copied().unwrap_or(0) < **k).map(|(n, _)| cut(n)).collect();
    elements.sort();
    elements.truncate(8);
    format!("attributes {attrs:?}, elements {elements:?} (or an element of the same name that differs)")
}
