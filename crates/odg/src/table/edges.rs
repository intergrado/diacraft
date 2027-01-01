//! The runs of the lines of a table by the grid line they run along: which lie in the grid, which join, and what crosses at a grid point.

use super::{Axis, Run};

/// The most runs looked back over for those that reach a grid point.
const MOST_BEHIND: usize = 8;

/// The runs of every pen with the widths of their lines, by the grid line they run along.
#[derive(Debug, Default)]
pub struct Edges {
    /// For each row line, from the top, the columns a run covers and its width, in order of the first column.
    across: Vec<Vec<(u32, u32, f64)>>,
    /// For each column line, from the left, the rows a run covers and its width, in order of the first row.
    down: Vec<Vec<(u32, u32, f64)>>,
}

impl Edges {
    /// The runs of `runs`, each with its line's width, of a grid of `rows` by `columns`. A run that does not lie in the grid is left out ([`lies_in`]).
    pub fn new(runs: impl IntoIterator<Item = (Run, f64)>, rows: u32, columns: u32) -> Edges {
        let lines = |count: u32| vec![Vec::new(); usize::try_from(count).map_or(0, |count| count.saturating_add(1))];
        let mut edges = Edges { across: lines(rows), down: lines(columns) };
        for (run, width) in runs {
            if !lies_in(run, rows, columns) {
                continue;
            }
            let held = match run.axis {
                Axis::Across => &mut edges.across,
                Axis::Down => &mut edges.down,
            };
            if let Some(line) = usize::try_from(run.edge).ok().and_then(|edge| held.get_mut(edge)) {
                line.push((run.from, run.to, width));
            }
        }
        for line in edges.across.iter_mut().chain(&mut edges.down) {
            line.sort_by_key(|&(from, to, _)| (from, to));
        }
        edges
    }

    /// The width of the thinnest of the lines that cross at the end of a run along `axis` on grid line `edge`, where it meets grid line `point` of the other axis; `None` where nothing crosses there.
    pub fn crossing_width(&self, axis: Axis, edge: u32, point: u32) -> Option<f64> {
        let held = match axis {
            Axis::Across => &self.down,
            Axis::Down => &self.across,
        };
        let line = held.get(usize::try_from(point).ok()?)?;
        // The runs that start at `edge` or before it end at or after it where they touch it. Runs of one line lie beside each other but for the strokes of a double line, so
        // a few from the last one back are enough.
        let after = line.partition_point(|&(from, ..)| from <= edge);
        line.get(..after)?.iter().rev().take(MOST_BEHIND).filter(|&&(_, to, _)| to >= edge).map(|&(.., width)| width).reduce(f64::min)
    }
}

/// Whether `run` lies in a grid of `rows` by `columns`: its grid line is one of the grid's, and it covers at least one track of the other axis and none past the last.
pub fn lies_in(run: Run, rows: u32, columns: u32) -> bool {
    let (lines, tracks) = match run.axis {
        Axis::Across => (rows, columns),
        Axis::Down => (columns, rows),
    };
    run.edge <= lines && run.from < run.to && run.to <= tracks
}

/// The runs joined where one goes on where another ends or before it, on one grid line at one offset: a line drawn once, in order of axis, line, offset and start.
pub fn joined(runs: &[Run]) -> Vec<Run> {
    let mut sorted: Vec<Run> = runs.to_vec();
    sorted.sort_by_key(|run| (run.axis == Axis::Down, run.edge, run.offset.to_bits(), run.from, run.to));
    let mut out: Vec<Run> = Vec::with_capacity(sorted.len());
    for run in sorted {
        match out.last_mut() {
            Some(last) if same_line(*last, run) && run.from <= last.to => last.to = last.to.max(run.to),
            _ => out.push(run),
        }
    }
    out
}

/// Whether two runs lie on one line at one offset.
fn same_line(a: Run, b: Run) -> bool {
    a.axis == b.axis && a.edge == b.edge && a.offset.to_bits() == b.offset.to_bits()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/table/edges/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/odg/src/table/edges/kani_proofs.rs"]
mod kani_proofs;
