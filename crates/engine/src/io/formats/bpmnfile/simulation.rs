//! The simulation of a BPMN file in the drawing made of it: its scenarios, with every value under the key of what it is for.
//!
//! The reader has found the data and what the names in it stand for, and `diacraft_bpsim` makes one simulation of it. Here the names become keys, once the shapes have their `ID`s.
//!
//! **Nothing here fails.** Data that the drawing cannot take is told with the reason, and the drawing opens without it.

mod places;
mod resources;

use std::collections::{BTreeMap, HashMap};

use diacraft_bpmn::model::{Page, Resource};
use diacraft_bpmn::notes::class;
use diacraft_bpmn::{Named, Notes, Simulation as Read};
use diacraft_bpsim::{Dropped, Fate, Simulation, join};
use diacraft_container::xml::El;
use diacraft_doc::Document;
use diacraft_sheetxml::passthrough::{element_bytes, element_cost, raw_element};

use super::roles::Listed;
use super::settings::Made;
use crate::graphpage::{Meter, NoMemory};
use crate::solutions::process::simulation::held;
use places::Places;
use resources::Resources;

/// What the data holds for an element, an attribute, a text or a comment beside its text, and how many forms of the data there are at once while the names in it change.
const ITEM_BYTES: usize = 96;
const FORMS: usize = 4;

/// Why data is left out that the memory does not hold.
const NO_MEMORY: &str = "there is not enough memory for it";

/// The most characters of an element's name in a case that says more than that name.
const NAME_CHARS: usize = 40;

/// The simulation data of a file, and what the names in it stand for.
pub(super) struct Incoming {
    data: Vec<El>,
    names: HashMap<String, Named>,
    resources: Resources,
    places: Places,
}

impl Incoming {
    /// What the reader read, in a file with these resources.
    pub(super) fn of(read: Read, resources: &[Resource]) -> Incoming {
        let resources = Resources::of(&read, resources);
        Incoming { data: read.data, names: read.names, resources, places: Places::default() }
    }

    /// Whether the data names the resource at `place` of the file's.
    pub(super) fn names_resource(&self, place: usize) -> bool {
        self.resources.is_named(place)
    }

    /// Takes the shapes that `made` tells of, for what is on `page`.
    pub(super) fn take_page(&mut self, page: &Page, made: &Made<'_>) {
        if !self.data.is_empty() {
            self.places.take_page(page, made);
        }
    }

    /// Puts the simulation into `doc`, whose list of resources is `listed`, within what `meter` has left, and tells in `notes` what is there and what is not. A file with no data leaves the
    /// drawing as it is.
    pub(super) fn put(self, doc: &mut Document, listed: &Listed, meter: &mut Meter, notes: &mut Notes) {
        let refuse = |notes: &mut Notes, why: &str, count: usize| (0..count).for_each(|_| notes.add(class::SIMULATION_REFUSED, why));
        let count = self.data.len();
        let Incoming { data, names, resources, places } = self;
        let copies = |element: &str| names.get(element).map_or(0, |named| places.keys(*named, listed).len().saturating_sub(1));
        if data.iter().try_for_each(|data| charge(data, &copies, meter)).is_err() {
            return refuse(notes, NO_MEMORY, count);
        }
        let joined = join(held::prefix_of(doc), data.into_iter().map(|data| raw_element(&data)).collect());
        for limit in &joined.refused {
            refuse(notes, &clause(&limit.to_string()), 1);
        }
        let taken = count.saturating_sub(joined.refused.len());
        if taken == 0 {
            return;
        }
        let mut simulation = joined.simulation;
        let mut told = Notes::default();
        joined.dropped.iter().for_each(|dropped| tell_dropped(dropped, &mut told));
        let put = move_in(&mut simulation, (&names, &resources, &places), listed, &mut told).map_err(|limit| limit.to_string()).and_then(|()| {
            tell(&simulation, &references(&names, &places, listed), &mut told);
            held::put(doc, simulation).map_err(|problem| problem.message)
        });
        match put {
            Ok(_) => add(notes, &told),
            Err(why) => refuse(notes, &clause(&why), taken),
        }
    }
}

