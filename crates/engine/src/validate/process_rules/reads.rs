//! What the rules read of a drawing: each page once in a check, and each read paid for before it is made.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Page, ShapeRef, SheetRef};

use super::names::{self, Name};
use super::page_read::PageRead;
use crate::draw::container::Holders;
use crate::draw::{Problem, Reader};
use crate::solutions::process::graph::{ProcessGraph, flow_kind, lines_cost, shown_lines, text_cost};

/// The steps of reading one shape of a page as an element or a flow, its text and its ties apart: some twenty cells looked up, and what holds it.
const SHAPE_STEPS: usize = 16;

/// The steps of reading one shape of a page to find the phases of its pools.
const PHASE_STEPS: usize = 4;

/// The bytes of a list of ties that one step pays for: it is read when the holders of a page are looked for, and when what each holds is asked.
const TIE_BYTES_A_STEP: usize = 8;

/// The most `Connect` rows that a graph reads of a page.
const MAX_CONNECT_ROWS: usize = 200_000;

/// How many pages are passed over in one step, by a look for the page of an `ID`.
const PAGES_A_STEP: usize = 16;

/// Why a rule was not run to its end on a page.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::validate) enum Stop {
    /// The check has fewer steps left than the work takes.
    OutOfSteps,
    /// The page cannot be read as a process, in words.
    NotRead(String),
}

/// What the rules have read of a drawing. It lives as long as a check.
pub(in crate::validate) struct ProcessReads<'d> {
    reader: Reader<'d>,
    /// The steps that the check has left.
    steps_left: u64,
    pages: HashMap<u32, Result<Rc<PageRead>, String>>,
    /// What the text of each shape asked for is compared by, by the `ID`s of its page and its own.
    names: HashMap<(u32, u32), Option<Name>>,
    doubled_pages: Option<Rc<HashSet<u32>>>,
    doubled_pools: Option<Rc<DoubledPools>>,
}

/// The frames of the pools whose name another pool has, by the `ID`s of their pages, those of one name together.
type DoubledPools = HashMap<u32, Vec<Vec<u32>>>;

impl<'d> ProcessReads<'d> {
    /// Nothing read yet of `doc`, and no steps to read with.
    pub(in crate::validate) fn new(doc: &'d Document) -> ProcessReads<'d> {
        ProcessReads {
            reader: Reader::new(doc),
            steps_left: 0,
            pages: HashMap::new(),
            names: HashMap::new(),
            doubled_pages: None,
            doubled_pools: None,
        }
    }

    /// Sets the steps that may be spent.
    pub(super) fn allot(&mut self, steps: u64) {
        self.steps_left = steps;
    }

    pub(super) fn steps_left(&self) -> u64 {
        self.steps_left
    }

    pub(super) fn doc(&self) -> &'d Document {
        self.reader.doc()
    }

    /// Takes `steps` for the work they pay for, which is not done when fewer are left.
    pub(super) fn charge(&mut self, steps: usize) -> Result<(), Stop> {
        let left = u64::try_from(steps).ok().and_then(|steps| self.steps_left.checked_sub(steps));
        self.steps_left = left.ok_or(Stop::OutOfSteps)?;
        Ok(())
    }

    /// `page` as a process.
    pub(super) fn page(&mut self, page: &Page) -> Result<Rc<PageRead>, Stop> {
        if let Some(known) = self.pages.get(&page.id) {
            return known.clone().map_err(Stop::NotRead);
        }
        self.pay_for(page)?;
        let read = PageRead::read(&self.reader, page).map(Rc::new).map_err(|problem| problem.message);
        self.pages.insert(page.id, read.clone());
        read.map_err(Stop::NotRead)
    }

    /// Pays for reading `page` as a process: the looks for the page, its `Connect` rows and the ties of its shapes; then [`SHAPE_STEPS`] for each shape on it, those in groups too, and what its
    /// text holds, for the graph reads its name.
    fn pay_for(&mut self, page: &Page) -> Result<(), Stop> {
        let pages = self.doc().pages.len().div_ceil(PAGES_A_STEP);
        let connects = page.connects.len().min(MAX_CONNECT_ROWS);
        self.charge(pages.saturating_add(connects).saturating_add(ties_cost(&self.reader, page)))?;
        let mut at = ShapeRef { owner: Owner::Page(page.id), path: Vec::new() };
        for (_, depth) in page.shapes.walk() {
            // The walk is in the order of the page: a shape at the depth of the path's end or above it is the next of that list.
            at.path.truncate(depth.saturating_add(1));
            match at.path.get_mut(depth) {
                Some(place) => *place = place.saturating_add(1),
                None => at.path.push(0),
            }
            self.charge(SHAPE_STEPS.saturating_add(text_cost(&self.reader, &at)))?;
        }
        Ok(())
    }

