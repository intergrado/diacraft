//! Whose settings go back on which element of the file.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use diacraft_container::xml::El;

use super::allowed::Allowed;
use super::given::Given;
use super::left_out::LeftOut;
use super::visit::Visit;
use crate::model::{NamedRoot, Of, Part as Kept, Settings};
use crate::write::contents::{Contents, Met};
use crate::write::event::definitions;
use crate::write::first_holder;
use crate::write::model::{Artifact, Common, DataKind, File, Key, Node, NodeKind, Trigger};
use crate::write::part::{Part, Place};

/// Most parts of an entry that are looked at for each of its holders. Many shapes may share an entry, and an entry is as untrusted as a file: without this the work and
/// the memory go by the two multiplied.
const MOST_PARTS: usize = 64;

/// The settings of everything in a file, each part with its holder and the element it goes back on.
#[derive(Default)]
pub(in crate::write) struct Holders<'a> {
    given: Vec<Given<'a>>,
    /// The root elements that the details of each name.
    names: Vec<(Key, &'a [NamedRoot])>,
}

/// What stands behind an element or beside it, for the parts that go back there.
#[derive(Clone, Copy, Default)]
struct Behind<'a> {
    /// The triggers of the element, when it is an event.
    triggers: &'a [Trigger],
    /// The data object, the data store, the global task or the value of the category that the element stands for.
    itself: Option<Place>,
    /// The name that the writer gives the data store or the global task, which is that of the element.
    name: Option<&'a str>,
    /// The process of a participant, or the element when it is a process.
    process: Option<Key>,
    /// The collaboration, when the element is one.
    collaboration: Option<Key>,
}

