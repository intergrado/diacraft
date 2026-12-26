//! The elements of the pages asked for, as plain values of the model (sections C to I and L): each page is read once, the walk of the pages says what each is,
//! what each has beside its flow nodes is gathered, and then the pages are made, what a sub-process holds before the sub-process.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_bpmn::write::model::{Bounds, Collaboration, Common, Diagram, File, Key, LaneSet, Page, Plane, Process, Scope, Text};
use diacraft_doc::{Document, ShapeRef};
use diacraft_sort::SharedSort as _;

use super::beside::{Beside, gather};
use super::details::PlainCalls;
use super::flows::Flows;
use super::left_out::Look;
use super::nodes::{Given, Making};
use super::notes::Notes;
use super::page_read::PageRead;
use super::pages::{How, Place, Plan, Sheet, Tie};
use super::pools::{Pools, common};
use super::shape_words::ShapeWords;
use super::stands::{Owner, attached_to};
use super::things::Things;
use super::{Choice, kept, left_out, pages_asked};
use crate::bpmnfile::user_rows;
use crate::bpmnfile::written::{Class, Told};
use crate::draw::container::Holders;
use crate::draw::subprocess::SubProcessLink;
use crate::draw::{Problem, Reader};
use crate::solutions::process::graph::{Boundary, Element, ElementKind};

/// The pages asked for and what the walk over them has decided.
struct Filling<'f, 'd> {
    reader: &'f Reader<'d>,
    reads: &'f [PageRead<'d>],
    plan: Plan,
    /// The process that each call activity calls, by its sheet and its place in the elements of the page.
    calls: HashMap<(usize, usize), Key>,
    /// Which shapes keep a plain global task that they called in the opened file.
    plain: PlainCalls<'d>,
    notes: Notes,
    /// The messages of all pages.
    messages: Vec<Common>,
    /// What each page of a sub-process holds, by its sheet, until its sub-process takes it.
    embedded: HashMap<usize, Scope>,
}

/// What is found of a page before any page is made, for what a call of it calls depends on it.
struct Found<'f, 'd> {
    pools: Pools<'f, 'd>,
    look: Look,
    /// The plain lines that are flows of the file, by their shapes.
    lines: HashSet<u32>,
    beside: Beside,
    /// Whether data, a flow or an artifact stands outside the pools of the page.
    holds_beside: bool,
}

/// What stands where on one page.
struct Standing {
    /// The flow nodes that each thing holds, in drawing order, by their places in the elements of the page.
    nodes: HashMap<Owner, Vec<usize>>,
    lanes: HashMap<Owner, Vec<LaneSet>>,
    /// What each expanded sub-process of the page holds, until it is made.
    inside: HashMap<usize, Scope>,
    beside: Beside,
}

impl<'f, 'd> Filling<'f, 'd> {
    /// The pages of the file in the order of the tabs.
    fn pages(&mut self, sheets: &[Sheet]) -> Result<Vec<Page>, Problem> {
        let mut found: Vec<Option<Found<'f, 'd>>> = Vec::new();
        for (sheet, read) in self.reads.iter().enumerate() {
            found.push(self.find(sheet, read));
        }
        self.call(sheets, &found);

        let mut pages: Vec<(usize, Page)> = Vec::new();
        for sheet in self.plan.deepest_first() {
            if let (Some(read), Some(found)) = (self.reads.get(sheet), found.get_mut(sheet).and_then(Option::take)) {
                pages.push((sheet, self.page(sheet, read, found)?));
            }
        }
        pages.shared_sort_by_key(|(sheet, _)| *sheet);
        Ok(pages.into_iter().map(|(_, page)| page).collect())
    }

