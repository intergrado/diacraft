//! A scenario: its own element, its entries by the element they name, and all else it holds, each at its place.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use diacraft_doc::RawNode;
use diacraft_sim::{Level, TimeUnit};

use super::entry::{self, Change, Place, is_spent};
use crate::schema::{CALENDAR, ENTRY, SCENARIO_PARAMETERS};
use crate::tree::{Element, Node};
use crate::value::{Name, span};
use crate::work;

/// A scenario. Its nodes stand in two lists: `head` ends with the last entry, so a new one goes at its end, and `tail` has the rest.
#[derive(Clone, Debug)]
pub(crate) struct Scenario {
    /// What stands before it in `BPSimData`, after the scenario before it: comments and blanks.
    pub(crate) lead: Vec<Node>,
    /// The element without its children.
    pub(crate) shell: Element,
    /// The level it states.
    pub(crate) stated: Option<Level>,
    /// Whether DiaCraft's prefix stands for DiaCraft's namespace in it.
    pub(crate) own_bound: bool,
    /// The nodes up to the last entry, or up to the parameters when there is none. A node that went leaves its place, so that the others keep theirs.
    head: Vec<Option<Node>>,
    tail: VecDeque<Node>,
    /// The places in `head` of the entries of each element, in order.
    places: BTreeMap<Arc<str>, Vec<usize>>,
    weights: Weights,
}

/// How many entries hold what a level above the first reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Weights {
    times: usize,
    resources: usize,
}

impl Scenario {
    /// The scenario `el`, with `lead` before it.
    pub(crate) fn new(lead: Vec<Node>, mut el: Element, own_bound: bool) -> Scenario {
        let children = std::mem::take(&mut el.children);
        let mut scenario = Scenario {
            lead,
            shell: el,
            stated: None,
            own_bound,
            head: children.into_iter().map(Some).collect(),
            tail: VecDeque::new(),
            places: BTreeMap::new(),
            weights: Weights::default(),
        };
        scenario.settle();
        scenario.index();
        scenario.stated = scenario.stated_level();
        scenario
    }

    /// The scenario as one element, without what stands before it.
    pub(crate) fn into_element(self) -> Element {
        let children = self.head.into_iter().flatten().chain(self.tail).collect();
        Element { children, ..self.shell }
    }

    pub(crate) fn id(&self) -> &str {
        self.shell.attr("id").unwrap_or_default()
    }

    /// The name a person sees: the scenario's own, or its id when it has none.
    pub(crate) fn name(&self) -> &str {
        self.shell.attr("name").filter(|name| !name.is_empty()).unwrap_or_else(|| self.id())
    }

    /// How many elements have an entry.
    pub(crate) fn len(&self) -> usize {
        self.places.len()
    }

    /// The level it states, or the one that what it holds asks for.
    pub(crate) fn level(&self) -> Level {
        self.stated.unwrap_or(match self.weights {
            Weights { resources: 0, times: 0 } => Level::Validation,
            Weights { resources: 0, .. } => Level::Time,
            Weights { .. } => Level::Resources,
        })
    }

    /// The elements directly in it, in order.
    pub(crate) fn elements(&self) -> impl Iterator<Item = &Element> {
        self.head.iter().flatten().chain(&self.tail).filter_map(as_element)
    }

    /// The elements directly in it, to change those that are no entries.
    pub(crate) fn elements_mut(&mut self) -> impl Iterator<Item = &mut Element> {
        self.head.iter_mut().flatten().chain(&mut self.tail).filter_map(|node| match node {
            Node::Element(el) => Some(el),
            Node::Other(_) => None,
        })
    }

    /// Every entry with the element it names, in order.
    pub(crate) fn entries(&self) -> impl Iterator<Item = (&str, &Element)> {
        self.head.iter().flatten().filter_map(as_element).filter_map(|el| Some((named(el)?, el)))
    }

    /// The places of the entries of `element`, which [`Scenario::entry`] gives.
    pub(crate) fn positions_of(&self, element: &str) -> &[usize] {
        work::step();
        self.places.get(element).map(Vec::as_slice).unwrap_or_default()
    }

    /// The entries of `element`, in order.
    pub(crate) fn entries_of(&self, element: &str) -> impl DoubleEndedIterator<Item = &Element> {
        work::step();
        let places = self.places.get(element).map(Vec::as_slice).unwrap_or_default();
        places.iter().filter_map(move |at| {
            work::step();
            self.head.get(*at)?.as_ref().and_then(as_element)
        })
    }

