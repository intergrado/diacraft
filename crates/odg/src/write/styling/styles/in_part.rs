//! Whether the part holds the style a save is about to write under the name the file gave it: an automatic style that markup kept as it was names is written whole with the document's own data
//! (`model/document.rs`), before the shapes are.

use diacraft_container::xml::{self, El, Node};
use diacraft_doc::RawElement;
use diacraft_sheetxml::passthrough::to_tree;

use crate::write::WriteError;
use crate::write::elements::shapes::Editor;
use crate::write::markup::kept::declared_by;
use crate::write::markup::scan::Fam;

/// What a part holds under the name a style is about to be written with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write) enum InPart {
    /// No style of the family and name.
    No,
    /// The same style: it is named, and not written again.
    Same,
    /// A style that says something else: the one made takes another name.
    Other,
}

impl Editor<'_, '_> {
    /// What the part made for a drawing with no file holds of `family` under `name`, beside `made`, the style as it would be written. A save into a file has the file's styles, which its own
    /// rules answer for.
    pub(in crate::write) fn in_part(&mut self, family: Fam, name: &str, made: &str) -> Result<InPart, WriteError> {
        if !self.work.model_path {
            return Ok(InPart::No);
        }
        self.beside(family, name, Some(made), |held, made| made.is_some_and(|made| same(held, made)))
    }

    /// The place of the automatic style of `family` called `name` that says what `kept` does, a style of the file with the names that the part has for the ones it names. A style that this save has
    /// written or changed is none: what the part held under its name is not what the file it makes will hold.
    pub(in crate::write) fn style_that_says(&mut self, family: Fam, name: &str, kept: &RawElement) -> Result<Option<usize>, WriteError> {
        let Some(book) = &self.book else { return Ok(None) };
        self.work.charge_steps(book.written.len())?;
        if book.is_written(name, family) {
            return Ok(None);
        }
        let mut kept = to_tree(kept);
        leave_declarations(&mut kept);
        for at in book.places(name, family) {
            let Some(held) = book.defs.get(at).and_then(|def| self.bytes.get(def.open.0..def.end)) else { continue };
            self.work.charge_copy(held.len(), self.limits)?;
            let Ok(mut held) = xml::parse(held) else { continue };
            leave_declarations(&mut held);
            if same(&held, &kept) {
                return Ok(Some(at));
            }
        }
        Ok(None)
    }

    /// What the part holds of the paragraph style `name` that a shape of the file names for its text, beside `made`, which says what the paragraph row of the shape does (`None` for a style that
    /// says nothing). It is the same style while it has the same parent and puts the words at the same side: that is what a reader takes of it, and the paragraphs say the rest of themselves.
    pub(in crate::write) fn text_style_in_file(&mut self, name: &str, made: Option<&str>) -> Result<InPart, WriteError> {
        let written = self.book.as_ref().is_some_and(|book| book.is_written(name, Fam::Paragraph));
        let found = self.beside(Fam::Paragraph, name, made, |held, made| made.map_or((None, "start"), of_words) == of_words(held))?;
        Ok(if written && found == InPart::Same { InPart::Other } else { found })
    }

    /// [`Editor::in_part`] of the paragraph properties alone of the paragraph style `name`, which is all that a shape says of the style its `draw:text-style-name` names (`None` for a style
    /// that says nothing): the text properties are its paragraphs' to say.
    pub(in crate::write) fn paragraph_in_part(&mut self, name: &str, made: Option<&str>) -> Result<InPart, WriteError> {
        let properties = |style: &El| {
            let is_properties = |node: &&Node| matches!(node, Node::El(el) if el.name.ends_with(":paragraph-properties"));
            said(style).into_iter().find(is_properties).cloned()
        };
        self.beside(Fam::Paragraph, name, made, |held, made| match (properties(held), made.and_then(properties)) {
            (Some(Node::El(held)), Some(Node::El(made))) => same(&held, &made),
            (held, made) => held.is_none() && made.is_none(),
        })
    }

    /// Whether the part made for a drawing with no file holds an automatic style of `family` called `name`.
    pub(in crate::write) fn holds_style(&self, family: Fam, name: &str) -> bool {
        self.work.model_path && self.book.as_ref().is_some_and(|book| book.find_def(name, family).is_some())
    }

    /// Compares the style the part holds with `made`, both charged before they are read.
    fn beside(&mut self, family: Fam, name: &str, made: Option<&str>, is_same: impl Fn(&El, Option<&El>) -> bool) -> Result<InPart, WriteError> {
        let held = self.book.as_ref().and_then(|book| book.find_def(name, family).and_then(|at| book.defs.get(at)));
        let Some(held) = held.and_then(|def| self.bytes.get(def.open.0..def.end)) else { return Ok(InPart::No) };
        self.work.charge_copy(held.len().saturating_add(made.map_or(0, str::len)), self.limits)?;
        let made = made.map(|made| xml::parse(made.as_bytes())).transpose();
        let same = match (xml::parse(held), made) {
            (Ok(held), Ok(made)) => is_same(&held, made.as_ref()),
            _ => false,
        };
        Ok(if same { InPart::Same } else { InPart::Other })
    }
}

/// The parent of a paragraph style, and the side at which it puts the words.
fn of_words(style: &El) -> (Option<&str>, &str) {
    fn value<'e>(el: &'e El, local: &str) -> Option<&'e str> {
        el.attrs.iter().find(|(name, _)| name.split_once(':').is_some_and(|(_, own)| own == local)).map(|(_, value)| value.as_str())
    }
    let properties = style.elements().find(|el| el.name.ends_with(":paragraph-properties"));
    let side = match properties.and_then(|el| value(el, "text-align")) {
        None | Some("left") => "start",
        Some("right") => "end",
        Some(side) => side,
    };
    (value(style, "parent-style-name"), side)
}

/// Takes the declarations off `style`: a style that is written again has those that its place needs.
fn leave_declarations(style: &mut El) {
    style.attrs.retain(|(name, _)| declared_by(name).is_none());
}

/// The children of `el` that say something: no white space, no comment, and no element without an attribute or a child.
fn said(el: &El) -> Vec<&Node> {
    let says = |node: &&Node| match node {
        Node::El(child) => !child.attrs.is_empty() || !child.children.is_empty(),
        Node::Text(text) | Node::CData(text) => !text.trim().is_empty(),
        Node::Comment(_) | Node::Pi { .. } => false,
    };
    el.children.iter().filter(says).collect()
}

/// Whether two styles say the same: the same elements in the same order, each with the same attributes, in whatever order they are written.
fn same(a: &El, b: &El) -> bool {
    let sorted = |el: &El| {
        let mut attrs = el.attrs.clone();
        attrs.sort_unstable();
        attrs
    };
    let mut pairs = vec![(a, b)];
    while let Some((a, b)) = pairs.pop() {
        let (inside_a, inside_b) = (said(a), said(b));
        if a.name != b.name || inside_a.len() != inside_b.len() || sorted(a) != sorted(b) {
            return false;
        }
        for nodes in inside_a.into_iter().zip(inside_b) {
            match nodes {
                (Node::El(a), Node::El(b)) => pairs.push((a, b)),
                (Node::Text(a) | Node::CData(a), Node::Text(b) | Node::CData(b)) if a == b => {}
                _ => return false,
            }
        }
    }
    true
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/styles/in_part/tests.rs"]
mod tests;
