//! What a delete or a cut of the shapes named takes, and what the locks keep ([`deletable`](crate::draw::protect::deletable())).

use std::collections::HashSet;

use diacraft_doc::{Document, ShapeRef};

use super::{Lock, Passed, Why, name_of};
use crate::draw::connect::path_label;
use crate::draw::{Problem, attached, layers};

/// What a delete or a cut of the shapes named takes, and what the locks keep ([`deletable`](crate::draw::protect::deletable())).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deletable {
    /// The shapes named that go, in the order named.
    pub named: Vec<u32>,
    /// The shapes that go that were not named and that a container or a list that stays gave up, with what those hold: one kept by its own `LockDelete`, and
    /// a list that a locked item keeps.
    pub given_up: Vec<u32>,
    /// The shapes that go that were not named because a container or a list that goes holds them, at any depth, with the frames of `frames` and what they hold, and the events attached to an activity
    /// that goes.
    pub held: Vec<u32>,
    /// The frames that a list of lanes selected takes with it (`frame_along`), also in `held`: a cut copies each with all it holds (`draw::cut_copy`), or
    /// the frame and the phases would be lost.
    pub frames: Vec<u32>,
    /// The shapes passed over: the ones named that the locks keep, and the shapes a container or a list holds that their own locks keep, whether or not anybody named them.
    pub passed: Vec<Passed>,
    /// The shapes to select after the delete or the cut: the one locked list item that stayed when a container round a classifier list went (`select_after`). Empty in every
    /// other case, where nothing is selected after beyond what the person had selected and the locks kept.
    pub select_after: Vec<u32>,
    /// Whether a shape that goes may have a callout: only then is the page asked which callouts stay.
    pub(crate) tied: bool,
}

impl Deletable {
    /// **Every shape that goes, exactly**: the ones named, the ones given up and the ones held. A delete takes these and nothing else, and a cut takes these off the page. Nobody
    /// asks the container module again what they hold: that would take a locked member along.
    pub fn taken(&self) -> Vec<u32> {
        self.named.iter().chain(&self.given_up).chain(&self.held).copied().collect()
    }
}

impl Deletable {
    /// The callouts and the labels of connectors that stay when the shapes this takes go, locked against deletion as they are, named with the shapes passed
    /// over. A move takes them along.
    fn with_staying(mut self, doc: &Document, page: u32, what: &str) -> Result<Deletable, Problem> {
        if what == "moved" {
            return Ok(self);
        }
        let taken = self.taken();
        let mut staying = path_label::staying(doc, page, &taken)?;
        if self.tied {
            staying.extend(crate::draw::callouts::staying::staying(doc, page, &taken)?);
        }
        let listed: HashSet<u32> = self.passed.iter().map(|p| p.id).collect();
        self.passed.extend(staying.into_iter().filter(|(id, _)| !listed.contains(id)).map(|(id, at)| own_delete(doc, &at, id)));
        Ok(self)
    }
}

impl Deletable {
    /// The events attached to an activity that goes go with it, as the members of a container do: one that its own `LockDelete` keeps is passed over by a delete and a cut, and one on a
    /// locked layer refuses in the words.
    fn with_events(mut self, doc: &Document, page: u32, what: &str) -> Result<Deletable, Problem> {
        let events = attached::events_along(doc, page, &self.taken())?;
        if events.is_empty() {
            return Ok(self);
        }
        if let Some((id, layer)) = layers::first_locked(doc, page, &events)? {
            return Err(Problem::bad(layers::follower_words(id, &layer, what)));
        }
        let (free, kept) = super::split_own(doc, page, &events, Lock::Delete)?;
        self.tied |= !free.is_empty();
        self.held.extend(free);
        let listed: HashSet<u32> = self.passed.iter().map(|p| p.id).collect();
        self.passed.extend(kept.into_iter().filter(|p| !listed.contains(&p.id)));
        Ok(self)
    }
}

/// The connectors a delete takes along, split by their own `LockDelete` as [`split_own`](super::split_own) does: those that go, and those passed over.
pub(crate) fn split_along(doc: &Document, page: u32, connectors: &[u32]) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    super::split_own(doc, page, connectors, Lock::Delete)
}

/// The labels that their own lock keeps of the connectors `going`, those that a delete does take: one that stays for its words keeps every label, and no lock is spoken of.
pub(crate) fn labels_kept(doc: &Document, page: u32, going: &[u32]) -> Result<Vec<Passed>, Problem> {
    Ok(path_label::staying(doc, page, going)?.into_iter().map(|(id, at)| own_delete(doc, &at, id)).collect())
}

/// The shape passed over for its own `LockDelete`.
fn own_delete(doc: &Document, at: &ShapeRef, id: u32) -> Passed {
    Passed { id, name: name_of(doc, at, id), why: Why::Own(Lock::Delete) }
}

/// [`deletable()`](crate::draw::protect::deletable()) as a delete or a cut asks it: a shape given up that is on a locked layer refuses in the words
/// (`what`: "deleted", "cut"), as it would for a container deleted that holds it.
pub(crate) fn deletable_for(doc: &Document, page: u32, ids: &[u32], what: &str) -> Result<Deletable, Problem> {
    let split = super::deletable(doc, page, ids)?.with_events(doc, page, what)?.with_staying(doc, page, what)?;
    if !split.given_up.is_empty()
        && let Some((id, layer)) = layers::first_locked(doc, page, &split.given_up)?
    {
        return Err(Problem::bad(layers::follower_words(id, &layer, what)));
    }
    Ok(split)
}