    /// Finds the pools, the flows, the data and the artifacts of the page `read`, which is the page `sheet` of those asked for; `None` for a page that is left out.
    fn find(&mut self, sheet: usize, read: &'f PageRead<'d>) -> Option<Found<'f, 'd>> {
        let place = self.plan.places.get(sheet).filter(|place| **place != Place::LeftOut)?;
        let pools = Pools::of(self.reader, read, matches!(place, Place::Inside { .. }));
        let (things, look) = (Things::of(read), Look::of(read));
        let flows = Flows::of(self.reader, read, &pools, (&things, &look));
        flows.tell(sheet, &mut self.notes);
        let mut beside = gather(self.reader, read, &flows, sheet, &mut self.notes);
        self.messages.append(&mut beside.messages);
        let (lines, holds_beside) = (flows.lines(), beside.scopes.contains_key(&Owner::Page));
        Some(Found { pools, look, lines, beside, holds_beside })
    }

    /// Finds the process that each call activity with a page calls. A page that has none is a tie the file cannot say.
    fn call(&mut self, sheets: &[Sheet], found: &[Option<Found<'f, 'd>>]) {
        for (sheet, held) in sheets.iter().enumerate() {
            for tie in held.ties.iter().filter(|tie| tie.how == How::Reusable) {
                let activity = (sheet, tie.element);
                let Some(to) = self.plan.led.get(&activity) else { continue };
                match found.get(*to).and_then(Option::as_ref).and_then(|found| found.pools.called(found.holds_beside)) {
                    Some(process) => {
                        self.calls.insert(activity, process);
                    }
                    None => self.plan.lose(sheet, tie.element),
                }
            }
        }
    }

    /// Makes the page `read`, which is the page `sheet` of those asked for. What it holds as the page of a sub-process is kept for that.
    fn page(&mut self, sheet: usize, read: &'f PageRead<'d>, found: Found<'f, 'd>) -> Result<Page, Problem> {
        let page = read.on.id;
        let Found { pools, look, lines, mut beside, holds_beside } = found;
        let holders = Holders::read(self.reader.doc(), page)?;
        pools.note(&holders, sheet, &mut self.notes)?;
        left_out::note(self.reader, (read, &look), &lines, &holders, sheet, &mut self.notes)?;

        let holder = match self.plan.places.get(sheet) {
            Some(Place::Inside { sheet, element, .. }) => Some((*sheet, *element)),
            _ => None,
        };
        let participants = pools.participants(sheet, &mut self.notes);
        let (flows, artifacts) = (std::mem::take(&mut beside.flows), std::mem::take(&mut beside.artifacts));
        // A message flow makes a collaboration without a pool, and the page of a sub-process has one that no plane names.
        let collaboration = (!participants.is_empty() || !flows.is_empty()).then(|| Collaboration {
            common: common(Key::Collaboration(page), Text::default()),
            participants,
            flows,
            artifacts,
            page_rows: Vec::new(),
        });

        let (nodes, lanes) = (nodes_of(read, holder.is_some()), pools.lane_sets(sheet, &mut self.notes));
        let mut standing = Standing { nodes, lanes, inside: HashMap::new(), beside };
        for sub_process in sub_processes(read) {
            let content = self.scope(sheet, read, &mut standing, Owner::Inside(sub_process));
            standing.inside.insert(sub_process, content);
        }

        let outside = self.scope(sheet, read, &mut standing, Owner::Page);
        let activity = holder.and_then(|(sheet, element)| self.key_of(sheet, element));
        let (plane, processes) = if let Some(activity) = activity {
            self.embedded.insert(sheet, outside);
            (Plane::Activity(activity), Vec::new())
        } else {
            let mut processes = Vec::new();
            if pools.has_page_process(holds_beside) {
                let common = common(Key::PageProcess(page), Arc::clone(&read.on.name));
                processes.push(Process { common, is_public: None, content: outside, page_rows: Vec::new() });
            }
            processes.extend(pools.processes(|owner| self.scope(sheet, read, &mut standing, owner)));
            (if collaboration.is_some() { Plane::Collaboration } else { Plane::Process }, processes)
        };
        Ok(Page { page, plane, collaboration, processes, diagram: empty_diagram(&read.on.name), settings: Arc::default() })
    }

