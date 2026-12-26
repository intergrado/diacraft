//! The thirteen distributions of BPSim as those of the simulation. Whether the numbers of one make sense is for `Distribution::fault` to say.

use diacraft_sim::{Distribution, Point, Span, TimeUnit, Timing};

use super::{Why, constant, timing};
use crate::limits::MAX_POINTS;
use crate::schema::{POINT, USER_DISTRIBUTION as USER};
use crate::tree::Element;
use crate::{number, unit};

/// Most tries that a binomial distribution can state, and most parts of an Erlang one: every number is read, and the judge finds those that are too large.
const MOST: u32 = u32::MAX;

/// The distribution `el` is, `None` when it is another kind of a value.
pub(super) fn read(el: &Element, base: TimeUnit) -> Result<Option<Timing>, Why> {
    let number = |name: &str| el.attr(name).and_then(number::read).ok_or(Why::Number);
    let whole = |name: &str| number::whole_of(number(name)?, MOST).ok_or(Why::Number);
    let draw = match el.local() {
        "BetaDistribution" => Distribution::Beta { shape: number("shape")?, scale: number("scale")? },
        "GammaDistribution" => Distribution::Gamma { shape: number("shape")?, scale: number("scale")? },
        "WeibullDistribution" => Distribution::Weibull { shape: number("shape")?, scale: number("scale")? },
        "BinomialDistribution" => Distribution::Binomial { trials: whole("trials")?, probability: number("probability")? },
        "ErlangDistribution" => Distribution::Erlang { mean: number("mean")?, k: whole("k")? },
        "LogNormalDistribution" => Distribution::LogNormal { mean: number("mean")?, deviation: number("standardDeviation")? },
        "NormalDistribution" => Distribution::Normal { mean: number("mean")?, deviation: number("standardDeviation")? },
        "NegativeExponentialDistribution" => Distribution::Exponential { mean: number("mean")? },
        "PoissonDistribution" => Distribution::Poisson { mean: number("mean")? },
        "TriangularDistribution" => Distribution::Triangular { min: number("min")?, mode: number("mode")?, max: number("max")? },
        "TruncatedNormalDistribution" => {
            Distribution::TruncatedNormal { mean: number("mean")?, deviation: number("standardDeviation")?, min: number("min")?, max: number("max")? }
        }
        "UniformDistribution" => Distribution::Uniform { min: number("min")?, max: number("max")? },
        USER => return points(el, base).map(Some),
        _ => return Ok(None),
    };
    Ok(Some(Timing { draw, unit: timing::unit_of(el, base)? }))
}

/// `draw` as an element.
pub(super) fn write(prefix: &str, draw: &Distribution, timed: TimeUnit) -> Element {
    let (local, numbers): (&str, Vec<(&str, f64)>) = match draw {
        Distribution::Constant(value) => return constant::write(prefix, *value, Some(timed)),
        Distribution::Points { points, between } => return write_points(prefix, points, *between, timed),
        Distribution::Beta { shape, scale } => ("BetaDistribution", vec![("shape", *shape), ("scale", *scale)]),
        Distribution::Gamma { shape, scale } => ("GammaDistribution", vec![("shape", *shape), ("scale", *scale)]),
        Distribution::Weibull { shape, scale } => ("WeibullDistribution", vec![("shape", *shape), ("scale", *scale)]),
        Distribution::Binomial { trials, probability } => {
            ("BinomialDistribution", vec![("probability", *probability), ("trials", f64::from(*trials))])
        }
        Distribution::Erlang { mean, k } => ("ErlangDistribution", vec![("mean", *mean), ("k", f64::from(*k))]),
        Distribution::LogNormal { mean, deviation } => ("LogNormalDistribution", vec![("mean", *mean), ("standardDeviation", *deviation)]),
        Distribution::Normal { mean, deviation } => ("NormalDistribution", vec![("mean", *mean), ("standardDeviation", *deviation)]),
        Distribution::Exponential { mean } => ("NegativeExponentialDistribution", vec![("mean", *mean)]),
        Distribution::Poisson { mean } => ("PoissonDistribution", vec![("mean", *mean)]),
        Distribution::Triangular { min, mode, max } => ("TriangularDistribution", vec![("mode", *mode), ("min", *min), ("max", *max)]),
        Distribution::TruncatedNormal { mean, deviation, min, max } => {
            ("TruncatedNormalDistribution", vec![("mean", *mean), ("standardDeviation", *deviation), ("min", *min), ("max", *max)])
        }
        Distribution::Uniform { min, max } => ("UniformDistribution", vec![("min", *min), ("max", *max)]),
    };
    let mut el = Element::new(prefix, local, &[("timeUnit", unit::write(timed))]);
    for (name, value) in numbers {
        el.attrs.push(name, &number::write(value));
    }
    el
}

/// A distribution of points. A constant of a point is in its own unit, in the distribution's or in `base`; all are given in the shortest unit that one of them has.
fn points(el: &Element, base: TimeUnit) -> Result<Timing, Why> {
    let base = timing::unit_of(el, base)?;
    if el.elements().filter(|child| child.is(POINT)).nth(MAX_POINTS).is_some() {
        return Err(Why::Refused(crate::error::Problem::TooManyPoints));
    }
    let mut read = Vec::new();
    for point in el.elements().filter(|child| child.is(POINT)) {
        let share = point.attr("probability").and_then(number::read).ok_or(Why::Number)?;
        let value = point.elements().find(|value| value.space == point.space).ok_or(Why::Number)?;
        read.push((share, timing::span(value, base)?));
    }
    let shortest = read.iter().map(|(_, span)| span.unit).min_by_key(|unit| unit.ticks()).unwrap_or(base);
    let placed = |(share, span): (f64, Span)| Point { share, value: unit::converted(span.value, span.unit, shortest) };
    let between = !matches!(el.attr("discrete"), Some("true" | "1"));
    Ok(Timing { draw: Distribution::Points { points: read.into_iter().map(placed).collect(), between }, unit: shortest })
}

/// A distribution of points as an element. Each point's constant names the unit too, so that no reader has to know whose unit it takes.
fn write_points(prefix: &str, points: &[Point], between: bool, timed: TimeUnit) -> Element {
    let mut el = Element::new(prefix, USER, &[("timeUnit", unit::write(timed))]);
    if !between {
        el.attrs.push("discrete", "true");
    }
    points.iter().fold(el, |el, point| {
        let share = number::write(point.share);
        el.with(Element::new(prefix, POINT, &[("probability", &share)]).with(constant::write(prefix, point.value, Some(timed))))
    })
}
