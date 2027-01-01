//! Values of the normal distribution, and of the log-normal one, which is made from it.

use libm::{exp, log};

use super::kept;
use super::stream::Stream;

/// From this ratio of the deviation to the mean on, the square of the ratio is so large that 1 more is lost behind its last digit.
const WIDE: f64 = 1e8;

/// A value with the mean 0 and the deviation 1.
pub(super) fn drawn(stream: &mut Stream) -> f64 {
    kept(0.0, || tried(stream))
}

/// One try of the polar method: an even point of a square, which is refused outside the circle in it. A point gives two values and the second is
/// dropped, so that a draw depends on nothing before it.
pub(super) fn tried(stream: &mut Stream) -> Option<f64> {
    let x = 2.0 * stream.share() - 1.0;
    let y = 2.0 * stream.share() - 1.0;
    let square = x * x + y * y;
    (square > 0.0 && square < 1.0).then(|| x * (-2.0 * log(square) / square).sqrt())
}

/// A log-normal value. `mean` and `deviation` are its own, not those of its logarithm.
pub(super) fn log_normal(stream: &mut Stream, mean: f64, deviation: f64) -> f64 {
    if deviation <= 0.0 {
        return mean;
    }
    let ratio = deviation / mean;
    let variance = if ratio < WIDE { log(1.0 + ratio * ratio) } else { 2.0 * (log(deviation) - log(mean)) };
    exp(log(mean) - variance / 2.0 + variance.sqrt() * drawn(stream))
}