    /// The elements with an entry whose name starts with `start`, in the order of their names.
    pub(crate) fn named_from(&self, start: &str) -> impl Iterator<Item = &str> {
        let from = (std::ops::Bound::Included(start), std::ops::Bound::Unbounded);
        let start = start.to_owned();
        self.places.range::<str, _>(from).map(|(name, _)| &**name).take_while(move |name| {
            work::step();
            name.starts_with(&start)
        })
    }

    /// The `ScenarioParameters`.
    pub(crate) fn parameters(&self) -> Option<&Element> {
        self.elements().find(|el| el.is(SCENARIO_PARAMETERS))
    }

    /// The `ScenarioParameters`, made as the first element when there are none. → how many elements that added.
    pub(crate) fn parameters_mut(&mut self) -> (Option<&mut Element>, usize) {
        let added = usize::from(self.parameters().is_none());
        if added > 0 {
            let made = Element::new(self.shell.prefix(), SCENARIO_PARAMETERS, &[]);
            self.head.insert(0, Some(Node::Element(made)));
            self.index();
        }
        (self.elements_mut().find(|el| el.is(SCENARIO_PARAMETERS)), added)
    }

    /// Puts a value into the entry of `element`. Without an entry one is made after the last.
    pub(crate) fn put(&mut self, element: &str, place: Place, make: &dyn Fn(&str) -> Element) -> Change {
        let places = self.places.get(element).map(Vec::as_slice).unwrap_or_default();
        let has = |at: &&usize| self.entry(**at).is_some_and(|el| entry::parameters(el, place).any(|parameter| entry::normal(parameter).is_some()));
        let at = places.iter().rev().find(has).or(places.last()).copied();
        if let Some(at) = at {
            let mut change = Change::default();
            self.change(at, |el| change = entry::put(el, place, make));
            return change;
        }
        let mut made = Element::new(self.shell.prefix(), ENTRY, &[("elementRef", element)]);
        let inside = entry::put(&mut made, place, make);
        self.weigh(&made, true);
        self.places.insert(Arc::from(element), vec![self.head.len()]);
        self.head.push(Some(Node::Element(made)));
        Change { added: inside.added.saturating_add(1), removed: 0 }
    }

    /// Takes a value out of the entries of `element`, and those of them that hold nothing without it. → how many elements went, and how many of them were entries.
    pub(crate) fn take(&mut self, element: &str, place: Place) -> (usize, usize) {
        let places = self.places.get(element).cloned().unwrap_or_default();
        let (mut removed, mut entries) = (0_usize, 0_usize);
        for at in places {
            let mut gone = 0;
            self.change(at, |el| gone = entry::take(el, place));
            removed = removed.saturating_add(gone);
            if gone > 0 && self.entry(at).is_some_and(is_spent) {
                removed = removed.saturating_add(1);
                entries = entries.saturating_add(1);
                self.drop_entry(element, at);
            }
        }
        (removed, entries)
    }

    /// Gives every entry to `each`, which says what stands in its place, and looks the entries up anew.
    pub(crate) fn replace_entries(&mut self, mut each: impl FnMut(Element) -> Option<Element>) {
        for slot in &mut self.head {
            *slot = match slot.take() {
                Some(Node::Element(el)) if named(&el).is_some() => each(el).map(Node::Element),
                other => other,
            };
        }
        self.settle();
        self.index();
    }

    /// Puts `entries` after the last one.
    pub(crate) fn append_entries(&mut self, entries: impl IntoIterator<Item = Element>) {
        self.head.extend(entries.into_iter().map(|el| Some(Node::Element(el))));
        self.index();
    }

    /// Changes the last entry of `element`, the one whose values count.
    pub(crate) fn change_last(&mut self, element: &str, edit: impl FnOnce(&mut Element)) {
        if let Some(at) = self.places.get(element).and_then(|places| places.last()).copied() {
            self.change(at, edit);
        }
    }

    /// Puts `calendars` in their order before what stands after the entries.
    pub(crate) fn add_calendars(&mut self, calendars: Vec<Element>) {
        for calendar in calendars.into_iter().rev() {
            self.tail.push_front(Node::Element(calendar));
        }
    }

    /// How many entries it holds as the limit counts them: each one, two of one element and those that name none among them.
    pub(crate) fn entry_count(&self) -> usize {
        self.elements().filter(|el| el.is(ENTRY)).count()
    }

    /// How many bytes of text its calendars have.
    pub(crate) fn calendar_bytes(&self) -> usize {
        let mut bytes = 0_usize;
        let mut open: Vec<&Element> = self.elements().collect();
        while let Some(el) = open.pop() {
            if el.is(CALENDAR) {
                bytes = el.children.iter().fold(bytes, |bytes, node| match node {
                    Node::Other(RawNode::Text(text)) => bytes.saturating_add(text.len()),
                    _ => bytes,
                });
            }
            open.extend(el.elements());
        }
        bytes
    }

