//! The settings of other programs on their way back into a file.
//!
//! **An entry of a drawing is as hostile as a file.** Each setting is measured before it is copied and tested before it is written, and what may not stand in the file is left out and told by
//! its holder. No value, no text and no name of a setting is in what is told.

mod allowed;
mod copy;
mod detail;
mod given;
mod holders;
mod ids;
mod left_out;
mod prefixes;
mod sound;
mod sums;
mod used;
mod visit;
mod words;

pub(super) use allowed::{cost, declared_bytes};
pub(super) use given::Given;
pub(super) use holders::{Holders, holder};
pub(super) use ids::ids_in;
pub(super) use sound::{is_sound, is_value, may_declare};
pub(super) use visit::Visit;
pub(super) use words::before_colons;

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{El, Node, write_element};

use super::contents::Contents;
use super::details::{self, Details};
use super::model::{File, Key, Text};
use super::room::Room;
use super::{Ids, first_holder};
use crate::limits::{ITEM_BYTES, KeepLimits, MAX_DECLARATIONS_EACH};
use crate::model::{Measure, Part};
use crate::names::{Holder, XML, declared, is_foreign};

use allowed::{Allowed, Attribute, Item, Setting};
use copy::Copy;
use prefixes::Prefixes;
use sound::escaped_bytes;
use sums::Sums;

/// How often the largest sum of settings may be looked at for one file. What fits is looked at once, so only settings that are left out one after the other for thousands of shapes come so far.
const MOST_LOOKS: usize = 8;

/// How often the details are fitted into a file. What names one that did not fit falls with it, so the second time all that is left fits, but for a prefix that is free now.
const MOST_FITTINGS: usize = 4;

/// What became of the settings of other programs in a file.
///
/// Each holder stands once in a list, in the order: a shape or a pool by its frame, a page by [`Key::Diagram`], the drawing by [`Key::Definitions`] and a resource by its own key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    /// The namespaces of the settings in the file, each once, in the order of the file. An empty one is none. `xml:` is no program and is not among them.
    pub namespaces: Vec<Text>,
    /// The holders of a setting that is not in the file: it has no place there, may not stand there, or did not fit.
    pub left_out: Vec<Key>,
    /// The holders that gave their id up and have a setting in the file that names an id given up: a copy whose settings name the original.
    pub given_up: Vec<Key>,
}

/// What is asked for: the settings that `holders` have, for the elements that `visits` lists in the order of the file.
pub(super) struct Asked<'a> {
    pub(super) file: &'a File,
    pub(super) contents: &'a Contents<'a>,
    pub(super) ids: &'a Ids,
    pub(super) holders: &'a Holders<'a>,
    pub(super) visits: &'a [Visit],
    /// How many namespaces are declared in what stands in the file besides, and how many bytes the file has without the settings.
    pub(super) declarations: usize,
    pub(super) bytes: usize,
}

/// The settings that go into a file, found one after the other in its order. The first that does not fit ends it, and all after it are left out.
struct Plan<'a> {
    limits: &'a KeepLimits,
    /// What may stand in the file at all, of each part.
    allowed: &'a HashMap<*const Part, Allowed<'a>>,
    prefixes: Prefixes,
    room: Room,
    /// How much those that are taken add up to.
    sums: Sums,
    /// What it cost to look at those that are taken and at those that are not, and the most that it may.
    cost: usize,
    most_cost: usize,
    is_full: bool,
    /// How many settings were taken, and the most that may be: as many as were when a detail did not fit, for what stood behind it did not either.
    taken: usize,
    most_taken: usize,
    /// The details that did not fit, by their numbers.
    unfit: Vec<usize>,
    seen: HashSet<&'a str>,
    kept: Kept,
    left_out: HashSet<Key>,
    /// The holders that gave an id up, the ids given up, and the holders whose settings name one.
    without_id: HashSet<Key>,
    old_ids: HashSet<&'a str>,
    given_up: HashSet<Key>,
}

/// What a setting adds to a file.
struct Added {
    size: Measure,
    /// Its bytes as they are written, and those of the tags and the blanks round it.
    bytes: usize,
    around: usize,
    declarations: usize,
}

