//! The sections that alike members of instances hold once: a member's outline is the same allocation in every instance of its master that writes it the same. The open shares them
//! as it makes the instances, and once more after its finish, which writes a copy of a section into each member whose values it works out.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Section, ShapeList};

/// The most differing sections that are kept to compare with, for one section of one master shape: instances of a few sizes, not of every size.
const MOST_KINDS: usize = 8;

/// The sections seen, by the master, the master shape and the section's place in its sheet.
#[derive(Debug, Default)]
pub(super) struct Alike {
    seen: HashMap<(u32, u32, usize), Vec<Arc<Section>>>,
}

impl Alike {
    /// Puts, for every member of `list` and of those below it, each section that a member of an instance of `master` holds already, in place of its own. → the sections looked at.
    pub(super) fn share(&mut self, list: &mut ShapeList, master: u32) -> u64 {
        self.share_at(list, master, 0)
    }

    fn share_at(&mut self, list: &mut ShapeList, master: u32, depth: usize) -> u64 {
        let mut looked = 0u64;
        if depth >= MAX_SHAPE_DEPTH {
            return looked;
        }
        for at in 0..list.len() {
            let Some(slot) = list.get_mut(at) else { break };
            let shape = Arc::make_mut(slot);
            let Some(of) = shape.master_shape else { continue };
            let sheet = Arc::make_mut(&mut shape.sheet);
            looked = looked.saturating_add(u64::try_from(sheet.sections.len()).unwrap_or(u64::MAX));
            for (place, section) in sheet.sections.iter_mut().enumerate() {
                let kinds = self.seen.entry((master, of, place)).or_default();
                match kinds.iter().find(|held| **held == *section) {
                    Some(held) => *section = Arc::clone(held),
                    None if kinds.len() < MOST_KINDS => kinds.push(Arc::clone(section)),
                    None => {}
                }
            }
            looked = looked.saturating_add(self.share_at(&mut shape.children, master, depth.saturating_add(1)));
        }
        looked
    }
}

/// [`Alike::share`] for the members of every instance of the drawing, after the finish has written their values. → the sections looked at.
pub(in crate::io::formats::drawiofile) fn share_after_finish(doc: &mut Document) -> u64 {
    let mut alike = Alike::default();
    let pages = 0..doc.pages.len();
    pages.fold(0u64, |looked, at| {
        let Some(page) = doc.pages.get_mut(at).map(Arc::make_mut) else { return looked };
        looked.saturating_add(share_instances(&mut page.shapes, &mut alike, 0))
    })
}

/// The instances in `list` and in the groups below it, each one's members shared.
fn share_instances(list: &mut ShapeList, alike: &mut Alike, depth: usize) -> u64 {
    let mut looked = 0u64;
    if depth >= MAX_SHAPE_DEPTH {
        return looked;
    }
    for at in 0..list.len() {
        let Some(of) = list.get(at).filter(|shape| !shape.children.is_empty()).map(|shape| shape.master) else { continue };
        let Some(slot) = list.get_mut(at) else { break };
        let members = &mut Arc::make_mut(slot).children;
        let below = match of {
            Some(master) => alike.share(members, master),
            None => share_instances(members, alike, depth.saturating_add(1)),
        };
        looked = looked.saturating_add(below);
    }
    looked
}
