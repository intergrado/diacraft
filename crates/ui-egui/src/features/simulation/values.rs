//! The values of the shapes selected, as `simulation.values` answers them: read once for a revision, a scenario and a selection, and written by `simulation.set`, one undo step each.

mod distribution;
mod flows;
mod item;
mod key;
mod needs;
mod numbers;
mod points_card;
mod row;
mod time_editor;

use std::sync::Arc;

use item::items_of;

use diacraft_engine::simulation::{Ways, gateway_ways};
use serde_json::{Map, Value, json};

use super::checked::Checked;
use super::level_choice::level_of;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::features::resources::names::Catalogue;
use crate::panes::Typed;

pub(super) use distribution::Draft;
pub(super) use item::Item;
pub(super) use key::Key;
pub(super) use numbers::Numbers;
pub(super) use points_card::PointsCard;

/// How the engine begins the words for a name of Responsible that the drawing's list of resources lacks.
pub(super) const NO_SUCH_NAME: &str = "The drawing has no resource";

/// What a person types that no value holds yet.
#[derive(Default)]
pub(super) struct Drafts {
    /// The text of a box that the engine refused, with the field's name: it stays in the box until it is typed over or Escape gives the old value back.
    refused: Option<(String, String)>,
    /// A distribution whose kind has been chosen and whose numbers are not all there, or a time of another unit than is held.
    time: Option<Draft>,
}

/// Where the value of a row comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Scenario,
    Inherited,
    Shape,
    /// No value is given: what holds without one counts.
    Default,
    /// The shapes selected take it from different places.
    Several,
}

/// What the shapes selected have of one value.
#[derive(Clone, Debug)]
pub(super) struct Common {
    /// The value, which is `None` when the shapes differ, have none or what they have cannot be used.
    pub value: Option<Value>,
    pub differs: bool,
    pub from: Source,
    /// Why a value that is there cannot be used.
    pub unusable: Option<String>,
}

/// What the rows are of: another of any of these is another reading.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Asked {
    generation: u64,
    revision: u64,
    pub page: u32,
    pub ids: Vec<u32>,
    pub scenario: Option<String>,
    level: u8,
}

/// The values of the shapes selected, and what else the rows are drawn from.
#[derive(Debug)]
pub(super) struct Shown {
    pub asked: Asked,
    pub items: Vec<Item>,
    /// The currency of the amounts of money, and the unit of a time that says none.
    pub currency: String,
    pub time_unit: String,
    /// The name of the scenario that values are inherited from.
    pub inherited_from: Option<String>,
    /// The drawing's list of resources.
    pub resources: Catalogue,
    /// The ways of the one gateway selected, and the probability of each of its flows.
    pub gateway: Option<(Ways, Vec<Item>)>,
    pub error: Option<String>,
}

impl Shown {
    /// Whether every shape selected takes some value: a shape that takes none shares nothing with the others.
    fn are_all_read(&self) -> bool {
        self.items.len() == self.asked.ids.len()
    }

    /// Whether something of `key` is held that Clear takes out: a value of the chosen scenario, or one that is there and cannot be used.
    pub(super) fn can_clear(&self, key: Key) -> bool {
        self.items.iter().any(|item| item.can_clear(key))
    }

