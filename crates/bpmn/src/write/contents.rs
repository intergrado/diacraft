//! What a file holds, in the order it is written in, and the elements that stand behind others: the values of the category, the data objects, the data stores and the global tasks.

mod met;

pub(super) use met::Met;

use std::borrow::Cow;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::ids::first_holder;
use super::model::{Artifact, Called, Data, DataKind, File, Key, Node, NodeKind, Process, Scope, Work};
use super::out::{clean, dropped};
use crate::limits::MAX_SUB_PROCESS_DEPTH;
use crate::model::Of;

/// What a file holds, in the order it is written in, and the elements that stand behind others.
#[derive(Default)]
pub(super) struct Contents<'a> {
    /// Everything in the collaborations of all pages, and then everything in their processes, to the depth that a file may hold.
    pub(super) met: Vec<Met<'a>>,
    /// The values of the category, each once.
    pub(super) values: Vec<Value<'a>>,
    /// The first reference to each data store.
    pub(super) stores: Vec<&'a Data>,
    /// How many characters the texts of the category lost.
    pub(super) dropped: u64,
    /// The place of each text among the values.
    places: HashMap<Cow<'a, str>, usize>,
    /// For each reference to a data object or a data store, the first one to the same.
    firsts: HashMap<Key, Key>,
    /// The data objects of each process and sub-process.
    objects: HashMap<Key, Vec<Object>>,
    /// For each call of a global task that others call too, the first of them.
    calls: HashMap<Key, Key>,
}

/// A value of the category.
pub(super) struct Value<'a> {
    pub(super) text: Cow<'a, str>,
    /// The group whose text it is, when it was first met as one.
    pub(super) group: Option<Key>,
}

/// A data object behind the references to it.
#[derive(Clone, Copy)]
pub(super) struct Object {
    /// The first reference to it.
    pub(super) first: Key,
    pub(super) is_collection: bool,
    /// The process or the sub-process that holds it.
    home: Key,
}