    /// What `owner` holds on the page `read`: its lanes, its flow nodes and what stands beside them.
    fn scope(&mut self, sheet: usize, read: &PageRead<'d>, standing: &mut Standing, owner: Owner) -> Scope {
        let lanes = standing.lanes.remove(&owner).unwrap_or_default();
        let mut nodes = Vec::new();
        for at in standing.nodes.remove(&owner).unwrap_or_default() {
            let Some(element) = read.graph.elements.get(at) else { continue };
            let Some(on_page) = read.at(element.shape) else { continue };
            let given = Given {
                content: standing.inside.remove(&at).or_else(|| self.content_of(sheet, at)).unwrap_or_default(),
                calls: self.calls.get(&(sheet, at)).copied(),
                attached_to: attached_to(element).filter(|activity| read.stands.element(*activity).is_some()).and_then(|at| self.key_of(sheet, at)),
                flows: standing.beside.nodes.remove(&at).unwrap_or_default(),
            };
            let words = ShapeWords::new(self.reader, on_page);
            let place = (sheet, read.place(element.shape).unwrap_or(0));
            let notes = &mut self.notes;
            let mut note = |class: Class, case: String| notes.add(place, class, case);
            let key = Key::Shape { page: read.on.id, shape: element.shape };
            let mut making = Making { reader: self.reader, words: &words, plain: &mut self.plain, note: &mut note };
            nodes.extend(making.node(element, key, given));
        }
        Scope { lanes, nodes, ..standing.beside.scopes.remove(&owner).unwrap_or_default() }
    }

    /// What the page holds that the element `at` of the page `sheet` leads to, when the file has it inside the element.
    fn content_of(&mut self, sheet: usize, at: usize) -> Option<Scope> {
        let to = self.plan.led.get(&(sheet, at))?;
        self.embedded.remove(to)
    }

    fn key_of(&self, sheet: usize, at: usize) -> Option<Key> {
        let read = self.reads.get(sheet)?;
        read.graph.elements.get(at).map(|element| Key::Shape { page: read.on.id, shape: element.shape })
    }
}

/// The file of the elements of `doc`, its diagrams still empty, with what was left out or changed in `told`.
pub(super) fn fill(doc: &Document, choice: &Choice, told: &mut Told) -> Result<File, Problem> {
    let reader = Reader::new(doc);
    let reads = pages_asked(doc, &choice.pages).into_iter().map(|page| PageRead::read(&reader, page)).collect::<Result<Vec<_>, _>>()?;
    let sheets: Vec<Sheet> = reads.iter().map(sheet_of).collect();
    let plan = Plan::of(&sheets, |id| doc.page(id).is_some_and(|page| !page.background));
    let mut filling = Filling {
        reader: &reader,
        reads: &reads,
        plan,
        calls: HashMap::new(),
        plain: PlainCalls::default(),
        notes: Notes::default(),
        messages: Vec::new(),
        embedded: HashMap::new(),
    };
    let pages = filling.pages(&sheets)?;

    let Filling { plan, mut notes, messages, .. } = filling;
    for (at, read) in reads.iter().enumerate().filter(|(at, _)| plan.places.get(*at) == Some(&Place::LeftOut)) {
        notes.add((at, 0), Class::PagesLeftOut, read.on.name.to_string());
    }
    for activity in &plan.lost {
        if let Some((at, place)) = place_of(&reads, *activity) {
            notes.add((activity.0, place), Class::PageTieLost, ShapeWords::new(&reader, at).case());
        }
    }
    for (page, sheet, element) in &plan.not_chosen {
        let place = place_of(&reads, (*sheet, *element)).map_or(0, |(_, place)| place);
        notes.add((*sheet, place), Class::PageNotChosen, doc.page(*page).map(|page| page.name.to_string()).unwrap_or_default());
    }
    notes.tell(told);
    left_out::tell_backgrounds(doc, pages.iter().map(|page| page.page), told);

    let written = reads.iter().zip(&plan.places).filter(|(_, place)| **place != Place::LeftOut).map(|(read, _)| read);
    Ok(File {
        name: Arc::clone(&doc.title),
        version: Text::from(env!("CARGO_PKG_VERSION")),
        namespace: user_rows::target_namespace(&reader).map(Text::from),
        kept: kept::ids(&reader, written),
        resources: Vec::new(),
        messages,
        pages,
        settings: Arc::default(),
        roots: Vec::new(),
    })
}

