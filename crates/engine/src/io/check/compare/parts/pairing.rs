//! Which shape of the file stands for which of the drawing, among those of one list: told by what names them alone, so that the shapes of the file need not be at hand.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList, ShapeType};
use diacraft_odg::RollHead;

use super::super::super::meter::Stop;
use super::super::Compare;

/// What a shape is paired by.
#[derive(Clone, Copy)]
pub(in super::super) struct Head<'a> {
    id: u32,
    kind: &'a ShapeType,
    names: [Option<&'a str>; 2],
}

/// The shapes of two lists, paired, each by its place in its list.
#[derive(Default)]
pub(in super::super) struct Paired {
    pub(in super::super) pairs: Vec<Places>,
    /// Shapes of the drawing the file has none for.
    pub(in super::super) lost: Vec<usize>,
    /// Shapes of the file the drawing has none for.
    pub(in super::super) added: Vec<usize>,
}

/// The places of two shapes that stand for one: in the drawing's list, and in the file's.
pub(in super::super) type Places = (usize, usize);

impl<'a> Head<'a> {
    pub(in super::super) fn of(shape: &'a Shape) -> Head<'a> {
        Head { id: shape.id, kind: &shape.kind, names: [shape.name.as_deref(), shape.name_u.as_deref()] }
    }

    pub(in super::super) fn in_roll(head: &'a RollHead) -> Head<'a> {
        Head { id: head.id, kind: &head.kind, names: [head.name.as_deref(), head.name_u.as_deref()] }
    }

    /// Whether the file's shape `after` can be this one of the drawing at the same place: of its kind, and under its names where it has them.
    fn is_like(&self, after: &Head<'_>) -> bool {
        (*self.kind == ShapeType::Unspecified || self.kind == after.kind)
            && self.names.iter().zip(&after.names).all(|(wanted, found)| wanted.is_none() || wanted == found)
    }
}

impl Compare<'_, '_> {
    /// The shapes of two lists (a page's, a master's, a group's) paired: by `ID`, and what the file gave another number by its place among those left. The shapes of the drawing the file has
    /// none for, and the shapes the file has that the drawing has none for, are left over.
    pub(in super::super) fn pair(&mut self, before: &[Head<'_>], after: &[Head<'_>]) -> Result<Paired, Stop> {
        self.step(before.len().saturating_add(after.len()))?;
        let mut paired = Paired::default();
        // A file that is spliced into numbers its shapes by their place, and writes them in the order the drawing holds them: as many shapes as the drawing holds are paired by place
        // ([`Splice`](super::Splice)). **So are an `.odg` the model writer made**, where a shape that shares its style keeps no number and the file numbers it by its place, when each pair is alike.
        let by_place = || {
            self.splice.is_some()
                || before.iter().zip(after).all(|(b, a)| b.id == a.id)
                || self.odg_model && before.iter().zip(after).all(|(b, a)| b.is_like(a))
        };
        if before.len() == after.len() && by_place() {
            paired.pairs = (0..before.len()).map(|at| (at, at)).collect();
            return Ok(paired);
        }
        // By `ID`: a file may hold an `ID` twice, and the first not yet taken is the one.
        let mut ids: Vec<(u32, usize)> = after.iter().enumerate().map(|(at, shape)| (shape.id, at)).collect();
        ids.sort_unstable();
        // For each `ID`, the next place in `ids` not yet given to a shape of the drawing, and where its places end: the shapes of one `ID` are paired in order, each in one step, however many share it.
        let mut cursors: HashMap<u32, (usize, usize)> = HashMap::new();
        for (place, (id, _)) in ids.iter().enumerate() {
            cursors.entry(*id).and_modify(|(_, end)| *end = place.saturating_add(1)).or_insert((place, place.saturating_add(1)));
        }
        let mut taken = vec![false; after.len()];
        for (at, shape) in before.iter().enumerate() {
            let found = cursors.get_mut(&shape.id).and_then(|(next, end)| {
                let place = (*next < *end).then(|| ids.get(*next).map(|(_, place)| *place)).flatten();
                *next = next.saturating_add(1);
                place
            });
            match found.and_then(|place| taken.get_mut(place).map(|slot| (place, slot))) {
                Some((place, slot)) => {
                    *slot = true;
                    paired.pairs.push((at, place));
                }
                None => paired.lost.push(at),
            }
        }
        paired.added = taken.iter().enumerate().filter(|(_, taken)| !**taken).map(|(at, _)| at).collect();
        // What the file gave another number: the first of those left on each side, in order.
        let renumbered = paired.lost.len().min(paired.added.len());
        paired.pairs.extend(paired.lost.drain(..renumbered).zip(paired.added.drain(..renumbered)));
        Ok(paired)
    }
}

/// What the shapes of `list` are paired by.
pub(in super::super) fn heads(list: &ShapeList) -> Vec<Head<'_>> {
    list.iter().map(|shape: &Arc<Shape>| Head::of(shape)).collect()
}
