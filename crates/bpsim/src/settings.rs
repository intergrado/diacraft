//! What a scenario takes for itself: its name, its level, its times, its unit and the numbers a run begins with.

use diacraft_sim::{Level, Span, TimeUnit};
use jiff::civil::DateTime;

use crate::limits::MAX_REPLICATIONS;
use crate::schema::DATE_TIME;
use crate::simulation::{Simulation, normal};
use crate::tree::Element;
use crate::value::span;
use crate::{date, number, unit};

/// The seed and the currency of a scenario that states none.
const SEED: i64 = 1;
const CURRENCY: &str = "USD";

/// The settings of a scenario as a run takes them: what it states, else what the scenarios it inherits from do, else the default.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub name: String,
    /// The texts that say something of this scenario alone. They are never inherited, and empty when they are not there.
    pub description: String,
    pub author: String,
    pub version: String,
    pub level: Level,
    /// The date and time, in UTC, that is 0 on the clock of a run.
    pub start: Option<DateTime>,
    pub duration: Option<Span>,
    pub time_unit: TimeUnit,
    pub currency: String,
    pub seed: i64,
    pub replications: u32,
    pub warm_up: Option<Span>,
}

impl Simulation {
    /// The settings of a scenario, `None` when there is none with this id.
    pub fn settings(&self, scenario: &str) -> Option<Settings> {
        let at = self.find(scenario)?;
        let own = self.scenarios.get(at)?;
        let text = |name: &str| own.shell.attrs.get(name).unwrap_or_default().to_owned();
        Some(Settings {
            name: own.name().to_owned(),
            description: text("description"),
            author: text("author"),
            version: text("version"),
            level: own.level(),
            start: self.parameter(at, "Start", |el, _| date_of(el)),
            duration: self.parameter(at, "Duration", |el, unit| span(el, unit).ok().filter(|span| span.value > 0.0)),
            time_unit: self.unit(at),
            currency: self.currency(at),
            seed: self.attribute(at, "seed", |text| text.parse().ok()).unwrap_or(SEED),
            replications: self.attribute(at, "replication", replications).unwrap_or(1),
            warm_up: self.parameter(at, "Warmup", |el, unit| span(el, unit).ok()),
        })
    }

    /// The currency of the scenario `at`: its own word, or that of the first it inherits from that has one.
    pub(crate) fn currency(&self, at: usize) -> String {
        self.attribute(at, "baseCurrencyUnit", |code| is_currency(code).then(|| code.to_owned())).unwrap_or_else(|| CURRENCY.to_owned())
    }

    /// What `read` makes of the attribute `name` of the first scenario along `inherits` whose parameters have one it can read.
    fn attribute<T>(&self, at: usize, name: &str, read: impl Fn(&str) -> Option<T>) -> Option<T> {
        self.chain(at).find_map(|at| read(self.scenarios.get(at)?.parameters()?.attr(name)?))
    }

    /// What `read` makes of the normal value of the parameter `name` of the first scenario along `inherits` that has one it can read. The unit is that scenario's.
    fn parameter<T>(&self, at: usize, name: &str, read: impl Fn(&Element, TimeUnit) -> Option<T>) -> Option<T> {
        self.chain(at).find_map(|at| {
            let parameters = self.scenarios.get(at)?.parameters()?;
            parameters.elements().rev().filter(|el| el.is(name)).filter_map(normal).find_map(|el| read(el, self.unit(at)))
        })
    }
}

/// Whether `code` is a currency: three letters from A to Z.
pub(crate) fn is_currency(code: &str) -> bool {
    code.len() == 3 && code.bytes().all(|byte| byte.is_ascii_uppercase())
}

/// The replications that `text` says, 1 to 1,000.
fn replications(text: &str) -> Option<u32> {
    number::whole(text, MAX_REPLICATIONS).filter(|count| *count > 0)
}

/// The date and time that `el` holds.
fn date_of(el: &Element) -> Option<DateTime> {
    if el.is(DATE_TIME) { el.attr("value").and_then(date::read) } else { None }
}

/// Whether `text` says something as the attribute `name` of a scenario's parameters. Every text does as one that DiaCraft does not read.
pub(crate) fn is_stated(name: &str, text: Option<&str>) -> bool {
    text.is_some_and(|text| match name {
        "seed" => text.parse::<i64>().is_ok(),
        "replication" => replications(text).is_some(),
        "baseTimeUnit" => unit::read(text).is_some(),
        "baseCurrencyUnit" => is_currency(text),
        _ => true,
    })
}
