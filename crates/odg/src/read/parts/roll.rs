//! The roll of a page: the shapes at its top level, in the order the page holds them.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList};

use super::roll_head::RollHead;
use crate::figures::Weight;

/// The shapes at the top level of a page, in the order the page holds them, and of some pages the `ID`s of all shapes.
#[derive(Clone, Debug)]
pub struct PageRoll {
    heads: Vec<RollHead>,
    ids: Option<Vec<u32>>,
    /// The place of each shape that is no deleted-member marker, in the order the elements are read.
    as_read: Vec<usize>,
    /// The deleted-member markers of the page, with their places: they are held whole.
    markers: Vec<(usize, Arc<Shape>)>,
}

impl PageRoll {
    /// The roll of the page whose outlines are `shapes`. `order` has for each of them that is no marker, in the order of the page, its number among those the read met. `with_ids` asks for the
    /// `ID`s of all shapes.
    pub(super) fn of(shapes: &ShapeList, order: &[usize], with_ids: bool) -> PageRoll {
        let mut as_read: Vec<(usize, usize)> = Vec::with_capacity(order.len());
        let mut markers = Vec::new();
        let mut order = order.iter();
        for (place, shape) in shapes.iter().enumerate() {
            if shape.del {
                markers.push((place, Arc::clone(shape)));
            } else {
                // (No step takes a shape off the page or puts one on it, so there is a number for each.)
                as_read.push((order.next().copied().unwrap_or(usize::MAX), place));
            }
        }
        as_read.sort_unstable();
        PageRoll {
            heads: shapes.iter().map(|shape| RollHead::of(shape)).collect(),
            ids: with_ids.then(|| ids_of(shapes)),
            as_read: as_read.into_iter().map(|(_, place)| place).collect(),
            markers,
        }
    }

    /// The roll of a page that is held whole, with the `ID`s of all its shapes.
    pub fn of_whole(shapes: &ShapeList) -> PageRoll {
        PageRoll::of(shapes, &[], true)
    }

    /// What stands at each place.
    pub fn heads(&self) -> &[RollHead] {
        &self.heads
    }

    /// The `ID` of every shape of the page, each before its members: of a page with a comment on a shape, whose place among all the shapes is asked for. `None` for any other page.
    pub fn ids(&self) -> Option<&[u32]> {
        self.ids.as_deref()
    }

    /// The place of the shape that the read meets as the one numbered `met`, from 0, among those that are no markers.
    pub(super) fn place_of(&self, met: usize) -> Option<usize> {
        self.as_read.get(met).copied()
    }

    pub(crate) fn markers(&self) -> &[(usize, Arc<Shape>)] {
        &self.markers
    }

    /// What the roll holds but for its markers.
    pub(super) fn weigh(&self, weight: &mut Weight) {
        weight.places(&self.heads);
        self.heads.iter().for_each(|head| head.weigh(weight));
        self.ids.iter().for_each(|ids| weight.places(ids));
        weight.places(&self.as_read);
        weight.places(&self.markers);
    }
}

/// The `ID`s of the shapes of `list` and of what is in them, each before its members.
fn ids_of(list: &ShapeList) -> Vec<u32> {
    let mut out = Vec::new();
    let mut stack: Vec<&Arc<Shape>> = list.iter().rev().collect();
    while let Some(shape) = stack.pop() {
        out.push(shape.id);
        stack.extend(shape.children.iter().rev());
    }
    out
}
