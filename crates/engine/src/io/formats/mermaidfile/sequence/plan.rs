//! Where everything of a sequence diagram stands, in plain numbers: depths, columns, the ends of messages, bars and notes. It knows no shape and no document.

use diacraft_mermaid::{NotePlace, Sequence, Step};

use super::columns;
use super::rows;
use super::widths;

/// The size in points of the text of a head, and of every other text.
pub(super) const HEAD_POINTS: f64 = 12.0;
pub(super) const TEXT_POINTS: f64 = 8.0;
/// A bar is 3 mm wide.
pub(super) const BAR_WIDTH: f64 = 3.0 / 25.4;
/// The loop of a self message reaches the master's width, 5 mm, to the right of its ends, and its text stands this far right of the loop.
pub(super) const LOOP: f64 = 5.0 / 25.4;
pub(super) const BESIDE: f64 = 0.05;
/// A head is as wide as its longest line and this, at least 18 mm, and as tall as its label and `HEAD_ROOM`, at least 9 mm.
const HEAD_PAD: f64 = 0.2;
const HEAD_LEAST_WIDTH: f64 = 18.0 / 25.4;
const HEAD_ROOM: f64 = 0.1;
const HEAD_LEAST_HEIGHT: f64 = 9.0 / 25.4;
/// A note's near edge stands this far from its lifeline.
const NOTE_GAP: f64 = 0.2;
/// A note is as wide as its text and `NOTE_PAD`, at least `NOTE_LEAST`; one over two lifelines at least their distance and `NOTE_REACH`.
const NOTE_LEAST: f64 = 1.0;
const NOTE_PAD: f64 = 0.2;
const NOTE_REACH: f64 = 0.5;
/// Depths are compared with this tolerance.
pub(super) const TOLERANCE: f64 = 1e-9;

/// Where everything stands. Depths are measured down from the lower edge of the heads of the first row, distances across from the first lifeline.
#[derive(Debug, Default)]
pub(super) struct Plan {
    /// The height of every head.
    pub(super) head: f64,
    /// The foot of the diagram.
    pub(super) foot: f64,
    /// One for each participant.
    pub(super) columns: Vec<Column>,
    /// One for each message, in the order of the steps.
    pub(super) runs: Vec<Run>,
    /// In the order they start.
    pub(super) bars: Vec<Bar>,
    /// In the order of the steps.
    pub(super) notes: Vec<Card>,
    /// The blocks and highlights, in the order they open.
    pub(super) frames: Vec<Frame>,
}

/// A participant's column.
#[derive(Clone, Debug, Default)]
pub(super) struct Column {
    pub(super) x: f64,
    pub(super) width: f64,
    /// The upper and the lower edge of the head, as depths.
    pub(super) head_top: f64,
    pub(super) head_bottom: f64,
    /// The depth the lifeline ends at.
    pub(super) foot: f64,
}

/// A message's two ends.
#[derive(Clone, Debug)]
pub(super) struct Run {
    /// The place of its step.
    pub(super) step: usize,
    pub(super) from: End,
    pub(super) to: End,
}

/// One end of a message.
#[derive(Clone, Debug, Default)]
pub(super) struct End {
    pub(super) x: f64,
    pub(super) depth: f64,
    /// The bar it stands at, a place in [`Plan::bars`].
    pub(super) bar: Option<usize>,
    /// Whether it is on the right side of that bar, or of the lifeline.
    pub(super) on_right: bool,
}

/// An activation bar.
#[derive(Clone, Debug)]
pub(super) struct Bar {
    pub(super) participant: usize,
    /// 1 and the number of bars open on its lifeline when it started.
    pub(super) level: u32,
    /// The bar one level below, a place in [`Plan::bars`].
    pub(super) below: Option<usize>,
    /// The distance of its middle to the right of the lifeline.
    pub(super) middle: f64,
    pub(super) start: f64,
    pub(super) end: f64,
}

