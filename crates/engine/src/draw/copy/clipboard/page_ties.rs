//! What ties a shape to the page it is on, and which shapes of a copy cannot leave it.
//!
//! A picture goes to another page without the relationship it had, and an embedded object, a control and a link go with theirs (`held_objects.rs`). **What nothing here knows cannot go**: an `Id` with
//! no relationship among those the drawing holds, one that leads to a document the drawing lacks, one of a type that is no lead, and an attribute of the
//! relationships namespace where no `Id` is looked for. On another page it would name another row, or none. A paste leaves such a shape out, whole, and says so; a move, and a copy whose shapes are
//! paired with the originals, is refused, since the shape would be lost.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::package::{Care, each_named_id};
use diacraft_doc::{ForeignData, Passthrough, Shape, ShapeList};

use super::held_objects::{HeldObjects, Key, key};
use super::{Contents, Entry, copied_raw, each_shape};
use crate::draw::Problem;
use crate::stencil::refs::relationships_in;

/// The words in every note about shapes that a paste left out, by which the window knows one.
pub const LEFT_OUT_OF_A_PASTE: &str = "left out of the paste";

/// The most steps the walk of one shape's kept markup takes.
const MAX_STEPS: u64 = 1_000_000;

/// What ties a shape to its page, the first that is named for a shape that holds two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Tie {
    /// An object of another program.
    Object,
    Control,
    Picture,
    /// A relationship in markup that no field of the drawing holds, or of a type DiaCraft does not know.
    Unknown,
}

/// What a paste on another page takes of the copy: the entries that can go there, `None` when all do; how many shapes those left out hold; and the words that say so.
#[derive(Default)]
pub(super) struct Going {
    pub(super) entries: Option<Vec<Entry>>,
    pub(super) left: usize,
    pub(super) notes: Vec<String>,
}

impl Tie {
    /// What ties the shape itself, and not a member of it, to its page; `None` for a shape that names no relationship.
    pub(super) fn of(shape: &Shape) -> Option<Tie> {
        match shape.foreign.as_deref().filter(|data| data.rel_id.is_some()) {
            Some(data) => Some(Tie::of_data(data)),
            None => (relationships_in(&copied_raw(&shape.raw), &shape.passthrough) > 0).then_some(Tie::Unknown),
        }
    }

    fn of_data(data: &ForeignData) -> Tie {
        if data.is_control() {
            Tie::Control
        } else if data.is_object() {
            Tie::Object
        } else {
            Tie::Picture
        }
    }

    /// The words that refuse a paste of a shape so tied where nothing of its page goes along (the shapes of a master).
    pub(super) fn page_bound(self) -> Problem {
        Problem::failed(match self {
            Tie::Object => "an object of another program belongs to the page it is on: a shape with one is pasted on a page of its drawing",
            Tie::Control => "a control belongs to the page it is on: a shape with one is pasted on a page of its drawing",
            Tie::Picture => "a picture belongs to the page it is on: a shape with one is pasted on the page it was copied from",
            Tie::Unknown => {
                "data of another program that DiaCraft does not know belongs to the page it is on: a shape with it is pasted on the page it was copied from"
            }
        })
    }

    /// The words that refuse a move, or a copy whose shapes are paired with the originals: the shape would be lost.
    fn would_be_lost(self) -> Problem {
        Problem::failed(match self {
            Tie::Object => {
                "the shapes cannot go to another page: the drawing lacks the document of an object among them, and the shape would be lost"
            }
            Tie::Control => "the shapes cannot go to another page: the drawing lacks a control among them, and the shape would be lost",
            Tie::Picture => "the shapes cannot go to another page: the drawing lacks a picture among them, and the shape would be lost",
            Tie::Unknown => {
                "the shapes cannot go to another page: one of them holds data of another program that DiaCraft does not know, and the shape would be lost"
            }
        })
    }

    /// The words that say that a paste left `n` shapes out.
    fn left_out(self, n: usize) -> String {
        match self {
            Tie::Object => crate::counted!(
                n,
                "{n} shape was left out of the paste: the drawing lacks the document of its object of another program",
                "{n} shapes were left out of the paste: the drawing lacks the documents of their objects of other programs",
            ),
            Tie::Control => crate::counted!(
                n,
                "{n} shape was left out of the paste: the drawing lacks the control it shows",
                "{n} shapes were left out of the paste: the drawing lacks the controls they show",
            ),
            Tie::Picture => crate::counted!(
                n,
                "{n} shape was left out of the paste: the drawing lacks the picture it shows",
                "{n} shapes were left out of the paste: the drawing lacks the pictures they show",
            ),
            Tie::Unknown => crate::counted!(
                n,
                "{n} shape was left out of the paste: it holds data of another program that DiaCraft does not know, which stays on its page",
                "{n} shapes were left out of the paste: they hold data of another program that DiaCraft does not know, which stays on its page",
            ),
        }
    }
}

