//! Where the closed references of the details lead: one table from the ids that the elements had in the opened file to the elements of the new one.

mod fits;

use std::collections::HashMap;

use fits::Fits;

use crate::schema::Kind;
use crate::write::model::{Key, Text};

/// The name under which the table has every element once more, for a reference that asks for no kind.
const ANY: &str = "";

/// Whose entry a detail stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Entry {
    /// That of a shape, a page, a resource or the whole drawing.
    Holder(Key),
    /// That of a root element, by its place in the file to write.
    Root(usize),
}

/// Where an element is looked for. A process goes by its number among the elements of the file, and `None` stands for the whole file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Scope {
    /// Among the details of one entry.
    Entry(Entry),
    /// The one element that the drawing gives for this key.
    Own(Key),
    /// Among what the drawing gives.
    Drawn(Option<usize>),
    /// Among the details of all entries but those of the root elements.
    Details(Option<usize>),
}

/// An element that a reference may lead to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Target {
    /// Its id in the new file.
    pub(super) id: Text,
    /// Its number among the elements in the details. `None` for one that the writer makes, which is there whatever becomes of a detail.
    pub(super) inner: Option<usize>,
}

/// A reference, as the table is asked for it.
pub(super) struct Asked<'q> {
    /// The id that it says, which is one of the opened file.
    pub(super) id: &'q str,
    pub(super) kind: Kind,
    /// Whether the holder of the reference got a new id itself, as a copy does.
    pub(super) is_new: bool,
    /// The scopes to ask, each with the number of its place: the first place with an element that fits decides.
    pub(super) places: &'q [(u8, Scope)],
}

/// The table.
#[derive(Default)]
pub(super) struct References<'a> {
    targets: Vec<Target>,
    /// What fits by the scope, the local name of the element and the id that it had.
    fits: HashMap<(Scope, &'a str, &'a str), Fits>,
    /// How many steps the table took.
    pub(super) steps: u64,
}

impl<'a> References<'a> {
    /// Adds the element `target`, called `name`, which had the id `old`. `is_new` says that it has another now.
    pub(super) fn add(&mut self, (name, old): (&'a str, &'a str), target: Target, is_new: bool, scopes: &[Scope]) {
        let one = Some((1, self.targets.len()));
        let one = if is_new { Fits { kept: None, new: one } } else { Fits { kept: one, new: None } };
        self.targets.push(target);
        for scope in scopes {
            for name in [name, ANY] {
                self.steps = self.steps.saturating_add(1);
                self.fits.entry((*scope, name, old)).or_default().add(one);
            }
        }
    }

    /// The element that `asked` leads to. `None` when none fits, or when several do and none of them more than the others.
    pub(super) fn find(&mut self, asked: &Asked<'_>) -> Option<&Target> {
        let names: &[&str] = if asked.kind == Kind::Any { &[ANY] } else { asked.kind.names() };
        for place in asked.places.chunk_by(|(one, _), (other, _)| one == other) {
            let mut fits = Fits::default();
            for (_, scope) in place {
                for name in names {
                    self.steps = self.steps.saturating_add(1);
                    if let Some(more) = self.fits.get(&(*scope, *name, asked.id)) {
                        fits.add(*more);
                    }
                }
            }
            if fits.kept.is_some() || fits.new.is_some() {
                return self.targets.get(fits.choose(asked.is_new)?);
            }
        }
        None
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/details/references/tests.rs"]
mod tests;
