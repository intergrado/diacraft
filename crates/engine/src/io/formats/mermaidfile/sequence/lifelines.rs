//! The lifelines of a sequence diagram: one instance for each participant, in their order, with its stem down to the foot and the points its ends need.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, RowKey, Sheet};
use diacraft_mermaid::{Sequence, Step};

use super::maker::{MOST_POINTS, Maker, steps};
use super::plan::Plan;
use super::rows::STEP;
use crate::draw::names::{numbered, set_name};
use crate::graphpage::instances::Unmade;
use crate::graphpage::node::{pin, set_size, shape_name};
use crate::stencil::{length, length_formula, plain};

const LIFELINE: &str = "uml-sequence.lifeline";
const ACTOR: &str = "uml-sequence.actor-lifeline";

/// The points the masters give a lifeline, down to 25 inches below its head.
const MASTER_POINTS: u32 = 100;

/// Makes the lifelines and gives their `ID`s, by participant.
pub(super) fn make(maker: &mut Maker, doc: &mut Document, sequence: &Sequence, plan: &Plan) -> Result<Vec<u32>, Unmade> {
    let ids: HashSet<&str> = sequence.participants.iter().map(|participant| participant.id.as_str()).collect();
    let deepest = deepest_points(sequence, plan);
    let mut made = Vec::with_capacity(sequence.participants.len());
    for ((participant, column), needed) in sequence.participants.iter().zip(&plan.columns).zip(deepest) {
        let master = if participant.is_actor { ACTOR } else { LIFELINE };
        let mut shape = maker.instance(doc, master, &participant.label)?;
        let size = (column.width, plan.head);
        maker.charge_points(needed.saturating_sub(MASTER_POINTS))?;
        let sheet = Arc::make_mut(&mut shape.sheet);
        set_size(sheet, size);
        set_stem(sheet, plan.foot);
        add_points(sheet, needed, size.0);
        pin(&mut shape, maker.at(column.x, -plan.head / 2.0));
        if let Some(name) = shape_name(&participant.id) {
            set_name(&mut shape, name);
        } else if let Some(theirs) = shape.name.clone().filter(|name| ids.contains(&**name)) {
            let name = numbered(&theirs, shape.id);
            set_name(&mut shape, name);
        }
        made.push(maker.push(shape));
    }
    Ok(made)
}

/// The stem ends at the Extend Lifeline handle, at the foot.
fn set_stem(sheet: &mut Sheet, foot: f64) {
    let at = CellAddr::in_row("Control", None, RowKey::name("Row_1"), "Y");
    // A sheet with no room for the cell keeps the stem of its master.
    sheet.set_cell(&at, length(-foot)).ok();
}

/// The points past those of the master, down to the deepest end, each a step below the last.
fn add_points(sheet: &mut Sheet, needed: u32, width: f64) {
    for ix in MASTER_POINTS..needed {
        let depth = f64::from(ix.saturating_add(1)) * STEP;
        let reached = format!("IF(Controls.Row_1.Y<=0.000001-{depth},-{depth},0)");
        let cells = [
            ("X", length_formula("Width*0.5", width / 2.0)),
            ("Y", length_formula(&reached, -depth)),
            ("DirX", plain(0.0)),
            ("DirY", plain(0.0)),
            ("Type", plain(0.0)),
        ];
        for (name, cell) in cells {
            sheet.set_cell(&CellAddr::in_row("Connection", None, RowKey::Ix(ix), name), cell).ok();
        }
    }
}

/// For each participant, the number of points that the deepest end on its lifeline needs, the ends past the most a shape has left out.
fn deepest_points(sequence: &Sequence, plan: &Plan) -> Vec<u32> {
    let mut deepest = vec![0; sequence.participants.len()];
    let mut take = |participant: usize, depth: f64| {
        let Some(found) = steps(depth).filter(|steps| *steps <= MOST_POINTS) else { return };
        if let Some(held) = deepest.get_mut(participant) {
            *held = found.max(*held);
        }
    };
    for run in &plan.runs {
        let Some(Step::Message(message)) = sequence.steps.get(run.step) else { continue };
        for (participant, end) in [(message.from, &run.from), (message.to, &run.to)] {
            if end.bar.is_none() {
                take(participant, end.depth);
            }
        }
    }
    for bar in plan.bars.iter().filter(|bar| bar.below.is_none()) {
        take(bar.participant, bar.start);
        take(bar.participant, bar.end);
    }
    deepest
}
