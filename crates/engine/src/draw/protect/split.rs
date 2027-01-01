//! What a delete or a cut takes of the shapes it names, by their locks ([`split_deletable`]).

use std::collections::HashMap;

use diacraft_doc::{Document, SheetRef};

use super::{GroupDelete, Lock, MAX_LOOKED_INSIDE, Passed, Why, is_on, locked_group_above, locked_member, name_of};
use crate::draw::Problem;
use crate::draw::callouts::staying::has_callouts;
use crate::draw::container::holds_members;
use crate::draw::read::Reader;
use crate::draw::scan;

/// The shapes a delete or a cut names, split by what the locks let it take ([`split_deletable`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Split {
    /// The free shapes, in the order named.
    pub(crate) free: Vec<u32>,
    /// The shapes passed over.
    pub(crate) passed: Vec<Passed>,
    /// Whether a free one holds members as a container does (only then is what it takes looked for: a walk of the page).
    pub(crate) holders: bool,
    /// The shapes passed over for their own `LockDelete` that hold members as a container or a list does: each still gives up the free shapes it holds.
    pub(crate) kept_holders: Vec<u32>,
    /// Whether a free one, or a shape inside it, has a callout.
    pub(crate) tied: bool,
}

/// The shapes `ids` a delete or a cut names, split by what the locks let it take: a shape whose `LockDelete` is on and a member
/// of a group that holds `LockGroup` at any level above it are passed over; a group that holds a member locked against deletion goes as `policy` says
/// ([`GroupDelete`]). A group that holds `LockGroup` itself is deleted. What the containers and the lists among the free ones take, and what the ones passed over
/// for their own `LockDelete` give up (`kept_holders`), the caller finds ([`deletable()`](crate::draw::protect::deletable())). Each `ID` is looked at once, however
/// often it is named; the free shapes keep their doubles.
pub(crate) fn split_deletable(doc: &Document, page: u32, ids: &[u32], policy: GroupDelete) -> Result<Split, Problem> {
    if ids.is_empty() {
        return Ok(Split::default());
    }
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let mut split = Split { free: Vec::with_capacity(ids.len()), ..Split::default() };
    // Whether each `ID` already looked at was passed over: a shape named again takes the answer it got, and a group is walked once.
    let mut answers: HashMap<u32, bool> = HashMap::with_capacity(ids.len());
    let mut budget = MAX_LOOKED_INSIDE;
    for id in ids {
        if let Some(passed) = answers.get(id) {
            if !passed {
                split.free.push(*id);
            }
            continue;
        }
        let Some(at) = named.get(*id) else {
            split.free.push(*id);
            continue;
        };
        let why = if is_on(&reader, &SheetRef::Shape(at.clone()), Lock::Delete) {
            Some(Why::Own(Lock::Delete))
        } else if let Some(group) = locked_group_above(doc, &reader, at) {
            Some(Why::InGroup { group })
        } else if policy == GroupDelete::Refuse {
            locked_member(doc, &reader, at, &mut budget)?.map(|member| Why::Holds { member, lock: Lock::Delete })
        } else {
            None
        };
        answers.insert(*id, why.is_some());
        match why {
            Some(why) => {
                if why == Why::Own(Lock::Delete) && holds_members(&reader, Some(at.clone())) {
                    split.kept_holders.push(*id);
                }
                split.passed.push(Passed { id: *id, name: name_of(doc, at, *id), why });
            }
            None => {
                split.holders = split.holders || holds_members(&reader, Some(at.clone()));
                split.tied = split.tied || has_callouts(doc, at)?;
                split.free.push(*id);
            }
        }
    }
    Ok(split)
}