impl<'a> Plan<'a> {
    fn new(asked: &Asked<'a>, limits: &'a KeepLimits, allowed: &'a HashMap<*const Part, Allowed<'a>>, left_out: HashSet<Key>) -> Plan<'a> {
        let replaced: HashSet<Key> = asked.ids.replaced().iter().copied().collect();
        Plan {
            limits,
            allowed,
            prefixes: Prefixes::new(),
            room: Room::default(),
            sums: Sums { file: asked.bytes, declarations: MAX_DECLARATIONS_EACH.saturating_add(asked.declarations), ..Sums::default() },
            cost: 0,
            most_cost: limits.items.saturating_mul(ITEM_BYTES).saturating_add(limits.bytes).saturating_mul(MOST_LOOKS),
            is_full: false,
            taken: 0,
            most_taken: usize::MAX,
            unfit: Vec::new(),
            seen: HashSet::new(),
            kept: Kept::default(),
            left_out,
            without_id: replaced.iter().copied().map(holder).collect(),
            old_ids: asked.file.kept.iter().filter(|(key, _)| replaced.contains(key)).map(|(_, id)| id.as_ref()).collect(),
            given_up: HashSet::new(),
        }
    }

    fn finish(self) -> (Room, Kept) {
        let in_order = |holders: HashSet<Key>| {
            let mut holders: Vec<Key> = holders.into_iter().collect();
            holders.sort_by(|one, other| first_holder(*one, *other));
            holders
        };
        let kept = Kept { left_out: in_order(self.left_out), given_up: in_order(self.given_up), ..self.kept };
        (Room { declarations: self.prefixes.into_added(), ..self.room }, kept)
    }

    /// Takes the settings of one part for the element that `visit` is.
    fn element(&mut self, visit: &Visit, given: Given<'a>) {
        let all = self.allowed;
        let Some(allowed) = all.get(&std::ptr::from_ref(given.part)) else { return };
        if allowed.lacks_attribute || allowed.lacks_content {
            self.leave_out(given);
        }
        let attributes = self.attributes(visit, given, &allowed.attributes);
        let extension = if visit.takes_content { self.content(visit, given, &allowed.content) } else { self.no_content(given, &allowed.content) };
        if !attributes.is_empty() || !extension.is_empty() {
            let further = self.room.further.entry(visit.at).or_default();
            further.attributes.extend(attributes);
            further.extension = extension;
        }
    }

    /// Those of `attributes` that the element that `visit` is gets, as they are written.
    fn attributes(&mut self, visit: &Visit, given: Given<'a>, attributes: &'a [Attribute<'a>]) -> Vec<(String, String)> {
        let own: HashSet<(&str, &str)> = visit.own_attributes().collect();
        let mut written = Vec::new();
        for one in attributes {
            // What the drawing says wins without a word.
            if own.contains(&(one.space, one.local)) {
                continue;
            }
            let is_other = is_foreign(one.space, Holder::Attribute { on: visit.colored(), name: one.local, value: one.value });
            if self.may_look(one.cost)
                && is_other
                && let Some(attribute) = self.attribute(one)
            {
                written.push(attribute);
                self.tell(given, one.space, self.old_ids.contains(one.value));
                continue;
            }
            self.leave_out(given);
            if self.is_full {
                break;
            }
        }
        written
    }

    /// The attribute `one` as it is written, when there is a prefix for it and it fits.
    fn attribute(&mut self, one: &Attribute<'a>) -> Option<(String, String)> {
        let before = self.prefixes.count();
        let name = format!("{}:{}", self.prefixes.for_attribute(one.prefix, one.space)?, one.local);
        for (prefix, uri) in &one.needs {
            self.prefixes.bind(prefix, uri);
        }
        // A blank, the equals sign and two quotes.
        let bytes = name.len().saturating_add(one.bytes).saturating_add(4);
        self.fits(&Added { size: one.size, bytes, around: 0, declarations: 0 }, before).then(|| (name, one.value.to_owned()))
    }

    /// The elements of `content` as they are written, with the comments beside them when there is such an element.
    fn content(&mut self, visit: &Visit, given: Given<'a>, content: &'a [(usize, Item<'a>)]) -> Vec<Node> {
        let (mut written, mut comments) = (Vec::new(), Vec::new());
        for (cost, item) in content {
            if !self.may_look(*cost) {
                self.leave_out(given);
                break;
            }
            let Item::Setting(setting) = item else {
                comments.push(item);
                continue;
            };
            // The first brings the extension with it.
            let around = visit.indent().saturating_add(if written.is_empty() { visit.around() } else { 0 });
            if let Some(el) = self.setting(setting, around) {
                let is_old = self.without_id.contains(&given.holder) && names_one(&el, &self.old_ids);
                self.tell(given, setting.space, is_old);
                self.comments(visit, given, &mut comments, &mut written);
                written.push(Node::El(el));
            } else {
                self.leave_out(given);
            }
        }
        if !written.is_empty() {
            self.comments(visit, given, &mut comments, &mut written);
        }
        written
    }

    /// No elements, for the element of the file has no place for any.
    fn no_content(&mut self, given: Given<'a>, content: &[(usize, Item<'a>)]) -> Vec<Node> {
        if !content.is_empty() {
            self.leave_out(given);
        }
        Vec::new()
    }

    /// The setting `asked` as it is written, with `around` bytes round it, when it fits.
    fn setting(&mut self, asked: &Setting<'a>, around: usize) -> Option<El> {
        let before = self.prefixes.count();
        for (prefix, uri) in &asked.needs {
            self.prefixes.bind(prefix, uri);
        }
        let mut copy = Copy::new(&self.prefixes);
        let setting = copy.setting(asked.el, asked.needs_none);
        let (declarations, is_past) = (copy.declarations, copy.is_past);
        // The writing says how long it is.
        let mut text = Vec::new();
        if is_past || write_element(&mut text, &setting).is_err() {
            self.prefixes.back_to(before);
            return None;
        }
        self.fits(&Added { size: asked.size, bytes: text.len(), around, declarations }, before).then_some(setting)
    }

    /// Adds the comments that wait for a setting beside them.
    fn comments(&mut self, visit: &Visit, given: Given<'a>, waiting: &mut Vec<&'a Item<'a>>, written: &mut Vec<Node>) {
        for item in waiting.drain(..) {
            let Item::Comment { text, size } = item else {
                self.leave_out(given);
                continue;
            };
            // `<!--` and `-->`.
            let added = Added { size: *size, bytes: text.len().saturating_add(7), around: visit.indent(), declarations: 0 };
            if !self.is_full && self.fits(&added, self.prefixes.count()) {
                written.push(Node::Comment((*text).to_owned()));
            } else {
                self.leave_out(given);
            }
        }
    }

    /// Whether another setting may be looked at, which costs `cost`: no more follow when the file is full, or when too many were looked at.
    fn may_look(&mut self, cost: usize) -> bool {
        self.cost = self.cost.saturating_add(cost);
        self.is_full |= self.cost > self.most_cost;
        !self.is_full
    }

    /// [`Plan::adds`], for a setting of another program.
    fn fits(&mut self, added: &Added, before: usize) -> bool {
        if self.taken >= self.most_taken {
            self.is_full = true;
            self.prefixes.back_to(before);
            return false;
        }
        self.taken = self.taken.saturating_add(1);
        self.adds(added, before)
    }

    /// Counts what a setting or a detail adds, with the declarations that it brought to the root after the first `before`. → whether it fits. One that does not is the last, and brings nothing.
    fn adds(&mut self, added: &Added, before: usize) -> bool {
        // A blank, `xmlns:`, the equals sign and two quotes.
        let bytes = |(prefix, uri): &(String, String)| prefix.len().saturating_add(escaped_bytes(uri)).saturating_add(10);
        let at_root = self.prefixes.since(before).iter().map(bytes).fold(0, usize::saturating_add);
        let sums = self.sums.with(added, at_root, self.limits);
        if let Some(sums) = sums {
            self.sums = sums;
        } else {
            self.is_full = true;
            self.prefixes.back_to(before);
        }
        sums.is_some()
    }

    /// Tells of a setting of the namespace `space` that is in the file. `is_old` says that it names an id that was given up.
    fn tell(&mut self, given: Given<'a>, space: &'a str, is_old: bool) {
        if space != XML && self.seen.insert(space) {
            self.kept.namespaces.push(Text::from(space));
        }
        if is_old && self.without_id.contains(&given.holder) {
            self.given_up.insert(given.holder);
        }
    }

    fn leave_out(&mut self, given: Given<'a>) {
        self.left_out.insert(given.holder);
    }
}

