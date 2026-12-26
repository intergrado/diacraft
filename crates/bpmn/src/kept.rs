//! What a read of a BPMN file keeps although no shape shows it, before it is known what holds it: the settings of other programs and the technical
//! details of the standard itself.
//!
//! The reader puts what each element has here and what it reads of the element names its place. Whatever draws the element takes it, once for each shape of it.
//! What nothing has taken when the drawing is done is left out, and the person is told of it ([`left`], [`finish`]).

mod detail;
mod entry;
mod finish;
mod give;
mod left;
mod missed;
mod needs;
mod once;
mod roots;
mod within;

pub(crate) use detail::{Answer, Detail, Says, Unless};
pub(crate) use entry::Entry;
pub(crate) use left::tell;
pub(crate) use missed::Missed;
pub(crate) use needs::Needs;
pub(crate) use once::Once;
pub(crate) use roots::Roots;
pub(crate) use within::Within;

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{El, Node};

use crate::bpsim::Found;
use crate::error::{Error, ErrorKind};
use crate::limits::KEEP_LIMITS;
use crate::model::{Measure, Of, Part, Past, Settings};

/// The name of the element that holds the details of a part.
pub(crate) const DETAILS: &str = "details";

/// The elements that are told of by another count, or are a detail of another element, when no shape shows them.
const TWICE: [&str; 6] = ["dataInput", "dataInputAssociation", "dataOutput", "dataOutputAssociation", "dataStore", "message"];

/// What a file keeps, and how much of its limits and of the memory is left for more.
#[derive(Debug, Default)]
pub(crate) struct Kept<'a> {
    /// The root of the file. `None` for a file of a format that has nothing to keep.
    root: Option<&'a El>,
    /// Whether the file holds anything of another program's. Nobody looks for settings in one that does not.
    has_settings: bool,
    held: Vec<Held<'a>>,
    /// The elements whose settings were looked at and that have any, by where they are in memory. Each has the place of its settings, or `None` when all of them are too large.
    elements: HashMap<*const El, Option<usize>>,
    /// The root elements that a diagram seldom shows.
    pub(crate) roots: Roots<'a>,
    /// The ids that something which is kept names, of those that are kept only then.
    named: HashSet<&'a str>,
    /// Which flow each data association is that may be one, by where it is in memory.
    lines: HashMap<*const El, usize>,
    /// The elements that something drawn holds whole, with all in them.
    whole: HashSet<*const El>,
    /// How large all settings and details are together.
    sum: Measure,
    /// Whether one was past what all may have together. No later one is kept.
    is_full: bool,
    /// The namespaces with a setting that is too large.
    large: Once<'a>,
    /// How many bytes of memory are left for copies.
    left: usize,
    /// The simulation data, which is no setting where it is read.
    pub(crate) simulation: Found<'a>,
    /// Whether a copy needed more than that.
    is_out: bool,
}

/// The settings and the details of one element.
#[derive(Debug)]
struct Held<'a> {
    /// Its settings. It says nothing for an element that has details alone.
    part: Part,
    /// The namespaces of its settings.
    spaces: Once<'a>,
    /// How many bytes a copy of its settings takes.
    bytes: usize,
    /// Whether something drawn holds a copy of its settings.
    is_taken: bool,
    details: Vec<Detail<'a>>,
    /// The local name of the element.
    was: &'a str,
    /// Whether something drawn was asked for its details.
    is_offered: bool,
    /// Whether another count or another detail tells of the element when nothing drawn holds it.
    is_twice: bool,
}

