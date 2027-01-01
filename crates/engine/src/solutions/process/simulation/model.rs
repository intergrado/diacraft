//! From the pages of a run to the model that is simulated. What the simulation does not run stays in the model as such, so that a check can name it.

mod kept;
mod kind;

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::Document;
use diacraft_sim::{Flow, Kind, Message, Model, Node, NodeId, Process, ProcessId, Trigger, limits};

use self::kept::Kept;
use super::left_out::LeftOut;
use super::pages::Page;
use crate::draw::Problem;

/// A model, and where each of its elements and flows is drawn.
#[derive(Debug, Default)]
pub(super) struct Drawn {
    pub(super) model: Model,
    pub(super) nodes: Vec<Origin>,
    pub(super) flows: Vec<Origin>,
    /// Which pages are in the model, by their places in the list of the pages.
    pub(super) used: BTreeSet<usize>,
    pub(super) notes: Vec<LeftOut>,
    /// How many signals and links without a name there are.
    unnamed: usize,
}

/// Where something of a model is drawn: a place in the list of the pages, and one among the elements or the flows of that page's graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Origin {
    pub(super) page: usize,
    pub(super) at: usize,
}

/// One use of a page: by the run itself, or as the content of one sub-process.
#[derive(Clone, Copy)]
struct Use {
    page: usize,
    within: Option<NodeId>,
}

impl Drawn {
    /// Makes a process of each pool that holds an element of the run, and after them one of what stands in no pool, which has the name of the page. → the process of each.
    fn add_processes(&mut self, doc: &Document, page: &Page, kept: &Kept) -> BTreeMap<Option<usize>, ProcessId> {
        let pools: BTreeSet<Option<usize>> = kept.nodes.iter().map(|node| node.pool).collect();
        let (outside, framed): (Vec<_>, Vec<_>) = pools.into_iter().partition(Option::is_none);
        let mut processes = BTreeMap::new();
        for pool in framed.into_iter().chain(outside) {
            let name = match pool {
                Some(pool) => page.graph.pools.get(pool).map(|pool| pool.name.clone()),
                None => doc.page(page.graph.page).map(|page| page.name.chars().take(limits::MAX_NAME_CHARS).collect()),
            };
            processes.insert(pool, ProcessId(u32::try_from(self.model.processes.len()).unwrap_or(u32::MAX)));
            self.model.processes.push(Process { name: name.unwrap_or_default() });
        }
        processes
    }

    /// Adds a copy of `kept`, what a run takes of `page`.
    fn add(&mut self, of: Use, page: &Page, kept: &Kept, processes: &BTreeMap<Option<usize>, ProcessId>) -> Result<(), Problem> {
        let base = self.model.nodes.len();
        room("5,000 elements", base, kept.nodes.len(), limits::MAX_NODES)?;
        room("8,000 sequence flows", self.model.flows.len(), kept.flows.len(), limits::MAX_FLOWS)?;
        room("8,000 message flows", self.model.messages.len(), kept.messages.len(), limits::MAX_MESSAGES)?;
        let around = of.within.and_then(|within| self.model.nodes.get(usize::try_from(within.0).ok()?)).map(|node| node.process);
        for node in &kept.nodes {
            crate::tally::core::model_step();
            let process = around.or_else(|| processes.get(&node.pool).copied()).unwrap_or(ProcessId(0));
            let parent = node.parent.map(|parent| id(base, parent)).or(of.within);
            let kind = self.placed(&node.kind, base);
            let name = page.graph.elements.get(node.element).map(|element| element.name.clone()).unwrap_or_default();
            self.model.nodes.push(Node { name, process, parent, kind });
            self.nodes.push(Origin { page: of.page, at: node.element });
        }
        for flow in &kept.flows {
            crate::tally::core::model_step();
            self.model.flows.push(Flow { from: id(base, flow.from), to: id(base, flow.to), rule: flow.rule });
            self.flows.push(Origin { page: of.page, at: flow.flow });
        }
        self.model.messages.extend(kept.messages.iter().map(|(from, to)| Message { from: id(base, *from), to: id(base, *to) }));
        if self.used.insert(of.page) {
            self.notes.extend(kept.notes.iter().cloned());
        }
        Ok(())
    }

    /// `kind` in a copy whose first element is at `base`.
    fn placed(&mut self, kind: &Kind, base: usize) -> Kind {
        match kind {
            Kind::Start(trigger) => Kind::Start(self.named(trigger)),
            Kind::Catch(trigger) => Kind::Catch(self.named(trigger)),
            Kind::Throw(trigger) => Kind::Throw(self.named(trigger)),
            Kind::End(trigger) => Kind::End(self.named(trigger)),
            Kind::Boundary { on, trigger, interrupts } => {
                let on = id(base, usize::try_from(on.0).unwrap_or(usize::MAX));
                Kind::Boundary { on, trigger: self.named(trigger), interrupts: *interrupts }
            }
            Kind::Activity(_) | Kind::SubProcess(_) | Kind::Gateway(_) | Kind::Unsupported(_) => kind.clone(),
        }
    }

    /// `trigger`, a signal or a link without a name with one that no other has: a name in the drawing holds no such character.
    fn named(&mut self, trigger: &Trigger) -> Trigger {
        let mut own = |name: &str| {
            if !name.is_empty() {
                return name.to_owned();
            }
            self.unnamed += 1;
            format!("\u{1}{}", self.unnamed)
        };
        match trigger {
            Trigger::Signal(name) => Trigger::Signal(own(name)),
            Trigger::Link(name) => Trigger::Link(own(name)),
            other => other.clone(),
        }
    }
}

/// The model of `pages`, the first of which the run starts from. A page that is the content of several sub-processes is in it once for each.
///
/// # Errors
/// The copies together are more than a simulation takes.
pub(super) fn of(doc: &Document, pages: &[Page]) -> Result<Drawn, Problem> {
    let kept: Vec<Kept> = pages.iter().enumerate().map(|(at, page)| kept::of(page, at == 0)).collect();
    let mut drawn = Drawn::default();
    let processes = pages.first().zip(kept.first()).map(|(page, kept)| drawn.add_processes(doc, page, kept)).unwrap_or_default();
    let mut uses = vec![Use { page: 0, within: None }];
    let mut done = 0_usize;
    while let Some(of) = uses.get(done).copied() {
        done += 1;
        let (Some(page), Some(kept)) = (pages.get(of.page), kept.get(of.page)) else { continue };
        let base = drawn.model.nodes.len();
        drawn.add(of, page, kept, &processes)?;
        // No page is its own content over others, and every use comes from an element of the model, so the list ends.
        let led = kept.nodes.iter().enumerate().filter_map(|(local, node)| Some((local, page.content.get(node.element).copied().flatten()?)));
        uses.extend(led.map(|(local, page)| Use { page, within: Some(id(base, local)) }));
    }
    Ok(drawn)
}

/// The element that is at `local` in a copy whose first element is at `base`.
fn id(base: usize, local: usize) -> NodeId {
    NodeId(u32::try_from(base.saturating_add(local)).unwrap_or(u32::MAX))
}

/// Refuses `more` things beside the `held` ones when they are more than `most` together, which `what` says in words.
fn room(what: &str, held: usize, more: usize, most: usize) -> Result<(), Problem> {
    if held.saturating_add(more) <= most {
        return Ok(());
    }
    Err(Problem::failed(format!(
        // i18n: what = 5,000 elements | 8,000 sequence flows | 8,000 message flows
        "This process has more than {what}, the most that a simulation takes. Each use of a page counts."
    )))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/model/tests.rs"]
mod tests;