    /// How many elements it is, itself among them.
    pub(crate) fn count(&self) -> usize {
        self.elements().fold(1_usize, |count, el| count.saturating_add(el.count()))
    }

    /// Puts `el` after everything else.
    pub(crate) fn push(&mut self, el: Element) {
        self.tail.push_back(Node::Element(el));
    }

    pub(crate) fn entry(&self, at: usize) -> Option<&Element> {
        self.head.get(at)?.as_ref().and_then(as_element)
    }

    /// Changes the entry at `at` and weighs it anew.
    fn change(&mut self, at: usize, edit: impl FnOnce(&mut Element)) {
        let Some(Some(Node::Element(mut el))) = self.head.get_mut(at).map(Option::take) else { return };
        self.weigh(&el, false);
        edit(&mut el);
        self.weigh(&el, true);
        if let Some(slot) = self.head.get_mut(at) {
            *slot = Some(Node::Element(el));
        }
    }

    fn drop_entry(&mut self, element: &str, at: usize) {
        if let Some(el) = self.head.get_mut(at).and_then(Option::take)
            && let Node::Element(el) = &el
        {
            self.weigh(el, false);
        }
        if let Some(places) = self.places.get_mut(element) {
            places.retain(|place| *place != at);
            if places.is_empty() {
                self.places.remove(element);
            }
        }
        self.settle();
    }

    /// Counts what `el` holds for the level, or takes it from the count.
    fn weigh(&mut self, el: &Element, counts: bool) {
        let (times, resources) = weight(el);
        let moved = |count: usize, by: bool| if counts { count.saturating_add(usize::from(by)) } else { count.saturating_sub(usize::from(by)) };
        self.weights = Weights { times: moved(self.weights.times, times), resources: moved(self.weights.resources, resources) };
    }

    /// Brings the end of `head` back to the last entry, or to the parameters when there is none.
    fn settle(&mut self) {
        while let Some(last) = self.head.pop() {
            match last {
                Some(Node::Element(el)) if el.is(ENTRY) || el.is(SCENARIO_PARAMETERS) => {
                    self.head.push(Some(Node::Element(el)));
                    return;
                }
                Some(node) => self.tail.push_front(node),
                None => {}
            }
        }
    }

    /// Looks up the entries anew, in one walk.
    fn index(&mut self) {
        self.places.clear();
        let mut weights = Weights::default();
        for (at, node) in self.head.iter().enumerate() {
            let Some(el) = node.as_ref().and_then(as_element) else { continue };
            let Some(name) = named(el) else { continue };
            work::step();
            self.places.entry(Arc::from(name)).or_default().push(at);
            let (times, resources) = weight(el);
            weights.times = weights.times.saturating_add(usize::from(times));
            weights.resources = weights.resources.saturating_add(usize::from(resources));
        }
        self.weights = weights;
    }
}

/// Two scenarios are the same when they hold the same nodes in the same order. A place that an entry left empty is nothing.
impl PartialEq for Scenario {
    fn eq(&self, other: &Scenario) -> bool {
        self.lead == other.lead
            && self.shell == other.shell
            && (self.stated, self.own_bound, self.weights, self.places.len()) == (other.stated, other.own_bound, other.weights, other.places.len())
            && self.head.iter().flatten().chain(&self.tail).eq(other.head.iter().flatten().chain(&other.tail))
    }
}

fn as_element(node: &Node) -> Option<&Element> {
    match node {
        Node::Element(el) => Some(el),
        Node::Other(_) => None,
    }
}

/// The element that `el` has values for, when it is an entry.
fn named(el: &Element) -> Option<&str> {
    if el.is(ENTRY) { el.attr("elementRef").filter(|name| !name.is_empty()) } else { None }
}

/// Whether an entry holds a time or an interval that is not 0, and whether it holds a quantity, a selection or a cost.
fn weight(el: &Element) -> (bool, bool) {
    let holds = |name: Name, wanted: &dyn Fn(&Element) -> bool| {
        entry::parameters(el, name.place()).any(|parameter| parameter.elements().any(|value| entry::is_value(value) && wanted(value)))
    };
    let any = |_: &Element| true;
    // A 0 is one in every unit.
    let not_zero = |value: &Element| !span(value, TimeUnit::Minute).is_ok_and(|span| span.value == 0.0);
    let resources = [Name::Quantity, Name::Needs, Name::Cost, Name::UnitCost].into_iter().any(|name| holds(name, &any));
    (holds(Name::Time, &any) || holds(Name::Interval, &not_zero), resources)
}
