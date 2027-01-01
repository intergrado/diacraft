//! The boxes of Protect Document, which the drawing's settings hold.

use std::sync::Arc;

use diacraft_doc::{Document, Placed, RawAttrs, RawElement, RawNode};

/// The name of the element of a drawing's settings that holds the boxes.
const SETTINGS: &str = "DocumentSettings";

/// Whether the box `word` of Protect Document is on: the settings' element of that name holds 1 (or `true`). A drawing that holds no such element has it off.
pub(crate) fn box_is_on(doc: &Document, word: &str) -> bool {
    doc.passthrough.iter().any(|placed| match &placed.node {
        RawNode::Element(settings) if local(&settings.name) == SETTINGS => settings.children.iter().any(|child| match child {
            RawNode::Element(el) if local(&el.name) == word => {
                let text: String = el.children.iter().filter_map(|n| if let RawNode::Text(t) = n { Some(&**t) } else { None }).collect();
                let value = text.trim();
                value.eq_ignore_ascii_case("true") || value.parse::<f64>().is_ok_and(|n| n != 0.0 && n.is_finite())
            }
            _ => false,
        }),
        _ => false,
    })
}

/// Writes the box `word` as 1 or 0 in the drawing's settings, which are made when the box is turned on in a drawing that has none. The other elements and attributes stay.
pub(crate) fn set_box(doc: &mut Document, word: &str, on: bool) {
    let text = if on { "1" } else { "0" };
    let at = doc.passthrough.iter().position(|placed| matches!(&placed.node, RawNode::Element(el) if local(&el.name) == SETTINGS));
    let nodes = doc.passthrough.nodes_mut();
    let at = match at {
        Some(at) => at,
        None if on => {
            let made = RawElement { name: Arc::from(SETTINGS), attrs: RawAttrs::new(), children: Vec::new() };
            nodes.insert(0, Placed { after: 0, node: RawNode::Element(made) });
            0
        }
        None => return,
    };
    let Some(Placed { node: RawNode::Element(settings), .. }) = nodes.get_mut(at) else { return };
    put_child(settings, word, on, text);
}

/// Gives the element `word` of `settings` the text `text`, making it in the prefix of the settings when it is turned on and missing.
fn put_child(settings: &mut RawElement, word: &str, on: bool, text: &str) {
    let found = settings.children.iter().position(|child| matches!(child, RawNode::Element(el) if local(&el.name) == word));
    if found.is_none() && !on {
        return;
    }
    let content = vec![RawNode::Text(Arc::from(text))];
    if let Some(RawNode::Element(el)) = found.and_then(|at| settings.children.get_mut(at)) {
        el.children = content;
        return;
    }
    let name = match settings.name.rsplit_once(':') {
        Some((prefix, _)) => format!("{prefix}:{word}"),
        None => word.to_owned(),
    };
    settings.children.push(RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::new(), children: content }));
}

fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, local)| local)
}
