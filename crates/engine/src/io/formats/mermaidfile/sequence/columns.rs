//! The places of the lifelines across the page: the greatest distance each pair of them asks for, then one pass from left to right.

use std::collections::BTreeMap;

use diacraft_mermaid::{Message, NotePlace, Sequence, Step};

use super::plan::{Measure, Plan, TEXT_POINTS, note_width};

/// Two neighbours are at least this far apart, and at least half of both heads and `NEIGHBOUR_ROOM`.
const NEIGHBOURS: f64 = 1.5;
const NEIGHBOUR_ROOM: f64 = 0.5;
/// What a message's text, a message to its own sender, a note beside a lifeline and a note over one ask for beside their width.
const MESSAGE_ROOM: f64 = 0.5;
const OWN_ROOM: f64 = 0.7;
const BESIDE_ROOM: f64 = 0.4;
const OVER_ROOM: f64 = 0.2;
const BETWEEN_LESS: f64 = 0.5;

/// The least distance of two lifelines, by the right one and then the left one.
type Demands = BTreeMap<(usize, usize), f64>;

/// Gives each column of `plan` its place, from the widths of the heads and of the texts.
pub(super) fn fill(sequence: &Sequence, measure: &mut Measure<'_>, plan: &mut Plan) {
    let mut demands = Demands::new();
    for (place, step) in sequence.steps.iter().enumerate() {
        match step {
            Step::Message(message) => ask_for_message(sequence, place, message, measure, plan, &mut demands),
            Step::Note(note) => {
                let width = note_width(width_of(&note.label, measure));
                ask_for_note(&note.place, width, &mut demands);
            }
            _ => {}
        }
    }
    sweep(plan, &demands);
}

fn width_of(label: &str, measure: &mut Measure<'_>) -> f64 {
    if label.is_empty() { 0.0 } else { measure(label, TEXT_POINTS).0 }
}

fn ask_for_message(sequence: &Sequence, place: usize, message: &Message, measure: &mut Measure<'_>, plan: &Plan, demands: &mut Demands) {
    let width = width_of(&message.label, measure);
    if message.from == message.to {
        ask(demands, message.from, message.from.saturating_add(1), width + OWN_ROOM);
        return;
    }
    let made = sequence.participants.get(message.to).is_some_and(|to| to.created_by == Some(place));
    let head = plan.columns.get(message.to).filter(|_| made).map_or(0.0, |column| column.width / 2.0);
    ask(demands, message.from, message.to, width + MESSAGE_ROOM + head);
}

fn ask_for_note(place: &NotePlace, width: f64, demands: &mut Demands) {
    match *place {
        NotePlace::LeftOf(participant) => ask_left(demands, participant, width + BESIDE_ROOM),
        NotePlace::RightOf(participant) => ask(demands, participant, participant.saturating_add(1), width + BESIDE_ROOM),
        NotePlace::Over(first, Some(second)) if first != second => ask(demands, first, second, width - BETWEEN_LESS),
        NotePlace::Over(participant, _) => {
            ask_left(demands, participant, width / 2.0 + OVER_ROOM);
            ask(demands, participant, participant.saturating_add(1), width / 2.0 + OVER_ROOM);
        }
    }
}

/// Asks of `participant` and its left neighbour, if it has one.
fn ask_left(demands: &mut Demands, participant: usize, distance: f64) {
    if let Some(left) = participant.checked_sub(1) {
        ask(demands, left, participant, distance);
    }
}

fn ask(demands: &mut Demands, one: usize, other: usize, distance: f64) {
    let held = demands.entry((one.max(other), one.min(other))).or_insert(distance);
    *held = held.max(distance);
}

/// Each lifeline at the least place that keeps every distance from the ones before it.
fn sweep(plan: &mut Plan, demands: &Demands) {
    let mut places: Vec<f64> = Vec::with_capacity(plan.columns.len());
    let mut before = 0.0;
    for (right, column) in plan.columns.iter_mut().enumerate() {
        let Some(last) = places.last().copied() else {
            places.push(0.0);
            before = column.width;
            continue;
        };
        let mut x = last + NEIGHBOURS.max(f64::midpoint(before, column.width) + NEIGHBOUR_ROOM);
        for (&(_, left), distance) in demands.range((right, 0)..(right.saturating_add(1), 0)) {
            x = places.get(left).map_or(x, |at| x.max(at + distance));
        }
        column.x = x;
        places.push(x);
        before = column.width;
    }
}
