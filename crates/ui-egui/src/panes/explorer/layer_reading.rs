//! What a page's shapes say of the layers they are on, read a part at a time: a page of many shapes is read over several frames, so that opening a layer does not hold the window up.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_engine::doc::{Document, MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, ShapeRef, SheetRef};
use diacraft_engine::draw::layers::{MemberBudget, read_layers, shape_layers_worked};
use diacraft_engine::draw::sheet::worked::Worked;

use crate::work;

/// The most shapes read in one frame.
pub(super) const PART: usize = 1_000;

/// The most memberships of shapes kept for the layers of a page, and the most places kept in the paths of those shapes. A file can put a shape a hundred groups deep on a thousand layers:
/// past either the reading ends, and the layers list what was read.
const MOST_MEMBERS: usize = 1_000_000;
const MOST_PLACES: usize = 4_000_000;

/// One shape on a layer: where it is (the places of the groups that hold it, then its own, one list for every layer it is on) and its `ID`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Member {
    pub path: Arc<[u32]>,
    pub id: u32,
}

/// The walk of one page's shapes, a group before its members, that fills in each layer's shapes.
#[derive(Debug)]
pub(super) struct LayerReading {
    /// The lists still to be read: the path of the group a list belongs to (empty for the page's own) and the next place in it.
    stack: Vec<(Vec<u32>, u32)>,
    budget: MemberBudget,
    /// The shapes on each layer, by the layer's number, in the order of the walk.
    members: HashMap<u32, Vec<Member>>,
    done: bool,
    /// The numbers of the page's layers, read with the first part: a number a shape lists that is no layer is not kept.
    known: Option<HashSet<u32>>,
    /// The memberships and places kept so far, and the most of each.
    kept: usize,
    places: usize,
    most_members: usize,
    most_places: usize,
}

impl LayerReading {
    pub fn done(&self) -> bool {
        self.done
    }

    /// The shapes on layer `ix` as far as the page has been read.
    pub fn members(&self, ix: u32) -> &[Member] {
        self.members.get(&ix).map_or(&[], Vec::as_slice)
    }

    /// Reads up to `most` more shapes of page `page`. A list the layers' commands would refuse to read (too long in all) ends the reading there.
    pub fn advance(&mut self, doc: &Document, page: u32, most: usize) {
        if self.known.is_none() {
            self.known = Some(read_layers(doc, page).map(|layers| layers.iter().map(|l| l.ix).collect()).unwrap_or_default());
        }
        let worked = Worked::new(doc);
        let mut read = 0;
        while read < most {
            let Some((path, at)) = self.stack.last_mut() else {
                self.done = true;
                break;
            };
            let place = *at;
            let Some(shape) = list_at(doc, page, path).and_then(|list| list.get(usize::try_from(place).unwrap_or(usize::MAX))) else {
                self.stack.pop();
                continue;
            };
            *at = place.saturating_add(1);
            if shape.del {
                continue;
            }
            read += 1;
            let mut here = path.clone();
            here.push(place);
            if shape.sheet.cell("LayerMember").is_some() && !self.keep(&worked, page, shape, &here) {
                (self.done, self.stack) = (true, Vec::new());
                break;
            }
            if here.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                self.stack.push((here, 0));
            }
        }
        work::count(|w| w.explorer_layer_read += read);
        // The last part may end with nothing left to read: it is done then, and not in another frame.
        while let Some((path, at)) = self.stack.last() {
            if list_at(doc, page, path).is_some_and(|list| usize::try_from(*at).is_ok_and(|at| at < list.len())) {
                return;
            }
            self.stack.pop();
        }
        self.done = true;
    }

    /// Puts the shape at `here` in the list of each layer it is on. → whether the reading may go on.
    fn keep(&mut self, worked: &Worked<'_>, page: u32, shape: &Shape, here: &[u32]) -> bool {
        let sheet = || SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: here.to_vec() });
        let Ok(mut layers) = shape_layers_worked(worked, sheet, shape, &mut self.budget) else { return false };
        layers.retain(|ix| self.known.as_ref().is_some_and(|known| known.contains(ix)));
        if layers.is_empty() {
            return true;
        }
        self.kept = self.kept.saturating_add(layers.len());
        self.places = self.places.saturating_add(here.len());
        if self.kept > self.most_members || self.places > self.most_places {
            return false;
        }
        let path: Arc<[u32]> = here.into();
        for ix in layers {
            self.members.entry(ix).or_default().push(Member { path: Arc::clone(&path), id: shape.id });
        }
        true
    }
}

impl Default for LayerReading {
    fn default() -> LayerReading {
        LayerReading {
            stack: vec![(Vec::new(), 0)],
            budget: MemberBudget::default(),
            members: HashMap::new(),
            done: false,
            known: None,
            kept: 0,
            places: 0,
            most_members: MOST_MEMBERS,
            most_places: MOST_PLACES,
        }
    }
}

/// The list at `path` of page `page`: the page's own for an empty path, else the members of the group there.
fn list_at<'d>(doc: &'d Document, page: u32, path: &[u32]) -> Option<&'d ShapeList> {
    if path.is_empty() {
        doc.page(page).map(|p| &p.shapes)
    } else {
        doc.shape(&ShapeRef { owner: Owner::Page(page), path: path.to_vec() }).map(|s| &s.children)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/explorer/layer_reading/tests.rs"]
mod tests;
