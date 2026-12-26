//! What of the elements that a simulation has values for is in the drawing.

use std::collections::HashSet;

use diacraft_bpsim::Key;
use diacraft_doc::{Document, SectionKey};

use crate::solutions::process::resources::MAX_NUMBER;

/// The rows of the document's sheet that a resource has start so, and go on with its number.
const RESOURCE_ROW: &str = "BpmnResource_";

/// The pages, the shapes and the resources of a drawing that some keys name.
pub(super) struct There {
    pages: HashSet<u32>,
    shapes: HashSet<(u32, u32)>,
    resources: HashSet<u32>,
}

impl There {
    /// Which of the elements that `asked` names are in `doc`. The shapes are walked once, those of a page that no key names left out.
    pub(super) fn of(doc: &Document, asked: impl Iterator<Item = Key>) -> There {
        let shape = |key| match key {
            Key::Shape { page, id } | Key::Role { page, id, .. } => Some((page, id)),
            Key::Page(_) | Key::Resource(_) => None,
        };
        let wanted: HashSet<(u32, u32)> = asked.filter_map(shape).collect();
        let on: HashSet<u32> = wanted.iter().map(|(page, _)| *page).collect();
        let pages = doc.pages.iter().filter(|page| on.contains(&page.id));
        let shapes = pages.flat_map(|page| page.shapes.walk().filter(|(shape, _)| !shape.del).map(move |(shape, _)| (page.id, shape.id)));
        There {
            shapes: shapes.filter(|shape| wanted.contains(shape)).collect(),
            pages: doc.pages.iter().map(|page| page.id).collect(),
            resources: resources(doc),
        }
    }

    /// Whether the element that `key` names is there.
    pub(super) fn has(&self, key: Key) -> bool {
        match key {
            Key::Shape { page, id } => self.shapes.contains(&(page, id)),
            Key::Page(page) => self.pages.contains(&page),
            Key::Resource(resource) => self.resources.contains(&resource),
            Key::Role { page, id, resource } => self.shapes.contains(&(page, id)) && self.resources.contains(&resource),
        }
    }
}

/// The numbers of the drawing's resources that are in use: each has a row of its number, listed or not.
fn resources(doc: &Document) -> HashSet<u32> {
    let rows = doc.sheet.section(&SectionKey::new("User", None)).filter(|section| !section.del);
    let numbers = rows.into_iter().flat_map(|section| section.rows.iter()).filter(|row| !row.del).filter_map(|row| {
        let number = row.name.as_deref()?.strip_prefix(RESOURCE_ROW)?;
        // A row and a key spell a number alike.
        match Key::read(&format!("r{number}"))? {
            Key::Resource(number) => Some(number),
            _ => None,
        }
    });
    numbers.filter(|number| (1..=MAX_NUMBER).contains(number)).collect()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/there/tests.rs"]
mod tests;