    /// Why what is held of `key` is not used, each reason once.
    pub(super) fn notes(&self, key: Key) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        for item in &self.items {
            for (_, what) in item.unread.iter().filter(|(parameter, _)| parameter == key.parameter()) {
                if !found.contains(what) {
                    found.push(what.clone());
                }
            }
        }
        found
    }

    /// The values that all the shapes selected take.
    pub(super) fn keys(&self) -> Vec<Key> {
        if !self.are_all_read() {
            return Vec::new();
        }
        Key::ALL.into_iter().filter(|key| !self.items.is_empty() && self.items.iter().all(|item| item.takes.contains(key))).collect()
    }

    /// The values that something is held of that the shapes selected do not take, with why, each once.
    pub(super) fn left_over(&self) -> Vec<(Key, String)> {
        let mut found: Vec<(Key, String)> = Vec::new();
        for item in &self.items {
            for key in Key::ALL.into_iter().filter(|key| !item.takes.contains(key)) {
                if let Some((_, what)) = item.unread.iter().find(|(parameter, _)| parameter == key.parameter())
                    && !found.iter().any(|(known, _)| *known == key)
                {
                    found.push((key, what.clone()));
                }
            }
        }
        found
    }

    /// What the shapes selected have of `key`. A shape that does not take it counts for nothing.
    pub(super) fn common(&self, key: Key) -> Common {
        let mut common: Option<Common> = None;
        for item in &self.items {
            let one = common_of(item, key);
            common = Some(match common {
                None => one,
                Some(mut all) => {
                    if all.value != one.value || all.unusable != one.unusable {
                        all.differs = true;
                        all.value = None;
                    }
                    if all.from != one.from {
                        all.from = Source::Several;
                    }
                    all.unusable = all.unusable.or(one.unusable);
                    all
                }
            });
        }
        common.unwrap_or(Common { value: None, differs: false, from: Source::Default, unusable: None })
    }

    /// Whether every shape selected is an intermediate event, whose interval is the time until it happens.
    pub(super) fn is_wait(&self) -> bool {
        !self.items.is_empty() && self.items.iter().all(|item| item.kind == "intermediate_event")
    }
}

impl DiacraftApp {
    /// The values of the shapes selected, read again when the drawing, its revision, the selection, the scenario or the level is another. None with nothing selected.
    pub(super) fn simulation_values_shown(&mut self, checked: &Checked) -> Option<Arc<Shown>> {
        let Some(asked) = self.what_values_are_asked(checked) else {
            self.ui.simulation.lit = None;
            return None;
        };
        if self.ui.simulation.shown.as_ref().is_none_or(|shown| shown.asked != asked) {
            // What was typed for other shapes, or before the drawing changed, is not for these.
            self.ui.simulation.drafts = Drafts::default();
            if self.ui.simulation.shown.as_ref().is_some_and(|shown| shown.asked.ids != asked.ids) {
                self.ui.simulation.lit = None;
            }
            let shown = self.read_values(asked, checked);
            self.ui.simulation.shown = Some(Arc::new(shown));
        }
        self.ui.simulation.shown.clone()
    }

    /// The values of the shapes `ids` on `page`: those shown, or else read for them. A box sends to the shapes it showed, which need not be those selected now.
    pub(super) fn values_of(&mut self, page: u32, ids: &[u32]) -> Option<Arc<Shown>> {
        let shown = self.ui.simulation.shown.clone()?;
        if shown.asked.page == page && shown.asked.ids == ids {
            return Some(shown);
        }
        let asked = Asked { page, ids: ids.to_vec(), ..shown.asked.clone() };
        let checked = self.simulation_checked()?;
        Some(Arc::new(self.read_values(asked, &checked)))
    }

    fn what_values_are_asked(&self, checked: &Checked) -> Option<Asked> {
        self.session.document()?;
        let page = self.ui.edit.selection_page()?;
        let ids = self.ui.edit.selection().to_vec();
        (!ids.is_empty()).then(|| Asked {
            generation: self.ui.generation,
            revision: self.session.revision(),
            page,
            ids,
            scenario: checked.scenario.as_ref().map(|scenario| scenario.id.clone()),
            level: checked.level,
        })
    }

    fn read_values(&mut self, asked: Asked, checked: &Checked) -> Shown {
        let answer = self.ask_values(&asked, &asked.ids);
        let (items, error) = match answer {
            Ok(answer) => (items_of(&answer), None),
            Err(why) => (Vec::new(), Some(why)),
        };
        let (mut currency, mut time_unit, mut inherited_from) = ("USD".to_owned(), "min".to_owned(), None);
        if let Some(scenario) = &asked.scenario
            && let Ok(settings) = self.session.execute("simulation.scenario", &json!({"scenario": scenario}))
        {
            currency = settings["currency"].as_str().map_or(currency, str::to_owned);
            time_unit = settings["time_unit"].as_str().map_or(time_unit, str::to_owned);
            let parent = settings["inherits"].as_str();
            inherited_from = parent.and_then(|id| checked.scenarios.iter().find(|one| one.id == id)).map(|one| one.name.clone());
        }
        let resources = self.session.execute("bpmn.resources", &json!({})).map_or_else(|_| Catalogue::default(), |answer| Catalogue::of(&answer));
        let gateway = self.read_ways(&asked, &items);
        Shown { asked, items, currency, time_unit, inherited_from, resources, gateway, error }
    }

