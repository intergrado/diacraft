//! The event list of a document: what is added goes in the list's place, once, and what is there stays.

use std::sync::Arc;

use diacraft_doc::{Document, DocumentEvent, RawAttrs, RawElement, RawNode};

const OPENED: DocumentEvent = DocumentEvent { code: 2, action: 1, target: "Mine", arguments: "/a" };

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<RawElement>) -> RawElement {
    let children = children.into_iter().map(RawNode::Element).collect();
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }
}

/// The names of the root's kept elements in the order they are written, and the `ID`s of the entries of its event list.
fn kept(doc: &Document) -> (Vec<String>, Vec<String>) {
    let (mut names, mut ids) = (Vec::new(), Vec::new());
    let mut nodes: Vec<_> = doc.passthrough.iter().collect();
    nodes.sort_by_key(|entry| entry.after);
    for entry in nodes {
        let RawNode::Element(el) = &entry.node else { continue };
        names.push(el.name.to_string());
        if el.name.ends_with("EventList") {
            ids.extend(
                el.children.iter().filter_map(|node| if let RawNode::Element(item) = node { item.attrs.get("ID").map(str::to_owned) } else { None }),
            );
        }
    }
    (names, ids)
}

#[test]
fn an_entry_is_added_once_in_the_place_of_the_list() {
    let mut doc = Document::new_blank();
    doc.passthrough.push(0, RawNode::Element(element("DocumentSettings", &[], Vec::new())));
    doc.passthrough.push(4, RawNode::Element(element("HeaderFooter", &[], Vec::new())));
    assert!(!doc.holds_event(&OPENED));
    for _ in 0..2 {
        doc.add_events(&[OPENED]);
        assert!(doc.holds_event(&OPENED));
        assert_eq!(kept(&doc), (["DocumentSettings", "EventList", "HeaderFooter"].map(str::to_owned).to_vec(), vec!["1".to_owned()]));
    }
    // An entry of the same target for another time is another entry.
    doc.add_events(&[DocumentEvent { code: 1, ..OPENED }]);
    assert_eq!(kept(&doc).1, ["1", "2"]);
}

#[test]
fn an_entry_takes_the_next_free_number_and_the_prefix_of_the_list_and_a_full_list_takes_none() {
    let list =
        |id: &str| element("v:EventList", &[], vec![element("v:EventItem", &[("ID", id), ("EventCode", "2"), ("Target", "Other")], Vec::new())]);
    let mut doc = Document::new_blank();
    doc.passthrough.push(4, RawNode::Element(list("41")));
    doc.add_events(&[OPENED]);
    assert_eq!(kept(&doc).1, ["41", "42"]);
    let RawNode::Element(held) = &doc.passthrough.iter().next().unwrap().node else { panic!("the list is an element") };
    assert!(held.children.iter().all(|node| matches!(node, RawNode::Element(item) if item.name.as_ref() == "v:EventItem")));
    let mut full = Document::new_blank();
    full.passthrough.push(4, RawNode::Element(list("4294967295")));
    full.add_events(&[OPENED]);
    assert!(!full.holds_event(&OPENED), "no number is left");
}
