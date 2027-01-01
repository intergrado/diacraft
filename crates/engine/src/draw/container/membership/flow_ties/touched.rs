//! What an edit did to the connectors of a page and to the shapes they are glued to.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Connect, Document, Owner, Shape, ShapeRef, SheetRef};

use super::Glue;
use crate::draw::Reader;
use crate::draw::page_index::{find_shape, unshared};
use crate::draw::ties::{IN_CONTAINER, IN_LIST, ON_EDGE, Ties};

/// The cells of the two ends of a one-dimensional shape.
const ENDS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// The shapes of a page that an edit gives a reason to ask for the containers of a connector.
#[derive(Default)]
pub(super) struct Touched {
    /// The lines the edit made, brought out of a group, moved an end of, glued or let go, or wrote the ties of.
    pub(super) lines: BTreeSet<u32>,
    /// Those of `lines` that the edit made or whose glue it changed: with no end glued to a shape, one goes by where it lies.
    pub(super) free: HashSet<u32>,
    /// The other shapes whose containers the edit changed, and the groups it made.
    pub(super) moved: HashSet<u32>,
}

impl Touched {
    /// What the edit that made `doc` of `before` did on page `page`. **Only the chunks of the page's list that the edit did not share are looked into**, and only the `Connect` rows between the first and the last
    /// that it changed.
    pub(super) fn read(before: &Document, doc: &Document, page: u32) -> Touched {
        let mut touched = Touched::default();
        let (Some(now), Some(was)) = (doc.page(page), before.page(page)) else { return touched };
        let then: HashMap<u32, &Arc<Shape>> = unshared(&was.shapes, Some(&now.shapes)).into_iter().map(|(_, shape)| (shape.id, shape)).collect();
        let reader = Reader::new(doc);
        for (at, shape) in unshared(&now.shapes, Some(&was.shapes)) {
            let old = then.get(&shape.id).copied();
            if old.is_some_and(|old| Arc::ptr_eq(old, shape) || (Arc::ptr_eq(&old.sheet, &shape.sheet) && old.master == shape.master)) {
                continue;
            }
            let Ok(at) = u32::try_from(at) else { continue };
            if reader.is_one_d(&SheetRef::Shape(ShapeRef::top(Owner::Page(page), at))) {
                touched.line(shape, old, || find_shape(before, page, shape.id).is_none());
                continue;
            }
            let moved = match old {
                Some(old) => holders_differ(old, shape),
                None => shape.sheet.cell("Relationships").is_some() || !shape.children.is_empty(),
            };
            if moved {
                touched.moved.insert(shape.id);
            }
        }
        if !now.connects.shares_with(&was.connects) {
            touched.glue(was.connects.iter().as_slice(), now.connects.iter().as_slice());
        }
        touched
    }

    pub(super) fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.moved.is_empty()
    }

    /// Takes in the line `shape`, which was `old`, or was not in the page's own list: `is_new` says whether the page held it nowhere.
    fn line(&mut self, shape: &Shape, old: Option<&Arc<Shape>>, is_new: impl FnOnce() -> bool) {
        let asked = match old {
            Some(old) => ENDS.iter().any(|end| old.sheet.cell(end) != shape.sheet.cell(end)) || holders_differ(old, shape),
            None => {
                if is_new() {
                    self.free.insert(shape.id);
                }
                true
            }
        };
        if asked {
            self.lines.insert(shape.id);
        }
    }

    /// Takes in the lines whose glue differs between the rows `was` and the rows `now`.
    fn glue(&mut self, was: &[Connect], now: &[Connect]) {
        let same = |(a, b): &(&Connect, &Connect)| a.from_sheet == b.from_sheet && a.to_sheet == b.to_sheet && a.from_cell == b.from_cell;
        let head = was.iter().zip(now).take_while(same).count();
        let (was, now) = (was.get(head..).unwrap_or_default(), now.get(head..).unwrap_or_default());
        let tail = was.iter().rev().zip(now.iter().rev()).take_while(same).count();
        let part = |rows: &[Connect]| Glue::read(rows.iter().take(rows.len().saturating_sub(tail)));
        let (was, now) = (part(was), part(now));
        for id in was.lines().chain(now.lines()) {
            if was.of(id) != now.of(id) {
                self.lines.insert(id);
                self.free.insert(id);
            }
        }
    }
}

/// Whether `shape` names other containers or another list than it did as `old`.
fn holders_differ(old: &Shape, shape: &Shape) -> bool {
    if old.sheet.cell("Relationships") == shape.sheet.cell("Relationships") {
        return false;
    }
    let holders = |shape: &Shape| {
        let ties = Ties::of_shape(shape).unwrap_or_default();
        std::iter::once(IN_CONTAINER).chain(ON_EDGE).chain([IN_LIST]).map(|code| ties.ids(code)).collect::<Vec<Vec<u32>>>()
    };
    holders(old) != holders(shape)
}
