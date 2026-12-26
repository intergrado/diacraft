//! The links of a text that is written into its file again, where the drawing says where each of them stands (`crate::links`): the places they had at the last save beside those they have now.
//!
//! The save then places no link by a rule of its own: each goes where the drawing has it, as it does in a file written from the model. Which of the file's tags is which link is told by where it stands,
//! which is where the text at the last save has it. A text whose links the drawing does not tell is left to the placing rule (`super::links`, [`place_links`](super::super::zero::links::place_links)).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{OdfLinks, OdfText, Shape};

use super::super::runs::Step;
use super::super::zero::links::{LinkPlace, TextLink, land_ends, pairs};
use super::super::zero::{Landed, MEMORY_WORDS, Zero};
use super::in_place_edit::Span;
use crate::links::{count_links, known_links, link_element};

/// Where the links of a text stood at the last save, and where they stand now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FollowedLinks {
    /// The links of the text that the file has, in the order they stand in there.
    was: Vec<Standing>,
    /// The same links in the text to write, in the order they stand in there: one that was divided once for each part. (A link that the file has no more has no tag there to write again.)
    now: Vec<Standing>,
    /// How many have no place in the text to write though no person took their words out, and had one at the last save.
    pub(crate) lost: usize,
}

/// Which link one is: the numbers of its paragraph and of its run there, as the file was read.
type Name = (usize, usize);

/// A link, and where it stands.
type Standing = (Name, LinkPlace);

impl FollowedLinks {
    /// The links of the text of `old`, which the file has, and of `new`: `None` where there are none, or where the drawing does not tell where each stands in both. A paragraph that `plan` keeps, and
    /// whose links stand elsewhere in it now, is made one to write again.
    pub(crate) fn of((old, new): (&Shape, &Shape), plan: &mut [Step], steps: &mut u64) -> Option<FollowedLinks> {
        let links = FollowedLinks::between(old, new, steps)?;
        for step in plan {
            if let Step::Keep { old, new } = *step
                && !links.stand_still(old, new)
            {
                *step = Step::Edit { old, new };
            }
        }
        Some(links)
    }

    /// Whether a link stands elsewhere in `new` than in `old`, two shapes with the same words. (Words that were taken out and typed again may have none.)
    pub(crate) fn moved(old: &Shape, new: &Shape, steps: &mut u64) -> bool {
        listed(old) != listed(new) && FollowedLinks::between(old, new, steps).is_some_and(|links| links.was != links.now)
    }

    fn between(old: &Shape, new: &Shape, steps: &mut u64) -> Option<FollowedLinks> {
        let (old, new) = (old.text.as_deref()?, new.text.as_deref()?);
        let read = &old.ext.get()?.odf;
        if count_links(read) == 0 || !has_the_same_links(read, &new.ext.get()?.odf) {
            return None;
        }
        let (was, now) = (known_links(old, steps), known_links(new, steps));
        if !(was.told && now.told) {
            return None;
        }
        let lost = now.lost.saturating_sub(was.lost);
        let was: Vec<Standing> = was.standing.iter().map(standing).collect();
        let in_the_file: HashSet<Name> = was.iter().map(|(name, _)| *name).collect();
        let now = now.standing.iter().map(standing).filter(|(name, _)| in_the_file.contains(name)).collect();
        Some(FollowedLinks { was, now, lost })
    }

    /// Whether the paragraph `new` has the links that the paragraph `old` of the file has, each on the same characters.
    fn stand_still(&self, old: usize, new: usize) -> bool {
        let on = |(name, at): &Standing| (*name, at.from, at.to);
        in_paragraph(&self.was, old).iter().map(on).eq(in_paragraph(&self.now, new).iter().map(on))
    }

    /// Whether the edit `span` of the characters of one text of the paragraph `old`, made where they stand, leaves each link of it where the paragraph `new` has it. `round` is the link round that text,
    /// by its characters.
    pub(super) fn stay_in_place(&self, (old, new): (usize, usize), round: Option<(usize, usize)>, span: &Span) -> bool {
        let (was, now) = (in_paragraph(&self.was, old), in_paragraph(&self.now, new));
        let shifted = |place: usize| place.checked_add_signed(span.delta);
        let after = |at: &LinkPlace| -> Option<(usize, usize)> {
            if round == Some((at.from, at.to)) {
                Some((at.from, shifted(at.to)?))
            } else if at.to <= span.from {
                Some((at.from, at.to))
            } else {
                Some((shifted(at.from)?, shifted(at.to)?))
            }
        };
        round.is_none_or(|round| was.iter().any(|(_, at)| (at.from, at.to) == round))
            && was.len() == now.len()
            && was.iter().zip(now).all(|((name, at), (other, to))| name == other && after(at) == Some((to.from, to.to)))
    }

