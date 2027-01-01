//! The frames of a sequence diagram across the page: each holds what its block holds and keeps its tag clear of the lifelines, worked out from the innermost frame outwards as the blocks
//! close.

use diacraft_mermaid::{Message, Note, NotePlace, Sequence, Step};

use super::guards::{self, GUARD_ROOM};
use super::plan::{BESIDE, Bar, Card, Column, Guard, LOOP, Measure, Plan, Run, TEXT_POINTS, TOLERANCE};
use super::rows::is_list;

/// A frame holds this much on either side of every lifeline that its messages and notes name.
const LIFELINE_ROOM: f64 = 0.2;
/// A frame stands this far round what it holds, a highlight `HIGHLIGHT_PAD`.
const FRAME_PAD: f64 = 0.15;
const HIGHLIGHT_PAD: f64 = 0.1;
/// The tag is 20 mm wide, and a lifeline and the guard stand this far from it.
const TAG: f64 = 20.0 / 25.4;
const TAG_GAP: f64 = 0.05;
/// The margins of a text block, 4 pt on each side, so twice that across and up and down.
pub(super) const MARGINS: f64 = 8.0 / 72.0;

/// A block or a highlight that is open, as it fills.
struct Holding {
    /// Its place in [`Plan::frames`].
    frame: usize,
    /// What it holds, nothing yet for `None`.
    span: Option<Span>,
    /// The width of the guard of each part with the margins, the block's own and then one for each section, 0 for none.
    guards: Vec<f64>,
    /// Whether it is a list of operands.
    is_list: bool,
    is_highlight: bool,
}

/// What of the plan a span is worked out from.
struct Held<'a> {
    columns: &'a [Column],
}

/// The left and the right edge of something, from the first lifeline.
type Span = (f64, f64);

impl Held<'_> {
    /// The lifelines, the ends and the text of the message of `run`.
    fn message(&self, message: &Message, run: &Run, measure: &mut Measure<'_>) -> Option<Span> {
        let ends = Some((run.from.x.min(run.to.x), run.from.x.max(run.to.x)));
        let mut span = join(ends, self.lifeline(message.from));
        span = join(span, self.lifeline(message.to));
        if message.from == message.to {
            span = join(span, Some((run.from.x, run.from.x + LOOP)));
        }
        if message.label.is_empty() {
            return span;
        }
        let width = measure(&message.label, TEXT_POINTS).0;
        let left = if message.from == message.to { run.from.x + LOOP + BESIDE } else { f64::midpoint(run.from.x, run.to.x) - width / 2.0 };
        join(span, Some((left, left + width)))
    }

    /// A note and the lifelines it names.
    fn note(&self, note: &Note, card: &Card) -> Option<Span> {
        let own = Some((card.x - card.width / 2.0, card.x + card.width / 2.0));
        match note.place {
            NotePlace::LeftOf(participant) | NotePlace::RightOf(participant) | NotePlace::Over(participant, None) => {
                join(own, self.lifeline(participant))
            }
            NotePlace::Over(first, Some(second)) => join(join(own, self.lifeline(first)), self.lifeline(second)),
        }
    }

    /// The room that the lifeline of `participant` takes.
    fn lifeline(&self, participant: usize) -> Option<Span> {
        self.columns.get(participant).map(|column| (column.x - LIFELINE_ROOM, column.x + LIFELINE_ROOM))
    }
}

/// The guard of a block or of a part whose text is `label`: in square brackets, with no second pair round a text that has them, and none for no text.
pub(super) fn guard(label: &str) -> String {
    let is_bracketed = label.starts_with('[') && label.ends_with(']');
    if label.is_empty() || is_bracketed { label.to_owned() } else { format!("[{label}]") }
}

