//! The activation bars of a sequence diagram: each an instance of `uml-sequence.activation` from its lower end to its upper one, in the order they start.

use diacraft_doc::Document;

use super::maker::{Maker, unroute};
use super::plan::Plan;
use crate::graphpage::instances::Unmade;

const ACTIVATION: &str = "uml-sequence.activation";

/// Makes the bars and gives their `ID`s, in the order of the plan's. A bar of level 1 is glued to its lifeline, a higher one to the right side of the bar one level below.
pub(super) fn make(maker: &mut Maker, doc: &mut Document, plan: &Plan, lifelines: &[u32]) -> Result<Vec<u32>, Unmade> {
    let mut made: Vec<u32> = Vec::with_capacity(plan.bars.len());
    for bar in &plan.bars {
        let across = plan.columns.get(bar.participant).map_or(0.0, |column| column.x) + bar.middle;
        let lifeline = lifelines.get(bar.participant).copied();
        let below = bar.below.and_then(|place| plan.bars.get(place).zip(made.get(place).copied()));
        let mut glue = |depth| match below {
            Some((below, id)) => maker.bar_glue(id, below, depth, true),
            None => lifeline.and_then(|id| maker.lifeline_glue(id, depth)),
        };
        let (low, high) = (glue(bar.end), glue(bar.start));
        let ends = [(low, maker.at(across, bar.end)), (high, maker.at(across, bar.start))];
        let mut shape = maker.line(doc, ACTIVATION, "", ends)?;
        // The master's thickness stands in place of the 0 of a line.
        unroute(&mut shape, &["Height"]);
        made.push(maker.push(shape));
    }
    Ok(made)
}
