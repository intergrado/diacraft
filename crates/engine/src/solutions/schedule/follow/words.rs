//! What an edit makes the words on a timeline say: the caption of a milestone or an interval whose dates, description or menu choices it changed, and the timelines whose dates it gave other words.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_doc::{Document, SectionKey, Shape, ShapeRef, SheetRef};

use super::{Led, step};
use crate::draw::layers::Locks;
use crate::draw::{self, Problem, Reader, page_index};
use crate::schedule::parts::{held_number, id_of, user};
use crate::schedule::timeline::{Caption, Role};
use crate::stencil;

/// A shape on a timeline whose words follow its rows, or whose rows follow its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Worded {
    /// An interim mark, whose place for its date follows the words.
    Mark,
    /// A milestone or an interval, whose caption says its dates and its description.
    Rider(Role),
    /// A today marker, whose word stands at its handle.
    Flag,
}

impl Worded {
    /// The document's masters of such shapes, by their `ID`. No shape of a page is read.
    pub(super) fn masters(doc: &Document) -> HashMap<u32, Worded> {
        doc.masters.iter().filter_map(|master| Some((master.id, Worded::of(stencil::known_master(master)?.1.id)?))).collect()
    }

    fn of(master: &str) -> Option<Worded> {
        if master == "timeline.interim" {
            return Some(Worded::Mark);
        }
        match Role::of(master)? {
            Role::Today => Some(Worded::Flag),
            role => (role.is_milestone() || role.is_interval()).then_some(Worded::Rider(role)),
        }
    }
}

/// Writes the captions of the milestones and intervals among `changed` whose rows say other words than before. A caption that a person wrote says what they wrote, and one on a locked layer stays. → the
/// timelines, each with its place, that have a mark whose date shows other words.
pub(super) fn follow(after: &mut Document, before: &Document, page: u32, changed: &[Led<Worded>]) -> Result<BTreeMap<u32, ShapeRef>, Problem> {
    let mut captions = Vec::new();
    let mut timelines = BTreeMap::new();
    {
        let (was, is) = (Reader::new(before), Reader::new(after));
        let mut locks = Locks::default();
        for led in changed {
            let (Some(old), Some(new)) = (before.shape(&led.was), after.shape(&led.is)) else { continue };
            let sheets = (SheetRef::Shape(led.was.clone()), SheetRef::Shape(led.is.clone()));
            match led.leader {
                Worded::Mark if !same_words(old, new) => {
                    let named = held_number(&is, &sheets.1, &user("Timeline")).and_then(id_of);
                    if let Some(id) = named
                        && let Some(at) = page_index::find_shape(after, page, id)
                    {
                        timelines.insert(id, at);
                    }
                }
                Worded::Mark | Worded::Flag => {}
                Worded::Rider(role) => {
                    let told = Caption::read(&is, &sheets.1, role).retold(&Caption::read(&was, &sheets.0, role), new);
                    if !told.is_empty() && step::locked_layer(&is, &mut locks, page, &led.is).is_none() {
                        captions.extend(told.into_iter().map(|(member, words)| (led.is.child(member), words)));
                    }
                }
            }
        }
    }
    for (at, words) in captions {
        draw::set_text_at(after, page, &at, &words)?;
    }
    Ok(timelines)
}

/// Whether the last members of two shapes, which show their words, hold the same words in the same letters.
fn same_words(old: &Shape, new: &Shape) -> bool {
    let (Some(old), Some(new)) = (old.children.iter().next_back(), new.children.iter().next_back()) else { return true };
    let letters = |shape: &Shape| shape.sheet.section(&SectionKey::new("Character", None)).cloned();
    Arc::ptr_eq(old, new) || (old.text == new.text && letters(old) == letters(new))
}
