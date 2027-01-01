//! The top-level shapes of a page, and what was read of them.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_engine::doc::{Shape, ShapeType};

use super::Item;
use super::carry::Took;
use super::near::Near;
use crate::edit::geom::P;

/// The top-level shapes of a page, in the page's order: a later one is in front of an earlier one. **The scene knows where every one is and reads a shape when it is asked for** (`demand.rs`):
/// what these lists give are the shapes read so far, and [`Scene::get`](super::Scene::get) and the hit tests answer for all.
pub struct Items {
    tops: Vec<Top>,
}

/// One top-level shape of the page.
#[derive(Clone)]
pub(super) struct Top {
    /// The shape itself, kept so that its address is its alone while the scene lives.
    pub(super) shape: Arc<Shape>,
    pub(super) near: Near,
    /// What a read of it gave, once there was one. The scene built after this one shares it where it still holds (`carry.rs`).
    pub(super) read: Rc<OnceCell<TopRead>>,
}

/// What the read of a top-level shape gave.
pub(super) struct TopRead {
    /// `None` for a shape that is not drawn.
    pub(super) item: Option<Item>,
    pub(super) took: Took,
    /// For a group: the box of all that its members draw, once it was asked for (`reach.rs`).
    pub(super) reach: OnceCell<Option<(P, P)>>,
}

impl Items {
    pub(super) fn new(tops: Vec<Top>) -> Items {
        Items { tops }
    }

    /// How many shapes were read, those that are not drawn left out.
    pub fn len(&self) -> usize {
        self.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }

    /// The shapes read, in the page's order.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Item> {
        self.tops.iter().filter_map(|top| top.read.get()?.item.as_ref())
    }

    /// Every top-level shape the scene knows, read or not, in the page's order.
    pub(super) fn tops(&self) -> &[Top] {
        &self.tops
    }

    pub(super) fn tops_mut(&mut self) -> &mut [Top] {
        &mut self.tops
    }

    /// Where each shape of `shapes` was among these, by the shape itself: `None` for one that was not. A change moves few shapes, so each is looked for after the one before it first.
    pub(super) fn places_of<'a>(&self, shapes: impl Iterator<Item = &'a Arc<Shape>>) -> Vec<Option<usize>> {
        let by_shape: OnceCell<HashMap<*const Shape, usize>> = OnceCell::new();
        let every = || self.tops.iter().enumerate().map(|(at, top)| (Arc::as_ptr(&top.shape), at)).collect();
        let mut next = 0_usize;
        shapes
            .map(|shape| {
                let follows = self.tops.get(next).is_some_and(|top| Arc::ptr_eq(&top.shape, shape));
                let found = if follows { Some(next) } else { by_shape.get_or_init(every).get(&Arc::as_ptr(shape)).copied() };
                next = found.unwrap_or(next).saturating_add(1);
                found
            })
            .collect()
    }
}

/// Whether the page draws `shape`: not a shape that was deleted from its master, nor a guide.
pub(super) fn is_drawn(shape: &Shape) -> bool {
    !shape.del && shape.kind != ShapeType::Guide
}
