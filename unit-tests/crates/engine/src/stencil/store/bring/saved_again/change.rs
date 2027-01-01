//! One change of a made-up master: a cell, a row, a mark, a picture.

use proptest::prelude::*;
use proptest::sample::Index;

use super::made::{Made, Node, layers, node};
use super::picture::KINDS as PICTURES;

/// How many kinds of changes [`Change::made_to`] knows.
const KINDS: usize = 16;

/// A change of the shape at `at` in the one place that `what` and `place` say: mostly to what the shape `from` states there.
#[derive(Clone, Debug)]
pub(super) struct Change {
    at: Index,
    what: usize,
    place: Index,
    from: Node,
    layers: Vec<[Option<bool>; 7]>,
}

impl Change {
    /// `made` with the change. A shape without words or without a path has nothing to change there: the next kind of change is taken, up to the first that makes another master.
    pub(super) fn made_to(&self, made: &Made) -> Made {
        let mut all = (0..KINDS).map(|on| self.one_made_to(made, (self.what + on) % KINDS));
        all.find(|other| other != made).unwrap_or_else(|| made.clone())
    }

    /// `made` with the change of the kind `what`. It is the same master where the two shapes state the same there.
    fn one_made_to(&self, made: &Made, what: usize) -> Made {
        let mut out = made.clone();
        let at = self.at.index(out.nodes.len());
        let (node, from, place) = (&mut out.nodes[at], &self.from, self.place);
        match what {
            0 => one(&mut node.block, &from.block, place),
            1 => node.filled = from.filled,
            2 => one(&mut node.heads, &from.heads, place),
            3 => {
                if let (Some(path), Some(other)) = (node.paths.first_mut(), from.paths.first()) {
                    path.no_fill = other.no_fill;
                }
            }
            4 => {
                if let (Some(path), Some(other)) = (node.paths.first_mut(), from.paths.first()) {
                    let at = place.index(path.rows.len());
                    (path.rows[at].to, path.rows[at].by) = (other.rows[0].to, other.rows[0].by);
                }
            }
            5 => {
                if let (Some(path), Some(other)) = (node.paths.first_mut(), from.paths.first()) {
                    one(&mut path.rows, &other.rows, place);
                }
            }
            6 => node.paths.clone_from(&from.paths),
            7 => one(&mut node.words.pieces, &from.words.pieces, place),
            8 => {
                let rows = &mut node.words.rows[place.index(3)];
                let at = place.index(rows.len().max(1));
                if let Some(Some(says)) = rows.get_mut(at) {
                    let cell = self.at.index(says.len());
                    says[cell] = !says[cell];
                }
            }
            9 => node.words.clone_from(&from.words),
            10 => node.picture.clone_from(&from.picture),
            11 => {
                if let (Some(picture), Some(other)) = (&mut node.picture, &from.picture) {
                    picture.says = other.says;
                    one(&mut picture.boxed, &other.boxed, place);
                }
            }
            12 => {
                if let Some(picture) = &mut node.picture {
                    picture.kind = place.index(PICTURES.len());
                }
            }
            13 => one(&mut node.names, &from.names, place),
            14 => node.late = from.late,
            _ => out.layers.clone_from(&self.layers),
        }
        out
    }
}

/// Gives the item of `to` at a place the item of `from` there, where both have one.
fn one<T: Clone>(to: &mut [T], from: &[T], place: Index) {
    let both = to.len().min(from.len());
    if both > 0 {
        let at = place.index(both);
        to[at] = from[at].clone();
    }
}

pub(super) fn change() -> impl Strategy<Value = Change> {
    (any::<Index>(), 0..KINDS, any::<Index>(), node(), layers()).prop_map(|(at, what, place, from, layers)| Change { at, what, place, from, layers })
}
