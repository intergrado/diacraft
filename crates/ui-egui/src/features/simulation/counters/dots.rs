//! The tokens that are on their way along a flow, seen for a moment. They are a picture of the run's moves and change nothing of it.

use std::collections::VecDeque;
use std::time::Duration;

use diacraft_engine::simulation::Move;

/// How long a token takes along its flow.
const LIFE: Duration = Duration::from_millis(400);

/// The most tokens seen at once. The others are counted by the badges alone.
pub(in super::super) const MOST: usize = 300;

/// The dots on the way, the oldest first.
#[derive(Debug, Default)]
pub(in super::super) struct Dots {
    live: VecDeque<Dot>,
}

/// One token on its way along a flow.
#[derive(Clone, Copy, Debug)]
struct Dot {
    flow: u32,
    born: Duration,
}

impl Dots {
    /// Takes the moves of a step, each as a dot that sets out at `now`, as long as there is room.
    pub(in super::super) fn add(&mut self, moves: &[Move], now: Duration) {
        let room = MOST.saturating_sub(self.live.len());
        self.live.extend(moves.iter().take(room).map(|went| Dot { flow: went.flow.0, born: now }));
    }

    /// Lets go of the dots that have come to the end of their flow.
    pub(in super::super) fn expire(&mut self, now: Duration) {
        while self.live.front().is_some_and(|dot| now.saturating_sub(dot.born) >= LIFE) {
            self.live.pop_front();
        }
    }

    pub(in super::super) fn is_empty(&self) -> bool {
        self.live.is_empty()
    }

    /// The flow of each dot with the share of it that lies behind the dot at `now`.
    pub(in super::super) fn on_the_way(&self, now: Duration) -> impl Iterator<Item = (u32, f64)> {
        self.live.iter().map(move |dot| (dot.flow, now.saturating_sub(dot.born).div_duration_f64(LIFE).min(1.0)))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/counters/dots/tests.rs"]
mod tests;
