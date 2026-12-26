//! What is still to happen in a run, in the order in which it will.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::binary_heap::PeekMut;

use super::slots::Turn;
use crate::ids::NodeId;
use crate::time::Ticks;

/// How much may stand in the queue before it is looked through for what is over.
const ROOM: usize = 1 << 16;

/// The events to come. Those of one time run in the order they were made, and deadlines after all others of their time, those included that this
/// time still makes.
#[derive(Clone, Debug, Default)]
pub(super) struct Queue {
    /// Each event behind its time, whether it is a deadline, and its number, which no other event has.
    heap: BinaryHeap<Reverse<(Ticks, bool, u64, Event)>>,
    made: u64,
    /// How much may stand here before the next [`tidy`](Self::tidy) looks at it.
    room: usize,
}

/// Something that happens at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Event {
    /// A token arrives at an entry of a process.
    Arrival(NodeId),
    /// The token of a visit comes to the element that it is on its way to.
    Comes(Turn),
    /// The work or the wait of a visit ends.
    Ends(Turn),
    /// The next of the last `left` messages and signals that `from` sends in `case` comes to its element. Each of them is an event, and they stand
    /// here as one, so that an element with thousands of message flows does not fill the queue.
    Sends { from: NodeId, case: u32, left: u16 },
    /// The next deadline of a visit is there: of an event on the edge, or after an event gateway.
    Due(Turn),
}

impl Queue {
    /// Puts `event` behind all others of the time `at` that are no deadlines.
    pub(super) fn put(&mut self, at: Ticks, event: Event) {
        self.add(at, false, event);
    }

    /// Takes numbers for the next `many` deadlines, and says the first of them. So they keep the order in which they were made, though a visit has
    /// only its next one here.
    pub(super) fn numbers(&mut self, many: usize) -> u64 {
        let first = self.made;
        self.made += many as u64;
        first
    }

    /// Puts the deadline with this number of `visit` at the time `at`.
    pub(super) fn put_due(&mut self, at: Ticks, number: u64, visit: Turn) {
        self.heap.push(Reverse((at, true, number, Event::Due(visit))));
    }

    /// The time of the next event and the event, which stays.
    pub(super) fn next(&self) -> Option<(Ticks, Event)> {
        self.heap.peek().map(|Reverse((at, _, _, event))| (*at, *event))
    }

    /// Takes the next event out. Of messages that are sent together only the next one goes, and the others stay before all that is made meanwhile.
    pub(super) fn take(&mut self) {
        let Some(mut next) = self.heap.peek_mut() else { return };
        let Reverse((.., event)) = &mut *next;
        if let Event::Sends { left, .. } = event
            && *left > 1
        {
            *left -= 1;
            return;
        }
        PeekMut::pop(next);
    }

    /// Drops the events that are over, those for which `is_to_come` is false, once the queue has grown to twice what the last look left. Such an
    /// event does nothing when its time comes, so this changes no run and only frees the room.
    pub(super) fn tidy(&mut self, is_to_come: impl Fn(&Event) -> bool) {
        if self.heap.len() < self.room.max(ROOM) {
            return;
        }
        self.heap.retain(|Reverse((.., event))| is_to_come(event));
        self.room = self.heap.len().saturating_mul(2);
    }

    fn add(&mut self, at: Ticks, is_deadline: bool, event: Event) {
        self.heap.push(Reverse((at, is_deadline, self.made, event)));
        self.made += 1;
    }
}

impl PartialEq for Queue {
    /// Two queues are equal when the same is to happen in the same order, however their heaps lie.
    fn eq(&self, other: &Self) -> bool {
        self.made == other.made && self.heap.len() == other.heap.len() && self.heap.clone().into_sorted_vec() == other.heap.clone().into_sorted_vec()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/queue/tests.rs"]
mod tests;
