//! A copy of a child that is a detail, whole: the elements of the model have the prefix `bpmn` in it, whatever the file used, a closed reference is a bare id, and
//! what other programs keep in it came along. It stands alone: it carries every declaration that it needs.

use diacraft_container::xml::{El, Node};

use super::super::Reader;
use crate::error::Error;
use crate::kept::{Detail, Missed, Needs, Once, Says, Unless, Within, attributes_bytes, element_bytes};
use crate::limits::KEEP_LIMITS;
use crate::model::measure_element;
use crate::names::{Colored, Holder, INSTANCE, MODEL, declared, is_foreign};
use crate::schema::{self, BLANKS, Child, Content, Element, Form, Holds, is_whole, own_type, test_within};

/// The prefix of the model's elements in a copy.
const PREFIX: &str = "bpmn:";

/// What a copy is found to need, to name and to lack while it is made.
#[derive(Default)]
pub(super) struct Copying<'a> {
    /// The declarations from further out that it needs.
    pub(super) needs: Needs<'a>,
    /// The ids of root elements that it names.
    pub(super) names: Once<'a>,
    pub(super) missed: Missed,
    within: Within<'a>,
    /// Whether an element in it says its type.
    has_type: bool,
    /// Whether an element in it uses one of the two prefixes of a copy for something else.
    is_torn: bool,
}

impl<'a> Copying<'a> {
    /// The declarations of `el` itself that its copy has. One that a copy has anyway is none.
    fn open(&mut self, el: &'a El) -> Vec<(String, String)> {
        let mut own = Vec::new();
        for (name, uri) in &el.attrs {
            let Some(prefix) = declared(name) else { continue };
            match prefix {
                "bpmn" | "xsi" if uri == standing(prefix) => {}
                "bpmn" | "xsi" => self.is_torn = true,
                _ => {
                    self.needs.declare(prefix);
                    own.push((name.clone(), uri.clone()));
                }
            }
        }
        own
    }

    /// Ends the scope of the declarations of `el`.
    fn close(&mut self, el: &'a El) {
        el.attrs.iter().filter_map(|(name, _)| declared(name)).for_each(|prefix| self.needs.undeclare(prefix));
    }
}

impl<'a> Reader<'a> {
    /// The child `el` at `place` of the element called `id`, whole. Its declarations are in scope.
    pub(super) fn child_detail(&mut self, el: &'a El, place: &'static Child, id: &str, unless: Unless<'a>) -> Result<Detail<'a>, Error> {
        let mut detail = Detail::new(el.local(), unless);
        let size = measure_element(el, &KEEP_LIMITS).ok().filter(|_| test_within(el, place, &mut self.names).is_ok());
        let Some(size) = size.filter(|size| self.raw.kept.admits_detail(*size)) else {
            detail.missed.add(id, detail.name);
            return Ok(detail);
        };
        // Each item gets a prefix at most.
        self.raw.kept.charge(element_bytes(el).saturating_add(size.items.saturating_mul(PREFIX.len())))?;
        let mut copying = Copying::default();
        let copy = self.copied_child(el, place, id, &mut copying);
        let Copying { needs, names, missed, within, has_type, is_torn } = copying;
        let mut needed = declarations(needs, has_type).filter(|_| !is_torn);
        if let Some(needed) = &mut needed {
            needed.retain(|(name, _)| name != "xmlns:bpmn");
            needed.insert(0, ("xmlns:bpmn".to_owned(), MODEL.to_owned()));
        }
        detail.missed = missed;
        if let Some((mut copy, needed)) = copy.zip(needed) {
            self.raw.kept.charge(attributes_bytes(&needed))?;
            copy.attrs.splice(0..0, needed);
            (detail.says, detail.names, detail.within, detail.source) = (Some(Says::Child(copy)), names, within, Some(el));
        } else if detail.missed.is_empty() {
            detail.missed.add(id, detail.name);
        }
        Ok(detail)
    }

    /// A copy of `el`, which has the form of a child at `place` of the element called `id`. `None` when it names nothing, or lacks what names nothing.
    fn copied_child(&mut self, el: &'a El, place: &Child, id: &str, copying: &mut Copying<'a>) -> Option<El> {
        match (place.element(el.local()), place.holds) {
            (Some(element), _) => self.copied(el, element, id, copying),
            (None, Holds::Value(form)) => {
                let Some(text) = only_text(el) else {
                    copying.missed.add(id, el.local());
                    return None;
                };
                let said = self.said(text, form, (id, el.local()), copying)?;
                let mut copy = El { name: format!("{PREFIX}{}", el.local()), attrs: copying.open(el), children: vec![Node::Text(said.to_owned())] };
                for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
                    self.copied_foreign((name, value), &mut copy, copying, true);
                }
                copying.close(el);
                Some(copy)
            }
            (None, _) => None,
        }
    }

