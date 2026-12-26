//! The colour of a gradient at one place of it.

use crate::Rgba;

/// The colour at `t`, from 0 to 1, of `stops` in the order of their places, each read by `read` as its place and its colour. A stop holds its colour
/// beyond the ends, two stops at one place make a hard edge, and the blend is straight ([`Rgba::lerp`]). Transparent where there is no stop.
pub fn colour_between<S>(stops: &[S], read: impl Fn(&S) -> (f64, Rgba), t: f64) -> Rgba {
    let (Some(first), Some(last)) = (stops.first().map(&read), stops.last().map(&read)) else {
        return Rgba::TRANSPARENT;
    };
    if t <= first.0 {
        return first.1;
    }
    if t >= last.0 {
        return last.1;
    }
    for pair in stops.windows(2) {
        if let [a, b] = pair {
            let (from, to) = (read(a), read(b));
            if t >= from.0 && t <= to.0 {
                let span = to.0 - from.0;
                return if span <= 0.0 { to.1 } else { from.1.lerp(to.1, (t - from.0) / span) };
            }
        }
    }
    last.1
}
