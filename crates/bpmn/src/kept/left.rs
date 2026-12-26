//! What the open says of what other programs keep in the file, and of the technical details, once the drawing is made.

use std::collections::HashSet;

use diacraft_container::xml::{El, Node};

use super::{Kept, Once};
use crate::model::{Drawing, Piece, pieces};
use crate::names::{Colored, Holder, Names, Space, XML, declared, holds_settings, is_extension, is_foreign};
use crate::notes::{class, space_case};

/// The case of text that stands directly in an extension element, which has no namespace.
pub(super) const TEXT: &str = "text";

/// What is round an element that the walk looks at.
#[derive(Clone, Copy)]
enum Round<'a> {
    /// The element called `local` in `space`, and whether all that other programs have on it is told of already.
    Element { space: Space, local: &'a str, is_told: bool },
    /// An extension element whose elements are told of already.
    Told,
}

/// One walk of the file for what of other programs nothing holds, and for the ids of its own elements.
struct Walk<'k, 'a> {
    kept: &'k Kept<'a>,
    names: Names<'a>,
    /// The namespaces of what nothing holds.
    left: Once<'a>,
    /// Whether an extension element holds text.
    has_text: bool,
    ids: HashSet<&'a str>,
}

impl<'a> Walk<'_, 'a> {
    /// Looks at `el` and what is in it. The tree is no deeper than the XML reader's limit. Data of a simulation has words of its own, and a detail that something drawn holds whole is told
    /// of already, with the ids in it.
    fn element(&mut self, el: &'a El, round: Round<'a>) {
        if self.kept.simulation.is_data(el) || self.kept.whole.contains(&std::ptr::from_ref(el)) {
            return;
        }
        self.names.enter(el);
        let uri = self.names.expand(&el.name, false).map_or("", |(uri, _)| uri);
        let is_other = is_foreign(uri, Holder::Element);
        // One of the simulation's that is no data is kept nowhere, whatever stands beside it.
        let is_stray = self.kept.simulation.is_at_its_place(el);
        if is_other && (is_stray || !matches!(round, Round::Told)) {
            self.left.add(uri);
        }
        if !is_other || !matches!(round, Round::Told) {
            self.content(el, round);
        }
        self.names.leave(el);
    }

    /// Looks at the attributes of `el` and at what is in it.
    fn content(&mut self, el: &'a El, round: Round<'a>) {
        let (space, local) = (self.names.space(el), el.local());
        if matches!(space, Space::Model | Space::Diagram) {
            self.ids.extend(el.attr("id").map(str::trim).filter(|id| !id.is_empty()));
        }
        let is_told = self.kept.is_told(el);
        if !is_told {
            self.attributes(el, Colored::of(space, local));
        }
        let inner = match round {
            Round::Element { space: outer, local: name, is_told: true } if holds_settings((outer, name), (space, local)) => Round::Told,
            _ => Round::Element { space, local, is_told },
        };
        for child in &el.children {
            match child {
                Node::El(child) => self.element(child, inner),
                Node::Text(text) | Node::CData(text) => self.has_text |= is_extension(space, local) && !text.trim().is_empty(),
                Node::Comment(_) | Node::Pi { .. } => {}
            }
        }
    }

    /// Notes the namespaces of the attributes of other programs on `el`, which may have the colors of `on`.
    fn attributes(&mut self, el: &'a El, on: Colored) {
        for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
            let Some((uri, local)) = self.names.expand(name, true).filter(|(uri, _)| !uri.is_empty()) else { continue };
            if is_foreign(uri, Holder::Attribute { on, name: local, value }) {
                self.left.add(uri);
            }
        }
    }
}

/// Adds to the notes of `drawing` which programs have settings in the file, by their namespaces: those whose settings it holds, those with settings that it does not, and those with settings
/// that are too large. Then the ids in the settings it holds that name a part of the file whose id it does not keep. The technical details are counted besides.
pub(crate) fn tell(kept: &Kept<'_>, drawing: &mut Drawing) {
    kept.count(drawing);
    let Some(root) = kept.root.filter(|_| kept.has_settings) else { return };
    let mut walk = Walk { kept, names: Names::default(), left: Once::default(), has_text: false, ids: HashSet::new() };
    walk.element(root, Round::Element { space: Space::Foreign, local: "", is_told: false });
    let Walk { mut left, has_text, mut ids, .. } = walk;
    let mut held = Once::default();
    kept.taken().flat_map(|held| held.spaces.iter()).for_each(|space| held.add(space));
    for detail in kept.given() {
        detail.within.spaces.iter().for_each(|space| held.add(space));
        detail.within.strays.iter().for_each(|space| left.add(space));
        if let Some(id) = detail.value().filter(|_| detail.name == "id") {
            ids.remove(id);
        }
    }
    for (class, spaces) in [(class::SETTINGS_KEPT, &held), (class::EXTENSION_IGNORED, &left), (class::SETTINGS_TOO_LARGE, &kept.large)] {
        // What the prefix `xml` stands for is no program.
        spaces.iter().filter(|space| *space != XML).for_each(|space| drawing.notes.add(class, space_case(space)));
    }
    if has_text {
        drawing.notes.add(class::EXTENSION_IGNORED, TEXT);
    }
    take_out_kept(drawing, &mut ids);
    let mut named = Once::default();
    for part in kept.taken().map(|held| &held.part) {
        values(&part.attributes, &ids, &mut named);
        texts(&part.content, &ids, &mut named);
    }
    kept.given().for_each(|detail| detail.within.name(&ids, &mut named));
    named.iter().for_each(|id| drawing.notes.add(class::SETTINGS_NAMES, id));
}

/// Takes the ids that `drawing` keeps out of `ids`, those of the file.
fn take_out_kept(drawing: &Drawing, ids: &mut HashSet<&str>) {
    let mut keep = |id: &str| {
        ids.remove(id);
    };
    keep(&drawing.definitions_id);
    for page in &drawing.pages {
        [&page.ids.process, &page.ids.collaboration, &page.ids.diagram].into_iter().for_each(|id| keep(id));
        for pool in &page.pools {
            keep(&pool.process);
            keep(&pool.label.id);
            pool.lanes.iter().for_each(|lane| keep(&lane.label.id));
        }
        for node in &page.nodes {
            keep(&node.label.id);
            keep(&node.object);
        }
        for link in &page.links {
            keep(&link.label.id);
            link.envelope.iter().for_each(|envelope| keep(&envelope.label.id));
        }
    }
}

/// Adds each of `ids` that is a whole value of `attributes` to `named`.
pub(super) fn values<'a>(attributes: &[(String, String)], ids: &HashSet<&'a str>, named: &mut Once<'a>) {
    let values = attributes.iter().filter(|(name, _)| declared(name).is_none());
    values.filter_map(|(_, value)| ids.get(value.as_str()).copied()).for_each(|id| named.add(id));
}

/// Adds each of `ids` that is a whole value or a whole text in `nodes` to `named`. A setting is no deeper than its limit.
pub(super) fn texts<'a>(nodes: &[Node], ids: &HashSet<&'a str>, named: &mut Once<'a>) {
    for piece in pieces(nodes) {
        match piece {
            Piece::El(el) => {
                values(&el.attrs, ids, named);
                texts(&el.children, ids, named);
            }
            Piece::Text(text) => ids.get(&*text).copied().into_iter().for_each(|id| named.add(id)),
            Piece::Comment(_) | Piece::Pi(..) => {}
        }
    }
}
