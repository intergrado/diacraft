//! The lane of a connector: the way a layered layout keeps free for it past the shapes of the layers between its two ends.
//!
//! A lane is a list of corners from the connector's begin to its end, level and upright by turns, with neither end in it. It crosses each layer on a line of its own, at least half the space
//! between shapes from the shapes and the lanes beside it, and it changes its line in the middle of the space between two layers, where no shape stands. A connector between two layers that
//! follow each other passes nothing and has no lane. The connectors between the same two shapes, whichever way they point, have lanes side by side (`layered/bundle.rs`).

mod laid;

pub(crate) use laid::Laid;

use diacraft_sort::SharedSort as _;

use crate::layered::Band;
use crate::model::size;

/// The way a layout keeps free for a connector.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lane {
    /// Its corners from the connector's begin to its end, neither end among them, level and upright by turns. Empty for a connector that passes no layer.
    pub corners: Vec<P>,
    /// The middle of the room kept for the connector's label on it, when it asked for some.
    pub label: Option<P>,
}

/// A place in the frame or on the page.
type P = (f64, f64);

impl Lane {
    fn each(&mut self) -> impl Iterator<Item = &mut P> {
        self.corners.iter_mut().chain(self.label.iter_mut())
    }

    fn points(&self) -> impl Iterator<Item = &P> {
        self.corners.iter().chain(self.label.iter())
    }
}

/// The lane through the stand-ins `run` (the place across and the layer of each), down the layers. `room` is the stand-in the label has its room at.
pub(crate) fn lane(run: impl Iterator<Item = (f64, usize)>, room: Option<usize>, bands: &[Band]) -> Lane {
    let after = |layer: usize| bands.get(layer).map(|band| band.after);
    let mut out = Lane::default();
    for (at, (across, layer)) in run.enumerate() {
        let (Some(enter), Some(leave)) = (layer.checked_sub(1).and_then(after), after(layer)) else { continue };
        if room == Some(at) {
            out.label = bands.get(layer).map(|band| (across, band.middle));
        }
        match out.corners.last_mut() {
            Some(last) if last.0 == across => last.1 = leave,
            _ => out.corners.extend([(across, enter), (across, leave)]),
        }
    }
    out
}

/// The connectors of `edges` that join two shapes, each by its number in `edges`, in the order of the shapes they join (those of the same two shapes as given): the lines that a
/// flowchart keeps lanes for.
#[expect(clippy::cast_possible_truncation, reason = "a layout reads at most MAX_EDGES connectors")]
pub(crate) fn lines(edges: &[(u32, u32)]) -> Vec<u32> {
    let mut lines: Vec<u32> = (0..edges.len() as u32).filter(|&i| edges[i as usize].0 != edges[i as usize].1).collect();
    lines.shared_sort_by_key(|&i| edges[i as usize]);
    lines
}

/// The room each line of `lines` asks for, from `asked` in the order of the connectors. A room that is no number is none.
pub(crate) fn rooms(asked: &[f64], lines: &[u32]) -> Vec<f64> {
    let room = |&i: &u32| asked.get(i as usize).copied().filter(|room| room.is_finite()).map_or(0.0, size);
    lines.iter().map(room).collect()
}

/// The lanes of the `count` connectors as they were given, from those of the lines `lines`. A connector of a shape to itself has none.
pub(crate) fn as_given(count: usize, lines: &[u32], lanes: Vec<Lane>) -> Vec<Lane> {
    let mut out = vec![Lane::default(); count];
    for (&i, lane) in lines.iter().zip(lanes) {
        if let Some(held) = out.get_mut(i as usize) {
            *held = lane;
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/layout/src/lanes/tests.rs"]
mod tests;
