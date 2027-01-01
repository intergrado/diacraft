//! How a value is given and answered: a time as a number or an object, the needs of an activity, and numbers that are held to their bounds.

use diacraft_bpsim::{MAX_ARRIVALS, MAX_NEEDS_EACH, MAX_POINTS, MAX_QUANTITY, Name, Need, Needs, Problem, Value as Given, unit};
use diacraft_sim::{Distribution, How, Point, Span, TimeUnit, Timing};
use serde_json::{Map, Value, json};

use crate::cmd::params::{known_keys, optional_whole_of, required_number_of};
use crate::error::{Result, bad, shown};

/// The unit that `word` names.
pub(super) fn unit_of(word: &str, cmd: &str) -> Result<TimeUnit> {
    unit::read(word).ok_or_else(|| bad(cmd, format!("there is no time unit `{}`; the units are year, day, hour, min, s and ms", shown(word))))
}

/// A constant time, `None` for a `null`.
pub(super) fn span(given: &Value, base: TimeUnit, name: &str, cmd: &str) -> Result<Option<Span>> {
    if given.is_null() {
        return Ok(None);
    }
    let timing = timing(given, base, name, cmd)?;
    let Distribution::Constant(value) = timing.draw else { return Err(bad(cmd, format!("`{name}` is a constant time, not a distribution"))) };
    let span = Span { value, unit: timing.unit };
    span.fault().map_or(Ok(Some(span)), |_| Err(bad(cmd, Problem::Time.to_string())))
}

/// The value `name` as `given`, held to its bounds. What an activity needs is read by [`needs`].
pub(super) fn value_of(name: Name, given: &Value, base: TimeUnit, cmd: &str) -> Result<Given> {
    let number = || required_number_of(Some(given), name.word(), cmd);
    let value = match name {
        Name::Arrivals => Given::Arrivals(count(given, MAX_ARRIVALS, Problem::Arrivals, cmd)?),
        Name::Quantity => Given::Quantity(count(given, MAX_QUANTITY, Problem::Quantity, cmd)?),
        Name::Probability => Given::Probability(number()?),
        Name::Cost => Given::Cost(number()?),
        Name::UnitCost => Given::UnitCost(number()?),
        Name::Interval => Given::Interval(timing(given, base, name.word(), cmd)?),
        Name::Time => Given::Time(timing(given, base, name.word(), cmd)?),
        Name::Needs => return Err(bad(cmd, "`needs` is no single value")),
    };
    match value.fault() {
        Some(problem) => Err(bad(cmd, problem.to_string())),
        None => Ok(value),
    }
}

/// A whole number from 0 to `most`: tested against the bound before it becomes one.
pub(super) fn count(given: &Value, most: u32, problem: Problem, cmd: &str) -> Result<u32> {
    let count = given.as_u64().and_then(|count| u32::try_from(count).ok()).filter(|count| *count <= most);
    count.ok_or_else(|| bad(cmd, problem.to_string()))
}

/// `{"all": [...]}` or `{"any": [...]}` of resources and quantities.
pub(super) fn needs(given: &Value, cmd: &str) -> Result<Needs> {
    const FORM: &str = "`needs` must be {\"all\": [...]} or {\"any\": [...]}, each of {\"resource\": 1, \"quantity\": 1}";
    let Value::Object(map) = given else { return Err(bad(cmd, FORM)) };
    known_keys(map, &["all", "any"], format_args!("`needs`"), "it takes all or any", cmd)?;
    let (how, listed) = match (map.get("all"), map.get("any")) {
        (Some(Value::Array(listed)), None) => (How::All, listed),
        (None, Some(Value::Array(listed))) => (How::Any, listed),
        _ => return Err(bad(cmd, FORM)),
    };
    if listed.len() > MAX_NEEDS_EACH {
        return Err(bad(cmd, Problem::TooManyNeeds.to_string()));
    }
    let need = |item: &Value| {
        let Value::Object(need) = item else { return Err(bad(cmd, FORM)) };
        known_keys(need, &["resource", "quantity"], format_args!("a need"), "it takes resource and quantity", cmd)?;
        let resource = optional_whole_of(need.get("resource"), "resource", cmd)?.ok_or_else(|| bad(cmd, FORM))?;
        let quantity = need.get("quantity").map_or(Ok(1), |given| count(given, MAX_QUANTITY, Problem::Quantity, cmd))?;
        Ok(Need { resource, quantity })
    };
    Ok(Needs { how, of: listed.iter().map(need).collect::<Result<Vec<_>>>()? })
}

