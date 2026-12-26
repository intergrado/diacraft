//! The numbers of the resources: which are in use, and which the next one gets.

use std::collections::BTreeSet;

use super::MAX_NUMBER;

/// The numbers in use, and the counter that keeps the number of a deleted resource from being given again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Numbers {
    used: BTreeSet<u32>,
    /// Above every number that was ever given, one past [`MAX_NUMBER`] at the most.
    counter: u32,
}

impl Numbers {
    /// The numbers `used`, with the counter as the drawing holds it. A counter that is missing, is above [`MAX_NUMBER`] or is not above every number in use says nothing, and is then one more
    /// than the highest.
    pub(super) fn new(used: BTreeSet<u32>, counter: Option<u32>) -> Numbers {
        let past = used.last().map_or(1, |highest| highest.saturating_add(1));
        let counter = counter.filter(|counter| (past..=MAX_NUMBER).contains(counter)).unwrap_or(past);
        Numbers { used, counter }
    }

    pub(super) fn counter(&self) -> u32 {
        self.counter
    }

    /// Gives the next number: the counter's, and when that is past the highest there is the lowest that is not in use. `None` when all are.
    pub(super) fn give(&mut self) -> Option<u32> {
        let number = if self.counter <= MAX_NUMBER { self.counter } else { self.lowest_free()? };
        self.used.insert(number);
        self.counter = self.counter.max(number.saturating_add(1));
        Some(number)
    }

    fn lowest_free(&self) -> Option<u32> {
        let mut free = 1_u32;
        for number in &self.used {
            if *number > free {
                break;
            }
            free = number.saturating_add(1);
        }
        (free <= MAX_NUMBER).then_some(free)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/resources/numbers/tests.rs"]
mod tests;
