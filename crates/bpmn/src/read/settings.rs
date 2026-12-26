//! What another program keeps on an element of the file: its attributes in other namespaces, and the elements of other namespaces that stand in its extension element.
//!
//! **Each number is tested before anything is copied**, and the copy is charged to the memory of the read. A copy stands alone: it carries what it needs of the declarations round it.

use diacraft_container::xml::{El, Node};

use super::Reader;
use crate::error::Error;
use crate::kept::{Needs, Once, attribute_bytes, node_bytes};
use crate::limits::KEEP_LIMITS;
use crate::model::{Measure, Of, Part, measure};
use crate::names::{Colored, Holder, declared, holds_settings, is_foreign};
use crate::raw::Raw;

/// What is found on one element.
#[derive(Default)]
struct Found<'a> {
    attributes: Vec<(String, String)>,
    content: Vec<Node>,
    /// The namespaces of the settings that are kept.
    spaces: Once<'a>,
    /// Whether there is any setting, kept or too large.
    is_any: bool,
}

impl<'a> Reader<'a> {
    /// The settings and the technical details on `el`, a part `of` what holds it: the element called `holder`. Its declarations are in scope. → their place among what is kept, `None` when there
    /// are none to keep. Those of a data object that nothing in the drawing stands for are in the detail that the whole of it is.
    pub(super) fn kept(&mut self, el: &'a El, of: Of, holder: &'a str) -> Result<Option<usize>, Error> {
        if self.is_hidden_object(el) {
            return Ok(None);
        }
        let settings = self.settings(el, of)?;
        let details = self.details(el, of, holder)?;
        Ok(self.raw.kept.keep(el, of, settings, details))
    }

    /// The settings on `el`, a part `of` what holds it, with their namespaces. `None` when there are none.
    pub(super) fn settings(&mut self, el: &'a El, of: Of) -> Result<Option<(Part, Once<'a>)>, Error> {
        if !self.raw.kept.is_asked() {
            return Ok(None);
        }
        let space = self.names.space(el);
        let mut found = Found::default();
        self.kept_attributes(el, Colored::of(space, el.local()), &mut found)?;
        self.extensions(el, |reader, at, extension| {
            if holds_settings((space, el.local()), (at, extension.local())) { reader.kept_content(extension, &mut found) } else { Ok(()) }
        })?;
        let Found { attributes, content, spaces, is_any } = found;
        Ok(is_any.then(|| (Part { attributes, content, ..Part::new(of) }, spaces)))
    }

    /// Keeps the settings and the details on `el`, a part `of` the node at `at`, with that node.
    pub(super) fn keep_in_node(&mut self, el: &'a El, at: usize, of: Of) -> Result<(), Error> {
        let place = self.kept(el, of, self.id_of(at))?;
        self.put_in_node(at, place);
        Ok(())
    }

    /// Keeps the settings on `el`, the lane set of the sub-process at `at`, with that node. No drawing shows its lanes, so its details are none of the node's.
    pub(super) fn keep_lanes(&mut self, el: &'a El, at: usize) -> Result<(), Error> {
        let settings = self.settings(el, Of::Lanes)?;
        let place = self.raw.kept.keep(el, Of::Lanes, settings, Vec::new());
        self.put_in_node(at, place);
        Ok(())
    }

    /// Puts what is kept at `place` among what the node at `at` holds.
    fn put_in_node(&mut self, at: usize, place: Option<usize>) {
        let Raw { nodes, kept, .. } = &mut self.raw;
        if let Some(node) = nodes.get_mut(at) {
            kept.put(&mut node.settings, place);
        }
    }

    /// Keeps the settings and the details on `el`, which has the id `id` and is no shape itself, for the shapes that stand for it.
    pub(super) fn keep_behind(&mut self, el: &'a El, id: &'a str) -> Result<(), Error> {
        let place = self.kept(el, Of::Behind, id)?;
        // An id that an element before it has names that one.
        if let Some(place) = place.filter(|_| !id.is_empty() && !self.repeated.contains(id)) {
            self.raw.behind.insert(id, place);
        }
        Ok(())
    }

    /// Adds the attributes of other programs on `el`, which may have the colors of `on`.
    fn kept_attributes(&mut self, el: &'a El, on: Colored, found: &mut Found<'a>) -> Result<(), Error> {
        let mut needs = Needs::default();
        let mut taken: Vec<(&'a str, &'a str)> = Vec::new();
        for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
            let Some((space, local)) = self.names.expand(name, true).filter(|(space, _)| !space.is_empty()) else { continue };
            if !is_foreign(space, Holder::Attribute { on, name: local, value }) {
                continue;
            }
            found.is_any = true;
            if self.raw.kept.admits(space, || Measure::of_attribute(name, value, &KEEP_LIMITS)) {
                needs.attribute(name, value, &mut self.names);
                taken.push((name.as_str(), value.as_str()));
                found.spaces.add(space);
            }
        }
        let bytes = taken.iter().fold(needs.bytes(), |sum, (name, value)| attribute_bytes(name, value).saturating_add(sum));
        self.raw.kept.charge(bytes)?;
        found.attributes = needs.declarations();
        found.attributes.extend(taken.into_iter().map(|(name, value)| (name.to_owned(), value.to_owned())));
        Ok(())
    }

    /// Adds the elements of other programs that stand in `extension`, and the comments beside them when there is such an element. The declarations of `extension` are in scope.
    fn kept_content(&mut self, extension: &'a El, found: &mut Found<'a>) -> Result<(), Error> {
        let mut taken: Vec<&'a Node> = Vec::new();
        let mut has_element = false;
        for node in &extension.children {
            match node {
                Node::El(el) => {
                    let space = self.space_inside(el);
                    if is_foreign(space, Holder::Element) && !self.raw.kept.simulation.is_at_its_place(el) {
                        found.is_any = true;
                        if self.raw.kept.admits(space, || measure(node, &KEEP_LIMITS)) {
                            taken.push(node);
                            has_element = true;
                            found.spaces.add(space);
                        }
                    }
                }
                Node::Comment(_) => taken.push(node),
                // A text is no setting, and is told of when the drawing is done.
                Node::Text(_) | Node::CData(_) | Node::Pi { .. } => {}
            }
        }
        for node in taken.into_iter().filter(|_| has_element) {
            if let Node::El(el) = node {
                let copy = self.standing_alone(el, node)?;
                found.content.push(copy);
            } else if measure(node, &KEEP_LIMITS).is_ok_and(|size| self.raw.kept.takes(size)) {
                self.raw.kept.charge(node_bytes(node))?;
                found.content.push(node.clone());
            }
        }
        Ok(())
    }

    /// The namespace of `el`, whose declarations are not in scope yet. An empty one is none.
    pub(super) fn space_inside(&mut self, el: &'a El) -> &'a str {
        self.names.enter(el);
        let space = self.names.expand(&el.name, false).map_or("", |(space, _)| space);
        self.names.leave(el);
        space
    }

    /// A copy of `node`, the element `el`, with every declaration from further out that it needs before its own attributes.
    fn standing_alone(&mut self, el: &'a El, node: &'a Node) -> Result<Node, Error> {
        let mut needs = Needs::default();
        needs.element(el, &mut self.names);
        self.raw.kept.charge(node_bytes(node).saturating_add(needs.bytes()))?;
        Ok(Node::El(needs.copy_of(el)))
    }
}
