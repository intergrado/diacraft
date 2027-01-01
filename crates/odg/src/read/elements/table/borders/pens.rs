//! The runs of the lines of a table, gathered into one pen for each look.

use std::collections::HashMap;
use std::sync::Arc;

use super::Side;
use crate::table::{Axis, Dash, Pen, Run};

/// The runs gathered into pens, one for each look, in the order first used.
#[derive(Default)]
pub(super) struct Pens {
    pub(super) pens: Vec<Pen>,
    by_look: HashMap<(Arc<str>, u64, Dash), usize>,
    open: HashMap<(usize, Axis, u32, u64), usize>,
}

impl Pens {
    /// Adds the piece of `edge` from `at` to `at + 1`, going on with the run that ends where it begins.
    pub(super) fn add(&mut self, side: &Side, (axis, edge, at): (Axis, u32, u32), (offset, width): (f64, f64)) {
        let key = (Arc::clone(&side.line.colour), width.to_bits(), side.line.dash);
        let pens = &mut self.pens;
        let pen = *self.by_look.entry(key).or_insert_with(|| {
            pens.push(Pen { colour: side.line.colour.clone(), width, dash: side.line.dash, transparency: 0.0, runs: Vec::new() });
            pens.len() - 1
        });
        let Some(pen_runs) = self.pens.get_mut(pen).map(|p| &mut p.runs) else { return };
        let of = (pen, axis, edge, offset.to_bits());
        if let Some(run) = self.open.get(&of).and_then(|at_run| pen_runs.get_mut(*at_run))
            && run.to == at
        {
            run.to = at + 1;
            return;
        }
        self.open.insert(of, pen_runs.len());
        pen_runs.push(Run { axis, edge, from: at, to: at + 1, offset });
    }
}