/// The attributes and the elements that are kept for the elements of a file, with the prefixes the root declares for them, and what is told of them.
pub(super) fn plan(asked: &Asked<'_>, limits: &KeepLimits) -> (Room, Kept, Details) {
    let allowed = Allowed::of_all(asked.holders, limits);
    let (places, left_out) = asked.holders.places(asked.visits, &allowed);
    let Asked { file, contents, ids, holders, visits, .. } = *asked;
    let wanted = details::Asked { file, contents, ids, holders, visits, places: &places, limits };
    let fittings = details::Fittings::of(&wanted);
    let mut details = details::Plan::of(wanted, &fittings, left_out.details);
    let mut most_taken = usize::MAX;
    for round in 1..=MOST_FITTINGS {
        let mut plan = Plan::new(asked, limits, &allowed, left_out.settings.clone());
        plan.most_taken = most_taken;
        for (number, visit) in visits.iter().enumerate() {
            plan.prefixes.enter(visit.depth);
            plan.details((number, visit), &details);
            plan.is_full |= details.is_full_at(number);
            if let Some(given) = places.get(&visit.at) {
                plan.element(visit, *given);
            }
        }
        if plan.unfit.is_empty() {
            let (room, kept) = plan.finish();
            return (Room { ports: details.ports(), triggers: details.said_triggers().collect(), ..room }, kept, details.finish());
        }
        if plan.is_full {
            most_taken = plan.taken;
        }
        if round.saturating_add(1) < MOST_FITTINGS { details.drop(&plan.unfit) } else { details.drop_all() }
    }
    (Room::default(), Kept::default(), details.finish())
}

/// How many namespaces are declared in `el` and in what stands in it.
pub(super) fn declarations_in(el: &El) -> usize {
    let mut count = 0_usize;
    let mut open = vec![el];
    while let Some(el) = open.pop() {
        count = count.saturating_add(el.attrs.iter().filter(|(name, _)| declared(name).is_some()).count());
        open.extend(el.elements());
    }
    count
}

/// Whether a whole value or a whole text in `setting` is one of `ids`.
fn names_one(setting: &El, ids: &HashSet<&str>) -> bool {
    setting.attrs.iter().any(|(name, value)| declared(name).is_none() && ids.contains(value.as_str()))
        || setting.children.iter().any(|child| match child {
            Node::El(el) => names_one(el, ids),
            Node::Text(text) | Node::CData(text) => ids.contains(text.as_str()),
            Node::Comment(_) | Node::Pi { .. } => false,
        })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/write/settings/tests.rs"]
mod tests;
