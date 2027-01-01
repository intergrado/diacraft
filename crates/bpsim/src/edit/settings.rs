//! A scenario's own settings are changed.

use diacraft_sim::{Level, Span, TimeUnit};
use jiff::civil::DateTime;

use crate::error::Problem;
use crate::limits::{MAX_DESCRIPTION_CHARS, MAX_NAME_CHARS, MAX_REPLICATIONS};
use crate::schema::{DATE_TIME, DURATION};
use crate::settings::{Settings, is_currency};
use crate::simulation::{Change, Simulation, put_in_group, take_in_group};
use crate::tree::Element;
use crate::{date, duration, unit};

/// How many elements a call adds at the most: the parameters with three of them and their values, and DiaCraft's extension with the level.
const MOST: usize = 9;

/// What an edit of the settings gives. What is `None` stays. An empty text takes the scenario's own out, and so does `Some(None)` for a time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Changes {
    pub name: Option<String>,
    pub description: Option<String>,
    pub author: Option<String>,
    pub version: Option<String>,
    pub level: Option<Level>,
    pub start: Option<Option<DateTime>>,
    pub duration: Option<Option<Span>>,
    pub time_unit: Option<TimeUnit>,
    pub currency: Option<String>,
    pub seed: Option<i64>,
    pub replications: Option<u32>,
    pub warm_up: Option<Option<Span>>,
}

impl Simulation {
    /// Changes the settings of a scenario. What it has already, by itself or from the scenario it inherits from, is not written. → whether that changed anything.
    ///
    /// # Errors
    /// The scenario is not there or holds results, or a setting breaks a rule.
    pub fn set_settings(&mut self, scenario: &str, changes: &Changes) -> Result<bool, Problem> {
        let at = self.editable(scenario)?;
        let Some(old) = self.settings(scenario) else { return Err(Problem::NoScenario(scenario.to_owned())) };
        self.judge(at, changes, &old)?;
        self.room_for(MOST, 0)?;
        let mut changed = false;
        if let Some(to) = changes.time_unit.filter(|to| *to != old.time_unit) {
            self.unit_fits(at, to)?;
            self.set_unit(at, to);
            changed |= self.set_parameter_attr(at, "baseTimeUnit", unit::write(to));
        }
        let texts = [
            ("name", &changes.name, &old.name),
            ("description", &changes.description, &old.description),
            ("author", &changes.author, &old.author),
            ("version", &changes.version, &old.version),
        ];
        for (name, new, old) in texts {
            let Some(new) = new.as_ref().filter(|new| *new != old) else { continue };
            let Some(scenario) = self.scenarios.get_mut(at) else { continue };
            changed |= if new.is_empty() { scenario.shell.remove_attr(name) } else { scenario.shell.set_attr(name, new) };
        }
        if let Some(seed) = changes.seed.filter(|seed| *seed != old.seed) {
            changed |= self.set_parameter_attr(at, "seed", &seed.to_string());
        }
        if let Some(count) = changes.replications.filter(|count| *count != old.replications) {
            changed |= self.set_parameter_attr(at, "replication", &count.to_string());
        }
        if let Some(code) = changes.currency.as_ref().filter(|code| **code != old.currency) {
            changed |= self.set_parameter_attr(at, "baseCurrencyUnit", code);
        }
        changed |= self.set_times(at, changes, &old);
        if let Some(level) = changes.level.filter(|level| *level != old.level) {
            let own = self.own.clone();
            let added = self.scenarios.get_mut(at).and_then(|scenario| scenario.state_level(level, &own));
            self.count(Change { added: added.unwrap_or(0), removed: 0 });
            changed |= added.is_some();
        }
        if changed {
            self.edited(at);
            self.refresh();
        }
        Ok(changed)
    }

