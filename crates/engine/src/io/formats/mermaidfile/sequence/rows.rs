//! The depths of a sequence diagram: one pass over its statements, with a stack of the blocks and of the bars that are open.

use diacraft_mermaid::{Block, Message, Sequence, Step};

use super::plan::{BAR_WIDTH, Bar, Card, End, Frame, Measure, Plan, Run, TEXT_POINTS, TOLERANCE};

/// Depths are multiples of this, the step of a lifeline's connection points.
pub(super) const STEP: f64 = 0.25;
/// The space above a row, and the space between a message's text and its line.
const GAP: f64 = 0.1;
const TEXT_GAP: f64 = 0.04;
/// A note is at least this tall, and this much taller than its text.
const NOTE_LEAST: f64 = 0.35;
const NOTE_PAD: f64 = 0.15;
/// A block of one fragment is at least 8 mm down to its first row; a list has a header of 6.21 mm.
const FRAGMENT_LEAST: f64 = 8.0 / 25.4;
const LIST_HEADER: f64 = 6.21 / 25.4;
/// An actor's figure stands 14 mm over its head.
pub(super) const FIGURE: f64 = 14.0 / 25.4;

/// The pass over the statements.
struct Rows<'a, 'm> {
    sequence: &'a Sequence,
    measure: &'a mut Measure<'m>,
    plan: &'a mut Plan,
    /// The depth reached.
    depth: f64,
    /// The bars open on each lifeline, places in the plan's bars.
    open_bars: Vec<Vec<usize>>,
    /// The blocks and highlights that are open, places in the plan's frames.
    open_frames: Vec<usize>,
    /// The depth of the last line of a destroyed participant's lifeline.
    ends: Vec<Option<f64>>,
}

impl Rows<'_, '_> {
    fn step(&mut self, place: usize, step: &Step) {
        match step {
            Step::Message(message) => self.message(place, message),
            Step::Note(note) => self.note(place, &note.label),
            Step::Activate(participant) => self.start_bar(*participant, up(self.depth).max(STEP)),
            Step::Deactivate(participant) => {
                let end = up(self.depth);
                self.end_bar(*participant, end);
            }
            Step::Open { block, label, is_divided } => self.open(place, *block, label, *is_divided),
            Step::Section(label) => self.section(label),
            Step::Highlight(_) => self.highlight(place),
            Step::Close => self.close(),
        }
    }

    /// The height of `label` set in the small letters, 0 for none.
    fn height(&mut self, label: &str) -> f64 {
        if label.is_empty() { 0.0 } else { (self.measure)(label, TEXT_POINTS).1 }
    }

    fn message(&mut self, place: usize, message: &Message) {
        let height = self.height(&message.label);
        let is_own = message.from == message.to;
        let lift = if message.label.is_empty() || is_own { 0.0 } else { height + TEXT_GAP };
        let mut line = up(self.depth + GAP + lift);
        let made = self.sequence.participants.get(message.to).is_some_and(|to| to.created_by == Some(place));
        let lower = if made { Some(self.make(message.to, &mut line)) } else { None };
        let end = if is_own { line + up(height).max(STEP) } else { line };
        self.depth = lower.map_or(end, |lower| end.max(lower));
        let at = |depth| End { depth, ..End::default() };
        self.plan.runs.push(Run { step: place, from: at(line), to: at(end) });
        self.destroyed(place, message, end);
        if message.deactivates {
            self.end_bar(message.from, line);
        }
        if message.activates {
            self.start_bar(message.to, end);
        }
    }

    /// Places the head of the participant the message at `line` makes, and gives the depth of its lower edge. `line` moves down until the head fits under what is above it.
    fn make(&mut self, participant: usize, line: &mut f64) -> f64 {
        let head = self.plan.head;
        let figure = self.sequence.participants.get(participant).filter(|made| made.is_actor).map_or(0.0, |_| FIGURE);
        let half = up(head / 2.0);
        let top = *line + half - head - figure;
        *line += up((self.depth + GAP - top).max(0.0));
        let lower = *line + half;
        if let Some(column) = self.plan.columns.get_mut(participant) {
            column.head_top = lower - head;
            column.head_bottom = lower;
        }
        lower
    }

    /// Notes the last line of each destroyed participant that `message` names.
    fn destroyed(&mut self, place: usize, message: &Message, depth: f64) {
        for participant in [message.from, message.to] {
            let gone = self.sequence.participants.get(participant).and_then(|own| own.destroyed_by).is_some_and(|by| place >= by);
            if let Some(end) = self.ends.get_mut(participant).filter(|_| gone) {
                *end = Some(depth);
            }
        }
    }

