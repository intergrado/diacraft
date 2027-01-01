//! The new sketch seeds of one command.

use std::hash::{BuildHasher, Hasher, RandomState};

use diacraft_doc::splitmix64;

/// The step of the SplitMix64 stream.
const STEP: u64 = 0x9E37_79B9_7F4A_7C15;

/// The source of the seeds a command writes: each a whole number from 1 to 65,535 and never the one the shape shows.
pub(crate) struct SketchSeeds {
    state: u64,
    /// Whether no shape gets a new seed from it: the command runs on the copy a preview is drawn from, which keeps the wobble.
    keeps: bool,
}

impl SketchSeeds {
    /// A source that starts from `state`.
    pub(super) fn from_state(state: u64) -> SketchSeeds {
        SketchSeeds { state, keeps: false }
    }

    /// A source that gives no shape a new seed ([`SketchSeeds::draws`]).
    pub(super) fn keeping() -> SketchSeeds {
        SketchSeeds { state: 0, keeps: true }
    }

    /// Whether a command gives its shapes new seeds from this source.
    pub(crate) fn draws(&self) -> bool {
        !self.keeps
    }

    /// The next seed for a shape that shows `held` (0 for a shape that shows none).
    pub(crate) fn next(&mut self, held: f64) -> f64 {
        let draw = splitmix64(self.state);
        self.state = self.state.wrapping_add(STEP);
        pick(draw, held)
    }
}

/// The seed `draw` picks for a shape that shows `held`: each whole number from 1 to 65,535 but `held`'s whole part comes from as many draws as each other.
fn pick(draw: u64, held: f64) -> f64 {
    let held = Some(held.trunc()).filter(|held| (1.0..=f64::from(u16::MAX)).contains(held));
    let span = u64::from(u16::MAX) - u64::from(held.is_some());
    // The remainder is below `span`, so one more than it is at most 65,535.
    let seed = f64::from(u16::try_from(draw % span).unwrap_or(0)) + 1.0;
    if held.is_some_and(|held| seed >= held) { seed + 1.0 } else { seed }
}

/// What a source starts from: a random number, the clock and `count`, the number of sources the session has made. **In the browser the random number hardly changes from one start to the
/// next**, so the clock goes in too.
pub(super) fn chance(count: u64) -> u64 {
    let random = RandomState::new().build_hasher().finish();
    let nanos = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    // The low 64 bits of the nanoseconds, which change at every reading.
    let clock = u64::try_from(nanos & u128::from(u64::MAX)).unwrap_or(0);
    splitmix64(random ^ splitmix64(clock) ^ splitmix64(count).rotate_left(17))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/clocks/sketch_seeds/tests.rs"]
mod tests;
