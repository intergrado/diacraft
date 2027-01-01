//! Makes the BPMN file of a drawing in memory: the plain values of the model ([`elements`], [`own`], [`places`]), their ids, the writer, and the file read
//! back and counted against what was written. It writes no file and changes nothing.
//!
//! **What a person drew and the file lacks is judged here**, so that the drawing stays unsaved: a class marked drawn, or a page left out that holds a shape.

mod associations;
mod beside;
mod counted;
mod details;
mod drawn_now;
mod elements;
mod flows;
mod homes;
mod kept;
mod layers;
mod left_out;
mod nodes;
mod notes;
pub(crate) mod own;
mod page_read;
mod pages;
mod places;
mod pools;
mod settings;
mod shape_words;
mod simulation;
mod stands;
mod things;
mod wires;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_bpmn::model::Drawing;
use diacraft_bpmn::write::Ids;
use diacraft_bpmn::write::model::{File, Key, Text};
use diacraft_container::xml::El;
use diacraft_doc::{Document, Page, ShapeType};

use super::simulation_out::{self, Output};
use super::written::{Class, Told};
use crate::draw::Problem;
use crate::draw::page_index::{InUse, KeptPageIndex};

/// The words of the refusal of a drawing, or of the pages chosen, without one element.
const NO_ELEMENT: &str = "this drawing holds no BPMN shape";

/// What a save or an export asks of the file.
#[derive(Clone, Debug)]
pub(crate) struct Choice {
    /// The pages asked for.
    pub pages: Pages,
    /// Whether the simulation is written.
    pub simulation: bool,
    /// Whether the Shape Data is written.
    pub details: bool,
}

/// The pages of the drawing that are asked for: every one that is not a background, or those with these ids, in the order of the tabs.
#[derive(Clone, Debug)]
pub(crate) enum Pages {
    All,
    These(Vec<u32>),
}

/// A BPMN file made in memory.
#[derive(Clone, Debug)]
pub(crate) struct Made {
    pub bytes: Vec<u8>,
    /// The id and name of each page written.
    pub pages: Vec<(u32, Text)>,
    pub elements: usize,
    pub flows: usize,
    pub told: Told,
    /// Whether the file lacks something a person drew.
    pub lacks_drawn: bool,
    /// The ids of the file.
    pub ids: Ids,
    /// The file as the reader reads it back.
    pub read: Arc<Drawing>,
}

/// The file of the pages `choice` asks for, in memory, or why there is none.
pub(crate) fn make(doc: &Document, choice: &Choice) -> Result<Made, Problem> {
    let drawn = drawn_now::drawing(doc);
    let doc = drawn.as_ref();
    // One index of the pages' shapes finds the shape of every element: without it each would be looked for from the top of its page.
    let kept = KeptPageIndex::default();
    let _pages_in_use = InUse::enter(&kept);
    let mut told = Told::default();
    let mut file = match seams::elements(doc, &choice.pages, &mut told) {
        Some(file) => file,
        None => elements::fill(doc, choice, &mut told)?,
    };
    places::fill(doc, &mut file, &mut told)?;
    // After the places, whose diagrams hold the descriptions of pages and the texts on edges that it fills and takes away.
    let unwritten = own::fill(doc, choice, &mut file, &mut told)?;
    let expected = counted::expected(&file);
    if expected.is_empty() {
        return Err(Problem::failed(NO_ELEMENT));
    }
    let ids = Ids::of(&file);
    note_replaced(&file, &ids, &mut told);
    let relationship = simulation_of(doc, choice, &file, &ids, &mut told)?;
    let written = diacraft_bpmn::write(&file, &ids, relationship.as_ref()).map_err(|refusal| Problem::failed(refusal.to_string()))?;
    told.add_counted(Class::CharactersDropped, written.dropped);
    settings::tell(doc, unwritten, (&written.settings, &written.details), &mut told)?;
    let read = Arc::new(counted::check(&expected, &ids, &written.bytes)?);
    let pages = pages_written(doc, &file);
    let lacks_drawn = told.drawn() || leaves_a_drawn_page(doc, &choice.pages, &pages);
    let (elements, flows) = (expected.elements.len(), expected.flows.len());
    Ok(Made { bytes: written.bytes, pages, elements, flows, told, lacks_drawn, ids, read })
}

/// The `relationship` that holds the simulation, when `choice` asks for it, and what is told of it.
fn simulation_of(doc: &Document, choice: &Choice, file: &File, ids: &Ids, told: &mut Told) -> Result<Option<El>, Problem> {
    if !choice.simulation {
        return Ok(None);
    }
    let given = simulation::Given::of(file, ids);
    let Output { relationship, notes } = simulation_out::write(doc, &given, &given)?;
    for (class, case) in &notes {
        told.add(*class, case);
    }
    Ok(relationship)
}

/// Counts each id that was to stay and got another one.
fn note_replaced(file: &File, ids: &Ids, told: &mut Told) {
    if ids.replaced().is_empty() {
        return;
    }
    // Of a thing with two ids the first counts, so that it is the last to be put in.
    let kept = file.kept.iter().rev().inspect(|_| crate::tally::io::kept_id_looked_at());
    let kept: HashMap<Key, &str> = kept.map(|(key, id)| (*key, id.as_ref())).collect();
    for key in ids.replaced() {
        told.add(Class::IdReplaced, kept.get(key).copied().unwrap_or_default());
    }
}

/// The id and name of each page of the file.
fn pages_written(doc: &Document, file: &File) -> Vec<(u32, Text)> {
    file.pages.iter().filter_map(|page| doc.page(page.page)).map(|page| (page.id, Arc::clone(&page.name))).collect()
}

/// The pages of `doc` that `asked` names, in the order of the tabs. A background page is none of the process.
fn pages_asked<'d>(doc: &'d Document, asked: &Pages) -> Vec<&'d Page> {
    let ids: Option<HashSet<u32>> = match asked {
        Pages::All => None,
        Pages::These(ids) => Some(ids.iter().copied().collect()),
    };
    let is_asked = |page: &&Page| !page.background && ids.as_ref().is_none_or(|ids| ids.contains(&page.id));
    doc.pages.iter().map(Arc::as_ref).filter(is_asked).collect()
}

/// Whether a page that was asked for and is not in the file holds a shape (`bpmn_write_pages_left_out`). Guides are no shapes of a person's drawing.
fn leaves_a_drawn_page(doc: &Document, asked: &Pages, written: &[(u32, Text)]) -> bool {
    let written: HashSet<u32> = written.iter().map(|(id, _)| *id).collect();
    pages_asked(doc, asked).into_iter().any(|page| !written.contains(&page.id) && holds_a_shape(page))
}

fn holds_a_shape(page: &Page) -> bool {
    page.shapes.iter().any(|shape| !shape.del && shape.kind != ShapeType::Guide)
}

#[cfg(not(any(test, feature = "test-support")))]
mod seams {
    use diacraft_bpmn::write::model::File;
    use diacraft_doc::Document;

    use super::Pages;
    use crate::bpmnfile::written::Told;

    pub(super) fn elements(_: &Document, _: &Pages, _: &mut Told) -> Option<File> {
        None
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/seams.rs"]
pub mod seams;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/tests.rs"]
mod tests;