/// A note's box.
#[derive(Clone, Debug)]
pub(super) struct Card {
    pub(super) step: usize,
    /// The middle across.
    pub(super) x: f64,
    pub(super) top: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

/// The rows and the width a block or a highlight takes.
#[derive(Clone, Debug)]
pub(super) struct Frame {
    pub(super) step: usize,
    pub(super) top: f64,
    pub(super) bottom: f64,
    /// The top of each operand of a list.
    pub(super) operands: Vec<f64>,
    /// The left and the right edge across, from the first lifeline.
    pub(super) left: f64,
    pub(super) right: f64,
    /// For each part, the block's own and then one for each section, where its guard stands when the fragment does not have it there of itself.
    pub(super) guards: Vec<Option<Guard>>,
}

/// The block of a guard that the drawing places itself.
#[derive(Clone, Copy, Debug)]
pub(super) struct Guard {
    /// Its left edge, from the first lifeline.
    pub(super) at: f64,
    /// The width of its text and the margins.
    pub(super) width: f64,
}

/// The width of the widest line and the height of all lines of a text set in so many points.
pub(super) type Measure<'a> = dyn FnMut(&str, f64) -> (f64, f64) + 'a;

/// The plan of `sequence`, whose texts `measure` sizes.
pub(super) fn of(sequence: &Sequence, measure: &mut Measure<'_>) -> Plan {
    let mut plan = Plan::default();
    heads(sequence, measure, &mut plan);
    rows::fill(sequence, measure, &mut plan);
    columns::fill(sequence, measure, &mut plan);
    place_ends(sequence, &mut plan);
    place_notes(sequence, measure, &mut plan);
    widths::fill(sequence, measure, &mut plan);
    plan
}

/// The widths of the heads and their one height.
fn heads(sequence: &Sequence, measure: &mut Measure<'_>, plan: &mut Plan) {
    let mut tallest: f64 = 0.0;
    for participant in &sequence.participants {
        let (width, height) = measure(&participant.label, HEAD_POINTS);
        tallest = tallest.max(height);
        plan.columns.push(Column { width: (width + HEAD_PAD).max(HEAD_LEAST_WIDTH), ..Column::default() });
    }
    plan.head = (tallest + HEAD_ROOM).max(HEAD_LEAST_HEIGHT);
    for column in &mut plan.columns {
        column.head_top = -plan.head;
    }
}

/// Every end of every message at its place, now that every bar is known.
fn place_ends(sequence: &Sequence, plan: &mut Plan) {
    let mut held: Vec<Vec<usize>> = vec![Vec::new(); plan.columns.len()];
    for (place, bar) in plan.bars.iter().enumerate() {
        if let Some(own) = held.get_mut(bar.participant) {
            own.push(place);
        }
    }
    let Plan { columns, runs, bars, .. } = plan;
    for run in runs {
        let Some(Step::Message(message)) = sequence.steps.get(run.step) else { continue };
        let at = |participant: usize| columns.get(participant).map_or(0.0, |column| column.x);
        let (from, to) = (at(message.from), at(message.to));
        let is_own = message.from == message.to;
        let sides = [(&mut run.from, message.from, from, is_own || to > from), (&mut run.to, message.to, to, is_own || from > to)];
        for (end, participant, lifeline, on_right) in sides {
            let covers = held.get(participant).map(Vec::as_slice).unwrap_or_default();
            end.on_right = on_right;
            end.bar = covering(bars, covers, end.depth, on_right);
            end.x = end.bar.and_then(|place| bars.get(place)).map_or(lifeline, |bar| {
                let half = BAR_WIDTH / 2.0;
                lifeline + bar.middle + if on_right { half } else { -half }
            });
        }
    }
}

/// The bar of `own` that a message at `depth` meets: the highest one on the right, the lowest on the left.
fn covering(bars: &[Bar], own: &[usize], depth: f64, on_right: bool) -> Option<usize> {
    let covers = |place: &usize| bars.get(*place).is_some_and(|bar| bar.start <= depth + TOLERANCE && depth <= bar.end + TOLERANCE);
    let level = |place: &usize| bars.get(*place).map_or(0, |bar| bar.level);
    let found = own.iter().copied().filter(covers);
    if on_right { found.max_by_key(level) } else { found.min_by_key(level) }
}

/// Every note across, now that the columns are known.
fn place_notes(sequence: &Sequence, measure: &mut Measure<'_>, plan: &mut Plan) {
    let Plan { columns, notes, .. } = plan;
    let at = |participant: usize| columns.get(participant).map_or(0.0, |column| column.x);
    for card in notes {
        let Some(Step::Note(note)) = sequence.steps.get(card.step) else { continue };
        let width = note_width(measure(&note.label, TEXT_POINTS).0);
        (card.x, card.width) = match note.place {
            NotePlace::LeftOf(participant) => (at(participant) - NOTE_GAP - width / 2.0, width),
            NotePlace::RightOf(participant) => (at(participant) + NOTE_GAP + width / 2.0, width),
            NotePlace::Over(first, Some(second)) if first != second => {
                let apart = (at(first) - at(second)).abs();
                (f64::midpoint(at(first), at(second)), width.max(apart + NOTE_REACH))
            }
            NotePlace::Over(participant, _) => (at(participant), width),
        };
    }
}

/// The width of a note whose text is `text` wide.
pub(super) fn note_width(text: f64) -> f64 {
    (text + NOTE_PAD).max(NOTE_LEAST)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/sequence/plan/tests.rs"]
mod tests;
