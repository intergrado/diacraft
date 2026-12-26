//! Which pages the file holds and what each of them is: one walk of the pages asked for, in the order of the tabs, over the activities that lead to a page.
//!
//! A page is a process of its own, or what one activity holds, or it is left out. The walk decides from plain values alone, so that a ring of pages is a ring of numbers: each page has one
//! place, a link is looked at once, and the way up from a page is never longer than the sub-processes that a file may hold one in another.

mod walk;

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use diacraft_sort::SharedSort as _;

use walk::Walk;

/// What a page asked for says to the walk.
#[derive(Clone, Debug, Default)]
pub(super) struct Sheet {
    /// The page's `ID`.
    pub(super) page: u32,
    pub(super) holds_element: bool,
    /// How many sub-processes the page holds one in another, a collapsed one too.
    pub(super) tall: usize,
    /// Its activities in the file that lead to a page, in drawing order.
    pub(super) ties: Vec<Tie>,
}

/// An activity that leads to a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Tie {
    /// Its place in the elements of its page.
    pub(super) element: usize,
    /// The `ID` of the page it leads to.
    pub(super) to: u32,
    pub(super) how: How,
    /// How many sub-processes of the page there are from the outermost that holds it to itself.
    pub(super) level: usize,
}

/// How an activity has its page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum How {
    /// The page is what a collapsed sub-process holds.
    Embedded,
    /// A call activity calls the page's process.
    Reusable,
    /// An expanded sub-process holds what is drawn inside it, and the file cannot say that it leads to a page.
    Expanded,
}

/// What a page is in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// A process of its own.
    Own,
    /// What the activity `element` of the sheet `sheet` holds. `depth` sub-processes with a page lead down to it.
    Inside {
        sheet: usize,
        element: usize,
        depth: usize,
    },
    LeftOut,
}

/// What the walk has decided. The places are those of the sheets it was given.
#[derive(Clone, Debug, Default)]
pub(super) struct Plan {
    /// For each sheet what it is.
    pub(super) places: Vec<Place>,
    /// The sheet that each activity, by its own sheet and its place there, holds or calls.
    pub(super) led: HashMap<(usize, usize), usize>,
    /// The activities whose tie to a page the file cannot say, by their sheet and their place there.
    pub(super) lost: Vec<(usize, usize)>,
    /// The `ID`s of the pages that activities lead to and that were not asked for, each once, with the first such activity.
    pub(super) not_chosen: Vec<(u32, usize, usize)>,
}

impl Plan {
    /// Decides for `sheets`, the pages asked for in the order of the tabs. `is_process` says of the `ID` of a page that was not asked for whether it could have been: a background page never can.
    pub(super) fn of(sheets: &[Sheet], is_process: impl Fn(u32) -> bool) -> Plan {
        let mut places: HashMap<u32, usize> = HashMap::with_capacity(sheets.len());
        for (at, sheet) in sheets.iter().enumerate() {
            places.entry(sheet.page).or_insert(at);
        }
        let mut walk = Walk { holder: vec![None; sheets.len()], tall: sheets.iter().map(|sheet| sheet.tall).collect() };
        for (sheet, tie) in ties(sheets).filter(|(_, tie)| tie.how == How::Embedded) {
            if let Some(to) = places.get(&tie.to) {
                walk.hold(sheet, *tie, *to);
            }
        }

        let mut plan = Plan::default();
        let mut reached = HashSet::new();
        let mut missed = HashSet::new();
        for (sheet, tie) in ties(sheets) {
            let activity = (sheet, tie.element);
            let Some(to) = places.get(&tie.to).copied() else {
                if tie.how == How::Expanded || !is_process(tie.to) {
                    plan.lost.push(activity);
                } else if missed.insert(tie.to) {
                    plan.not_chosen.push((tie.to, sheet, tie.element));
                }
                continue;
            };
            reached.insert(to);
            let holder = walk.holder.get(to).copied().flatten();
            let is_said = match tie.how {
                How::Embedded => holder.is_some_and(|(of, by)| (of, by.element) == activity),
                How::Reusable => holder.is_none(),
                How::Expanded => false,
            };
            if is_said {
                plan.led.insert(activity, to);
            } else {
                plan.lost.push(activity);
            }
        }
        plan.places = sheets.iter().enumerate().map(|(at, sheet)| walk.place(at, sheet.holds_element || reached.contains(&at))).collect();
        plan
    }

    /// The sheets in the file, those that lie deepest first, so that what an activity holds is made before the activity.
    pub(super) fn deepest_first(&self) -> Vec<usize> {
        let depth = |place: &Place| if let Place::Inside { depth, .. } = place { *depth } else { 0 };
        let mut sheets: Vec<(usize, usize)> =
            self.places.iter().enumerate().filter(|(_, place)| **place != Place::LeftOut).map(|(at, place)| (depth(place), at)).collect();
        sheets.shared_sort_by_key(|(depth, at)| (Reverse(*depth), *at));
        sheets.into_iter().map(|(_, at)| at).collect()
    }

    /// Counts the tie of an activity among those that the file cannot say, when what it calls turns out to have no process.
    pub(super) fn lose(&mut self, sheet: usize, element: usize) {
        self.led.remove(&(sheet, element));
        self.lost.push((sheet, element));
    }
}

/// Every tie of `sheets` with its sheet, in the order of the tabs and then the drawing order.
fn ties(sheets: &[Sheet]) -> impl Iterator<Item = (usize, &Tie)> {
    sheets.iter().enumerate().flat_map(|(at, sheet)| sheet.ties.iter().map(move |tie| (at, tie)))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/pages/tests.rs"]
mod tests;
