//! The last chapter: the resources of the drawing and the activities that name each.

use std::collections::{HashMap, HashSet};

use diacraft_report::{Anchor, Cell, Run};

use super::content::Telling;
use super::draft::{Draft, cell, listed, table_of};
use super::options::Kinds;
use super::page_read::PageRead;
use super::roles::{ROLES, names};
use super::tree::is_among;
use super::words::Label;
use crate::draw::Problem;
use crate::solutions::process::resources::{Kind, List};

/// The activities among the kinds.
const ACTIVITIES: Kinds = Kinds { activities: true, gateways: false, events: false, data: false };

/// A resource of the drawing.
struct Resource {
    name: String,
    /// `None` for a name that an activity holds and the drawing's list lacks.
    kind: Option<Label>,
    /// The activities that name it, in the order of the pages and of their flow.
    activities: Vec<Run>,
}

/// Tells the resources. `pages` are all pages of the drawing that could be read, those that are not told too: a resource is used wherever an activity names it.
///
/// Gives how many are told; there is no chapter for none.
pub(super) fn tell(telling: &Telling<'_, '_>, pages: &[&PageRead<'_>], draft: &mut Draft) -> Result<usize, Problem> {
    let mut resources = resources_of(telling, pages);
    if !telling.choices.unused_resources {
        resources.retain(|resource| !resource.activities.is_empty());
    }
    if resources.is_empty() {
        return Ok(0);
    }
    let words = telling.words;
    let told = resources.len();
    draft.chapter(1, words.of(Label::Resources), Anchor::new("resources", &[]))?;
    let row = |resource: Resource| -> Vec<Cell> {
        vec![cell(&resource.name), cell(resource.kind.map_or("", |kind| words.of(kind))), listed(resource.activities)]
    };
    let header = [Label::Name, Label::Kind, Label::Activities].map(|label| words.of(label));
    draft.table(table_of(&[2, 1, 4], &header, resources.into_iter().map(row).collect()))?;
    Ok(told)
}

/// The resources of the drawing's list in its order, then the names that activities hold and the list lacks.
fn resources_of(telling: &Telling<'_, '_>, pages: &[&PageRead<'_>]) -> Vec<Resource> {
    let mut resources: Vec<Resource> = Vec::new();
    let mut place_of: HashMap<String, usize> = HashMap::new();
    for entry in List::read(telling.reader.doc()).items {
        place_of.entry(entry.name.to_lowercase()).or_insert(resources.len());
        let kind = if entry.kind == Kind::Entity { Label::Entity } else { Label::Role };
        resources.push(Resource { name: entry.name, kind: Some(kind), activities: Vec::new() });
    }
    for page in pages {
        for element in page.graph.in_flow_order() {
            let Some(of) = page.graph.elements.get(element).filter(|of| is_among(ACTIVITIES, of.kind) && !page.is_hidden(of.shape)) else {
                continue;
            };
            let Some(sheet) = page.sheet(of.shape) else { continue };
            let mut known = HashSet::new();
            for name in ROLES.iter().flat_map(|(row, _)| names(telling.reader, &sheet, row)) {
                let key = name.to_lowercase();
                if !known.insert(key.clone()) {
                    continue;
                }
                let place = *place_of.entry(key).or_insert(resources.len());
                if place == resources.len() {
                    resources.push(Resource { name, kind: None, activities: Vec::new() });
                }
                if let Some(resource) = resources.get_mut(place) {
                    resource.activities.push(page.named_element(telling.words, element));
                }
            }
        }
    }
    resources
}