    /// Whether each link among `anchors`, the elements of the paragraphs of the file that are written again, stands where the text at the last save has one. (One round no character is no link.)
    pub(super) fn know(&self, anchors: &HashMap<usize, Vec<Zero>>) -> bool {
        anchors
            .iter()
            .all(|(paragraph, zeros)| pairs(zeros).all(|(open, close)| open.at == close.at || self.name_of(*paragraph, (open, close)).is_some()))
    }

    /// Which link of the paragraph `paragraph` of the file the two tags are of.
    fn name_of(&self, paragraph: usize, (open, close): (&Zero, &Zero)) -> Option<Name> {
        let here = in_paragraph(&self.was, paragraph);
        let (name, at) = here.get(here.binary_search_by_key(&open.at, |(_, at)| at.from).ok()?)?;
        (at.to == close.at).then_some(*name)
    }

    /// Puts the tags of the links among `anchors` where the text to write has them, adding them to `landed`. `written` is the steps that write a paragraph again, put one in or take one out: a link in
    /// any other stays with its bytes. The first tags of a link stand for each of its places, so that parts divided before become one again. `steps` counts what is looked at.
    pub(super) fn land(
        &self,
        written: impl Iterator<Item = Step> + Clone,
        anchors: &HashMap<usize, Vec<Zero>>,
        steps: &mut u64,
        landed: &mut Vec<Landed>,
    ) -> Result<(), &'static str> {
        *steps = steps.saturating_add(self.now.len() as u64);
        let made: HashSet<usize> = written.clone().filter_map(made_by).filter(|new| !in_paragraph(&self.now, *new).is_empty()).collect();
        // The places of each link in those paragraphs, and whether another part of it stands before.
        let mut places: HashMap<Name, Vec<(bool, LinkPlace)>> = HashMap::new();
        let mut begun: HashSet<Name> = HashSet::new();
        for (name, at) in &self.now {
            let again = !begun.insert(*name);
            if made.contains(&at.paragraph) {
                let here = places.entry(*name).or_default();
                here.try_reserve(1).map_err(|_| MEMORY_WORDS)?;
                here.push((again, *at));
            }
        }
        for old in written.filter_map(taken_by) {
            for ends in pairs(anchors.get(&old).map_or(&[][..], Vec::as_slice)) {
                *steps = steps.saturating_add(2);
                let Some(name) = self.name_of(old, ends) else { continue };
                for (again, at) in places.remove(&name).unwrap_or_default() {
                    land_ends(ends, again, at, landed)?;
                }
            }
        }
        Ok(())
    }
}

/// The list of places that the text of `shape` holds.
fn listed(shape: &Shape) -> Option<&Arc<OdfLinks>> {
    shape.text.as_deref()?.ext.get()?.odf.links.as_ref()
}

/// Whether the two hold the same links of one file, so that a name is of the same link in both.
fn has_the_same_links(a: &OdfText, b: &OdfText) -> bool {
    a.paragraphs.len() == b.paragraphs.len()
        && a.paragraphs.iter().zip(&b.paragraphs).all(|(a, b)| {
            a.runs.len() == b.runs.len()
                && a.runs.iter().zip(&b.runs).all(|(a, b)| match (link_element(a), link_element(b)) {
                    (None, None) => true,
                    (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                    _ => false,
                })
        })
}

fn standing(link: &TextLink) -> Standing {
    ((link.paragraph, link.run), link.at)
}

/// The links of `all`, which are in order, that stand in the paragraph `paragraph`.
fn in_paragraph(all: &[Standing], paragraph: usize) -> &[Standing] {
    let from = all.partition_point(|(_, at)| at.paragraph < paragraph);
    let to = all.partition_point(|(_, at)| at.paragraph <= paragraph);
    all.get(from..to).unwrap_or_default()
}

/// The paragraph of the model that a step writes.
fn made_by(step: Step) -> Option<usize> {
    match step {
        Step::Edit { new, .. } | Step::Insert { new } => Some(new),
        Step::Keep { .. } | Step::Remove { .. } => None,
    }
}

/// The paragraph of the file that a step writes again or takes out.
fn taken_by(step: Step) -> Option<usize> {
    match step {
        Step::Edit { old, .. } | Step::Remove { old } => Some(old),
        Step::Keep { .. } | Step::Insert { .. } => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/followed_links/tests.rs"]
mod tests;
