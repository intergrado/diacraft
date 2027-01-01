//! What of the details goes into a file, and on which of its elements.

use std::collections::{HashMap, HashSet};

use super::Details;
use super::beside::Verdict;
use super::detail::{Detail, What};
use super::ends::Ends;
use super::fitting::Fitting;
use super::fittings::Fittings;
use super::own::Facts;
use super::piece::Piece;
use super::references::{Entry, References, Scope, Target};
use super::roots::place_of;
use super::rows::Stand;
use super::settle::Answer;
use crate::limits::KeepLimits;
use crate::model::{Measure, NamedRoot};
use crate::write::contents::Contents;
use crate::write::model::{File, Key, Text};
use crate::write::part::{Part, Place};
use crate::write::settings::{Given, Holders, Visit};
use crate::write::{Ids, first_holder};

/// What a plan is made of: the file, its ids, whose details it has, and its elements in their order.
#[derive(Clone, Copy)]
pub(in crate::write) struct Asked<'a> {
    pub(in crate::write) file: &'a File,
    pub(in crate::write) contents: &'a Contents<'a>,
    pub(in crate::write) ids: &'a Ids,
    pub(in crate::write) holders: &'a Holders<'a>,
    pub(in crate::write) visits: &'a [Visit],
    /// Which part each element gets.
    pub(in crate::write) places: &'a HashMap<Place, Given<'a>>,
    pub(in crate::write) limits: &'a KeepLimits,
}

/// The details that go into a file. What is left out falls with all that needs it, so that every closed reference of what is left leads to an element of the file.
pub(in crate::write) struct Plan<'f, 'a> {
    pub(super) asked: Asked<'a>,
    pub(super) pieces: Vec<Piece<'f, 'a>>,
    /// The elements in the details, those of one detail one after the other.
    pub(super) inner: Vec<Inner>,
    /// Where each word in the details leads, in the order of the details.
    pub(super) words: Vec<Answer>,
    pub(super) references: References<'a>,
    /// What got another id than its row says.
    replaced: HashSet<Key>,
    /// The root elements that the entries name: by the entry the lists of its names, and by the list the places by the ids.
    pub(super) lists: HashMap<Entry, Vec<*const [NamedRoot]>>,
    pub(super) leads: HashMap<*const [NamedRoot], HashMap<&'a str, usize>>,
    /// What the lines to data end on.
    pub(super) ends: Ends,
    /// The details of each element that are in the file, by the number of the element, in their order.
    pub(super) by_visit: HashMap<usize, Vec<usize>>,
    /// What all details looked at have together.
    size: Measure,
    is_full: bool,
    /// The element whose details were the first that no file has room for, by its number.
    full_from: Option<usize>,
    /// How many ids of the details the file has.
    ids: u64,
    pub(super) left_out: HashSet<Key>,
}

/// An element in a detail.
pub(super) struct Inner {
    pub(super) piece: usize,
    /// Its id in the new file.
    pub(super) id: Option<Text>,
    pub(super) is_out: bool,
}

/// Whose a detail is, and the element that it goes to.
struct Whose {
    holder: Key,
    entry: Entry,
    visit: usize,
    process: Option<usize>,
}

impl<'f, 'a> Plan<'f, 'a> {
    /// The details of `asked` that may stand in the file, before any limit. `left_out` has the holders of those that no element gets.
    pub(in crate::write) fn of(asked: Asked<'a>, fittings: &'f Fittings<'a>, left_out: HashSet<Key>) -> Plan<'f, 'a> {
        let mut plan = Plan {
            asked,
            pieces: Vec::new(),
            inner: Vec::new(),
            words: Vec::new(),
            references: References::default(),
            replaced: asked.ids.replaced().iter().copied().collect(),
            lists: HashMap::new(),
            leads: HashMap::new(),
            ends: Ends::default(),
            by_visit: HashMap::new(),
            size: Measure::default(),
            is_full: false,
            full_from: None,
            ids: 0,
            left_out,
        };
        let facts = Facts::of(asked.file, asked.contents);
        plan.names();
        plan.roots(fittings);
        let mut process = None;
        for (number, visit) in asked.visits.iter().enumerate() {
            match visit.name {
                "bpmn:process" => process = Some(number),
                "bpmndi:BPMNDiagram" => process = None,
                _ => {}
            }
            plan.drawn(visit, process, &facts);
            if let Some(given) = asked.places.get(&visit.at)
                && let Some(fitting) = fittings.parts.get(&(std::ptr::from_ref(given.part), visit.local()))
            {
                plan.element((number, visit), process, given.holder, fitting, &facts);
            }
        }
        plan.settle(&facts);
        plan
    }

