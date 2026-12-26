//! The package being read: the lists it fills, and what has to wait until everything is read.

use std::sync::Arc;

use super::given::{Given, GivenFlow, GivenNode};
use super::ids::{Home, Ids, Named};
use super::part::Part;
use super::version::Version;
use crate::error::Error;
use crate::limits::{MAX_FLOWS_READ, MAX_SHAPES_READ};
use crate::model::{Kind, Leaves, Task};
use crate::notes::{case, class};
use crate::raw::{Definitions, Format, Inside, Origin, Raw, RawFlow, RawNode, Ref, Sort, Tags};
use crate::text::Gathered;

/// The package being read.
#[derive(Debug)]
pub(super) struct Front<'a> {
    pub(super) raw: Raw<'a>,
    pub(super) given: Given<'a>,
    pub(super) ids: Ids<'a>,
    /// The names of the participants.
    pub(super) people: Vec<Arc<str>>,
    /// What each global activity does.
    pub(super) globals: Vec<Task>,
    /// What each set of steps says of itself, beside [`Given::sets`].
    pub(super) kinds: Vec<SetKind>,
    /// For each lane, itself, or for one that holds others the first inside it.
    pub(super) leaves: Vec<usize>,
    pub(super) waiting: Waiting<'a>,
    /// How many points the connectors have together.
    pub(super) points: usize,
    /// How many steps the walks from lane to lane and from set to set took.
    pub(super) steps: u64,
}

/// What a set of steps says of the sub-process that it is.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct SetKind {
    /// Whether it is ad hoc, and then whether its steps are taken one after another.
    pub(super) ad_hoc: Option<bool>,
    pub(super) is_event: bool,
}

/// What names something that may stand further on in the file, and what is told only of what is drawn.
#[derive(Debug, Default)]
pub(super) struct Waiting<'a> {
    /// The steps that are of the kind of another step, which the reference names.
    pub(super) tasks: Vec<(usize, Ref<'a>)>,
    pub(super) blocks: Vec<Block<'a>>,
    pub(super) splits: Vec<Split>,
    pub(super) told: Vec<(Told, &'static str)>,
}

/// A step that stands for a set of steps.
#[derive(Clone, Copy, Debug)]
pub(super) struct Block<'a> {
    pub(super) node: usize,
    pub(super) set: Ref<'a>,
    pub(super) is_transaction: bool,
}

/// A step, no gateway, that says how it splits and joins.
#[derive(Clone, Copy, Debug)]
pub(super) struct Split {
    pub(super) node: usize,
    /// Whether it chooses between the flows that leave it.
    pub(super) chooses: bool,
    /// Whether it waits for more than one of the flows that enter it.
    pub(super) waits: bool,
}

/// What a class counts once it is known to be drawn.
#[derive(Clone, Copy, Debug)]
pub(super) enum Told {
    Node(usize),
    Flow(usize),
}