impl<'a> Holders<'a> {
    /// The settings of everything in `file`, whose `contents` are what it holds.
    pub(in crate::write) fn of(file: &'a File, contents: &Contents<'a>) -> Holders<'a> {
        let mut holders = Holders::default();
        holders.add(Key::Definitions, &file.settings, |of| (of == Of::Element).then_some((Key::Definitions, Part::Itself)));
        for message in &file.messages {
            holders.common(message, Behind::default());
        }
        for resource in &file.resources {
            holders.add(resource.key, &resource.settings, |of| (of == Of::Element).then_some((resource.key, Part::Itself)));
        }
        for page in &file.pages {
            let (diagram, process) = (Key::Diagram(page.page), Key::PageProcess(page.page));
            holders.add(diagram, &page.settings, |of| match of {
                Of::Diagram => Some((diagram, Part::Itself)),
                Of::Plane => Some((diagram, Part::Plane)),
                Of::Collaboration => Some((Key::Collaboration(page.page), Part::Itself)),
                Of::Process => Some((process, Part::Itself)),
                Of::Lanes => Some((process, Part::Lanes(0))),
                _ => None,
            });
        }
        for met in &contents.met {
            holders.met(*met, contents);
        }
        holders
    }

    pub(in crate::write) fn is_empty(&self) -> bool {
        self.given.is_empty()
    }

    /// The root elements that the entry of each holder names, the first holder by page and then by shape ID first.
    pub(in crate::write) fn names(&self) -> Vec<(Key, &'a [NamedRoot])> {
        let mut names = self.names.clone();
        names.sort_by(|(one, _), (other, _)| first_holder(*one, *other));
        names
    }

    /// The details of each element that has any, of several holders those of the first in the order.
    pub(in crate::write) fn first_details(&self) -> Vec<(Place, &'a El)> {
        let mut firsts: HashMap<Place, Given<'a>> = HashMap::new();
        let mut order = Vec::new();
        for given in &self.given {
            let Some(at) = given.at else { continue };
            let first = firsts.entry(at).or_insert_with(|| {
                order.push(at);
                *given
            });
            if first_holder(given.holder, first.holder) == Ordering::Less {
                *first = *given;
            }
        }
        order.into_iter().filter_map(|at| Some((at, firsts.get(&at)?.part.details.as_ref()?))).collect()
    }

    pub(super) fn parts(&self) -> impl Iterator<Item = &'a Kept> + '_ {
        self.given.iter().map(|given| given.part)
    }

    /// Which part each element of `visits` gets, and the holders of a part that none gets: the file has no such element, or another holder's says something else there. Of several holders the
    /// first by page and then by shape ID gives its own. `allowed` says which parts are too large to be compared: such a part says something else than any other.
    pub(super) fn places(&self, visits: &[Visit], allowed: &HashMap<*const Kept, Allowed<'_>>) -> (HashMap<Place, Given<'a>>, LeftOut) {
        let written: HashSet<Place> = visits.iter().map(|visit| visit.at).collect();
        let mut places: HashMap<Place, Given<'a>> = HashMap::new();
        let (mut others, mut left_out) = (Vec::new(), LeftOut::default());
        for given in &self.given {
            let Some(at) = given.at.filter(|at| written.contains(at)) else {
                left_out.add(*given);
                continue;
            };
            match places.get_mut(&at) {
                Some(first) if first_holder(given.holder, first.holder) == Ordering::Less => others.push((at, std::mem::replace(first, *given))),
                Some(_) => others.push((at, *given)),
                None => {
                    places.insert(at, *given);
                }
            }
        }
        // Each two parts are compared once, however many shapes hold them.
        let mut compared: HashMap<(*const Kept, *const Kept, bool), bool> = HashMap::new();
        for (at, other) in others {
            let Some(first) = places.get(&at) else { continue };
            let (one, two) = (std::ptr::from_ref(first.part), std::ptr::from_ref(other.part));
            let has_one_name = first.called().is_some() && first.called() == other.called();
            let is_past = |part: &*const Kept| allowed.get(part).is_none_or(|allowed| allowed.is_past);
            let is_same = || one == two || !is_past(&one) && !is_past(&two) && first.says_the_same_as(&other, has_one_name);
            if !*compared.entry((one, two, has_one_name)).or_insert_with(is_same) {
                left_out.add(other);
            }
        }
        (places, left_out)
    }

    fn met(&mut self, met: Met<'a>, contents: &Contents<'a>) {
        match met {
            Met::Collaboration(collaboration) => {
                self.common(&collaboration.common, Behind { collaboration: Some(collaboration.common.key), ..Behind::default() });
            }
            Met::Participant(participant) => self.common(&participant.common, Behind { process: participant.process, ..Behind::default() }),
            Met::Message(flow) => self.common(&flow.common, Behind::default()),
            Met::Artifact(Artifact::Group { common, value }) => {
                let itself = contents.value(value).map(|at| (Key::Definitions, Part::Value(at)));
                self.common(common, Behind { itself, ..Behind::default() });
            }
            Met::Artifact(Artifact::Annotation { common, .. } | Artifact::Association { common, .. }) => self.common(common, Behind::default()),
            Met::Process(process) => self.common(&process.common, Behind { process: Some(process.common.key), ..Behind::default() }),
            Met::Lanes { of, at, set } => {
                self.add(of, &set.settings, |part| matches!(part, Of::Lanes | Of::Element).then_some((of, Part::Lanes(at))));
            }
            Met::Lane(lane) => self.common(&lane.common, Behind::default()),
            Met::Node(node) => self.node(node, contents),
            Met::Data { data, .. } => {
                let first = contents.first(data.common.key);
                let (itself, name) = match data.kind {
                    DataKind::Object { .. } => (Some((first, Part::Object)), None),
                    DataKind::Store { .. } => (Some((first, Part::Store)), Some(&*data.common.name)),
                    DataKind::Input { .. } | DataKind::Output { .. } => (None, None),
                };
                self.common(&data.common, Behind { itself, name, ..Behind::default() });
            }
            Met::Flow(flow) => self.common(&flow.common, Behind::default()),
        }
    }

    fn node(&mut self, node: &'a Node, contents: &Contents<'a>) {
        let itself = Some((contents.first_call(node.common.key), Part::Called));
        let triggers = if let NodeKind::Event { triggers, .. } = &node.kind { triggers.as_slice() } else { &[] };
        self.common(&node.common, Behind { itself, name: Some(&*node.common.name), triggers, ..Behind::default() });
        for flow in node.inputs.iter().chain(&node.outputs) {
            self.common(&flow.common, Behind::default());
        }
    }

    /// Adds the settings of an element of the model, which are on it, on what stands behind it or in it, and on its shape or edge.
    fn common(&mut self, common: &'a Common, behind: Behind<'a>) {
        let (key, added) = (common.key, self.given.len());
        self.add(key, &common.settings, |of| {
            let part = match of {
                Of::Element => Part::Itself,
                Of::Multiplicity => Part::Multiplicity,
                Of::Loop => Part::Loop,
                // A definition is one of its own kind alone.
                Of::Definition { n, kind } => {
                    let at = usize::try_from(n.checked_sub(1)?).ok()?;
                    definitions(behind.triggers).nth(at).filter(|trigger| *trigger == kind)?;
                    Part::Definition(at)
                }
                Of::State => Part::State,
                Of::Condition => Part::Condition,
                Of::Output => Part::HalfOutput,
                Of::Input => Part::HalfInput,
                Of::Shape => Part::Drawn,
                Of::Label => Part::Label,
                Of::Behind => return behind.itself,
                Of::Collaboration => return behind.collaboration.map(|collaboration| (collaboration, Part::Itself)),
                Of::Process => return behind.process.map(|process| (process, Part::Itself)),
                Of::Lanes => return Some((behind.process.unwrap_or(key), Part::Lanes(0))),
                Of::Diagram | Of::Plane | Of::Root => return None,
            };
            Some((key, part))
        });
        for given in self.given.iter_mut().skip(added).filter(|given| given.part.of == Of::Behind) {
            given.name = behind.name;
        }
    }

    fn add(&mut self, key: Key, settings: &'a Settings, place: impl Fn(Of) -> Option<Place>) {
        let holder = holder(key);
        self.given.extend(settings.parts.iter().take(MOST_PARTS).map(|part| Given { holder, part, at: place(part.of), name: None }));
        // The first of those past the most has no place, so that the holder is told of.
        self.given.extend(settings.parts.get(MOST_PARTS).map(|part| Given { holder, part, at: None, name: None }));
        if !settings.names.is_empty() {
            self.names.push((holder, &settings.names));
        }
    }
}

/// The holder of what stands at `key`: a pool's frame for its process, and the page, which its diagram stands for, for what is the page's own.
pub(in crate::write) fn holder(key: Key) -> Key {
    match key {
        Key::PoolProcess { page, shape } | Key::Leader { page, shape } => Key::Shape { page, shape },
        Key::PageProcess(page) | Key::Collaboration(page) => Key::Diagram(page),
        key => key,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/settings/holders/tests.rs"]
mod tests;
