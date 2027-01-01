//! What a drawing keeps of the settings of other programs and of the technical details of the standard, by the content of each entry. The key of an entry is made anew at every open, so that it is
//! never compared: where an entry names a root element by the key of another entry, what that entry holds is compared in its place. The direction of a gateway
//! follows its flows in every file, and those are compared themselves: the word that was kept is not. The roles of an activity stand in every file in the order of its rows, and
//! after them those that no row says: in which order they were kept is not compared.

use std::collections::BTreeMap;
use std::fmt;

use diacraft_bpmn::model::{Of, Part, Settings, same};
use diacraft_container::xml::{El, Node, write_element};
use diacraft_doc::{Document, RawElement, RawNode};
use diacraft_sheetxml::passthrough::to_tree;

/// The row that names an entry, on the sheet of a drawing, a page or a shape.
pub(super) const ROW: &str = "bpmn_settings";

/// The detail of a gateway that a save says anew.
const DIRECTION: &str = "gatewayDirection";

/// The elements that say who does an activity.
const ROLES: [&str; 4] = ["performer", "humanPerformer", "potentialOwner", "resourceRole"];

/// All that an entry says beside its key, with the root elements that it leads to.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Entry(Settings);

impl Entry {
    /// The whole element is compared, so that a part of a word that no reader knows counts too.
    fn of(mut element: El) -> Entry {
        element.children.retain_mut(|child| if let Node::El(part) = child { !said_nothing_but_a_direction(part) } else { true });
        elements_of(&mut element).filter(|part| part.attr("of") == Some("element")).flat_map(elements_of).for_each(sort_roles);
        Entry(Settings { parts: vec![Part { content: vec![Node::El(element)], ..Part::new(Of::Element) }], ..Settings::default() })
    }

    /// Whether the two are the same trees: whatever prefix, order of attributes or way to write a text each has.
    pub(super) fn says_the_same_as(&self, other: &Entry) -> bool {
        same(&self.0, &other.0)
    }

    /// Whether nothing is left to compare.
    pub(super) fn says_nothing(&self) -> bool {
        self.0.parts.iter().flat_map(|part| &part.content).all(|node| matches!(node, Node::El(entry) if entry.children.is_empty()))
    }
}

impl fmt::Display for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = Vec::new();
        for node in self.0.parts.iter().flat_map(|part| &part.content) {
            if let Node::El(element) = node {
                write_element(&mut out, element).unwrap();
            }
        }
        write!(f, "{}", String::from_utf8_lossy(&out))
    }
}

/// Takes the direction of a gateway from `part`. → whether it was all that the part said.
fn said_nothing_but_a_direction(part: &mut El) -> bool {
    let mut took = false;
    for details in elements_of(part) {
        let count = details.attrs.len();
        details.attrs.retain(|(name, _)| name != DIRECTION);
        took |= details.attrs.len() < count;
    }
    took && part.children.iter().all(|child| matches!(child, Node::El(details) if details.attrs.is_empty() && details.children.is_empty()))
}

/// Puts the roles among `details` in the order of their kinds, their ids, their names and what they name, at the places where roles stand.
fn sort_roles(details: &mut El) {
    let is_role = |child: &Node| matches!(child, Node::El(child) if ROLES.contains(&child.local()));
    let said = |role: &Node| {
        let Node::El(role) = role else { return Vec::new() };
        let named = role.elements().find(|child| child.is("resourceRef")).map(El::text).unwrap_or_default().trim().to_owned();
        let [id, name] = ["id", "name"].map(|attribute| role.attr(attribute).unwrap_or_default().to_owned());
        vec![role.local().to_owned(), id, name, named]
    };
    let mut roles: Vec<Node> = details.children.iter().filter(|child| is_role(child)).cloned().collect();
    roles.sort_by_cached_key(said);
    details.children.iter_mut().filter(|child| is_role(child)).zip(roles).for_each(|(place, role)| *place = role);
}

fn elements_of(el: &mut El) -> impl Iterator<Item = &mut El> {
    el.children.iter_mut().filter_map(|child| if let Node::El(child) = child { Some(child) } else { None })
}

/// The entries of `doc`, each by its key.
pub(super) fn contents(doc: &Document) -> BTreeMap<String, Entry> {
    let held = doc.diacraft_child_as_given(ROW).into_iter().flat_map(|element| element.children.iter());
    let mut entries: BTreeMap<&str, &RawElement> = BTreeMap::new();
    for node in held {
        if let RawNode::Element(entry) = node
            && let Some(key) = entry.attrs.get("key")
        {
            entries.entry(key).or_insert(entry);
        }
    }
    entries.iter().map(|(key, entry)| ((*key).to_owned(), Entry::of(without_keys(entry, &entries, &mut vec![*key])))).collect()
}

/// The entry `entry` without its key, and with each entry that it names in the place of the key that leads there. `round` has the keys of the entries round it, so that a ring of them ends.
fn without_keys<'e>(entry: &RawElement, entries: &BTreeMap<&'e str, &'e RawElement>, round: &mut Vec<&'e str>) -> El {
    let mut element = to_tree(entry);
    element.attrs.retain(|(name, _)| name != "key");
    for child in &mut element.children {
        let Node::El(named) = child else { continue };
        let Some(at) = named.attrs.iter().position(|(name, _)| name == "entry").filter(|_| named.is("names")) else { continue };
        let (_, key) = named.attrs.remove(at);
        let led = entries.get_key_value(key.as_str()).filter(|(key, _)| !round.contains(key));
        named.children.push(led.map_or_else(
            || Node::Comment("an entry that is not there".to_owned()),
            |(key, entry)| {
                round.push(*key);
                let element = without_keys(entry, entries, round);
                round.pop();
                Node::El(element)
            },
        ));
    }
    element
}