/// A time as it is answered: always with its unit.
pub(super) fn timing_json(timing: &Timing) -> Value {
    let mut out = match &timing.draw {
        Distribution::Constant(value) => json!({ "constant": value }),
        Distribution::Uniform { min, max } => json!({ "distribution": "uniform", "min": min, "max": max }),
        Distribution::Triangular { min, mode, max } => json!({ "distribution": "triangular", "min": min, "mode": mode, "max": max }),
        Distribution::Normal { mean, deviation } => json!({ "distribution": "normal", "mean": mean, "standard_deviation": deviation }),
        Distribution::TruncatedNormal { mean, deviation, min, max } => {
            json!({ "distribution": "truncated_normal", "mean": mean, "standard_deviation": deviation, "min": min, "max": max })
        }
        Distribution::LogNormal { mean, deviation } => json!({ "distribution": "log_normal", "mean": mean, "standard_deviation": deviation }),
        Distribution::Exponential { mean } => json!({ "distribution": "negative_exponential", "mean": mean }),
        Distribution::Erlang { mean, k } => json!({ "distribution": "erlang", "mean": mean, "k": k }),
        Distribution::Gamma { shape, scale } => json!({ "distribution": "gamma", "shape": shape, "scale": scale }),
        Distribution::Beta { shape, scale } => json!({ "distribution": "beta", "shape": shape, "scale": scale }),
        Distribution::Weibull { shape, scale } => json!({ "distribution": "weibull", "shape": shape, "scale": scale }),
        Distribution::Poisson { mean } => json!({ "distribution": "poisson", "mean": mean }),
        Distribution::Binomial { trials, probability } => json!({ "distribution": "binomial", "trials": trials, "probability": probability }),
        Distribution::Points { points, between } => {
            let points: Vec<Value> = points.iter().map(|point| json!({ "probability": point.share, "value": point.value })).collect();
            json!({ "distribution": "user", "points": points, "discrete": !between })
        }
    };
    if let Some(map) = out.as_object_mut() {
        map.insert("unit".to_owned(), json!(unit::write(timing.unit)));
    }
    out
}

/// A time: a number in `base`, `{constant, unit}`, or `{distribution, unit}` with the distribution's numbers.
fn timing(given: &Value, base: TimeUnit, name: &str, cmd: &str) -> Result<Timing> {
    if let Some(value) = given.as_f64() {
        return Ok(Timing { draw: Distribution::Constant(value), unit: base });
    }
    let Value::Object(map) = given else { return Err(bad(cmd, format!("`{name}` must be a number or an object"))) };
    let unit = match map.get("unit") {
        None | Some(Value::Null) => base,
        Some(Value::String(word)) => unit_of(word, cmd)?,
        Some(_) => return Err(bad(cmd, format!("`{name}`: `unit` must be text"))),
    };
    let draw = match map.get("distribution") {
        None => {
            known_keys(map, &["constant", "unit"], format_args!("`{name}`"), "it takes constant and unit, or distribution", cmd)?;
            Distribution::Constant(required_number_of(map.get("constant"), "constant", cmd)?)
        }
        Some(Value::String(word)) => distribution(word, map, cmd)?,
        Some(_) => return Err(bad(cmd, format!("`{name}`: `distribution` must be text"))),
    };
    Ok(Timing { draw, unit })
}