    /// A copy of `el`, which has the form of `element` and stands in the element called `id`. `None` when it lacks what names nothing in the file. It is no deeper than the limit of a
    /// detail.
    fn copied(&mut self, el: &'a El, element: &'static Element, id: &str, copying: &mut Copying<'a>) -> Option<El> {
        let element = own_type(el, element, &mut self.names).ok()?;
        let id = super::own_id(el).unwrap_or(id);
        let mut copy = El { name: format!("{PREFIX}{}", el.local()), attrs: copying.open(el), children: Vec::new() };
        for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
            let Some(attribute) = element.attribute(name) else {
                self.copied_foreign((name, value), &mut copy, copying, false);
                continue;
            };
            let value = match attribute.form {
                Form::Open(_) | Form::Closed(_) | Form::Bare(_) => {
                    let Some(said) = self.said(value, attribute.form, (id, attribute.name), copying) else { continue };
                    said
                }
                _ => {
                    copying.needs.words(value, &mut self.names);
                    value
                }
            };
            copy.attrs.push((name.clone(), value.to_owned()));
        }
        for node in &el.children {
            copy.children.extend(self.copied_node(node, element, id, copying));
        }
        copying.close(el);
        is_whole(&copy, element).then_some(copy)
    }

    /// Adds to `copy` the attribute `name` with a prefix: that of another program, and the type that the element says it is of. DiaCraft's own say what the drawing says. A value leaves its
    /// type out, for its place already says it.
    fn copied_foreign(&mut self, (name, value): (&'a String, &'a String), copy: &mut El, copying: &mut Copying<'a>, is_value: bool) {
        let Some((uri, local)) = self.names.expand(name, true).filter(|(uri, _)| !uri.is_empty()) else { return };
        if (uri, local) == (INSTANCE, "type") {
            if is_value {
                return;
            }
            let said = value.trim_matches(BLANKS);
            copy.attrs.push(("xsi:type".to_owned(), format!("{PREFIX}{}", said.split_once(':').map_or(said, |(_, local)| local))));
            copying.has_type = true;
        } else if is_foreign(uri, Holder::Attribute { on: Colored::Nothing, name: local, value }) {
            copying.needs.attribute(name, value, &mut self.names);
            copying.within.spaces.add(uri);
            copying.within.values.push(value);
            copy.attrs.push((name.clone(), value.clone()));
        }
    }

    /// A copy of `node`, which stands in `element` called `id`. The blanks and the comments between elements are none of what a detail says.
    fn copied_node(&mut self, node: &'a Node, element: &'static Element, id: &str, copying: &mut Copying<'a>) -> Option<Node> {
        let holds_texts = matches!(element.content, Content::Texts | Content::Words);
        match node {
            Node::El(child) => self.copied_inner(child, node, element, id, copying),
            Node::Text(text) | Node::CData(text) if holds_texts => {
                copying.needs.words(text, &mut self.names);
                Some(node.clone())
            }
            Node::Text(_) | Node::CData(_) | Node::Comment(_) | Node::Pi { .. } => None,
        }
    }

    /// A copy of `node`, the element `child` in `element` called `id`. An element of another program stands in an extension element, or among the words of a person, and nowhere else.
    fn copied_inner(&mut self, child: &'a El, node: &'a Node, element: &'static Element, id: &str, copying: &mut Copying<'a>) -> Option<Node> {
        let uri = self.space_inside(child);
        if uri != MODEL {
            if element.content == Content::Words {
                copying.needs.element(child, &mut self.names);
                return Some(node.clone());
            }
            if is_foreign(uri, Holder::Element) {
                copying.within.strays.add(uri);
            }
            return None;
        }
        self.names.enter(child);
        let copy = if child.local() == "extensionElements" {
            self.copied_settings(child, copying)
        } else if element.content == Content::Words {
            schema::element(child.local()).and_then(|inner| self.copied(child, inner, id, copying))
        } else {
            element.child(child.local()).and_then(|(_, place)| self.copied_child(child, place, id, copying))
        };
        self.names.leave(child);
        copy.map(Node::El)
    }

    /// A copy of the extension element `el` with the settings of other programs in it. `None` when it holds none. An element of a simulation is none where its data is read.
    fn copied_settings(&mut self, el: &'a El, copying: &mut Copying<'a>) -> Option<El> {
        let mut copy = El { name: format!("{PREFIX}extensionElements"), attrs: copying.open(el), children: Vec::new() };
        let mut has_element = false;
        for node in &el.children {
            match node {
                Node::El(child) => {
                    let uri = self.space_inside(child);
                    if self.raw.kept.simulation.is_at_its_place(child) {
                        copying.within.strays.add(uri);
                    } else if is_foreign(uri, Holder::Element) {
                        copying.needs.element(child, &mut self.names);
                        copying.within.spaces.add(uri);
                        copying.within.elements.push(child);
                        copy.children.push(node.clone());
                        has_element = true;
                    }
                }
                Node::Comment(_) => copy.children.push(node.clone()),
                Node::Text(text) | Node::CData(text) if !text.trim().is_empty() => copying.within.add_text(),
                Node::Text(_) | Node::CData(_) | Node::Pi { .. } => {}
            }
        }
        copying.close(el);
        has_element.then_some(copy)
    }
}

/// The declarations that `needs` asks for, and that of the types of a schema when `has_type` says so. `None` when it asks for one of the two prefixes of a copy with another meaning.
pub(super) fn declarations(needs: Needs<'_>, has_type: bool) -> Option<Vec<(String, String)>> {
    let mut found = needs.declarations();
    for prefix in ["bpmn", "xsi"] {
        let is_other = |(name, uri): &(String, String)| declared(name) == Some(prefix) && uri != standing(prefix);
        if found.iter().any(is_other) {
            return None;
        }
    }
    if has_type && !found.iter().any(|(name, _)| name == "xmlns:xsi") {
        found.insert(0, ("xmlns:xsi".to_owned(), INSTANCE.to_owned()));
    }
    Some(found)
}

/// What the prefix `prefix` stands for in every copy that has it.
fn standing(prefix: &str) -> &'static str {
    if prefix == "bpmn" { MODEL } else { INSTANCE }
}

/// The text of `el`, when it is in one piece.
fn only_text(el: &El) -> Option<&str> {
    let mut texts = el.children.iter().filter_map(|node| match node {
        Node::Text(text) | Node::CData(text) if !text.trim_matches(BLANKS).is_empty() => Some(text.as_str()),
        _ => None,
    });
    texts.next().filter(|_| texts.next().is_none())
}