    /// The answer of `simulation.values` for the shapes `ids` of what is asked.
    fn ask_values(&mut self, asked: &Asked, ids: &[u32]) -> Result<Value, String> {
        let mut params = Map::from_iter([("ids".to_owned(), json!(ids)), ("page".to_owned(), json!(asked.page))]);
        params.extend(asked.scenario.as_ref().map(|id| ("scenario".to_owned(), json!(id))));
        self.session.execute("simulation.values", &Value::Object(params)).map_err(|error| refusal_words(&error))
    }

    /// The ways of the one gateway selected, with the values of their flows.
    fn read_ways(&mut self, asked: &Asked, items: &[Item]) -> Option<(Ways, Vec<Item>)> {
        let [item] = items else { return None };
        if asked.ids.len() != 1 || item.kind != "gateway" {
            return None;
        }
        let ways = gateway_ways(self.session.document()?, asked.page, item.id, asked.scenario.as_deref(), level_of(asked.level))?;
        let flows: Vec<u32> = ways.ways.iter().map(|way| way.flow).collect();
        let values = if flows.is_empty() { Vec::new() } else { self.ask_values(asked, &flows).map(|answer| items_of(&answer)).unwrap_or_default() };
        Some((ways, values))
    }

    /// Writes the value `key` of the shapes `ids` on `page` as one step; `null` takes the scenario's own out. → the words of a refusal.
    pub(super) fn write_value(&mut self, key: Key, value: Value, page: u32, ids: &[u32]) -> Result<(), String> {
        let mut params = Map::from_iter([("ids".to_owned(), json!(ids)), ("page".to_owned(), json!(page))]);
        params.insert(key.word().to_owned(), value);
        let scenario = self.ui.simulation.shown.as_ref().and_then(|shown| shown.asked.scenario.clone());
        params.extend(scenario.map(|id| ("scenario".to_owned(), json!(id))));
        self.execute("simulation.set", &Value::Object(params)).map(|_| ()).map_err(|error| refusal_words(&error))
    }

    /// Sends what was typed in a box of the Simulation pane, by the field's name.
    pub(crate) fn send_simulation_typed(&mut self, typed: Typed) {
        let Some(rest) = typed.name.strip_prefix("simulation.value.") else { return };
        let (word, part) = rest.split_once('.').map_or((rest, None), |(word, part)| (word, Some(part)));
        let at = (typed.page, typed.ids.as_slice());
        match (word, part) {
            ("flow", Some(_)) => self.send_number_typed(Key::Probability, at, &typed.text, &typed.name),
            ("needs", Some(place)) => {
                if let Ok(place) = place.parse() {
                    self.send_quantity_typed(place, at, &typed.text, &typed.name);
                }
            }
            (word, part) => {
                let Some(key) = Key::ALL.into_iter().find(|key| key.word() == word) else { return };
                match part {
                    Some(number) => self.send_time_typed(key, at, number, &typed.text, &typed.name),
                    None => self.send_number_typed(key, at, &typed.text, &typed.name),
                }
            }
        }
    }

    /// Clears the scenario's own value of the shapes `ids`, which gives back what stands behind it. A refusal is told in the status bar.
    pub(super) fn clear_value(&mut self, key: Key, page: u32, ids: &[u32]) {
        self.ui.simulation.drafts = Drafts::default();
        self.field_accepted();
        if let Err(why) = self.write_value(key, Value::Null, page, ids) {
            self.set_notice(&why);
        }
    }
}

/// What one shape has of `key`.
fn common_of(item: &Item, key: Key) -> Common {
    let found = item.values.get(key.word());
    let from = match found.and_then(|found| found["from"].as_str()) {
        Some("scenario") => Source::Scenario,
        Some("inherited") => Source::Inherited,
        Some("shape") => Source::Shape,
        _ => Source::Default,
    };
    let unusable = (from == Source::Default)
        .then(|| item.unread.iter().find(|(parameter, _)| parameter == key.parameter()).map(|(_, what)| what.clone()))
        .flatten();
    let value = found.filter(|_| from != Source::Default && unusable.is_none()).map(|found| found["value"].clone());
    Common { value, differs: false, from, unusable }
}