/// Charges `meter` for what is made of `data`, with the entries that stand in the drawing more than once: `copies` says how many times more those for an element do. The entries that a
/// drawing holds have a limit, but not what is written in them.
fn charge(data: &El, copies: &dyn Fn(&str) -> usize, meter: &mut Meter) -> Result<(), NoMemory> {
    let mut held = |el: &El, times: usize| {
        let bytes = element_cost(el).saturating_mul(ITEM_BYTES).saturating_add(element_bytes(el));
        meter.charge(bytes.saturating_mul(FORMS).saturating_mul(times))
    };
    held(data, 1)?;
    for entry in data.elements().flat_map(El::elements) {
        // The names of the file are held without the blanks at their ends.
        match entry.attr("elementRef").map_or(0, |name| copies(name.trim_matches([' ', '\t', '\r', '\n']))) {
            0 => {}
            more => held(entry, more)?,
        }
    }
    Ok(())
}

/// Gives each entry of `simulation` the key of what it is for, and tells in `told` of each that is for nothing in the drawing.
///
/// # Errors
/// The simulation would pass a limit, for what stands on several pages has an entry on each.
fn move_in(
    simulation: &mut Simulation,
    (names, resources, places): (&HashMap<String, Named>, &Resources, &Places),
    listed: &Listed,
    told: &mut Notes,
) -> Result<(), diacraft_bpsim::Problem> {
    let number = |name: &str| resources.find(name).and_then(|place| listed.number(place));
    let fate = |element: &str| {
        let keys = names.get(element).map(|named| places.keys(*named, listed)).unwrap_or_default();
        if keys.is_empty() {
            told.add(class::SIMULATION_NOT_CARRIED, element);
        }
        Fate::To(keys.iter().map(ToString::to_string).collect())
    };
    let strange = simulation.move_in(&places.activities(names, listed), &number, fate)?;
    strange.iter().for_each(|name| told.add(class::SIMULATION_NOT_CARRIED, name));
    Ok(())
}

/// The name in the file of what has each key. Of the shapes of one element the first alone has one here, so that a value that is on all of them is told once.
fn references<'a>(names: &'a HashMap<String, Named>, places: &Places, listed: &Listed) -> BTreeMap<String, &'a str> {
    let mut references: BTreeMap<String, &str> = BTreeMap::new();
    for (name, named) in names {
        if let Some(key) = places.keys(*named, listed).first() {
            // Two spellings of one name are told as the first of them in the order of letters.
            references.entry(key.to_string()).and_modify(|held| *held = (*held).min(name)).or_insert(name);
        }
    }
    references
}

/// Tells of the scenarios of `simulation`, and of the values in them that no run uses. One that holds the results of a run has none for another.
fn tell(simulation: &Simulation, references: &BTreeMap<String, &str>, told: &mut Notes) {
    for head in simulation.scenarios() {
        told.add(class::SCENARIOS_READ, &head.name);
        if head.output_of.is_some() {
            continue;
        }
        for unread in simulation.unread(&head.id) {
            if let Some(reference) = references.get(&unread.element) {
                told.add(class::SIMULATION_UNREAD, &case(reference, &unread.parameter));
            }
        }
    }
}

/// Tells of the values that BPSim 2.0 or the currency of the scenario has no place for.
fn tell_dropped(dropped: &Dropped, told: &mut Notes) {
    told.add(class::SIMULATION_NOT_CARRIED, &case(&dropped.element, dropped.attribute));
    told.count(class::SIMULATION_NOT_CARRIED, dropped.count.saturating_sub(1));
}

/// The case that names a thing of the file and what of it is meant.
fn case(reference: &str, what: &str) -> String {
    let start: String = reference.chars().take(NAME_CHARS).collect();
    if start.is_empty() { what.to_owned() } else { format!("{start}: {what}") }
}

/// Adds what `told` has to `notes`.
fn add(notes: &mut Notes, told: &Notes) {
    for (class, noted) in told.iter() {
        noted.cases.iter().for_each(|case| notes.add(class, case));
        notes.count(class, noted.count.saturating_sub(u64::try_from(noted.cases.len()).unwrap_or(u64::MAX)));
    }
}

/// The sentence `words` as a clause that stands after a colon.
fn clause(words: &str) -> String {
    let mut letters = words.trim_end_matches('.').chars();
    letters.next().map(|first| first.to_lowercase().chain(letters).collect()).unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/simulation/tests.rs"]
mod tests;
