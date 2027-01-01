//! The page that keeps its swimlanes: the cross-functional flowcharts that the shapes Create from Selection moves stand in are copied to the new page, each with all its lanes and phases
//! and nothing that stands in them, and each shape goes into the copies of the parts that held it.

mod around;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, ShapeRef};
use diacraft_sort::SharedSort as _;

use self::around::Around;
use super::left_lanes::LeftLanes;
use super::move_plan::MovePlan;
use crate::draw::container::{self, Flowchart, Holders, Swimlanes};
use crate::draw::scan::named;
use crate::draw::{Problem, copy_parts};

/// The most flowcharts that are copied.
const MAX_FLOWCHARTS: usize = 16;

/// The swimlanes of the shapes that move, read before anything moves.
pub(super) struct Lanes {
    /// The flowcharts to copy, in drawing order.
    flowcharts: Vec<Flowchart>,
    /// Each part of one that holds a shape or a connector that goes, before that one, by their `ID`s on the overview.
    ties: Vec<(u32, u32)>,
    left: LeftLanes,
}

impl Lanes {
    /// What is copied for the shapes `plan` moves from page `page`; `lines` are the connectors that go, or of which a copy goes. Refused when it is more than is copied.
    pub(super) fn of(doc: &Document, page: u32, plan: &MovePlan, lines: impl Iterator<Item = u32>) -> Result<Lanes, Problem> {
        let holders = Holders::read(doc, page)?;
        let mut around = Around::new(&holders, &plan.going);
        let mut found: HashMap<u32, Flowchart> = HashMap::new();
        let mut left = LeftLanes::default();
        for (shape, _) in &plan.shapes {
            let mut untold = false;
            for lanes in around.of(*shape)?.iter().flat_map(|met| &met.lanes) {
                match &**lanes {
                    // A flowchart that moves itself brings its lanes along.
                    Swimlanes::Flowchart(chart) if !plan.going.contains(&chart.head()) => {
                        if !found.contains_key(&chart.lane_list) {
                            check_size(chart, found.len())?;
                            found.insert(chart.lane_list, chart.clone());
                        }
                    }
                    Swimlanes::Pool => left.pool = true,
                    Swimlanes::Untold => untold = true,
                    Swimlanes::Flowchart(_) | Swimlanes::Other => {}
                }
            }
            left.untold += usize::from(untold);
        }
        let parts: HashSet<u32> = found.values().flat_map(Flowchart::parts).collect();
        let mut ties = Vec::new();
        if !parts.is_empty() {
            let mut seen = HashSet::new();
            for shape in plan.shapes.iter().map(|(id, _)| *id).chain(lines) {
                let met = around.of(shape)?;
                let held = met.iter().flat_map(|met| &met.holders).filter(|holder| parts.contains(holder));
                ties.extend(held.map(|part| (*part, shape)).filter(|tie| seen.insert(*tie)));
            }
        }
        let mut flowcharts: Vec<Flowchart> = found.into_values().collect();
        flowcharts.shared_sort_by_key(|chart| holders.shape_ref(chart.head()).map(|at| at.path));
        Ok(Lanes { flowcharts, ties, left })
    }

    /// The places on page `page` of what stands for the flowcharts: their frames, and all the parts of one that has none.
    pub(super) fn frames(&self, doc: &Document, page: u32) -> Result<Vec<ShapeRef>, Problem> {
        if self.flowcharts.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<u32> =
            self.flowcharts.iter().flat_map(|chart| chart.frame.map_or_else(|| chart.parts().collect(), |frame| vec![frame])).collect();
        Ok(named(doc, page, &ids)?.1.into_iter().map(|(_, at)| at).collect())
    }

    /// Copies the flowcharts' own shapes from page `source` to page `target`, at the same places on paper and with `ID`s above `above`. → each with the `ID` of its copy.
    pub(super) fn copy(&self, doc: &mut Document, source: u32, target: u32, above: u32) -> Result<HashMap<u32, u32>, Problem> {
        if self.flowcharts.is_empty() {
            return Ok(HashMap::new());
        }
        let parts: Vec<u32> = self.flowcharts.iter().flat_map(Flowchart::parts).collect();
        Ok(copy_parts(doc, source, target, &parts, above)?.into_iter().collect())
    }

    /// Puts each shape that went to page `target` into the copies of the parts that held it, where it stands. `parts` and `moved` give the `ID` there of each part and of each shape.
    pub(super) fn hold(&self, doc: &mut Document, target: u32, parts: &HashMap<u32, u32>, moved: &HashMap<u32, u32>) -> Result<(), Problem> {
        let ties: Vec<(u32, u32)> = self.ties.iter().filter_map(|(part, shape)| Some((*parts.get(part)?, *moved.get(shape)?))).collect();
        if ties.is_empty() { Ok(()) } else { container::tie_members(doc, target, &ties) }
    }

    /// The copies that stand for the flowcharts, in drawing order.
    pub(super) fn made(&self, parts: &HashMap<u32, u32>) -> Vec<u32> {
        let mut made: Vec<u32> = self.flowcharts.iter().filter_map(|chart| parts.get(&chart.head()).copied()).collect();
        // Two lists of lanes that a file puts in one frame stand one after the other here.
        made.dedup();
        made
    }

    /// The words of what `count` shapes, moved to the page `name`, left behind.
    pub(super) fn words(&self, count: usize, name: &str) -> Vec<String> {
        self.left.words(count, name, !self.flowcharts.is_empty())
    }
}

/// Refuses, in words, one flowchart more than are copied, and one with more lanes or phases than are.
fn check_size(chart: &Flowchart, found: usize) -> Result<(), Problem> {
    if found >= MAX_FLOWCHARTS {
        return Err(Problem::failed(format!(
            "the shapes stand in more than {MAX_FLOWCHARTS} cross-functional flowcharts, the most that a sub-process page takes: select fewer"
        )));
    }
    let most = container::MAX_LIST_MEMBERS;
    if chart.lanes.len() > most || chart.phases.len() > most {
        return Err(Problem::failed(format!("a cross-functional flowchart of more than {most} lanes or phases is not copied to a sub-process page")));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/subprocess/lanes/tests.rs"]
mod tests;
