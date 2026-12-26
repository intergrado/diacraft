//! The automatic styles that markup kept as it was names. Such markup is written again as it is, and what a shape, a paragraph or a run of the model says of a style it names goes with that shape
//! alone, which may be edited or gone by then: a style that kept markup names is held whole (`StyleSet::hold_unused`), whatever else names it.

use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use diacraft_container::xml::El;

use crate::read::styling::styles::Family;
use crate::read::values::names::{Names, Ns, ns_of_uri};

/// The styles named by the kept markup of the part being read, each by its family and a hash of its name (two names of one hash hold one style more than the markup needs, and lose none).
#[derive(Debug, Default)]
pub(crate) struct StyleNames {
    here: HashSet<(Family, u64)>,
    masters: HashSet<(Family, u64)>,
}

impl StyleNames {
    /// Notes the styles that `el`, markup kept as it is, names, itself and everything in it. A prefix stands for what it does where `el` stands: one that an element inside binds anew is not
    /// looked at. Gives how many styles are noted that were not.
    pub(crate) fn note(&mut self, names: &Names<'_>, el: &El) -> usize {
        let before = self.here.len();
        let mut stack = vec![el];
        while let Some(here) = stack.pop() {
            self.here.extend(named_by(names, here).map(|(family, name)| (family, hash(name))));
            stack.extend(here.elements());
        }
        self.here.len().saturating_sub(before)
    }

    /// Notes the paragraph style `name`, which a shape names for its text and which the shape's rows do not say alone. Gives whether it was not noted yet.
    pub(crate) fn note_paragraph(&mut self, name: &str) -> bool {
        self.here.insert((Family::Paragraph, hash(name)))
    }

    /// The master pages of a flat drawing are read, and its pages come next: the two are written in different parts of a package.
    pub(crate) fn masters_read(&mut self) {
        self.masters.extend(self.here.drain());
    }

    /// Whether kept markup names the style `name` of `family`: that of the part itself, and that of the master pages of a flat drawing.
    pub(crate) fn names(&self, family: Family, name: &str) -> (bool, bool) {
        let key = (family, hash(name));
        (self.here.contains(&key), self.masters.contains(&key))
    }

    /// The part is read.
    pub(crate) fn clear(&mut self) {
        self.here.clear();
        self.masters.clear();
    }
}

/// The styles that the attributes of `el` name, each with its family. A prefix stands for what `names` says.
pub(crate) fn named_by<'e>(names: &'e Names<'_>, el: &'e El) -> impl Iterator<Item = (Family, &'e str)> {
    el.attrs.iter().filter(|(name, _)| name.ends_with("style-name")).filter_map(move |(name, value)| {
        let (_, local) = name.split_once(':')?;
        let ns = names.uri_of(name).map_or(Ns::None, ns_of_uri);
        Some((family(names.element(el), (ns, local))?, value.as_str()))
    })
}

fn hash(name: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}

/// The family of the style that the attribute `attr` of the element `el` names, each a namespace and a local name: `None` for an attribute that names none of the three families.
fn family((el_ns, el): (Ns, &str), (ns, attr): (Ns, &str)) -> Option<Family> {
    match (ns, attr) {
        (Ns::Draw, "style-name") => Some(Family::Graphic),
        (Ns::Draw, "text-style-name") => Some(Family::Paragraph),
        (Ns::Text, "style-name") if el_ns == Ns::Text && matches!(el, "p" | "h") => Some(Family::Paragraph),
        // (A `text:style-name` of a list or a section names a style of another family, which none of the text family has the name of.)
        (Ns::Text, "style-name" | "visited-style-name") | (Ns::Style, "style-name") => Some(Family::Text),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/kept/style_names/tests.rs"]
mod tests;
