//! Drawn numbers that are the same on every machine and in the browser.
//!
//! **No number depends on the machine.** The crate works with `+ - * /`, `sqrt`, `floor`, comparisons, and `log`, `exp` and `pow` of `libm`, which
//! are plain arithmetic. The logarithm of `f64` and its kin are the system's, and each system rounds their last digit its own way. A test holds the
//! crate's sources to this.

mod discrete;
mod gamma;
mod normal;
mod points;
mod stream;
mod truncated;

pub(crate) use points::mean as mean_of_points;

use libm::{log, pow};

use crate::ids::{NodeId, Position as _};
use crate::scenario::{Distribution, Timing};
use crate::tally;
use crate::time::Ticks;
use stream::Stream;

/// How many streams an element has, one for each [`Use`].
const USES: usize = 3;

/// Most tries of a method that refuses values. Each keeps a third of its tries at least, so the chance that all are refused is under 1e-40.
const TRIES: u32 = 256;

/// The streams of random numbers of one run.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Draws {
    streams: Vec<Stream>,
}

/// What a number is drawn for. Each use of each element has a stream of its own, so that a change at one element leaves the draws of all others as
/// they were.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Use {
    /// The time between two arrivals.
    Interval,
    /// The time of an activity or an event.
    Time,
    /// Which way a token goes, or whether an event happens.
    Choice,
}

impl Draws {
    /// The streams of `nodes` elements, all of which follow from `seed`.
    pub(crate) fn new(seed: u64, nodes: usize) -> Self {
        Self { streams: (0_u64..).take(nodes.saturating_mul(USES)).map(|number| Stream::new(seed, number)).collect() }
    }

    /// The next number of `node` for `what`, from 0 to under 1. An element that is not there always gets 0.
    pub(crate) fn share(&mut self, node: NodeId, what: Use) -> f64 {
        self.stream(node, what).map_or(0.0, Stream::share)
    }

    /// The next time of `node` for `what`, drawn from `timing`. An element that is not there always gets no time.
    pub(crate) fn time(&mut self, node: NodeId, what: Use, timing: &Timing) -> Ticks {
        self.stream(node, what).map_or(Ticks::ZERO, |stream| Ticks::of(drawn(stream, &timing.draw), timing.unit))
    }

    fn stream(&mut self, node: NodeId, what: Use) -> Option<&mut Stream> {
        let place = match what {
            Use::Interval => 0,
            Use::Time => 1,
            Use::Choice => 2,
        };
        node.at().checked_mul(USES).and_then(|first| self.streams.get_mut(first + place))
    }
}

/// The value at `share` of the way from `from` to `to`, and never outside the two. It works with halves, so that the difference of two huge numbers
/// is not infinite. For all others the last digit is that of `from + (to - from) * share`.
pub(crate) fn between(from: f64, to: f64, share: f64) -> f64 {
    let half = from / 2.0 + (to / 2.0 - from / 2.0) * share;
    (half * 2.0).max(from.min(to)).min(from.max(to))
}

/// One value of `distribution`, in its unit. It is finite when the distribution has no [`fault`](Distribution::fault).
fn drawn(stream: &mut Stream, distribution: &Distribution) -> f64 {
    let value = match *distribution {
        Distribution::Constant(value) => value,
        Distribution::Uniform { min, max } => between(min, max, stream.share()),
        Distribution::Triangular { min, mode, max } => triangular(min, mode, max, stream.share()),
        Distribution::Normal { mean, deviation } => mean + deviation * normal::drawn(stream),
        Distribution::TruncatedNormal { mean, deviation, min, max } => truncated::drawn(stream, mean, deviation, min, max),
        Distribution::LogNormal { mean, deviation } => normal::log_normal(stream, mean, deviation),
        Distribution::Exponential { mean } => mean * wait(stream),
        Distribution::Erlang { mean, k } => gamma::drawn(stream, f64::from(k)) * (mean / f64::from(k)),
        Distribution::Gamma { shape, scale } => gamma::drawn(stream, shape) * scale,
        Distribution::Beta { shape, scale } => gamma::beta(stream, shape, scale),
        Distribution::Weibull { shape, scale } => scale * pow(wait(stream), 1.0 / shape),
        Distribution::Poisson { mean } => discrete::poisson(stream, mean),
        Distribution::Binomial { trials, probability } => discrete::binomial(stream, f64::from(trials), probability),
        Distribution::Points { ref points, between: line } => points::drawn(points, line, stream.share()),
    };
    value.clamp(f64::MIN, f64::MAX)
}

/// What `share` draws from the triangular distribution: below the mode's share it is measured from the left end, above it from the right one.
fn triangular(min: f64, mode: f64, max: f64, share: f64) -> f64 {
    let width = max / 2.0 - min / 2.0;
    if width <= 0.0 {
        return min;
    }
    let left = (mode / 2.0 - min / 2.0) / width;
    if share < left {
        return between(min, max, (share * left).sqrt());
    }
    let right = (max / 2.0 - mode / 2.0) / width;
    between(max, min, ((1.0 - share) * right).sqrt())
}

/// A value of the exponential distribution with the mean 1.
fn wait(stream: &mut Stream) -> f64 {
    -log(1.0 - stream.share())
}

/// The first value that `once` does not refuse. After [`TRIES`] tries it is `nearest`, the allowed value nearest the mean, so that no numbers make
/// a run hang.
fn kept(nearest: f64, mut once: impl FnMut() -> Option<f64>) -> f64 {
    for _ in 0..TRIES {
        tally::step();
        if let Some(value) = once() {
            return value;
        }
    }
    nearest
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/src/random/tests.rs"]
mod tests;