impl<'a> Kept<'a> {
    /// What to keep of the file under `root`, which holds the data `simulation`, with `left` bytes of memory for it. `has_settings` says whether it holds anything of another program's.
    pub(crate) fn new(root: &'a El, left: usize, has_settings: bool, simulation: Found<'a>) -> Kept<'a> {
        Kept { root: Some(root), has_settings, left, simulation, ..Kept::default() }
    }

    /// Whether the file holds anything of another program's.
    pub(crate) fn is_asked(&self) -> bool {
        self.has_settings
    }

    /// Whether details are looked for.
    pub(crate) fn has_details(&self) -> bool {
        self.root.is_some()
    }

    /// Whether there is room for a detail of the size `size`. After one that is past the sum of all none is kept.
    pub(crate) fn admits_detail(&mut self, size: Measure) -> bool {
        let is_kept = self.takes(size);
        self.is_full |= !is_kept;
        is_kept
    }

    /// Notes that something which is kept names the element called `id`.
    pub(crate) fn name(&mut self, id: &'a str) {
        self.named.insert(id);
    }

    /// Notes that the data association `el` is the flow at the place `flow`.
    pub(crate) fn line(&mut self, el: &'a El, flow: usize) {
        self.lines.insert(std::ptr::from_ref(el), flow);
    }

    /// Whether the setting in the namespace `space` whose size is what `measure` says is kept. One past a limit is told of by its namespace. After one that is past the sum of all none is
    /// kept, so none is measured.
    pub(crate) fn admits(&mut self, space: &'a str, measure: impl FnOnce() -> Result<Measure, Past>) -> bool {
        if !self.is_full {
            match measure() {
                Ok(size) if self.takes(size) => return true,
                Ok(_) => self.is_full = true,
                Err(_) => {}
            }
        }
        self.large.add(space);
        false
    }

    /// Adds `size` to that of all settings and details, when there is room for it.
    pub(crate) fn takes(&mut self, size: Measure) -> bool {
        let sum = self.sum.with(size, &KEEP_LIMITS).filter(|_| !self.is_full);
        self.sum = sum.unwrap_or(self.sum);
        sum.is_some()
    }

    /// Takes `bytes` of the memory for a copy, before it is made.
    pub(crate) fn charge(&mut self, bytes: usize) -> Result<(), Error> {
        self.left = self.left.checked_sub(bytes).ok_or_else(out_of_memory)?;
        Ok(())
    }

    /// Keeps `details` of `el`, a part `of` what holds it, and `settings`, those of other programs with their namespaces. `None` when they were not looked at or there are none. → its
    /// place, `None` when nothing is kept.
    pub(crate) fn keep(&mut self, el: &'a El, of: Of, settings: Option<(Part, Once<'a>)>, details: Vec<Detail<'a>>) -> Option<usize> {
        let place = self.held.len();
        let mut held = Held {
            part: Part::new(of),
            spaces: Once::default(),
            bytes: 0,
            is_taken: false,
            details,
            was: el.local(),
            is_offered: false,
            is_twice: of == Of::State || TWICE.contains(&el.local()),
        };
        if let Some((part, spaces)) = settings {
            self.elements.insert(std::ptr::from_ref(el), (!part.is_empty()).then_some(place));
            let content = part.content.iter().fold(0, |sum: usize, node| node_bytes(node).saturating_add(sum));
            held.bytes = attributes_bytes(&part.attributes).saturating_add(content);
            (held.part, held.spaces) = (part, spaces);
        }
        let is_kept = !held.part.is_empty() || !held.details.is_empty();
        if is_kept {
            self.held.push(held);
        }
        is_kept.then_some(place)
    }

    /// Puts what is kept at `place` among the `places` of what is read of an element, in the stead of those of another part of the same kind: the reader takes the later of two.
    pub(crate) fn put(&self, places: &mut Vec<usize>, place: Option<usize>) {
        if let Some(place) = place {
            places.retain(|other| self.of(*other) != self.of(place));
            places.push(place);
        }
    }

    /// The one of `places` that is a part `of` what holds it.
    pub(crate) fn find(&self, places: &[usize], of: Of) -> Option<usize> {
        places.iter().copied().find(|place| self.of(*place) == Some(of))
    }

    fn of(&self, place: usize) -> Option<Of> {
        self.held.get(place).map(|held| held.part.of)
    }

    /// Gives `to` a copy of the settings at `places`, those that `named` has a part for. When the memory is not enough nothing more is copied, and [`Kept::check`] says so.
    pub(crate) fn give(&mut self, to: &mut Settings, places: &[usize], named: impl Fn(Of) -> Option<Of>) {
        for place in places {
            let Some(held) = self.held.get_mut(*place).filter(|held| !held.part.is_empty()) else { continue };
            let Some(of) = named(held.part.of) else { continue };
            let Some(left) = self.left.checked_sub(held.bytes).filter(|_| !self.is_out) else {
                self.is_out = true;
                return;
            };
            self.left = left;
            held.is_taken = true;
            to.parts.push(Part { attributes: held.part.attributes.clone(), content: held.part.content.clone(), ..Part::new(of) });
        }
        to.parts.sort_by_key(|part| part.of);
    }

    /// Refuses the file when the copies of what it keeps needed more memory than there was.
    pub(crate) fn check(&self) -> Result<(), Error> {
        if self.is_out { Err(out_of_memory()) } else { Ok(()) }
    }

    /// Whether everything another program has on `el` is told of already: something drawn holds it, or it is too large.
    fn is_told(&self, el: &El) -> bool {
        match self.elements.get(&std::ptr::from_ref(el)) {
            None => false,
            Some(None) => true,
            Some(Some(place)) => self.held.get(*place).is_some_and(|held| held.is_taken),
        }
    }

    /// The settings that something drawn holds, in the order of the file.
    fn taken(&self) -> impl Iterator<Item = &Held<'a>> {
        self.held.iter().filter(|held| held.is_taken)
    }

    /// The details that something drawn holds, the root elements among them.
    fn given(&self) -> impl Iterator<Item = &Detail<'a>> {
        let details = self.held.iter().flat_map(|held| &held.details).chain(self.roots.details().map(|(detail, _)| detail));
        details.filter(|detail| detail.is_given)
    }
}

/// How many bytes of memory a copy of `attributes` takes.
pub(crate) fn attributes_bytes(attributes: &[(String, String)]) -> usize {
    attributes.iter().fold(0, |sum, (name, value)| attribute_bytes(name, value).saturating_add(sum))
}

/// How many bytes of memory an attribute takes.
pub(crate) fn attribute_bytes(name: &str, value: &str) -> usize {
    size_of::<(String, String)>().saturating_add(name.len()).saturating_add(value.len())
}

/// How many bytes of memory a copy of `el` takes, without the element itself.
pub(crate) fn element_bytes(el: &El) -> usize {
    let own = el.name.len().saturating_add(attributes_bytes(&el.attrs));
    el.children.iter().fold(own, |sum, child| node_bytes(child).saturating_add(sum))
}

/// How many bytes of memory a copy of `node` takes.
pub(crate) fn node_bytes(node: &Node) -> usize {
    let held = match node {
        Node::El(el) => element_bytes(el),
        Node::Text(text) | Node::CData(text) | Node::Comment(text) => text.len(),
        Node::Pi { target, data } => target.len().saturating_add(data.len()),
    };
    held.saturating_add(size_of::<Node>())
}

fn out_of_memory() -> Error {
    Error::new(ErrorKind::OutOfMemory, "the model needs more memory than is left")
}
