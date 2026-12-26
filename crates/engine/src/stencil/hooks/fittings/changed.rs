//! What an edit did to the drain parts of a page, as far as it can undo a join. Only the shapes that the edit wrote are looked at, and a part that kept its ends as they were asks for
//! nothing, so an edit of a page without parts costs a look at what it wrote.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Owner, SectionKey, Shape, ShapeRef, SheetRef};

use super::facing::facing;
use super::parts::{Words, is_pipe, join_end, named};
use crate::draw::Reader;
use crate::draw::page_index::unshared;

/// A part as the edit found it, and where it stood in the drawing before the edit.
pub(super) struct Was {
    pub at: ShapeRef,
    pub shape: Arc<Shape>,
}

/// The parts of a page that an edit changed.
#[derive(Default)]
pub(super) struct Changed {
    /// Each part that the edit wrote or made, as it was; `None` for a new one.
    pub written: HashMap<u32, Option<Was>>,
    /// Those whose ends look another way in their own frame now: swapped, flipped or seen from elsewhere.
    pub turned: HashSet<u32>,
    /// Those that say they are held and whose place and turn are not all read from one shape any more.
    pub loose: HashSet<u32>,
    /// Those that went from the top of the page: deleted, or put into a group.
    pub gone: HashMap<u32, Was>,
}

impl Changed {
    /// What the edit that made `after` of `before` did to the parts of `page`.
    pub(super) fn between(before: &Document, after: &Document, page: u32) -> Changed {
        let mut changed = Changed::default();
        // The parts of a page that the edit made are copies, whose formulas name each other.
        let (Some(now), Some(was)) = (after.page(page), before.page(page)) else { return changed };
        if was.shapes.is_same_list_as(&now.shapes) {
            return changed;
        }
        let top = |index: usize| u32::try_from(index).ok().map(|index| ShapeRef::top(Owner::Page(page), index));
        let (fresh, mut old) = (unshared(&now.shapes, Some(&was.shapes)), HashMap::new());
        for (index, shape) in unshared(&was.shapes, Some(&now.shapes)) {
            old.entry(shape.id).or_insert((index, shape));
        }
        let (mut words, mut words_before) = (Words::new(), Words::new());
        // The readers are made for the first part whose ends may look another way.
        let readers = OnceCell::new();
        for (index, shape) in fresh {
            let held = old.remove(&shape.id);
            let Some(at) = top(index).filter(|_| held.is_none_or(|(_, was)| !Arc::ptr_eq(was, shape))) else { continue };
            if is_pipe(after, shape, &mut words).is_none() {
                continue;
            }
            if join_end(shape).is_some() && named(shape).is_none() {
                changed.loose.insert(shape.id);
            }
            let was = held.and_then(|(index, was)| Some(Was { at: top(index)?, shape: Arc::clone(was) }));
            if let Some(was) = was.as_ref().filter(|was| may_look_another_way(&was.shape, shape)) {
                let (then, now) = readers.get_or_init(|| (Reader::new(before), Reader::new(after)));
                if ways(then, &was.at) != ways(now, &at) {
                    changed.turned.insert(shape.id);
                }
            }
            changed.written.insert(shape.id, was);
        }
        for (id, (index, shape)) in old {
            if let Some(at) = top(index).filter(|_| is_pipe(before, shape, &mut words_before).is_some()) {
                changed.gone.insert(id, Was { at, shape: Arc::clone(shape) });
            }
        }
        changed
    }

    /// Whether a join may have to be let go of or written again.
    pub(super) fn asks(&self) -> bool {
        !(self.turned.is_empty() && self.loose.is_empty() && self.gone.is_empty())
    }
}

/// Whether the edit wrote a cell that the ways of the ends of a part follow: its flips, its rows of numbers or its points.
fn may_look_another_way(was: &Shape, now: &Shape) -> bool {
    let section = |shape: &Shape, name: &str| shape.sheet.section(&SectionKey::new(name, None)).map(Arc::as_ptr);
    was.master != now.master
        || ["FlipX", "FlipY"].iter().any(|flip| was.sheet.cell(flip) != now.sheet.cell(flip))
        || ["User", "Connection"].iter().any(|name| section(was, name) != section(now, name))
}

/// The ways the four ends that a part may have look in its own frame.
fn ways(reader: &Reader<'_>, at: &ShapeRef) -> [Option<(f64, f64)>; 4] {
    let sheet = SheetRef::Shape(at.clone());
    [1, 2, 3, 4].map(|number| facing(reader, &sheet, number))
}
