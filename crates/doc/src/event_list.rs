//! The event list of a document, one of the elements the model keeps as the file has them. DiaCraft reads which entries are there and adds its own; **it runs none**.

use std::sync::Arc;

use crate::parts::document::Document;
use crate::print_header_footer::{name_is, root_attrs, root_child_at, typed_children};
use crate::sheet::raw::{RawAttrs, RawElement, RawNode};

const ELEMENT: &str = "EventList";
const ITEM: &str = "EventItem";
/// The root's kept children that come before an `EventList`.
const BEFORE: [&str; 1] = ["DocumentSettings"];

/// An entry of a document's event list: what happens to the document, and what a program that runs entries does then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentEvent {
    /// `EventCode`: 1 for the making of the document and 2 for its opening.
    pub code: u32,
    /// `Action`: 1 to start what `target` names.
    pub action: u32,
    /// `Target`.
    pub target: &'static str,
    /// `TargetArgs`.
    pub arguments: &'static str,
}

impl DocumentEvent {
    /// Whether the entry `item` has this code and this target, whatever its arguments and its action are.
    fn is(&self, item: &RawElement) -> bool {
        let code = item.attrs.get("EventCode").and_then(|text| text.trim().parse::<u32>().ok());
        code == Some(self.code) && item.attrs.get("Target").is_some_and(|target| target.eq_ignore_ascii_case(self.target))
    }

    /// The entry with the `ID` `id`, spelled with the prefix of its list.
    fn item(&self, id: u32, name: &str) -> RawElement {
        let (id, action, code) = (id.to_string(), self.action.to_string(), self.code.to_string());
        let attrs = [
            ("ID", id.as_str()),
            ("Action", action.as_str()),
            ("EventCode", code.as_str()),
            ("Enabled", "1"),
            ("Target", self.target),
            ("TargetArgs", self.arguments),
        ];
        RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs), children: Vec::new() }
    }
}

impl Document {
    /// Whether the document's event list has an entry of the code and the target of `event`.
    pub fn holds_event(&self, event: &DocumentEvent) -> bool {
        let root = root_attrs(&self.ext);
        self.passthrough.iter().any(|entry| match &entry.node {
            RawNode::Element(list) if name_is(list, ELEMENT, None, root) => items(list).any(|item| event.is(item)),
            _ => false,
        })
    }

    /// Adds to the document's event list, which is made when there is none, each of `events` it has no entry of ([`Document::holds_event`]), under the next free `ID`. Every other entry stays as it
    /// is. An `ID` past the largest a list can hold adds nothing.
    pub fn add_events(&mut self, events: &[DocumentEvent]) {
        let missing: Vec<&DocumentEvent> = events.iter().filter(|event| !self.holds_event(event)).collect();
        if missing.is_empty() {
            return;
        }
        let root = root_attrs(&self.ext);
        let typed = typed_children(&self.colors, &self.ext);
        let nodes = self.passthrough.nodes_mut();
        let at = root_child_at(nodes, typed, root, (ELEMENT, &BEFORE));
        let Some(RawNode::Element(list)) = nodes.get_mut(at).map(|entry| &mut entry.node) else { return };
        let name = list.name.rsplit_once(':').map_or_else(|| ITEM.to_owned(), |(prefix, _)| format!("{prefix}:{ITEM}"));
        let mut last = items(list).filter_map(|item| item.attrs.get("ID")?.trim().parse::<u32>().ok()).max().unwrap_or(0);
        for event in missing {
            let Some(id) = last.checked_add(1) else { return };
            list.children.push(RawNode::Element(event.item(id, &name)));
            last = id;
        }
    }
}

/// The entries of the event list `list`.
fn items(list: &RawElement) -> impl Iterator<Item = &RawElement> {
    list.children.iter().filter_map(|node| match node {
        RawNode::Element(item) if crate::sheet::raw::local_name(&item.name) == ITEM => Some(item),
        _ => None,
    })
}
