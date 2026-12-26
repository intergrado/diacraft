//! Where each part of the entries of a reading stands, which root elements the entries name, and which elements the reading holds.

use std::collections::BTreeSet;

use diacraft_bpmn::model::{Drawing, NamedRoot, Of, Page, Part, Pool, Settings};

/// What the parts of an entry stand on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum On<'a> {
    Root,
    /// An element by its id, empty for one that has none.
    Element(&'a str),
    /// A resource by its name: a reading keeps no id of one.
    Resource(&'a str),
}

/// Every part of `drawing` with what it stands on. Those of its root elements are not among them.
pub(super) fn parts(drawing: &Drawing) -> Vec<(On<'_>, &Part)> {
    let mut found: Vec<(On<'_>, &Part)> = drawing.settings.parts.iter().map(|part| (On::Root, part)).collect();
    for resource in &drawing.resources {
        found.extend(resource.settings.parts.iter().map(|part| (On::Resource(&resource.name), part)));
    }
    for page in &drawing.pages {
        found.extend(page.settings.parts.iter().map(|part| (On::Element(of_page(page, part.of)), part)));
        for pool in &page.pools {
            found.extend(pool.settings.parts.iter().map(|part| (On::Element(of_pool(pool, part.of)), part)));
            for lane in &pool.lanes {
                found.extend(lane.settings.parts.iter().map(|part| (On::Element(&lane.label.id), part)));
            }
        }
        for node in &page.nodes {
            found.extend(node.settings.parts.iter().map(|part| (On::Element(&node.label.id), part)));
        }
        for link in &page.links {
            found.extend(link.settings.parts.iter().map(|part| (On::Element(&link.label.id), part)));
            if let Some(envelope) = &link.envelope {
                found.extend(envelope.settings.parts.iter().map(|part| (On::Element(&envelope.label.id), part)));
            }
        }
    }
    found
}

/// Every part of `drawing` with what it stands on, the root elements among them.
pub(super) fn every_part(drawing: &Drawing) -> Vec<(On<'_>, &Part)> {
    let mut found = parts(drawing);
    found.extend(drawing.roots.iter().flat_map(|root| root.settings.parts.iter().map(|part| (On::Element(&root.id), part))));
    found
}

/// The root elements that each entry of `drawing` names, with what the entry stands on. An entry of a page stands on its process.
pub(super) fn named(drawing: &Drawing) -> Vec<(On<'_>, &[NamedRoot])> {
    let mut found: Vec<(On<'_>, &Settings)> = vec![(On::Root, &drawing.settings)];
    found.extend(drawing.resources.iter().map(|resource| (On::Resource(&resource.name), &resource.settings)));
    for page in &drawing.pages {
        found.push((On::Element(&page.ids.process), &page.settings));
        for pool in &page.pools {
            found.push((On::Element(&pool.label.id), &pool.settings));
            found.extend(pool.lanes.iter().map(|lane| (On::Element(&lane.label.id), &lane.settings)));
        }
        found.extend(page.nodes.iter().map(|node| (On::Element(&node.label.id), &node.settings)));
        for link in &page.links {
            found.push((On::Element(&link.label.id), &link.settings));
            found.extend(link.envelope.iter().map(|envelope| (On::Element(&envelope.label.id), &envelope.settings)));
        }
    }
    let names = found.into_iter().filter(|(_, settings)| !settings.names.is_empty());
    names.map(|(on, settings)| (on, settings.names.as_slice())).collect()
}

/// The elements of `drawing` that have an id, whether they have settings or not, and its resources by name. Its root elements are not among them.
pub(super) fn held(drawing: &Drawing) -> BTreeSet<On<'_>> {
    let mut ids: Vec<&str> = drawing.model_ids.iter().map(|id| &**id).collect();
    for page in &drawing.pages {
        ids.extend([&*page.ids.diagram, &*page.ids.collaboration, &*page.ids.process]);
        for pool in &page.pools {
            ids.extend([&*pool.label.id, &*pool.process]);
            ids.extend(pool.lanes.iter().map(|lane| &*lane.label.id));
        }
        ids.extend(page.nodes.iter().map(|node| &*node.label.id));
        for link in &page.links {
            ids.push(&link.label.id);
            ids.extend(link.envelope.iter().map(|envelope| &*envelope.label.id));
        }
    }
    let elements = ids.into_iter().filter(|id| !id.is_empty()).map(On::Element);
    elements.chain(drawing.resources.iter().map(|resource| On::Resource(&resource.name))).collect()
}

/// The id of the element that the part `of` a page's settings stands on, or stands in.
fn of_page(page: &Page, of: Of) -> &str {
    match of {
        Of::Diagram | Of::Plane => &page.ids.diagram,
        Of::Collaboration => &page.ids.collaboration,
        _ => &page.ids.process,
    }
}

/// The same for a pool's: the participant, or the pool's process.
fn of_pool(pool: &Pool, of: Of) -> &str {
    match of {
        Of::Process | Of::Lanes => &pool.process,
        _ => &pool.label.id,
    }
}
