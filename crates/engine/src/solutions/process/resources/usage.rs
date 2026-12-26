//! Which activities of a drawing name which resources.

use std::collections::HashMap;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, Page, ShapeList, ShapeRef, SheetRef};

use super::list::List;
use super::names::key;
use super::role::Role;
use super::roles::Roles;
use crate::draw::{Problem, Reader};
use crate::solutions::process::graph::ElementKind;

/// The most shapes of a drawing one command looks through.
const MAX_SHAPES_WALKED: usize = 2_000_000;

/// The activities of every page that have one of the four rows, in the order of the pages, background pages and the members of groups included.
pub(crate) struct Usage {
    pub(super) activities: Vec<(ShapeRef, Roles)>,
}

/// A list of shapes that is being walked, and the way to it.
type Level<'d> = (&'d ShapeList, Vec<u32>);

impl Usage {
    /// Refused, in words, for a drawing of more shapes than one command looks through.
    pub(crate) fn of(doc: &Document) -> Result<Usage, Problem> {
        Usage::within(doc, MAX_SHAPES_WALKED)
    }

    /// [`Usage::of`] with at most `most` shapes looked at.
    pub(super) fn within(doc: &Document, most: usize) -> Result<Usage, Problem> {
        let reader = Reader::new(doc);
        let mut usage = Usage { activities: Vec::new() };
        let mut left = most;
        doc.pages.iter().try_for_each(|page| usage.walk(&reader, page, &mut left))?;
        Ok(usage)
    }

    fn walk(&mut self, reader: &Reader<'_>, page: &Page, left: &mut usize) -> Result<(), Problem> {
        let mut levels: Vec<Level<'_>> = vec![(&page.shapes, Vec::new())];
        while let Some((shapes, way)) = levels.pop() {
            for (place, shape) in shapes.iter().enumerate().filter(|(_, shape)| !shape.del) {
                *left = left.checked_sub(1).ok_or_else(|| Problem::failed("The drawing has too many shapes to look through for its resources."))?;
                let Ok(place) = u32::try_from(place) else { break };
                let mut path = way.clone();
                path.push(place);
                if path.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                    levels.push((&shape.children, path.clone()));
                }
                let at = ShapeRef { owner: Owner::Page(page.id), path };
                let sheet = SheetRef::Shape(at.clone());
                let roles = Roles::read(reader, &sheet);
                if roles.has_rows() && ElementKind::of(reader, &sheet).is_some_and(ElementKind::is_activity) {
                    self.activities.push((at, roles));
                }
            }
        }
        Ok(())
    }

    /// The activities whose rows say other things in `doc` than here, each with those rows alone and what they said.
    pub(super) fn moved(&self, doc: &Document) -> Vec<(ShapeRef, Roles)> {
        let reader = Reader::new(doc);
        let moved = self.activities.iter().filter_map(|(at, was)| {
            let now = Roles::read(&reader, &SheetRef::Shape(at.clone()));
            let back = was.changed(|role, value| value.filter(|value| now.value(role) != Some(*value)).map(str::to_owned));
            back.has_rows().then(|| (at.clone(), back))
        });
        moved.collect()
    }

    /// How many activities name each resource, by what its name is known by ([`key`]). An activity counts once, whatever its roles.
    fn counts(&self) -> HashMap<String, usize> {
        let mut counts = HashMap::new();
        for name in self.activities.iter().flat_map(|(_, roles)| roles.keys()) {
            let count: &mut usize = counts.entry(name).or_default();
            *count = count.saturating_add(1);
        }
        counts
    }

    /// How many activities name the resource called `name`.
    pub(super) fn count(&self, name: &str) -> usize {
        let wanted = key(name);
        self.activities.iter().filter(|(_, roles)| roles.keys().contains(&wanted)).count()
    }

    /// How many activities name each resource of `list`, in its order, and then the names that activities show and `list` lacks, as the first of them spells each, with how many name it.
    pub(crate) fn told(&self, list: &List) -> (Vec<usize>, Vec<(String, usize)>) {
        let mut counts = self.counts();
        let used = list.items.iter().map(|resource| counts.remove(&key(&resource.name)).unwrap_or(0)).collect();
        let shown = self.activities.iter().flat_map(|(_, roles)| Role::ALL.into_iter().flat_map(move |role| roles.names(role)));
        // A count that was told is gone, so each name comes once.
        let unlisted = shown.filter_map(|name| Some((name.to_owned(), counts.remove(&key(name))?))).collect();
        (used, unlisted)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/resources/usage/tests.rs"]
mod tests;