/// Refuses, in the words of what ties it, a copy with a shape that something ties to its page, where nothing of a page goes along.
pub(super) fn refuse_what_is_tied(c: &Contents) -> Result<(), Problem> {
    let mut first: Option<Tie> = None;
    for entry in c.entries.iter().filter(|_| c.pictures) {
        each_shape(&entry.shape, |shape| {
            first = Tie::of(shape).into_iter().chain(first).min();
            Ok(())
        })?;
    }
    first.map_or(Ok(()), |tie| Err(tie.page_bound()))
}

/// What keeps each of `entries` on its page, itself or a member of it; `None` for one that can go to another page.
pub(super) fn that_hold(objects: &HeldObjects, entries: &[Entry]) -> Result<Vec<Option<Tie>>, Problem> {
    let whole = objects.whole();
    let mut found = Vec::with_capacity(entries.len());
    for entry in entries {
        let mut first: Option<Tie> = None;
        each_shape(&entry.shape, |shape| {
            if !shape.del && Tie::of(shape).is_some() {
                first = holding(objects, &whole, shape).into_iter().chain(first).min();
            }
            Ok(())
        })?;
        found.push(first);
    }
    Ok(found)
}

/// What of `c` goes to another page. With `whole` nothing may be left out, and a shape that cannot go refuses them all; so does a copy of which nothing can go.
pub(super) fn going(c: &Contents, whole: bool) -> Result<Going, Problem> {
    let mut all = Going::default();
    let held: Vec<Tie> = c.holds.iter().flatten().copied().collect();
    let Some(first) = held.iter().min() else { return Ok(all) };
    if whole {
        return Err(first.would_be_lost());
    }
    for tie in [Tie::Object, Tie::Control, Tie::Picture, Tie::Unknown] {
        let count = held.iter().filter(|held| **held == tie).count();
        if count > 0 {
            all.notes.push(tie.left_out(count));
        }
    }
    let (stay, go): (Vec<_>, Vec<_>) = c.entries.iter().zip(&c.holds).partition(|(_, held)| held.is_some());
    if go.is_empty() {
        return Err(Problem::failed(format!("nothing can be pasted on this page: {}", all.notes.join("; "))));
    }
    for (entry, _) in stay {
        each_shape(&entry.shape, |shape| {
            all.left = all.left.saturating_add(usize::from(!shape.del));
            Ok(())
        })?;
    }
    all.entries = Some(go.into_iter().map(|(entry, _)| entry.clone()).collect());
    Ok(all)
}

/// What keeps the shape itself, and not a member of it, on its page; `None` when every relationship it names goes along, being among `whole`, those of the copy that do.
fn holding(objects: &HeldObjects, whole: &HashSet<Key>, shape: &Shape) -> Option<Tie> {
    let known = |id: &str| objects.source_of(shape).is_some_and(|source| whole.contains(&key(source, id)));
    if let Some(data) = &shape.foreign {
        // A picture that is held whole needs no relationship: the page gives it one of its own.
        if !shows_a_picture(data) && !data.rel_id.as_deref().is_none_or(known) {
            return Some(Tie::of_data(data));
        }
        let rest = data.ext.get().into_iter().flat_map(|held| held.vsdx.0.iter()).map(|(_, held)| relationships_in(&held.raw, &held.kept));
        if rest.sum::<usize>() > 0 || relationships_in(&data.attrs, &data.passthrough) > 0 {
            return Some(Tie::Unknown);
        }
    }
    if kept_goes(shape, &known) { None } else { Some(Tie::Unknown) }
}

/// Whether the shape shows a picture that the drawing holds whole, and is no object that the picture stands for.
pub(super) fn shows_a_picture(data: &ForeignData) -> bool {
    data.picture.is_some() && !data.is_object()
}

/// Whether each relationship in the markup that the shape keeps is one that `known` finds, named where a paste looks for it.
fn kept_goes(shape: &Shape, known: &impl Fn(&str) -> bool) -> bool {
    let raw = copied_raw(&shape.raw);
    let count = relationships_in(&raw, &shape.passthrough);
    if count == 0 {
        return true;
    }
    if relationships_in(&raw, &Passthrough::new()) > 0 {
        return false;
    }
    // The `Id`s of the markup, by the namespace their attributes are of here: what the markup itself does not declare is not said on another page.
    let kept = ShapeList::from_vec(vec![Arc::new(Shape { raw, passthrough: shape.passthrough.clone(), ..Shape::default() })]);
    let mut named: Vec<bool> = Vec::new();
    let mut room = MAX_STEPS;
    let seen = each_named_id(&kept, &[], Care::Named, &mut room, &mut |_, id| named.push(known(id)));
    seen && named.len() == count && named.iter().all(|known| *known)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/page_ties/tests.rs"]
mod tests;