/// Gives every frame of `plan`, whose columns, ends and notes are placed, its left and right edge and the guards that it moves.
pub(super) fn fill(sequence: &Sequence, measure: &mut Measure<'_>, plan: &mut Plan) {
    let Plan { columns, bars, runs, notes, frames, .. } = plan;
    let held = Held { columns };
    let (mut runs, mut notes) = (runs.iter(), notes.iter());
    let mut open: Vec<Holding> = Vec::new();
    let mut next = 0;
    for step in &sequence.steps {
        match step {
            Step::Open { block, label, is_divided } => {
                let guards = vec![guard_width(label, measure)];
                open.push(Holding { frame: next, span: None, guards, is_list: is_list(*block, *is_divided), is_highlight: false });
                next += 1;
            }
            Step::Highlight(_) => {
                open.push(Holding { frame: next, span: None, guards: Vec::new(), is_list: false, is_highlight: true });
                next += 1;
            }
            Step::Section(label) => {
                let width = guard_width(label, measure);
                if let Some(own) = open.last_mut() {
                    own.guards.push(width);
                }
            }
            Step::Message(message) => {
                let span = runs.next().and_then(|run| held.message(message, run, measure));
                hold(&mut open, span);
            }
            Step::Note(note) => {
                let span = notes.next().and_then(|card| held.note(note, card));
                hold(&mut open, span);
            }
            Step::Close => {
                let Some(own) = open.pop() else { continue };
                let (edges, moved) = edges(&own, columns, bars);
                if let Some(frame) = frames.get_mut(own.frame) {
                    (frame.left, frame.right) = edges;
                    frame.guards = moved;
                }
                // A highlight is not drawn, so what it holds is what the frame around it holds.
                hold(&mut open, if own.is_highlight { own.span } else { Some(edges) });
            }
            Step::Activate(_) | Step::Deactivate(_) => {}
        }
    }
}

/// How far the drawing reaches across: the heads, the notes, the frames and the texts of the messages.
pub(super) fn extent(sequence: &Sequence, measure: &mut Measure<'_>, plan: &Plan) -> Span {
    let held = Held { columns: &plan.columns };
    let heads = plan.columns.iter().map(|column| (column.x - column.width / 2.0, column.x + column.width / 2.0));
    let notes = plan.notes.iter().map(|card| (card.x - card.width / 2.0, card.x + card.width / 2.0));
    let frames = plan.frames.iter().map(|frame| (frame.left, frame.right));
    let mut found = heads.chain(notes).chain(frames).reduce(union);
    for run in &plan.runs {
        let Some(Step::Message(message)) = sequence.steps.get(run.step) else { continue };
        let span = held.message(message, run, measure);
        found = join(found, span);
    }
    found.unwrap_or_default()
}

/// The width of the block of the guard of `label`, 0 for none.
fn guard_width(label: &str, measure: &mut Measure<'_>) -> f64 {
    let text = guard(label);
    if text.is_empty() { 0.0 } else { measure(&text, TEXT_POINTS).0 + MARGINS }
}

/// The edges of a frame and the guards that it moves: round what it holds, or the row of lifelines, with its left edge far enough left that no lifeline crosses its tag, and wide enough for its
/// tag and guards.
fn edges(own: &Holding, columns: &[Column], bars: &[Bar]) -> (Span, Vec<Option<Guard>>) {
    let pad = if own.is_highlight { HIGHLIGHT_PAD } else { FRAME_PAD };
    let (left, right) = match own.span {
        Some((left, right)) => (left - pad, right + pad),
        None => {
            let row = (columns.first().map_or(0.0, |column| column.x), columns.last().map_or(0.0, |column| column.x));
            (row.0 - LIFELINE_ROOM, row.1 + LIFELINE_ROOM)
        }
    };
    // A highlight has no tag and no guard.
    if own.is_highlight {
        return ((left, right), Vec::new());
    }
    let left = clear_of_tag(left, columns);
    let moved = guards::moved(left, own.is_list, &own.guards, columns, bars);
    let widest = own.guards.iter().copied().fold(0.0, f64::max);
    let least = right.max(left + TAG + TAG_GAP + widest + GUARD_ROOM);
    let right = moved.iter().flatten().fold(least, |right, guard| right.max(guard.at + guard.width + GUARD_ROOM));
    ((left, right), moved)
}

/// The left edge moved left from `left` until the first lifeline at it or right of it stands past the tag and `TAG_GAP`.
fn clear_of_tag(left: f64, columns: &[Column]) -> f64 {
    // The columns stand from left to right: an edge that passes one of them looks at those left of it.
    columns.iter().rev().fold(left, |left, column| {
        let is_on_tag = column.x >= left - TOLERANCE && column.x - left < TAG + TAG_GAP - TOLERANCE;
        if is_on_tag { column.x - TAG - TAG_GAP } else { left }
    })
}

/// Adds `span` to what the innermost open frame holds.
fn hold(open: &mut [Holding], span: Option<Span>) {
    if let Some(own) = open.last_mut() {
        own.span = join(own.span, span);
    }
}

fn union(one: Span, other: Span) -> Span {
    (one.0.min(other.0), one.1.max(other.1))
}

fn join(one: Option<Span>, other: Option<Span>) -> Option<Span> {
    match (one, other) {
        (Some(one), Some(other)) => Some(union(one, other)),
        (one, other) => one.or(other),
    }
}
