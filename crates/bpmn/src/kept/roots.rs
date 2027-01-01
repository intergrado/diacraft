//! The root elements of a file that a diagram seldom shows, such as a message or a data type: each is read once, and whatever names it leads to it.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{El, Node};

use super::{Detail, Once, Says, Unless};
use crate::model::{NamedRoot, Of, Part, Root, RootRef, Settings};

/// The root elements of a file, by their places in its order.
#[derive(Debug, Default)]
pub(crate) struct Roots<'a> {
    held: Vec<RootElement<'a>>,
    /// The place of each by its id, and of each interface by the ids of its operations too.
    places: HashMap<&'a str, usize>,
    /// The place of each that is left out, by the ids by which nothing can name it.
    lost: HashMap<&'a str, usize>,
}

/// One of them.
#[derive(Debug, Default)]
struct RootElement<'a> {
    id: &'a str,
    /// The element whole.
    detail: Detail<'a>,
    /// Whether something drawn leads to it.
    is_reached: bool,
    /// Whether a shape or an envelope shows it.
    is_shown: bool,
}

/// The root elements that a drawing keeps.
pub(super) struct Final {
    pub(super) roots: Vec<Root>,
    /// The place in that list of each root element of the file. `None` for one that is not kept.
    pub(super) places: Vec<Option<usize>>,
}

impl<'a> Roots<'a> {
    /// Makes room for `count` of them, each at its place.
    pub(crate) fn expect(&mut self, count: usize) {
        self.held.resize_with(count, RootElement::default);
    }

    /// Puts `detail`, the element called `id`, at `place`. `ids` are those by which something may name it in the file, its own among them. What is left out of it cannot be named.
    pub(crate) fn put(&mut self, place: usize, id: &'a str, detail: Detail<'a>, ids: &[&'a str]) {
        let copy = if let Some(Says::Child(el)) = &detail.says { Some(el) } else { None };
        let held: HashSet<&str> =
            copy.into_iter().chain(copy.into_iter().flat_map(El::elements)).filter_map(|el| el.attr("id")).map(str::trim).collect();
        for id in ids {
            if held.contains(id) {
                self.places.entry(id).or_insert(place);
            } else {
                self.lost.entry(id).or_insert(place);
            }
        }
        if let Some(one) = self.held.get_mut(place) {
            *one = RootElement { id, detail, ..RootElement::default() };
        }
    }

    /// Whether `id` names one that is kept.
    pub(crate) fn has(&self, id: &str) -> bool {
        self.places.contains_key(id)
    }

    /// Whether `id` names one that is left out.
    pub(crate) fn is_lost(&self, id: &str) -> bool {
        self.lost.contains_key(id) && !self.has(id)
    }

    /// Notes that a shape or an envelope shows the one called `id`, which may be left out as a whole: the drawing has it all the same.
    pub(crate) fn show(&mut self, id: &str) {
        if let Some(one) = self.places.get(id).or_else(|| self.lost.get(id)).and_then(|place| self.held.get_mut(*place)) {
            one.is_shown = true;
        }
    }

    /// Notes that something drawn names `names`. → where they lead.
    pub(super) fn reach(&mut self, names: &Once<'a>) -> Vec<NamedRoot> {
        let mut found = Vec::new();
        for id in names.iter() {
            let Some(place) = self.places.get(id).copied() else { continue };
            if let Some(one) = self.held.get_mut(place) {
                one.is_reached = true;
                found.push(NamedRoot { id: id.into(), root: RootRef::Place(place) });
            }
        }
        found
    }

    /// Follows what is reached to all that it names itself. Each is looked at once, so two that name each other end it too.
    fn follow(&mut self) {
        let mut waiting: Vec<usize> = self.held.iter().enumerate().filter(|(_, one)| one.is_reached).map(|(place, _)| place).collect();
        while let Some(place) = waiting.pop() {
            let named = self.held.get(place).map(|one| one.detail.names.iter().filter_map(|id| self.places.get(id).copied()).collect::<Vec<_>>());
            for to in named.unwrap_or_default() {
                if let Some(one) = self.held.get_mut(to).filter(|one| !one.is_reached) {
                    one.is_reached = true;
                    waiting.push(to);
                }
            }
        }
    }

    /// Ends the giving: what something drawn leads to is kept, and what nothing leads to and no shape shows is kept with the document. One that says no more than its id is kept only when it is
    /// among the ids that something names, `named`.
    pub(super) fn finish(&mut self, named: &HashSet<&'a str>) -> Final {
        self.follow();
        let mut places = Vec::with_capacity(self.held.len());
        let mut count = 0_usize;
        for one in &mut self.held {
            let is_wanted = one.detail.unless == Unless::Nothing || named.contains(one.id);
            one.detail.is_given = one.detail.says.is_some() && (one.is_reached || is_wanted && !one.is_shown);
            places.push(one.detail.is_given.then_some(count));
            count = count.saturating_add(usize::from(one.detail.is_given));
        }
        let mut roots = Vec::with_capacity(count);
        for one in self.held.iter_mut().filter(|one| one.detail.is_given) {
            let Some(Says::Child(el)) = one.detail.says.take() else { continue };
            let lead = |id: &'a str| Some((id, places.get(*self.places.get(id)?).copied().flatten()?));
            let names =
                one.detail.names.iter().filter_map(lead).map(|(id, place)| NamedRoot { id: id.into(), root: RootRef::Place(place) }).collect();
            let details = El { name: super::DETAILS.to_owned(), attrs: Vec::new(), children: vec![Node::El(el)] };
            let part = Part { details: Some(details), ..Part::new(Of::Root) };
            roots.push(Root { id: one.id.into(), settings: Settings { parts: vec![part], names }, is_of_document: !one.is_reached });
        }
        Final { roots, places }
    }

    /// The details that the root elements are, each with whether a shape or an envelope shows it. What shows one has its details, and tells of them.
    pub(super) fn details(&self) -> impl Iterator<Item = (&Detail<'a>, bool)> {
        self.held.iter().map(|one| (&one.detail, one.is_shown))
    }
}