    /// Refuses the first setting that breaks a rule.
    fn judge(&self, at: usize, changes: &Changes, old: &Settings) -> Result<(), Problem> {
        if let Some(name) = &changes.name {
            self.judge_name(name, Some(at))?;
        }
        let texts = [
            (&changes.description, MAX_DESCRIPTION_CHARS, Problem::Description),
            (&changes.author, MAX_NAME_CHARS, Problem::Author),
            (&changes.version, MAX_NAME_CHARS, Problem::Version),
        ];
        for (text, most, problem) in texts {
            let Some(text) = text else { continue };
            judge_text(text, most, problem)?;
        }
        if changes.currency.as_ref().is_some_and(|code| !is_currency(code)) {
            return Err(Problem::Currency);
        }
        if changes.replications.is_some_and(|count| !(1..=MAX_REPLICATIONS).contains(&count)) {
            return Err(Problem::Replications);
        }
        // One that is written as no time at all, or as one too short to be read again, is none.
        let is_none = |span: Span| duration::write(span).as_deref().and_then(duration::read).is_none_or(|span| span.value == 0.0);
        if changes.duration.flatten().is_some_and(is_none) {
            return Err(Problem::Duration);
        }
        if changes.warm_up.flatten().is_some_and(|span| span.fault().is_some()) {
            return Err(Problem::Time);
        }
        // A file may hold a warm-up as long as the run, and the rest of its settings can be changed all the same.
        let (new_duration, new_warm_up) = (changes.duration.unwrap_or(old.duration), changes.warm_up.unwrap_or(old.warm_up));
        let same = new_duration == old.duration && new_warm_up == old.warm_up;
        let length = |span: Span| unit::converted(span.value, span.unit, TimeUnit::Millisecond);
        match (new_duration, new_warm_up) {
            (Some(run), Some(warm_up)) if !same && length(warm_up) >= length(run) => Err(Problem::WarmUp),
            _ => Ok(()),
        }
    }

    /// Refuses a name that breaks a rule or that another scenario than `at` has, letter case ignored.
    pub(super) fn judge_name(&self, name: &str, at: Option<usize>) -> Result<(), Problem> {
        judge_text(name, MAX_NAME_CHARS, Problem::Name)?;
        let folded = name.trim().to_lowercase();
        if folded.is_empty() {
            return Err(Problem::Name);
        }
        let taken = self.scenarios().iter().enumerate().find(|(other, head)| Some(*other) != at && head.name.to_lowercase() == folded);
        taken.map_or(Ok(()), |(_, head)| Err(Problem::NameTaken(head.name.clone())))
    }

    /// Writes the three times that are given and are others than before.
    fn set_times(&mut self, at: usize, changes: &Changes, old: &Settings) -> bool {
        let start = changes.start.filter(|new| *new != old.start).map(|new| (DATE_TIME, new.map(date::write)));
        let length = |new: Option<Option<Span>>, old: Option<Span>| {
            // 36 hours are a day and a half, whichever a person gives.
            let new = new?.and_then(duration::write);
            (new != old.and_then(duration::write)).then_some((DURATION, new))
        };
        let times = [("Start", start), ("Duration", length(changes.duration, old.duration)), ("Warmup", length(changes.warm_up, old.warm_up))];
        let mut changed = false;
        for (name, new) in times {
            changed |= match new {
                Some((kind, Some(text))) => {
                    self.change_parameters(at, |own| put_in_group(own, name, &|prefix| Element::new(prefix, kind, &[("value", &text)])))
                }
                Some((_, None)) if self.scenarios.get(at).is_some_and(|scenario| scenario.parameters().is_some()) => {
                    self.change_parameters(at, |own| Change { added: 0, removed: take_in_group(own, name) })
                }
                _ => false,
            };
        }
        changed
    }

    /// Gives the parameters of the scenario `at` an attribute.
    fn set_parameter_attr(&mut self, at: usize, name: &str, value: &str) -> bool {
        let mut set = false;
        self.change_parameters(at, |own| {
            set = own.set_attr(name, value);
            Change::default()
        });
        set
    }

    /// Changes the `ScenarioParameters` of the scenario `at`, made when there are none, and counts what that added. → whether an element came or went.
    fn change_parameters(&mut self, at: usize, edit: impl FnOnce(&mut Element) -> Change) -> bool {
        let Some(scenario) = self.scenarios.get_mut(at) else { return false };
        let (Some(own), made) = scenario.parameters_mut() else { return false };
        let change = edit(own);
        self.count(Change { added: change.added.saturating_add(made), removed: change.removed });
        change != Change::default()
    }
}

/// Refuses a text with more than `most` characters, and one with a character that XML has no place for.
fn judge_text(text: &str, most: usize, problem: Problem) -> Result<(), Problem> {
    if text.chars().nth(most).is_some() {
        return Err(problem);
    }
    let stands = |c: char| !matches!(c, '\u{0}'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}');
    if text.chars().all(stands) { Ok(()) } else { Err(Problem::Letters) }
}