/// What is still to be met of a process.
enum Step<'a> {
    /// What the process or sub-process of the key holds, so many sub-processes deep.
    Scope(&'a Scope, Key, usize),
    Node(&'a Node, usize),
    /// What stands after the flow nodes.
    Rest(&'a Scope, Key),
}

impl<'a> Contents<'a> {
    pub(super) fn of(file: &'a File) -> Contents<'a> {
        let mut contents = Contents::default();
        for collaboration in file.pages.iter().filter_map(|page| page.collaboration.as_ref()) {
            contents.met.push(Met::Collaboration(collaboration));
            contents.met.extend(collaboration.participants.iter().map(Met::Participant));
            contents.met.extend(collaboration.flows.iter().map(Met::Message));
            contents.met.extend(collaboration.artifacts.iter().map(Met::Artifact));
        }
        for process in file.pages.iter().flat_map(|page| &page.processes) {
            contents.meet(process);
        }
        contents.gather_values();
        contents.gather_data();
        contents.gather_calls();
        contents
    }

    /// The place among the values of the one that says `text`. `None` for a text that says nothing.
    pub(super) fn value(&self, text: &str) -> Option<usize> {
        self.places.get(&*clean(text)).copied()
    }

    /// The first reference to what the reference `data` stands for: the one that the data object or the data store is made for.
    pub(super) fn first(&self, data: Key) -> Key {
        self.firsts.get(&data).copied().unwrap_or(data)
    }

    /// The first call of the global task that the activity `call` calls: the one that the global task is made for.
    pub(super) fn first_call(&self, call: Key) -> Key {
        self.calls.get(&call).copied().unwrap_or(call)
    }

    /// The data objects that the process or sub-process `of` holds.
    pub(super) fn objects(&self, of: Key) -> &[Object] {
        self.objects.get(&of).map(Vec::as_slice).unwrap_or_default()
    }

    /// Meets everything in `process`, with a list of what is still to come and no call into itself.
    fn meet(&mut self, process: &'a Process) {
        let of = process.common.key;
        self.met.push(Met::Process(process));
        let ports = process.content.data.iter().filter(|data| is_port(data));
        self.met.extend(ports.map(|data| Met::Data { data, process: of, scope: of }));
        let mut open = vec![Step::Scope(&process.content, of, 0)];
        while let Some(step) = open.pop() {
            match step {
                Step::Scope(scope, of, depth) => {
                    for (at, set) in scope.lanes.iter().enumerate() {
                        self.met.push(Met::Lanes { of, at, set });
                        self.met.extend(set.lanes.iter().map(Met::Lane));
                    }
                    open.push(Step::Rest(scope, of));
                    open.extend(scope.nodes.iter().rev().map(|node| Step::Node(node, depth)));
                }
                Step::Node(node, depth) => {
                    self.met.push(Met::Node(node));
                    if let NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } = &node.kind {
                        // What is deeper than a file may hold is not met: the writing refuses it.
                        if depth < MAX_SUB_PROCESS_DEPTH {
                            open.push(Step::Scope(content, node.common.key, depth.saturating_add(1)));
                        }
                    }
                }
                Step::Rest(scope, scope_key) => {
                    let data = scope.data.iter().filter(|data| !is_port(data));
                    self.met.extend(data.map(|data| Met::Data { data, process: of, scope: scope_key }));
                    self.met.extend(scope.flows.iter().map(Met::Flow));
                    self.met.extend(scope.artifacts.iter().map(Met::Artifact));
                }
            }
        }
    }

    fn gather_values(&mut self) {
        let mut found: Vec<(&'a str, Option<Key>)> = Vec::new();
        for met in &self.met {
            let common = match *met {
                Met::Node(node) => &node.common,
                Met::Data { data, .. } if !is_port(data) => &data.common,
                Met::Flow(flow) => &flow.common,
                Met::Artifact(Artifact::Group { common, value }) => {
                    found.push((value.as_ref(), Some(common.key)));
                    continue;
                }
                _ => continue,
            };
            found.extend(common.categories.iter().map(|category| (category.as_ref(), None)));
        }
        for (text, group) in found {
            self.dropped = self.dropped.saturating_add(dropped(text));
            let text = clean(text);
            if text.is_empty() {
                continue;
            }
            if let Entry::Vacant(free) = self.places.entry(text.clone()) {
                free.insert(self.values.len());
                self.values.push(Value { text, group });
            }
        }
    }

    /// Finds the data objects and data stores that several references share. A data object that only one process or sub-process refers to stands in it, and any other in the process, where
    /// all of it sees it.
    fn gather_data(&mut self) {
        // The first reference of each word: a data object is one of its process, a data store one of the file.
        let mut words: HashMap<(Option<Key>, &'a str), Key> = HashMap::new();
        let mut objects: Vec<Object> = Vec::new();
        let mut places: HashMap<Key, usize> = HashMap::new();
        for met in &self.met {
            let Met::Data { data, process, scope } = *met else { continue };
            let key = data.common.key;
            let (word, holder) = match &data.kind {
                DataKind::Object { shared, .. } => (shared, Some(process)),
                DataKind::Store { shared } => (shared, None),
                DataKind::Input { .. } | DataKind::Output { .. } => continue,
            };
            let word = word.as_deref().filter(|word| !word.is_empty());
            let first = word.map_or(key, |word| *words.entry((holder, word)).or_insert(key));
            self.firsts.insert(key, first);
            let DataKind::Object { is_collection, .. } = data.kind else {
                if first == key {
                    self.stores.push(data);
                }
                continue;
            };
            let at = *places.entry(first).or_insert(objects.len());
            match objects.get_mut(at) {
                Some(object) => {
                    object.is_collection |= is_collection;
                    if object.home != scope {
                        object.home = process;
                    }
                }
                None => objects.push(Object { first, is_collection, home: scope }),
            }
        }
        for object in objects {
            self.objects.entry(object.home).or_default().push(object);
        }
    }

    /// Finds the calls that share a global task: those that hold one id for it, and call the same type of task. The first by its page and its shape has its details.
    fn gather_calls(&mut self) {
        let mut shared: HashMap<(&'static str, &'a str), Vec<Key>> = HashMap::new();
        for met in &self.met {
            let Met::Node(node) = *met else { continue };
            let NodeKind::Activity { work: Work::Call(Called::GlobalTask(task)), .. } = &node.kind else { continue };
            let behind = node.common.settings.parts.iter().find(|part| part.of == Of::Behind);
            if let Some(id) = behind.and_then(|part| part.details.as_ref()?.attr("id")).filter(|id| !id.is_empty()) {
                shared.entry((task.global_name(), id)).or_default().push(node.common.key);
            }
        }
        for calls in shared.into_values() {
            let first = calls.iter().copied().min_by(|one, other| first_holder(*one, *other));
            self.calls.extend(first.into_iter().flat_map(|first| calls.iter().map(move |call| (*call, first))));
        }
    }
}

/// Whether `data` is an input or an output of a process, which its specification holds.
pub(super) fn is_port(data: &Data) -> bool {
    matches!(data.kind, DataKind::Input { .. } | DataKind::Output { .. })
}
