//! The ways a time can be drawn, as the pane names them: each kind, the numbers it takes, what `simulation.set` says of it and what it is on average.

use diacraft_engine::simulation::{Distribution, Point};
use diacraft_i18n::{n_, nc_, tc, tl};
use serde_json::{Map, Value, json};

use super::Key;
use super::numbers::json_of;

pub(super) const CONSTANT: &str = "constant";
pub(super) const USER: &str = "user";

pub(super) static KINDS: [Kind; 14] = [
    // i18n: A time that is the same each time. The words from here to Weibull name ways to draw a time, as in statistics.
    Kind { word: CONSTANT, name: n_!("Constant"), numbers: &[CONSTANT] },
    // i18n: The Beta distribution of statistics. A name in a list of ways to draw a time.
    Kind { word: "beta", name: n_!("Beta"), numbers: &["shape", "scale"] },
    // i18n: The binomial distribution of statistics. A name in a list of ways to draw a time.
    Kind { word: "binomial", name: n_!("Binomial"), numbers: &["trials", "probability"] },
    // i18n: The Erlang distribution of statistics, named after a person. A name in a list of ways to draw a time.
    Kind { word: "erlang", name: n_!("Erlang"), numbers: &["mean", "k"] },
    // i18n: The negative exponential distribution of statistics. A name in a list of ways to draw a time.
    Kind { word: "negative_exponential", name: n_!("Exponential"), numbers: &["mean"] },
    // i18n: The Gamma distribution of statistics. A name in a list of ways to draw a time.
    Kind { word: "gamma", name: n_!("Gamma"), numbers: &["shape", "scale"] },
    // i18n: The log-normal distribution of statistics. A name in a list of ways to draw a time.
    Kind { word: "log_normal", name: n_!("Log-normal"), numbers: &["mean", "standard_deviation"] },
    // i18n: The normal (Gaussian) distribution of statistics. A name in a list of ways to draw a time.
    Kind { word: "normal", name: nc_!("simulation.value", "Normal"), numbers: &["mean", "standard_deviation"] },
    // i18n: The Poisson distribution of statistics, named after a person. A name in a list of ways to draw a time.
    Kind { word: "poisson", name: n_!("Poisson"), numbers: &["mean"] },
    // i18n: The triangular distribution of statistics. A name in a list of ways to draw a time.
    Kind { word: "triangular", name: n_!("Triangular"), numbers: &["min", "mode", "max"] },
    // i18n: A normal distribution that is cut off at a smallest and a largest value. A name in a list of ways to draw a time.
    Kind { word: "truncated_normal", name: n_!("Truncated Normal"), numbers: &["mean", "standard_deviation", "min", "max"] },
    // i18n: The uniform distribution of statistics: each value between two numbers is as likely. A name in a list of ways to draw a time.
    Kind { word: "uniform", name: n_!("Uniform"), numbers: &["min", "max"] },
    // i18n: A list of values that a person writes down, each with how likely it is. A name in a list of ways to draw a time.
    Kind { word: USER, name: n_!("User distribution"), numbers: &[] },
    // i18n: The Weibull distribution of statistics, named after a person. A name in a list of ways to draw a time.
    Kind { word: "weibull", name: n_!("Weibull"), numbers: &["shape", "scale"] },
];

/// The units of a time, by the words of `simulation.set`.
pub(super) static UNITS: [&str; 6] = ["year", "day", "hour", "min", "s", "ms"];

/// A kind of time: a constant, one of the distributions of BPSim or a list of points.
pub(super) struct Kind {
    /// The word of it in `simulation.set`; a constant has none there.
    pub word: &'static str,
    /// Its name in the list.
    pub name: &'static str,
    /// The words of the numbers it takes.
    pub numbers: &'static [&'static str],
}

/// What is chosen of a time, whole or not: its kind, the numbers typed so far and its unit.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::features::simulation) struct Draft {
    pub page: u32,
    pub ids: Vec<u32>,
    pub key: Key,
    pub kind: &'static str,
    pub numbers: Vec<(&'static str, f64)>,
    pub unit: String,
}

impl Draft {
    /// The draft of the time `value` as `simulation.values` answers it, or of a constant with no number for no value.
    pub(super) fn of(value: Option<&Value>, (page, ids): (u32, &[u32]), key: Key, unit: &str) -> Draft {
        let mut draft = Draft { page, ids: ids.to_vec(), key, kind: CONSTANT, numbers: Vec::new(), unit: unit.to_owned() };
        let Some(value) = value else { return draft };
        let word = value["distribution"].as_str().unwrap_or(CONSTANT);
        if let Some(kind) = kind_of(word) {
            draft.kind = kind.word;
            draft.numbers = kind.numbers.iter().filter_map(|number| Some((*number, value[*number].as_f64()?))).collect();
        }
        value["unit"].as_str().unwrap_or(unit).clone_into(&mut draft.unit);
        draft
    }

    /// Whether this is a draft of the value `key` of the shapes `ids` on `page`.
    pub(super) fn is_of(&self, page: u32, ids: &[u32], key: Key) -> bool {
        self.page == page && self.ids == ids && self.key == key
    }

    pub(super) fn number(&self, number: &str) -> Option<f64> {
        self.numbers.iter().find(|(known, _)| *known == number).map(|(_, value)| *value)
    }

    /// Puts `value` for `number`, or takes the number out for none.
    pub(super) fn put(&mut self, number: &str, value: Option<f64>) {
        self.numbers.retain(|(known, _)| *known != number);
        let Some(known) = kind_of(self.kind).and_then(|kind| kind.numbers.iter().find(|known| **known == number)) else { return };
        self.numbers.extend(value.map(|value| (*known, value)));
    }

