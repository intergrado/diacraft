//! Where every word in the details leads, and what falls with a reference that leads nowhere.

use std::collections::{HashMap, HashSet, VecDeque};

use super::detail::What;
use super::inner::{Leads, Word};
use super::own::Facts;
use super::piece::Piece;
use super::plan::Plan;
use super::references::{Asked, Entry, Scope, Target};
use crate::model::NamedRoot;
use crate::schema::Kind;
use crate::write::model::{Key, Text};
use crate::write::part::Part;
use crate::write::settings::holder;

/// The references that reach no other process, though they find what is not in one.
const NEAR: [&str; 3] = ["activityRef", "sourceRef", "targetRef"];

/// Where a word in a detail leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Answer {
    /// It is written as it stands.
    AsItIs,
    To(Target),
    /// Nowhere: it is not written.
    Nowhere,
}

/// Something that is left out.
enum Gone {
    Word(usize),
    Inner(usize),
    Piece(usize),
}

/// What is left out, and what is still to be seen to because of it.
struct Fall {
    waiting: Vec<Gone>,
    /// The words that lead to each element in a detail.
    led_by: HashMap<usize, Vec<usize>>,
    /// The detail of each word.
    pieces: Vec<usize>,
    /// How many are left at a place where one has to be, by the element round it and the number of the place.
    left: HashMap<(usize, usize), usize>,
}

/// Where the references of one detail find elements.
#[derive(Default)]
struct Places {
    before: Vec<(u8, Scope)>,
    process: Option<usize>,
    /// Whether the detail says how an activity repeats, so that its references reach no other process.
    is_in_loop: bool,
    lists: Vec<*const [NamedRoot]>,
}

