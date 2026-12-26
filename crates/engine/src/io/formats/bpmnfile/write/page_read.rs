//! What one page of the drawing holds, read once and kept for the whole write: its process graph, its shapes, which of them the layers hide, and where each element stands in the file.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Page, Shape, ShapeList, ShapeRef};

use super::layers::Layers;
use super::stands::Stands;
use crate::draw::{Problem, Reader};
use crate::solutions::process::graph::{ElementKind, ProcessGraph};

/// One page of the drawing.
pub(super) struct PageRead<'d> {
    pub(super) on: &'d Page,
    pub(super) graph: ProcessGraph,
    /// Every shape of the page in drawing order, a group before its members. A deleted member of a group is none.
    pub(super) shapes: Vec<PageShape<'d>>,
    pub(super) stands: Stands,
    /// The place of each shape in [`PageRead::shapes`], by its `ID`. The first of an `ID` that a hostile page repeats counts.
    places: HashMap<u32, usize>,
    /// The shapes whose layers are all hidden, by their `ID`s.
    hidden: HashSet<u32>,
}

/// A shape of a page.
pub(super) struct PageShape<'d> {
    pub(super) at: ShapeRef,
    pub(super) shape: &'d Shape,
    /// The group that holds it, in [`PageRead::shapes`].
    pub(super) group: Option<usize>,
}

/// A list of shapes that is being walked, and the group it belongs to.
struct Level<'d> {
    list: &'d ShapeList,
    next: usize,
    group: Option<usize>,
}

impl<'d> PageRead<'d> {
    pub(super) fn read(reader: &Reader<'d>, on: &'d Page) -> Result<PageRead<'d>, Problem> {
        let graph = ProcessGraph::read(reader.doc(), on.id)?;
        let shapes = shapes_of(on);
        let mut places = HashMap::with_capacity(shapes.len());
        let mut hidden = HashSet::new();
        let mut layers = Layers::read(reader.doc(), on.id)?;
        for (place, held) in shapes.iter().enumerate() {
            let id = held.shape.id;
            if places.contains_key(&id) {
                continue;
            }
            places.insert(id, place);
            if layers.hide(reader, &held.at, held.shape)? {
                hidden.insert(id);
            }
        }
        let stands = Stands::of(&graph, |id| hidden.contains(&id));
        Ok(PageRead { on, graph, shapes, stands, places, hidden })
    }

    /// Whether the page holds an element, one on a hidden layer too.
    pub(super) fn holds_element(&self) -> bool {
        self.graph.elements.iter().any(|element| element.kind != ElementKind::Unknown)
    }

    pub(super) fn is_hidden(&self, id: u32) -> bool {
        self.hidden.contains(&id)
    }

    /// Where the shape `id` is on the page.
    pub(super) fn at(&self, id: u32) -> Option<&ShapeRef> {
        self.shapes.get(self.place(id)?).map(|held| &held.at)
    }

    /// The place of the shape `id` in the drawing order.
    pub(super) fn place(&self, id: u32) -> Option<usize> {
        crate::tally::io::process_shape_looked_up();
        self.places.get(&id).copied()
    }
}

/// The shapes of `page` in drawing order, with a list of the levels that are open and no recursion.
fn shapes_of(page: &Page) -> Vec<PageShape<'_>> {
    let mut found = Vec::new();
    let mut path: Vec<u32> = Vec::new();
    let mut levels = vec![Level { list: &page.shapes, next: 0, group: None }];
    while let Some(level) = levels.last_mut() {
        let (place, group) = (level.next, level.group);
        level.next = place.saturating_add(1);
        let (Some(shape), Ok(step)) = (level.list.get(place), u32::try_from(place)) else {
            levels.pop();
            continue;
        };
        if shape.del {
            continue;
        }
        if found.len() >= MAX_SHAPES_PER_PAGE {
            break;
        }
        crate::tally::draw::node_walked();
        path.truncate(levels.len().saturating_sub(1));
        path.push(step);
        let at = ShapeRef { owner: Owner::Page(page.id), path: path.clone() };
        found.push(PageShape { at, shape: Arc::as_ref(shape), group });
        if !shape.children.is_empty() && levels.len() < MAX_SHAPE_DEPTH {
            levels.push(Level { list: &shape.children, next: 0, group: found.len().checked_sub(1) });
        }
    }
    found
}
