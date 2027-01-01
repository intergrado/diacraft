//! One stream of random numbers: SplitMix64, which is public domain. `diacraft-doc` has the same function, and a standalone crate cannot use that
//! one.

use crate::time::exact;

/// 2^-53, the step between two shares.
const STEP: f64 = 1.0 / 9_007_199_254_740_992.0;

/// What the state grows by at each step.
const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// A stream: its state, from which all its numbers follow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Stream(u64);

impl Stream {
    /// The stream `number` of the run with `seed`. Both go through the mixing, so that streams next to each other have nothing in common.
    pub(super) fn new(seed: u64, number: u64) -> Self {
        Self(mixed(mixed(seed) ^ number))
    }

    /// The next number, from 0 to under 1: the upper 53 bits of 64.
    pub(super) fn share(&mut self) -> f64 {
        exact(self.word() >> 11) * STEP
    }

    /// The next number, above 0 and under 1, for a logarithm: a 0 counts as half a step.
    pub(super) fn inner(&mut self) -> f64 {
        self.share().max(STEP / 2.0)
    }

    /// The next 64 bits.
    fn word(&mut self) -> u64 {
        let word = mixed(self.0);
        self.0 = self.0.wrapping_add(GOLDEN);
        word
    }
}

/// SplitMix64 of `x`. All arithmetic wraps, so every input gives an answer.
fn mixed(x: u64) -> u64 {
    let mut z = x.wrapping_add(GOLDEN);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/random/stream/tests.rs"]
mod tests;
