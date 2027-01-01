//! The ids of a package: a table for each kind of element, over the whole file and for each list of its own.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

/// The kinds of element an id can be of. Elements of two kinds may have one id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Named {
    Page,
    Participant,
    Process,
    Set,
    GlobalActivity,
    Store,
    Pool,
    Lane,
    Step,
    Artifact,
    /// A data object, an input or an output of a process, or a reference to a data store.
    Data,
    Transition,
    MessageFlow,
    Association,
    DataAssociation,
}

/// The list an element stands in: that of the package, of a process, or of one of its sets. For a lane it is its pool that takes the place of the process.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Home {
    pub(super) process: Option<usize>,
    pub(super) set: Option<usize>,
}

/// Where an id is looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Scope {
    Package,
    Process(usize),
    List(Home),
}

/// The ids of a package.
#[derive(Debug, Default)]
pub(super) struct Ids<'a> {
    /// The first element with each id, as its place in the list of its kind.
    held: HashMap<(Named, Scope, &'a str), usize>,
    repeated: HashSet<(Named, &'a str)>,
    /// The ids that two elements of a kind or more have in the whole file.
    twice: HashSet<(Named, &'a str)>,
    /// Whether an id is one element's only within the list it stands in, as in version 1.0.
    is_by_list: bool,
}

impl<'a> Ids<'a> {
    pub(super) fn new(is_by_list: bool) -> Ids<'a> {
        Ids { is_by_list, ..Ids::default() }
    }

    /// Makes `id` name the element of the kind `kind` at `at`, which stands in `home`, where no earlier one has it. → whether it is to be told that one has.
    pub(super) fn own(&mut self, kind: Named, home: Home, id: &'a str, at: usize) -> bool {
        let is_first_here = self.hold(kind, Scope::List(home), id, at);
        if let Some(process) = home.process {
            self.hold(kind, Scope::Process(process), id, at);
        }
        let is_first = self.hold(kind, Scope::Package, id, at);
        if !is_first {
            self.twice.insert((kind, id));
        }
        let is_repeated = if self.is_by_list { !is_first_here } else { !is_first };
        is_repeated && self.repeated.insert((kind, id))
    }

    /// Makes `id` name the element at `at` among those of the kind `kind` too, where none has it. It is one of another kind, so nothing is told.
    pub(super) fn lend(&mut self, kind: Named, home: Home, id: &'a str, at: usize) {
        if let Some(process) = home.process {
            self.hold(kind, Scope::Process(process), id, at);
        }
        self.hold(kind, Scope::Package, id, at);
    }

    /// The element `id` names in the list `home`, else in its process.
    pub(super) fn inside(&self, kind: Named, home: Home, id: &'a str) -> Option<usize> {
        self.look(kind, Scope::List(home), id).or_else(|| self.look(kind, Scope::Process(home.process?), id))
    }

    /// The element `id` names in the list `home`, else in its process, else anywhere.
    pub(super) fn near(&self, kind: Named, home: Home, id: &'a str) -> Option<usize> {
        self.inside(kind, home, id).or_else(|| self.anywhere(kind, id))
    }

    /// The element `id` names in the whole file, when it names one only.
    pub(super) fn sole(&self, kind: Named, id: &'a str) -> Option<usize> {
        self.anywhere(kind, id).filter(|_| !self.twice.contains(&(kind, id)))
    }

    /// The first element of the file that `id` names.
    pub(super) fn anywhere(&self, kind: Named, id: &'a str) -> Option<usize> {
        self.look(kind, Scope::Package, id)
    }

    fn look(&self, kind: Named, scope: Scope, id: &'a str) -> Option<usize> {
        self.held.get(&(kind, scope, id)).copied()
    }

    /// → whether the id was free.
    fn hold(&mut self, kind: Named, scope: Scope, id: &'a str, at: usize) -> bool {
        match self.held.entry((kind, scope, id)) {
            Entry::Vacant(free) => {
                free.insert(at);
                true
            }
            Entry::Occupied(_) => false,
        }
    }
}