impl<'a> Plan<'_, 'a> {
    /// Finds where every word leads, and leaves out what cannot stand without one that leads nowhere.
    pub(super) fn settle(&mut self, facts: &Facts<'a>) {
        let seen = self.find_ends(facts);
        let mut nowhere: Vec<Gone> = seen.fallen.into_iter().map(Gone::Piece).collect();
        for piece in 0..self.pieces.len() {
            let Some(one) = self.pieces.get(piece).filter(|_| !seen.ends.contains(&piece)) else { continue };
            let (detail, first) = (one.detail, one.words);
            let places = self.places(piece, facts);
            for (number, word) in detail.walk.words.iter().enumerate() {
                let answer = self.answer(piece, word, &places);
                let number = first.saturating_add(number);
                if answer == Answer::Nowhere {
                    nowhere.push(Gone::Word(number));
                } else if let Some(place) = self.words.get_mut(number) {
                    *place = answer;
                }
            }
        }
        for (piece, one) in self.pieces.iter_mut().enumerate() {
            let (Some(own), What::Attribute { value, form, .. }) = (&one.own, one.detail.what) else { continue };
            let says = match self.words.get(one.words).filter(|_| !one.detail.walk.words.is_empty()) {
                Some(Answer::To(target)) => target.id.as_ref(),
                _ => value,
            };
            // What the drawing says as well is said once, and nobody is told.
            if form.says_the_same(says, own) {
                one.is_out = true;
            } else {
                nowhere.push(Gone::Piece(piece));
            }
        }
        nowhere.extend(self.take_triggers().into_iter().map(Gone::Piece));
        self.leave_out(nowhere);
    }

    /// The scopes in which the references of the detail `piece` find elements, each with the number of its place in the order. The root elements that its entry names stand between
    /// the third and the fourth.
    fn places(&self, piece: usize, facts: &Facts<'a>) -> Places {
        let Some(one) = self.pieces.get(piece) else { return Places::default() };
        let at = self.asked.visits.get(one.visit).map(|visit| visit.at);
        let mut before = vec![(1, Scope::Entry(one.entry))];
        if let Some(line) = at.and_then(|at| facts.line(at)) {
            for end in [line.node, line.data] {
                before.extend([(2, Scope::Own(end)), (2, Scope::Entry(Entry::Holder(holder(end))))]);
            }
        }
        before.extend(one.process.map(|process| (3, Scope::Drawn(Some(process)))));
        Places {
            before,
            process: one.process,
            is_in_loop: at.is_some_and(|(_, part)| part == Part::Loop),
            lists: self.lists.get(&one.entry).cloned().unwrap_or_default(),
        }
    }

    fn answer(&mut self, piece: usize, word: &Word<'a>, places: &Places) -> Answer {
        let Some(one) = self.pieces.get(piece) else { return Answer::AsItIs };
        let (detail, is_new) = (one.detail, one.is_new);
        if let Some(resource) = self.resource(one, word) {
            return Answer::To(resource);
        }
        let named = |plan: &Self| {
            let lead = |list: &*const [NamedRoot]| plan.leads.get(list)?.get(&*word.says).copied();
            places.lists.iter().find_map(lead).and_then(|root| plan.asked.ids.root(root)).map(|root| Scope::Entry(Entry::Root(root)))
        };
        match word.leads {
            Leads::Type | Leads::Open { kind: None, .. } => Answer::AsItIs,
            // It is a word like any other, unless it names a root element that is kept.
            Leads::Open { kind: Some(kind), .. } => {
                let Some(root) = named(self) else { return Answer::AsItIs };
                self.ask(word, kind, is_new, &[(1, root)]).map_or(Answer::AsItIs, Answer::To)
            }
            Leads::Closed { kind, .. } => {
                let name = word.attribute.or_else(|| Some(detail.walk.inner.get(word.inner?)?.el.local()));
                let is_near = places.process.is_some() && (places.is_in_loop || name.is_some_and(|name| NEAR.contains(&name)));
                let mut scopes = places.before.clone();
                scopes.extend((!is_near).then_some((4, Scope::Drawn(None))));
                scopes.extend(named(self).map(|root| (5, root)));
                scopes.extend(places.process.map(|process| (6, Scope::Details(Some(process)))));
                scopes.extend((!is_near).then_some((7, Scope::Details(None))));
                self.ask(word, kind, is_new, &scopes).map_or(Answer::Nowhere, Answer::To)
            }
        }
    }

    /// The resource that `word` names, when `one` is a role that says a name of a row: it is known which that is, whatever else had its id.
    fn resource(&self, one: &Piece<'_, '_>, word: &Word<'_>) -> Option<Target> {
        let role = one.role?;
        let named = one.detail.walk.inner.get(word.inner?).filter(|inner| inner.within == Some(0) && inner.el.is("resourceRef"));
        let id = named.and_then(|_| self.asked.ids.part((role.resource, Part::Itself)))?;
        Some(Target { id: Text::from(id), inner: None })
    }

    fn ask(&mut self, word: &Word<'a>, kind: Kind, is_new: bool, places: &[(u8, Scope)]) -> Option<Target> {
        self.references.find(&Asked { id: &word.says, kind, is_new, places }).cloned()
    }

    /// Leaves out the details `pieces`, which do not fit into the file, with all that cannot stand without them.
    pub(in crate::write) fn drop(&mut self, pieces: &[usize]) {
        self.leave_out(pieces.iter().map(|piece| Gone::Piece(*piece)).collect());
    }

    /// Leaves out every detail.
    pub(in crate::write) fn drop_all(&mut self) {
        self.leave_out((0..self.pieces.len()).map(Gone::Piece).collect());
    }

    /// Leaves out `gone` and all that cannot stand without it, and finds what the file has of the rest.
    fn leave_out(&mut self, gone: Vec<Gone>) {
        let mut fall = Fall { waiting: gone, led_by: HashMap::new(), pieces: Vec::with_capacity(self.words.len()), left: HashMap::new() };
        for (number, piece) in self.pieces.iter().enumerate() {
            fall.pieces.extend(piece.detail.walk.words.iter().map(|_| number));
        }
        for (number, word) in self.words.iter().enumerate() {
            if let Answer::To(Target { inner: Some(inner), .. }) = word {
                fall.led_by.entry(*inner).or_default().push(number);
            }
        }
        // Each step leaves something out for good, so this ends.
        while let Some(gone) = fall.waiting.pop() {
            match gone {
                Gone::Word(word) => self.leave_word(word, &mut fall),
                Gone::Inner(inner) => self.leave_inner(inner, &mut fall),
                Gone::Piece(piece) => self.leave_piece(piece, &mut fall),
            }
        }
        self.arrange();
    }

    fn leave_word(&mut self, number: usize, fall: &mut Fall) {
        let Some(answer) = self.words.get_mut(number).filter(|answer| **answer != Answer::Nowhere) else { return };
        let Some(piece) = fall.pieces.get(number).copied() else { return };
        let Some(one) = self.pieces.get_mut(piece).filter(|one| !one.is_out) else { return };
        let Some(word) = one.detail.walk.words.get(number.saturating_sub(one.words)) else { return };
        let Leads::Closed { is_required, .. } = word.leads else {
            *answer = Answer::AsItIs;
            return;
        };
        let inner = word.inner.map(|inner| one.inner.saturating_add(inner));
        if inner.and_then(|inner| self.inner.get(inner)).is_some_and(|inner| inner.is_out) {
            return;
        }
        *answer = Answer::Nowhere;
        one.lacks = true;
        match inner {
            None => fall.waiting.push(Gone::Piece(piece)),
            Some(inner) if is_required || word.attribute.is_none() => fall.waiting.push(Gone::Inner(inner)),
            Some(_) => {}
        }
    }

    fn leave_inner(&mut self, number: usize, fall: &mut Fall) {
        let Some(piece) = self.inner.get(number).filter(|inner| !inner.is_out).map(|inner| inner.piece) else { return };
        let Some(one) = self.pieces.get_mut(piece) else { return };
        let (first, walk) = (one.inner, &one.detail.walk.inner);
        one.lacks = true;
        let local = number.saturating_sub(first);
        let Some(me) = walk.get(local) else { return };
        let Some(within) = me.within else {
            fall.waiting.push(Gone::Piece(piece));
            return;
        };
        self.take_out(number..first.saturating_add(me.end), fall);
        // What the schema asks for has to be there, or the element round it goes too.
        let siblings = || walk.iter().enumerate().take(walk.get(within).map_or(0, |round| round.end)).skip(within);
        let is_there = |plan: &Self, number: usize| plan.inner.get(first.saturating_add(number)).is_some_and(|inner| !inner.is_out);
        if me.place.is_required {
            let left = fall.left.entry((first.saturating_add(within), me.at)).or_insert_with(|| {
                let alike = siblings().filter(|(number, one)| one.within == Some(within) && one.at == me.at && is_there(self, *number));
                alike.count().saturating_add(1)
            });
            *left = left.saturating_sub(1);
            if *left == 0 {
                fall.waiting.push(Gone::Inner(first.saturating_add(within)));
            }
        }
        if !me.place.is_many {
            let behind = siblings().filter(|(_, one)| one.within == Some(within) && one.at == me.at.saturating_add(1) && one.place.follows());
            fall.waiting.extend(behind.map(|(number, _)| Gone::Inner(first.saturating_add(number))));
        }
    }

    fn leave_piece(&mut self, number: usize, fall: &mut Fall) {
        let Some(one) = self.pieces.get_mut(number).filter(|one| !one.is_out) else { return };
        (one.is_out, one.lacks) = (true, true);
        let all = one.inner..one.inner.saturating_add(one.detail.walk.inner.len());
        self.take_out(all, fall);
        fall.waiting.extend(self.with_end(number).iter().copied().map(Gone::Piece));
    }

    /// Takes the elements `all` out, and lets every reference to one of them lead nowhere.
    fn take_out(&mut self, all: std::ops::Range<usize>, fall: &mut Fall) {
        for number in all {
            let Some(inner) = self.inner.get_mut(number).filter(|inner| !inner.is_out) else { continue };
            inner.is_out = true;
            fall.waiting.extend(fall.led_by.remove(&number).unwrap_or_default().into_iter().map(Gone::Word));
        }
    }

    /// Finds the root elements that something in the file leads to, in the order of their first use and then those of the whole drawing, and lists what is left for each element.
    fn arrange(&mut self) {
        let is_of_document = |at: usize| self.asked.file.roots.get(at).is_some_and(|root| root.is_of_document);
        let (mut used, mut order) = (HashSet::new(), Vec::new());
        let firsts = self.numbers(|piece| piece.root().is_none());
        let mut of_document = self.numbers(|piece| piece.root().is_some_and(is_of_document));
        // They stand in the order of the drawing, whichever entry led to them first.
        of_document.sort_by_key(|number| self.pieces.get(*number).and_then(Piece::root));
        for first in firsts.into_iter().chain(of_document) {
            let mut waiting = VecDeque::from([first]);
            while let Some(number) = waiting.pop_front() {
                let Some(piece) = self.pieces.get(number) else { continue };
                if piece.root().is_some() && !used.insert(number) {
                    continue;
                }
                if piece.is_out {
                    continue;
                }
                order.push(number);
                let words = piece.words..piece.words.saturating_add(piece.detail.walk.words.len());
                let led = self.words.get(words).unwrap_or_default().iter().filter_map(|word| self.root_behind(word));
                waiting.extend(led);
            }
        }
        let mut by_visit: HashMap<usize, Vec<usize>> = HashMap::new();
        for number in order {
            if let Some(piece) = self.pieces.get(number) {
                by_visit.entry(piece.visit).or_default().push(number);
            }
        }
        let place =
            |number: &usize| self.pieces.get(*number).map(|piece| if let What::Child { at, .. } = piece.detail.what { Some(at) } else { None });
        by_visit.values_mut().for_each(|pieces| pieces.sort_by_key(place));
        let told = |(number, piece): &(usize, &Piece<'_, '_>)| piece.lacks && (piece.root().is_none() || used.contains(number));
        let told: Vec<Key> = self.pieces.iter().enumerate().filter(told).map(|(_, piece)| piece.holder).collect();
        self.left_out.extend(told);
        self.by_visit = by_visit;
        self.place_ports();
    }

    /// The numbers of the details for which `wanted` holds.
    fn numbers(&self, wanted: impl Fn(&Piece<'_, '_>) -> bool) -> Vec<usize> {
        self.pieces.iter().enumerate().filter(|(_, piece)| wanted(piece)).map(|(number, _)| number).collect()
    }

    /// The detail that is the root element which `word` leads to, or into.
    fn root_behind(&self, word: &Answer) -> Option<usize> {
        let Answer::To(Target { inner: Some(inner), .. }) = word else { return None };
        let piece = self.inner.get(*inner).filter(|inner| !inner.is_out)?.piece;
        self.pieces.get(piece)?.root().map(|_| piece)
    }
}