impl<'a> Front<'a> {
    pub(super) fn new(version: Version) -> Front<'a> {
        Front {
            raw: Raw { format: Format::Xpdl, ..Raw::default() },
            given: Given::default(),
            ids: Ids::new(version == Version::One),
            people: Vec::new(),
            globals: Vec::new(),
            kinds: Vec::new(),
            leaves: Vec::new(),
            waiting: Waiting::default(),
            points: 0,
            steps: 0,
        }
    }

    /// Makes the id of `part` name the element of the kind `kind` at `at`. → the id, empty when it has none.
    pub(super) fn own(&mut self, part: &Part<'a>, kind: Named, home: Home, at: usize) -> &'a str {
        let id = part.word("Id").unwrap_or_default();
        if !id.is_empty() && self.ids.own(kind, home, id, at) {
            self.raw.notes.add(class::ID_REPEATED, id);
        }
        id
    }

    /// Counts the reference `attribute` of the element called `id`, which names nothing.
    pub(super) fn unresolved(&mut self, id: &str, attribute: &str) {
        self.raw.notes.add(class::REFERENCE_UNRESOLVED, &case(id, attribute));
    }

    /// What the word of the attribute `name` stands for in `words`. `None` for a missing one, and for one that is not there, which is counted.
    pub(super) fn choose<T: Copy>(&mut self, part: &Part<'a>, name: &str, words: &[(&str, T)]) -> Option<T> {
        self.meaning(name, part.word(name)?, words)
    }

    /// What `word`, which the attribute `name` holds, stands for in `words`, whatever its case. One that is not there is counted.
    pub(super) fn meaning<T: Copy>(&mut self, name: &str, word: &str, words: &[(&str, T)]) -> Option<T> {
        let found = words.iter().find(|(known, _)| known.eq_ignore_ascii_case(word)).map(|(_, meaning)| *meaning);
        if found.is_none() {
            let shown: String = word.chars().take(60).collect();
            self.raw.notes.add(class::ELEMENT_UNSUPPORTED, &case(name, &shown));
        }
        found
    }

    /// The text `gathered` for the element called `id`, counted when it was cut.
    pub(super) fn finish(&mut self, gathered: Gathered, id: &str) -> Arc<str> {
        if gathered.is_cut {
            self.raw.notes.add(class::TEXT_CUT, id);
        }
        gathered.finish()
    }

    /// The attribute `name` of `part` as a text of the element called `id`.
    pub(super) fn text(&mut self, part: &Part<'a>, name: &str, id: &str) -> Arc<str> {
        let mut gathered = Gathered::new();
        gathered.push(part.el.attr(name).unwrap_or_default());
        self.finish(gathered, id)
    }

    /// The notes of `part`, called `id`: its description, its documentation and that of its `Object`, each on a line of its own.
    pub(super) fn documentation(&mut self, part: &Part<'a>, id: &str) -> Arc<str> {
        let mut gathered = Gathered::new();
        for note in part.all("Description").chain(part.all("Documentation")).chain(part.listed("Object", "Documentation")) {
            if note.says_something() {
                if !gathered.is_empty() {
                    gathered.push("\n");
                }
                note.gather(&mut gathered);
            }
        }
        self.finish(gathered, id)
    }

    /// Adds the shape of `part`, which stands in `home`. → its place in the list.
    pub(super) fn node(&mut self, part: &Part<'a>, home: Home, (named, origin): (Named, Origin), kind: Kind) -> Result<usize, Error> {
        let at = self.raw.nodes.len();
        if at >= MAX_SHAPES_READ {
            return Err(Error::too_large(format!("the file has more than {MAX_SHAPES_READ} steps, artifacts and data shapes")));
        }
        let id = self.own(part, named, home, at);
        let name = self.text(part, "Name", id);
        let documentation = self.documentation(part, id);
        let entries = self.node_entries(part, id, true);
        self.raw.nodes.push(RawNode {
            id,
            text: Arc::clone(&name),
            name,
            documentation,
            rows: Arc::default(),
            kind,
            leaves: Leaves::Nothing,
            origin,
            inside: Inside { process: home.process, ..Inside::default() },
            refers: None,
            default: None,
            event: Definitions::default(),
            has_marker: false,
            is_left_out: false,
            tags: Tags::default(),
            settings: Vec::new(),
        });
        self.given.nodes.push(GivenNode { set: home.set, entries, ..GivenNode::default() });
        if let Some(set) = home.set.and_then(|set| self.given.sets.get_mut(set)) {
            set.nodes.push(at);
        }
        Ok(at)
    }

    /// Adds the connector of `part`, which stands in `home`, between what its attributes `ends` name. → its place in the list.
    pub(super) fn flow(&mut self, part: &Part<'a>, home: Home, (named, sort): (Named, Sort), ends: [&'static str; 2]) -> Result<usize, Error> {
        let at = self.raw.flows.len();
        if at >= MAX_FLOWS_READ {
            return Err(Error::too_large(format!("the file has more than {MAX_FLOWS_READ} transitions, message flows and associations")));
        }
        let id = self.own(part, named, home, at);
        let name = self.text(part, "Name", id);
        let documentation = self.documentation(part, id);
        let entries = self.flow_entries(part, id)?;
        let [source, target] = ends.map(|attribute| reference(part, attribute));
        let inside = Inside { process: home.process, ..Inside::default() };
        self.raw.flows.push(RawFlow {
            id,
            name,
            documentation,
            rows: Arc::default(),
            sort,
            condition: None,
            sources: vec![source],
            target: Some(target),
            message: None,
            inside,
            is_left_out: false,
            tags: Tags::default(),
            settings: Vec::new(),
        });
        self.given.flows.push(GivenFlow { set: home.set, entries });
        Ok(at)
    }
}

/// The reference the attribute `attribute` of `part` holds, still to be looked up.
pub(super) fn reference<'a>(part: &Part<'a>, attribute: &'static str) -> Ref<'a> {
    Ref { id: part.word(attribute), found: None, attribute }
}