/// What the page `read` says to the walk of the pages.
fn sheet_of(read: &PageRead<'_>) -> Sheet {
    let mut sheet = Sheet { page: read.on.id, holds_element: read.holds_element(), ..Sheet::default() };
    for (at, element) in read.graph.elements.iter().enumerate() {
        let Some(stand) = read.stands.element(at) else { continue };
        let Some(how) = how_of(element) else { continue };
        let level = stand.depth.saturating_add(1);
        if how != How::Reusable {
            sheet.tall = sheet.tall.max(level);
        }
        if let SubProcessLink::Page(to) = element.subprocess {
            sheet.ties.push(Tie { element: at, to, how, level });
        }
    }
    sheet
}

/// Where the element `activity` is on its page and in the drawing order of it, by its sheet and its place in the elements of the page.
fn place_of<'p>(reads: &'p [PageRead<'_>], activity: (usize, usize)) -> Option<(&'p ShapeRef, usize)> {
    let read = reads.get(activity.0)?;
    let shape = read.graph.elements.get(activity.1)?.shape;
    Some((read.at(shape)?, read.place(shape)?))
}

/// How the element would have a page: `None` for one that is no sub-process, no call and no task with a page.
fn how_of(element: &Element) -> Option<How> {
    match element.kind {
        ElementKind::Task { .. } => matches!(element.subprocess, SubProcessLink::Page(_)).then_some(How::Embedded),
        ElementKind::SubProcess { boundary: Boundary::Call, .. } => Some(How::Reusable),
        ElementKind::SubProcess { is_expanded, .. } => Some(if is_expanded { How::Expanded } else { How::Embedded }),
        _ => None,
    }
}

/// The flow nodes of the page `read` by what holds them.
fn nodes_of(read: &PageRead<'_>, is_embedded: bool) -> HashMap<Owner, Vec<usize>> {
    let mut nodes: HashMap<Owner, Vec<usize>> = HashMap::new();
    for (at, (element, stand)) in read.graph.elements.iter().zip(&read.stands.elements).enumerate() {
        if let Some(stand) = stand.as_ref().filter(|_| element.kind.is_flow_object()) {
            nodes.entry(stand.owner(is_embedded)).or_default().push(at);
        }
    }
    nodes
}

/// The expanded sub-processes of the page `read` that are in the file, the innermost first.
fn sub_processes(read: &PageRead<'_>) -> Vec<usize> {
    let mut found: Vec<(usize, usize)> = Vec::new();
    for (at, element) in read.graph.elements.iter().enumerate() {
        if let Some(stand) = read.stands.element(at).filter(|_| how_of(element) == Some(How::Expanded)) {
            found.push((stand.depth, at));
        }
    }
    found.shared_sort_by_key(|(depth, at)| (Reverse(*depth), *at));
    found.into_iter().map(|(_, at)| at).collect()
}

/// A diagram with the name of its page and nothing in it: its places are read from the drawing after the elements.
fn empty_diagram(name: &Text) -> Diagram {
    let page = Bounds::default();
    Diagram { name: Arc::clone(name), documentation: Text::default(), resolution: 0.0, page, shapes: Vec::new(), edges: Vec::new() }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/elements/tests.rs"]
mod tests;
