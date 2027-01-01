//! Values of the gamma distribution, and of the beta one, which is made from two of them.

use libm::{log, pow};

use super::stream::Stream;
use super::{kept, normal};

/// A value of the gamma distribution with `shape` and the scale 1. A shape under 1 goes by the one above it.
pub(super) fn drawn(stream: &mut Stream, shape: f64) -> f64 {
    if shape < 1.0 { from_one(stream, shape + 1.0) * pow(stream.inner(), 1.0 / shape) } else { from_one(stream, shape) }
}

/// A value of the beta distribution, from 0 to 1.
pub(super) fn beta(stream: &mut Stream, alpha: f64, beta: f64) -> f64 {
    let (x, y) = (drawn(stream, alpha), drawn(stream, beta));
    if x <= 0.0 && y <= 0.0 {
        // Two tiny shapes give values too small for a number, one of them far larger than the other.
        return if stream.share() < part(alpha, beta) { 1.0 } else { 0.0 };
    }
    part(x, y)
}

/// `x / (x + y)` for two numbers from 0 on that are not both 0, without their sum, which could be infinite.
fn part(x: f64, y: f64) -> f64 {
    1.0 / (1.0 + y / x)
}

/// A value of the gamma distribution with a `shape` of 1 or more, by the method of Marsaglia and Tsang: the cube of a normal value, moved and scaled,
/// and one test with a logarithm.
fn from_one(stream: &mut Stream, shape: f64) -> f64 {
    let middle = shape - 1.0 / 3.0;
    let step = 1.0 / (9.0 * middle).sqrt();
    kept(shape, || {
        let normal = normal::tried(stream)?;
        let root = 1.0 + step * normal;
        if root <= 0.0 {
            return None;
        }
        let cube = root * root * root;
        // The two terms that nearly cancel are added first, so that a large shape loses no digits.
        let most = normal * normal / 2.0 + middle * (1.0 - cube + log(cube));
        (log(stream.inner()) < most).then_some(middle * cube)
    })
}