/// The names of the numbers that the distribution `word` takes.
fn numbers_of(word: &str) -> Option<&'static [&'static str]> {
    Some(match word {
        "beta" | "gamma" | "weibull" => &["shape", "scale"],
        "binomial" => &["trials", "probability"],
        "erlang" => &["mean", "k"],
        "log_normal" | "normal" => &["mean", "standard_deviation"],
        "negative_exponential" | "poisson" => &["mean"],
        "triangular" => &["min", "mode", "max"],
        "truncated_normal" => &["mean", "standard_deviation", "min", "max"],
        "uniform" => &["min", "max"],
        "user" => &["points", "discrete"],
        _ => return None,
    })
}

fn distribution(word: &str, map: &Map<String, Value>, cmd: &str) -> Result<Distribution> {
    let Some(numbers) = numbers_of(word) else { return Err(bad(cmd, format!("there is no distribution `{}`", shown(word)))) };
    let mut keys = vec!["distribution", "unit"];
    keys.extend_from_slice(numbers);
    known_keys(map, &keys, format_args!("`{word}`"), format_args!("it takes {}", numbers.join(", ")), cmd)?;
    let at = |key: &str| required_number_of(map.get(key), key, cmd);
    let whole = |key: &str| optional_whole_of(map.get(key), key, cmd)?.ok_or_else(|| bad(cmd, format!("missing `{key}`")));
    Ok(match word {
        "beta" => Distribution::Beta { shape: at("shape")?, scale: at("scale")? },
        "gamma" => Distribution::Gamma { shape: at("shape")?, scale: at("scale")? },
        "weibull" => Distribution::Weibull { shape: at("shape")?, scale: at("scale")? },
        "binomial" => Distribution::Binomial { trials: whole("trials")?, probability: at("probability")? },
        "erlang" => Distribution::Erlang { mean: at("mean")?, k: whole("k")? },
        "log_normal" => Distribution::LogNormal { mean: at("mean")?, deviation: at("standard_deviation")? },
        "normal" => Distribution::Normal { mean: at("mean")?, deviation: at("standard_deviation")? },
        "negative_exponential" => Distribution::Exponential { mean: at("mean")? },
        "poisson" => Distribution::Poisson { mean: at("mean")? },
        "triangular" => Distribution::Triangular { min: at("min")?, mode: at("mode")?, max: at("max")? },
        "truncated_normal" => {
            Distribution::TruncatedNormal { mean: at("mean")?, deviation: at("standard_deviation")?, min: at("min")?, max: at("max")? }
        }
        "uniform" => Distribution::Uniform { min: at("min")?, max: at("max")? },
        _ => return points(map, cmd),
    })
}

/// A distribution of points that a person wrote down.
fn points(map: &Map<String, Value>, cmd: &str) -> Result<Distribution> {
    let form = || bad(cmd, "`points` must be an array of {\"probability\": 0.5, \"value\": 10}");
    let Some(Value::Array(listed)) = map.get("points") else { return Err(form()) };
    if listed.len() > MAX_POINTS {
        return Err(bad(cmd, Problem::TooManyPoints.to_string()));
    }
    let point = |item: &Value| {
        let Value::Object(point) = item else { return Err(form()) };
        known_keys(point, &["probability", "value"], format_args!("a point"), "it takes probability and value", cmd)?;
        Ok(Point {
            share: required_number_of(point.get("probability"), "probability", cmd)?,
            value: required_number_of(point.get("value"), "value", cmd)?,
        })
    };
    let points = listed.iter().map(point).collect::<Result<Vec<_>>>()?;
    let between = match map.get("discrete") {
        None | Some(Value::Null) => true,
        Some(Value::Bool(discrete)) => !discrete,
        Some(_) => return Err(bad(cmd, "`discrete` must be true or false")),
    };
    Ok(Distribution::Points { points, between })
}