    fn start_bar(&mut self, participant: usize, start: f64) {
        let Some(open) = self.open_bars.get_mut(participant) else { return };
        let level = u32::try_from(open.len()).unwrap_or(u32::MAX).saturating_add(1);
        let below = open.last().copied();
        open.push(self.plan.bars.len());
        let middle = (f64::from(level) - 1.0) * BAR_WIDTH / 2.0;
        self.plan.bars.push(Bar { participant, level, below, middle, start, end: start });
    }

    /// Ends the bar opened last on the lifeline, at `depth` and at least a step below its start.
    fn end_bar(&mut self, participant: usize, depth: f64) {
        let Some(place) = self.open_bars.get_mut(participant).and_then(Vec::pop) else { return };
        let Some(bar) = self.plan.bars.get_mut(place) else { return };
        bar.end = depth.max(bar.start + STEP);
        self.depth = self.depth.max(bar.end);
    }

    fn note(&mut self, place: usize, label: &str) {
        let height = NOTE_LEAST.max(self.height(label) + NOTE_PAD);
        let top = self.depth + GAP;
        self.depth = top + height;
        self.plan.notes.push(Card { step: place, x: 0.0, top, width: 0.0, height });
    }

    fn open(&mut self, place: usize, block: Block, label: &str, is_divided: bool) {
        let list = is_list(block, is_divided);
        let height = self.height(label);
        let top = self.depth + GAP;
        let mut operands = Vec::new();
        if list {
            operands.push(top + LIST_HEADER);
            self.depth = top + LIST_HEADER + height + GAP;
        } else {
            self.depth = top + FRAGMENT_LEAST.max(height + GAP);
        }
        self.push_frame(Frame { step: place, top, bottom: top, operands, left: 0.0, right: 0.0, guards: Vec::new() });
    }

    fn section(&mut self, label: &str) {
        let top = self.depth + GAP;
        self.depth = top + self.height(label) + GAP;
        if let Some(frame) = self.open_frames.last().and_then(|place| self.plan.frames.get_mut(*place)) {
            frame.operands.push(top);
        }
    }

    fn highlight(&mut self, place: usize) {
        let top = self.depth + GAP;
        self.depth = top;
        self.push_frame(Frame { step: place, top, bottom: top, operands: Vec::new(), left: 0.0, right: 0.0, guards: Vec::new() });
    }

    fn push_frame(&mut self, frame: Frame) {
        self.open_frames.push(self.plan.frames.len());
        self.plan.frames.push(frame);
    }

    fn close(&mut self) {
        let Some(place) = self.open_frames.pop() else { return };
        self.depth += GAP;
        if let Some(frame) = self.plan.frames.get_mut(place) {
            frame.bottom = self.depth;
        }
    }

    /// The foot of the diagram, and with it the ends of the lifelines and of the bars that are not closed.
    fn finish(self) {
        let foot = up(self.depth + STEP).max(1.0);
        self.plan.foot = foot;
        for (column, end) in self.plan.columns.iter_mut().zip(&self.ends) {
            column.foot = end.unwrap_or(foot);
        }
        for place in self.open_bars.into_iter().flatten() {
            if let Some(bar) = self.plan.bars.get_mut(place) {
                bar.end = foot;
            }
        }
    }
}

/// Fills the rows of `plan`, whose columns hold their heads.
pub(super) fn fill(sequence: &Sequence, measure: &mut Measure<'_>, plan: &mut Plan) {
    let open_bars = vec![Vec::new(); plan.columns.len()];
    let ends = vec![None; plan.columns.len()];
    let mut rows = Rows { sequence, measure, plan, depth: 0.0, open_bars, open_frames: Vec::new(), ends };
    for (place, step) in sequence.steps.iter().enumerate() {
        rows.step(place, step);
    }
    rows.finish();
}

/// Whether a block is drawn as a list of operands: every `alt`, and a `par` or a `critical` with a section.
pub(super) fn is_list(block: Block, is_divided: bool) -> bool {
    block == Block::Alternative || (is_divided && matches!(block, Block::Parallel | Block::Critical))
}

/// The least multiple of a step that is not less than `depth`, with the tolerance of the specification.
pub(super) fn up(depth: f64) -> f64 {
    ((depth - TOLERANCE) / STEP).ceil() * STEP
}