    /// Notes which root elements each entry names.
    fn names(&mut self) {
        let holders = self.asked.holders.names().into_iter().map(|(key, names)| (Entry::Holder(key), names));
        let roots = self.asked.file.roots.iter().enumerate().map(|(at, root)| (Entry::Root(at), root.settings.names.as_slice()));
        for (entry, names) in holders.chain(roots).filter(|(_, names)| !names.is_empty()) {
            let list = std::ptr::from_ref(names);
            self.lists.entry(entry).or_default().push(list);
            self.leads.entry(list).or_insert_with(|| names.iter().filter_map(|named| Some((named.id.as_ref(), place_of(named)?))).collect());
        }
    }

    /// Takes the root elements that an entry leads to, and those of the whole drawing.
    fn roots(&mut self, fittings: &'f Fittings<'a>) {
        let mut holders: HashMap<usize, Key> = HashMap::new();
        let mut order = Vec::new();
        let ids = self.asked.ids;
        let of_document = self.asked.file.roots.iter().enumerate().filter(|(_, root)| root.is_of_document).map(|(at, _)| (Key::Definitions, at));
        // Of several holders of one entry the first has said it for all.
        let mut read = HashSet::new();
        let named = self.asked.holders.names().into_iter().filter(|(_, names)| read.insert(std::ptr::from_ref(*names)));
        let named = named.flat_map(|(key, names)| names.iter().filter_map(place_of).map(move |at| (key, at)));
        let mut waiting: Vec<(Key, usize)> = Vec::new();
        for first in of_document.chain(named) {
            waiting.push(first);
            while let Some((key, at)) = waiting.pop() {
                let Some(at) = ids.root(at).filter(|at| !holders.contains_key(at)) else { continue };
                holders.insert(at, key);
                order.push((key, at));
                let names = self.asked.file.roots.get(at).map(|root| root.settings.names.as_slice()).unwrap_or_default();
                waiting.extend(names.iter().filter_map(place_of).map(|at| (key, at)));
            }
        }
        for (holder, at) in order {
            let detail = fittings.roots.get(at).and_then(Option::as_ref);
            let is_of_document = self.asked.file.roots.get(at).is_some_and(|root| root.is_of_document);
            let root = (Key::Definitions, Part::Root(at));
            let Some(detail) = detail.filter(|detail| self.has_room(detail, root)) else {
                self.note_full(0);
                // What names another that is left out tells of it.
                if is_of_document {
                    self.left_out.insert(holder);
                }
                continue;
            };
            let entry = Entry::Root(at);
            self.take(detail, root, Whose { holder, entry, visit: 0, process: None }, &[Scope::Entry(entry)]);
        }
    }

    /// Notes the element that `visit` is among those that a reference may lead to, when the drawing has a row for the id that it had.
    fn drawn(&mut self, visit: &'a Visit, process: Option<usize>, facts: &Facts<'a>) {
        let key = visit.at.0;
        if visit.at.1 != Part::Itself {
            return;
        }
        if let (Some(old), Some(id)) = (facts.old_ids.get(&key), self.asked.ids.id(key)) {
            let scopes = [Scope::Own(key), Scope::Drawn(None), Scope::Drawn(process)];
            let count = if process.is_some() { 3 } else { 2 };
            let target = Target { id: Text::from(id), inner: None };
            self.references.add((visit.local(), old), target, id != *old, scopes.get(..count).unwrap_or_default());
        }
    }

