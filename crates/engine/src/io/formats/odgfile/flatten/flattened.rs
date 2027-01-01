//! What the shapes an earlier save flattened are, to be given again: for each by its page's `ID` and its own, the shape of the model it was made from, the copy, what it holds that is not written, and what the copy was made under.

pub(super) mod theme_seen;

use super::{Context, Lost, Made};
use diacraft_doc::Shape;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use theme_seen::ThemeSeen;

/// What the shapes an earlier save flattened are, to be given again: for each by its page's `ID` and its own, the shape of the model it was made from, the
/// copy, what it holds that is not written, and what the copy was made under.
#[derive(Clone, Debug, Default)]
pub(crate) struct Flattened {
    pub(super) entries: BTreeMap<(u32, u32), Made>,
    /// The shapes flattened as members of groups, at any depth, by the page's `ID` and the shape's, with what each copy lost: one that is put at another place (a group taken apart, a shape
    /// removed from one) is flattened again, since the file holds it as that copy.
    pub(super) inside: BTreeMap<(u32, u32), Lost>,
    /// The groups with no members an earlier save wrote as plain shapes, by the page's `ID` and the shape's.
    pub(super) memberless: BTreeSet<(u32, u32)>,
    pub(super) context: Option<Context>,
    /// What the look of the shapes that follow the theme rested on when the file was read or last saved.
    pub(super) theme: Option<ThemeSeen>,
    /// The shapes of the pages that the last save held with the cells of their own styles ([`super::own_styles`]).
    pub(super) own_styles: Copies,
}

/// Copies of shapes of the top level, each by its page's `ID` and its own.
pub(super) type Copies = BTreeMap<(u32, u32), Arc<Shape>>;

impl Flattened {
    /// Nothing flattened yet: the file of the drawing `doc` was just read.
    pub(crate) fn of_a_file(doc: &diacraft_doc::Document) -> Flattened {
        Flattened { theme: Some(ThemeSeen::of(doc)), ..Flattened::default() }
    }

    /// The bits of what the shape's copy lost, if it was flattened.
    pub(crate) fn lost(&self, page: u32, shape: u32) -> Option<Lost> {
        self.entries.get(&(page, shape)).map(|m| m.lost)
    }

    /// What an earlier save said the shape's copy lost, as itself or as a member of a group.
    pub(super) fn said(&self, page: u32, shape: u32) -> Lost {
        self.lost(page, shape).or_else(|| self.inside.get(&(page, shape)).copied()).unwrap_or(0)
    }

    /// The groups with no members that the saves so far wrote as plain shapes, each by its page's `ID` and its own.
    pub(crate) fn memberless(&self) -> impl Iterator<Item = (u32, u32)> {
        self.memberless.iter().copied()
    }

    /// Whether an earlier save flattened the shape, as itself or as a member of a group.
    pub(in crate::io::formats::odgfile) fn was_flattened(&self, page: u32, shape: u32) -> bool {
        self.entries.contains_key(&(page, shape)) || self.inside.contains_key(&(page, shape))
    }

    /// The shapes of the model the copies were made from, which the engine holds beside the model.
    pub(crate) fn sources(&self) -> Vec<Arc<Shape>> {
        self.entries.values().map(|m| Arc::clone(&m.source)).collect()
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/flatten/flattened/probes.rs"]
mod probes;
