//! What the check found of the process, kept for what it was asked of.

use std::sync::Arc;

use diacraft_engine::simulation::Weight;
use serde_json::{Map, Value, json};

use super::level_choice::LEAST;
use super::marks::{self, Marked};
use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;

/// The most rows that a frame draws, and the most marks: a check can find thousands of things.
pub(super) const MOST_ROWS: usize = 300;

/// One thing the check found.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Found {
    pub weight: Weight,
    /// The shape it is about, with its page. None for a resource and for the process as a whole.
    pub shape: Option<(u32, u32)>,
    pub words: String,
}

/// A scenario of the drawing.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Listed {
    pub id: String,
    pub name: String,
}

/// What a check is asked of: another of any of these is another check.
#[derive(Clone, Debug, PartialEq)]
struct Asked {
    generation: u64,
    revision: u64,
    page: u32,
    scenario: Option<String>,
    level: Option<u8>,
}

/// The answers of `simulation.scenarios` and `simulation.check`.
#[derive(Debug)]
pub(super) struct Checked {
    asked: Asked,
    /// The scenarios that a run can take, in the drawing's order.
    pub scenarios: Vec<Listed>,
    /// Those that hold the results of a run, which nothing takes: each by the name of the scenario whose results they are.
    pub results: Vec<String>,
    /// Why the data of the drawing's simulation cannot be read. No scenario is offered then, and no edit.
    pub unreadable: Option<String>,
    /// The scenario that was checked. None: the drawing has none.
    pub scenario: Option<Listed>,
    pub level: u8,
    /// What was found: what stops a run first, then what is missing, then what is only told.
    pub found: Vec<Found>,
    /// The same by shape, for the signs on the page.
    pub marked: Vec<Marked>,
    /// Why nothing could be checked.
    pub error: Option<String>,
}

impl Checked {
    /// Why there can be no run: the first thing that stops one.
    pub(super) fn stop(&self) -> Option<&str> {
        let first = self.found.first().filter(|found| found.weight == Weight::Stops);
        self.error.as_deref().or_else(|| first.map(|found| found.words.as_str()))
    }

    /// How many things were found of that weight.
    pub(super) fn count(&self, weight: Weight) -> usize {
        self.found.iter().filter(|found| found.weight == weight).count()
    }

    fn read(asked: Asked, scenarios: &Value, answer: Result<Value, String>) -> Checked {
        let listed: Vec<Listed> = scenarios["scenarios"].as_array().into_iter().flatten().filter_map(scenario_of).collect();
        let (answer, error) = match answer {
            Ok(answer) => (answer, None),
            Err(why) => (Value::Null, Some(why)),
        };
        let checked = answer["scenario"].as_str().map(str::to_owned).or_else(|| asked.scenario.clone());
        let mut found: Vec<Found> = answer["findings"].as_array().into_iter().flatten().filter_map(found_of).collect();
        // A stable sort: things of one weight keep the order of the check, which is that of the elements.
        found.sort_by_key(|found| rank(found.weight));
        Checked {
            scenario: listed.iter().find(|one| Some(&one.id) == checked.as_ref()).cloned(),
            scenarios: listed,
            results: scenarios["scenarios"].as_array().into_iter().flatten().filter_map(|one| results_of(one, scenarios)).collect(),
            unreadable: scenarios["unreadable"].as_str().map(str::to_owned),
            level: answer["level"].as_u64().and_then(|level| u8::try_from(level).ok()).or(asked.level).unwrap_or(LEAST),
            marked: marks::marked(&found),
            found,
            error,
            asked,
        }
    }
}

impl DiacraftApp {
    /// What the check found as things stand, read again when the drawing, its revision, the page, the scenario or the level is another. None while the view is off.
    pub(super) fn simulation_checked(&mut self) -> Option<Arc<Checked>> {
        if self.ui.simulation.on() && self.simulation_checked_now().is_none() {
            self.read_the_check();
        }
        self.simulation_checked_now().cloned()
    }

    /// The same as last read, or none when it was read of something else.
    pub(super) fn simulation_checked_now(&self) -> Option<&Arc<Checked>> {
        let asked = self.what_a_check_is_asked()?;
        self.ui.simulation.checked.as_ref().filter(|checked| checked.asked == asked)
    }

    fn read_the_check(&mut self) {
        let scenarios = self.session.execute("simulation.scenarios", &json!({})).unwrap_or(Value::Null);
        // A scenario that is gone, as an undo takes one, is chosen no more.
        let is_there = |id: &String| scenarios["scenarios"].as_array().into_iter().flatten().any(|one| one["scenario"].as_str() == Some(id));
        self.ui.simulation.scenario = self.ui.simulation.scenario.take().filter(is_there);
        let Some(asked) = self.what_a_check_is_asked() else { return };
        let mut params = Map::new();
        params.insert("page".to_owned(), json!(asked.page));
        params.extend(asked.scenario.as_ref().map(|id| ("scenario".to_owned(), json!(id))));
        params.extend(asked.level.map(|level| ("level".to_owned(), json!(level))));
        let answer = self.session.execute("simulation.check", &Value::Object(params)).map_err(|e| refusal_words(&e));
        self.ui.simulation.checked = Some(Arc::new(Checked::read(asked, &scenarios, answer)));
    }

    fn what_a_check_is_asked(&self) -> Option<Asked> {
        self.session.document()?;
        let state = &self.ui.simulation;
        Some(Asked {
            generation: self.ui.generation,
            revision: self.session.revision(),
            page: state.page?,
            scenario: state.scenario.clone(),
            level: state.level,
        })
    }
}

/// Where a weight stands in the list.
fn rank(weight: Weight) -> u8 {
    match weight {
        Weight::Stops => 0,
        Weight::Missing => 1,
        Weight::Warns => 2,
    }
}

/// A scenario of the answer, unless it holds the results of a run.
fn scenario_of(one: &Value) -> Option<Listed> {
    let text = |key: &str| one[key].as_str().map(str::to_owned);
    one["output_of"].is_null().then_some(())?;
    Some(Listed { id: text("scenario")?, name: text("name")? })
}

/// The name of the scenario whose results `one` holds, when it holds results. A source that is gone leaves the name of `one`.
fn results_of(one: &Value, scenarios: &Value) -> Option<String> {
    let of = one["output_of"].as_str()?;
    let source = scenarios["scenarios"].as_array().into_iter().flatten().find(|other| other["scenario"].as_str() == Some(of));
    let name = source.and_then(|source| source["name"].as_str()).or_else(|| one["name"].as_str());
    name.map(str::to_owned)
}

fn found_of(finding: &Value) -> Option<Found> {
    let weight = match finding["weight"].as_str()? {
        "stops" => Weight::Stops,
        "missing" => Weight::Missing,
        "warns" => Weight::Warns,
        _ => return None,
    };
    Some(Found { weight, shape: id_of(finding, "page").zip(id_of(finding, "id")), words: finding["words"].as_str()?.to_owned() })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/simulation/checked/tests.rs"]
mod tests;