    /// Takes the details in `fitting`, those of `holder`, for the element with the number `number` that `visit` is.
    fn element(&mut self, (number, visit): (usize, &'a Visit), process: Option<usize>, holder: Key, fitting: &'f Fitting<'a>, facts: &Facts<'a>) {
        let entry = Entry::Holder(holder);
        let scopes = [Scope::Entry(entry), Scope::Details(None), Scope::Details(process)];
        let scopes = scopes.get(..if process.is_some() { 3 } else { 2 }).unwrap_or_default();
        if fitting.lacks {
            self.left_out.insert(holder);
        }
        if let (Some(old), Some(id)) = (fitting.id, self.asked.ids.part(visit.at)) {
            if !has_row(visit.at) {
                self.ids = self.ids.saturating_add(1);
                self.references.add((visit.local(), old), Target { id: Text::from(id), inner: None }, id != old, scopes);
            } else if id != old {
                self.left_out.insert(holder);
            }
        }
        let mut beside = facts.beside(visit);
        for detail in &fitting.details {
            if !self.has_room(detail, visit.at) {
                self.left_out.insert(holder);
                self.note_full(number);
                if self.is_full {
                    return;
                }
                continue;
            }
            let stand = facts.stand(visit.at, detail);
            // Whoever was taken out of the row is no role of the activity any more, and nobody is told.
            let verdict = if stand == Some(Stand::Gone) { Verdict::Silent } else { beside.verdict(detail) };
            match verdict {
                Verdict::Silent => {}
                Verdict::Out => {
                    self.left_out.insert(holder);
                }
                Verdict::Take { own, says } => {
                    self.take(detail, visit.at, Whose { holder, entry, visit: number, process }, scopes);
                    if let Some(piece) = self.pieces.last_mut() {
                        (piece.own, piece.says) = (own, says);
                        piece.role = if let Some(Stand::Says(role)) = stand { Some(role) } else { None };
                    }
                }
            }
        }
    }

    /// Whether `detail`, one of the element at `at`, may still be looked at, and everything in it has its id. The first that is too much ends it: no file has room for what comes after it.
    fn has_room(&mut self, detail: &Detail<'_>, at: Place) -> bool {
        let sum = self.size.with(detail.size, self.asked.limits).filter(|_| !self.is_full);
        self.is_full = sum.is_none();
        self.size = sum.unwrap_or(self.size);
        let has_ids =
            if let What::Child { number, .. } = detail.what { self.asked.ids.inner(at, number).len() == detail.ids().count() } else { true };
        !self.is_full && has_ids
    }

    /// Notes that the element with the number `visit` has the first detail that no file has room for, when that is so.
    fn note_full(&mut self, visit: usize) {
        self.full_from = self.full_from.or(self.is_full.then_some(visit));
    }

    /// Takes `detail`, one of the element at `at`. `scopes` are those in which a reference finds the elements in it.
    fn take(&mut self, detail: &'f Detail<'a>, at: Place, whose: Whose, scopes: &[Scope]) {
        let (piece, first) = (self.pieces.len(), self.inner.len());
        self.inner.extend(detail.walk.inner.iter().map(|_| Inner { piece, id: None, is_out: false }));
        if let What::Child { number, .. } = detail.what {
            let given = self.asked.ids.inner(at, number);
            for ((inner, name, old), id) in detail.ids().zip(given) {
                let inner = first.saturating_add(inner);
                self.references.add((name, old), Target { id: Text::clone(id), inner: Some(inner) }, id.as_ref() != old, scopes);
                if let Some(inner) = self.inner.get_mut(inner) {
                    inner.id = Some(Text::clone(id));
                }
            }
        }
        let is_new = match whose.entry {
            Entry::Holder(_) => self.replaced.contains(&at.0),
            Entry::Root(_) => {
                self.inner.get(first).and_then(|inner| inner.id.as_deref()) != detail.walk.inner.first().and_then(|inner| inner.el.attr("id"))
            }
        };
        let words = self.words.len();
        self.words.extend(detail.walk.words.iter().map(|_| Answer::AsItIs));
        let Whose { holder, entry, visit, process } = whose;
        self.pieces.push(Piece {
            detail,
            holder,
            entry,
            visit,
            process,
            is_new,
            inner: first,
            words,
            own: None,
            says: None,
            role: None,
            trigger: None,
            is_out: false,
            lacks: false,
        });
    }

    /// The details that go to the element with the number `visit`, by their numbers, in the order of the file: first the attributes, and then the children.
    pub(in crate::write) fn at(&self, visit: usize) -> &[usize] {
        self.by_visit.get(&visit).map(Vec::as_slice).unwrap_or_default()
    }

    /// Whether a detail of the element with the number `visit`, or of one before it, was more than any file has room for. What stands behind that detail has no room either.
    pub(in crate::write) fn is_full_at(&self, visit: usize) -> bool {
        self.full_from.is_some_and(|from| from <= visit)
    }

    /// The element of the writer's own in whose place the detail with the number `piece` stands: that of a name in a row.
    pub(in crate::write) fn stands_for(&self, piece: usize) -> Option<Place> {
        let one = self.pieces.get(piece)?;
        Some((self.asked.visits.get(one.visit)?.at.0, Part::Role(one.role?)))
    }

    /// The end of the plan, when the file has all that is left of it.
    pub(in crate::write) fn finish(self) -> Details {
        let written = self.by_visit.values().map(Vec::len).fold(0_usize, usize::saturating_add);
        let mut left_out: Vec<Key> = self.left_out.into_iter().collect();
        left_out.sort_by(|one, other| first_holder(*one, *other));
        Details { written: u64::try_from(written).unwrap_or(u64::MAX).saturating_add(self.ids), left_out }
    }
}

/// Whether the drawing has a row for the id of the element at `at`, so that its details have none.
pub(super) fn has_row(at: Place) -> bool {
    at.1 == Part::Itself && !matches!(at.0, Key::Resource(_) | Key::OtherResource(_))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/details/plan/tests.rs"]
mod tests;