    /// What the text that the shape `shape` of `read` shows is compared by; `None` when it shows none.
    pub(super) fn name(&mut self, read: &PageRead, shape: u32) -> Result<Option<Name>, Stop> {
        let key = (read.graph.page, shape);
        if let Some(known) = self.names.get(&key) {
            return Ok(known.clone());
        }
        let Some(at) = read.shape_ref(shape) else { return Ok(None) };
        self.charge(lines_cost(&self.reader, &at).saturating_add(1))?;
        let name = Name::of(&shown_lines(&self.reader, &at));
        self.names.insert(key, name.clone());
        Ok(name)
    }

    /// Whether the flow `shape` of `read` says which kind it is. One whose row holds a word that is no kind is told as a sequence flow.
    pub(super) fn is_kind_known(&self, read: &PageRead, shape: u32) -> bool {
        read.shape_ref(shape).is_some_and(|at| flow_kind(&self.reader, &at).is_some())
    }

    /// The phases of each pool of `read`, each with the place of its pool in the graph.
    pub(super) fn phases(&mut self, read: &PageRead, page: &Page) -> Result<Vec<(usize, u32)>, Stop> {
        if read.graph.pools.is_empty() {
            return Ok(Vec::new());
        }
        self.charge(page.shapes.len().saturating_mul(PHASE_STEPS).saturating_add(ties_cost(&self.reader, page)))?;
        phases_of(self.doc(), &read.graph).map_err(|problem| Stop::NotRead(problem.message))
    }

    /// The pages whose name another page has.
    pub(super) fn doubled_pages(&mut self) -> Result<Rc<HashSet<u32>>, Stop> {
        if let Some(known) = &self.doubled_pages {
            return Ok(Rc::clone(known));
        }
        let found = Rc::new(names::doubled_pages(self)?);
        self.doubled_pages = Some(Rc::clone(&found));
        Ok(found)
    }

    /// The frames of the pools whose name another pool of the drawing has, by the `ID`s of their pages, those of one name together.
    pub(super) fn doubled_pools(&mut self) -> Result<Rc<DoubledPools>, Stop> {
        if let Some(known) = &self.doubled_pools {
            return Ok(Rc::clone(known));
        }
        let found = Rc::new(names::doubled_pools(self)?);
        self.doubled_pools = Some(Rc::clone(&found));
        Ok(found)
    }
}

/// The steps of reading the ties of the shapes of `page`, their own or their masters': what the `Relationships` of each hold. Only a shape of the page's own list holds others.
fn ties_cost(reader: &Reader<'_>, page: &Page) -> usize {
    let relationships = CellAddr::direct("Relationships");
    let places = (0..page.shapes.len()).filter_map(|place| u32::try_from(place).ok());
    places.fold(0_usize, |cost, place| {
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(page.id), path: vec![place] });
        let cell = reader.resolver().resolve(&sheet, &relationships).and_then(|found| found.formula.cell);
        match cell.map(|cell| &cell.formula) {
            Some(FormulaSlot::Local(formula)) => cost.saturating_add(formula.source.len().div_ceil(TIE_BYTES_A_STEP)),
            _ => cost,
        }
    })
}

/// The phases of each pool of `graph`, in the order of its lists, each once.
fn phases_of(doc: &Document, graph: &ProcessGraph) -> Result<Vec<(usize, u32)>, Problem> {
    let holders = Holders::read(doc, graph.page)?;
    let mut phases = Vec::new();
    let mut seen = HashSet::new();
    for (pool, frame) in graph.pools.iter().enumerate() {
        for part in holders.parts(frame.shape)? {
            for id in holders.list_members_of(part)? {
                if holders.is_phase(id)? && seen.insert(id) {
                    phases.push((pool, id));
                }
            }
        }
    }
    Ok(phases)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/validate/process_rules/reads/tests.rs"]
mod tests;
