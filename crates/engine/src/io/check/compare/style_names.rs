//! The name that a shape has for the paragraph style of its text.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Kept, RawElement, RawNode};

use super::super::kept;
use super::super::meter::Meter;
use super::{Compare, node_cost};

/// The attribute of a shape that names the paragraph style of its text.
const NAMED_BY: &str = "draw:text-style-name";

/// The paragraph styles of a drawing, as its shapes name them.
#[derive(Default)]
pub(super) struct ParagraphStyles<'d> {
    /// The names of the common ones (`office:styles`).
    common: HashSet<&'d str>,
    /// What no cell reads of an automatic one, by whether it is of `styles.xml` and its name.
    automatic: HashMap<(bool, &'d str), &'d RawElement>,
}

impl<'d> ParagraphStyles<'d> {
    /// Those of `doc`: its style sheets that came from one, and those it holds whole. A step for each style.
    fn of(doc: &'d Document, meter: &Meter) -> ParagraphStyles<'d> {
        let held = doc.ext.get().map_or(&[][..], |ext| &ext.odf.styles);
        let mut styles = ParagraphStyles::default();
        if !meter.charge(doc.styles.len().saturating_add(held.len())) {
            return styles;
        }
        let sheets = doc.styles.iter().filter_map(|style| style.ext.get()).map(|ext| &ext.odf);
        styles.common.extend(sheets.filter(|odf| odf.family.as_deref() == Some("paragraph")).filter_map(|odf| odf.name.as_deref()));
        for style in held {
            match &*style.family {
                "common:paragraph" => drop(styles.common.insert(&style.name)),
                "auto:paragraph" => drop(styles.automatic.insert((false, &style.name), &style.element)),
                "auto-styles:paragraph" => drop(styles.automatic.insert((true, &style.name), &style.element)),
                _ => {}
            }
        }
        styles
    }
}

impl Compare<'_, '_> {
    /// Whether the markup that a shape kept is in the file: `before` of the drawing's shape and `after` of the file's, `in_styles` says for each whether the shape is of a master page.
    ///
    /// **The name of an automatic style is no content, and what the style says is**: nobody sees the name, and the model writer gives a shape a style of its own where the shapes that shared
    /// one need different ones (it writes what the paragraphs of a shape say into that style). The cells and the style sheet that the shape has of its style are compared as every other, and here
    /// what no cell reads of it. The name of a common style is a person's, and is asked for.
    pub(super) fn markup_kept(&self, before: (&Kept, bool), after: (&Kept, bool)) -> bool {
        if self.kept_kept(before.0, after.0) {
            return true;
        }
        let (Some(was), Some(now)) = (before.0.raw.get(NAMED_BY), after.0.raw.get(NAMED_BY)) else { return false };
        if !self.model_file || was == now || !kept::kept_kept_except(before.0, after.0, &self.meter, |name| name == NAMED_BY) {
            return false;
        }
        let (of_drawing, of_file) =
            self.paragraph_styles.get_or_init(|| (ParagraphStyles::of(self.before, &self.meter), ParagraphStyles::of(self.after, &self.meter)));
        !of_drawing.common.contains(was)
            && !of_file.common.contains(now)
            && match (of_drawing.automatic.get(&(before.1, was)), of_file.automatic.get(&(after.1, now))) {
                (None, _) => true,
                (Some(_), None) => false,
                (Some(said), Some(says)) => !self.meter.charge(cost(said, says)) || is_said(said, says),
            }
    }
}

/// What [`is_said`] walks at the most: each attribute of the one looked for among those of the other, and each child of the one walked beside each child of the other.
fn cost(said: &RawElement, says: &RawElement) -> usize {
    let whole = |element: &RawElement| element.children.iter().map(node_cost).fold(0usize, usize::saturating_add);
    let beside = |one: &RawElement, other: &RawElement| whole(one).saturating_mul(other.children.len());
    said.attrs.len().saturating_mul(says.attrs.len()).saturating_add(beside(said, says)).saturating_add(beside(says, said)).saturating_add(1)
}

/// Whether `says` holds what `said` does, but for the name of the style. A namespace is declared by the root of a file or by the element that needs it, which says nothing of the style.
fn is_said(said: &RawElement, says: &RawElement) -> bool {
    said.attrs.iter().all(|(name, value)| name == "style:name" || declares(name) || says.attrs.get(name) == Some(value))
        && said.children.iter().all(|child| says.children.iter().any(|held| is_same(child, held)))
}

/// Whether the two nodes are the same but for the namespaces that their elements declare: one walk through both, side by side.
pub(super) fn is_same(one: &RawNode, other: &RawNode) -> bool {
    let (RawNode::Element(one), RawNode::Element(other)) = (one, other) else { return one == other };
    let of_one = one.attrs.iter().filter(|(name, _)| !declares(name));
    let of_other = other.attrs.iter().filter(|(name, _)| !declares(name));
    one.name == other.name
        && of_one.eq(of_other)
        && one.children.len() == other.children.len()
        && one.children.iter().zip(&other.children).all(|(one, other)| is_same(one, other))
}

/// Whether the attribute `name` declares a namespace.
pub(super) fn declares(name: &str) -> bool {
    name == "xmlns" || name.starts_with("xmlns:")
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/style_names/tests.rs"]
mod tests;