    /// Takes the kind `kind`, keeping the numbers that it takes too. The mean of a distribution and the number of a constant stand for one another.
    pub(super) fn change_kind(&mut self, kind: &'static Kind) {
        let held = std::mem::take(&mut self.numbers);
        let found = |wanted: &str| held.iter().find(|(known, _)| *known == wanted).map(|(_, value)| *value);
        let other = |wanted: &str| match wanted {
            CONSTANT => found("mean"),
            "mean" => found(CONSTANT),
            _ => None,
        };
        self.kind = kind.word;
        self.numbers = kind.numbers.iter().filter_map(|number| Some((*number, found(number).or_else(|| other(number))?))).collect();
    }

    /// What `simulation.set` takes for it, once all the numbers of its kind are there.
    pub(super) fn value(&self) -> Option<Value> {
        let kind = kind_of(self.kind)?;
        let mut out = Map::from_iter([("unit".to_owned(), json!(self.unit))]);
        for number in kind.numbers {
            out.insert((*number).to_owned(), json_of(self.number(number)?));
        }
        if kind.word == USER {
            return None;
        }
        if kind.word != CONSTANT {
            out.insert("distribution".to_owned(), json!(kind.word));
        }
        Some(Value::Object(out))
    }
}

/// The kind of that word.
pub(super) fn kind_of(word: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|kind| kind.word == word)
}

/// The words over the box of a number of a distribution.
pub(super) fn number_label(number: &str) -> &'static str {
    match number {
        // i18n: A number of a statistical distribution that sets its form.
        "shape" => tl!("Shape parameter"),
        // i18n: A number of a statistical distribution that sets how wide it spreads.
        "scale" => tl!("Scale parameter"),
        // i18n: The average of a statistical distribution.
        "mean" => tl!("Mean"),
        // i18n: How far the values of a statistical distribution spread from its average.
        "standard_deviation" => tl!("Standard deviation"),
        // i18n: The smallest value that a time can be.
        "min" => tl!("Smallest"),
        // i18n: The value that a time most often is.
        "mode" => tl!("Most likely"),
        // i18n: The largest value that a time can be.
        "max" => tl!("Largest"),
        // i18n: A number of a binomial distribution: how many tries are made.
        "trials" => tl!("Trials"),
        // i18n: A number of a binomial distribution: how likely a try succeeds, from 0 to 1.
        "probability" => tl!("Chance of success"),
        // i18n: A number of an Erlang distribution: how many equal parts a time is made of.
        "k" => tl!("Phases"),
        // i18n: The one number of a time that is the same each time.
        _ => tc!("simulation.value", "Time"),
    }
}

/// The word of a unit of time as the pane shows it.
pub(super) fn unit_name(unit: &str) -> &'static str {
    match unit {
        // i18n: A unit of time, after a number.
        "year" => tl!("years"),
        // i18n: A unit of time, after a number.
        "day" => tl!("days"),
        // i18n: A unit of time, after a number.
        "hour" => tl!("hours"),
        // i18n: A unit of time, short for seconds, after a number.
        "s" => tl!("s"),
        // i18n: A unit of time, short for milliseconds, after a number.
        "ms" => tl!("ms"),
        // i18n: A unit of time, short for minutes, after a number.
        _ => tl!("min"),
    }
}

/// The distribution of a time as `simulation.values` answers it.
fn distribution_of(value: &Value) -> Option<Distribution> {
    let at = |number: &str| value[number].as_f64();
    let whole = |number: &str| value[number].as_u64().and_then(|number| u32::try_from(number).ok());
    let Some(word) = value["distribution"].as_str() else { return at(CONSTANT).map(Distribution::Constant) };
    Some(match word {
        "beta" => Distribution::Beta { shape: at("shape")?, scale: at("scale")? },
        "binomial" => Distribution::Binomial { trials: whole("trials")?, probability: at("probability")? },
        "erlang" => Distribution::Erlang { mean: at("mean")?, k: whole("k")? },
        "negative_exponential" => Distribution::Exponential { mean: at("mean")? },
        "gamma" => Distribution::Gamma { shape: at("shape")?, scale: at("scale")? },
        "log_normal" => Distribution::LogNormal { mean: at("mean")?, deviation: at("standard_deviation")? },
        "normal" => Distribution::Normal { mean: at("mean")?, deviation: at("standard_deviation")? },
        "poisson" => Distribution::Poisson { mean: at("mean")? },
        "triangular" => Distribution::Triangular { min: at("min")?, mode: at("mode")?, max: at("max")? },
        "truncated_normal" => {
            Distribution::TruncatedNormal { mean: at("mean")?, deviation: at("standard_deviation")?, min: at("min")?, max: at("max")? }
        }
        "uniform" => Distribution::Uniform { min: at("min")?, max: at("max")? },
        USER => points_of(value)?,
        "weibull" => Distribution::Weibull { shape: at("shape")?, scale: at("scale")? },
        _ => return None,
    })
}

/// The list of points of a time of the kind "user", with whether it takes only its points.
fn points_of(value: &Value) -> Option<Distribution> {
    let point = |point: &Value| Some(Point { share: point["probability"].as_f64()?, value: point["value"].as_f64()? });
    let points = value["points"].as_array()?.iter().map(point).collect::<Option<Vec<_>>>()?;
    Some(Distribution::Points { points, between: value["discrete"] != true })
}

/// The time on average of `value`, in its unit, for numbers that are a distribution.
pub(super) fn about(value: &Value) -> Option<f64> {
    let distribution = distribution_of(value)?;
    distribution.fault().is_none().then(|| distribution.about())
}
