//! The scenarios of a drawing's simulation: `simulation.scenarios`, `.scenario`, `.scenario_add`, `.scenario_set` and `.scenario_delete`.

use diacraft_bpsim::{Changes, Problem, Settings, date};
use serde_json::{Value, json};

use super::{edit, given_level, number_of, params};
use crate::Session;
use crate::cmd::{optional_text, required_text};
use crate::error::{Result, bad};
use crate::solutions::process::simulation::held::{self, Held};
use crate::solutions::process::simulation::words;
use crate::undo_label;

pub(super) fn list(s: &mut Session, _: &Value) -> Result<Value> {
    let doc = s.document_or("simulation.scenarios")?;
    let (heads, unreadable) = match Held::of(doc) {
        Held::Absent => (Vec::new(), None),
        Held::Unreadable(why) => (Vec::new(), Some(held::refusal(doc, why).message)),
        Held::Data(simulation) => (simulation.scenarios().to_vec(), None),
    };
    let listed: Vec<Value> = heads
        .iter()
        .map(|head| {
            json!({
                "scenario": head.id, "name": head.name, "level": number_of(head.level), "entries": head.entries,
                "inherits": head.inherits, "output_of": head.output_of,
            })
        })
        .collect();
    Ok(json!({ "scenarios": listed, "unreadable": unreadable }))
}

pub(super) fn one(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "simulation.scenario";
    let id = required_text(p, "scenario", ID)?;
    let doc = s.document_or(ID)?;
    let none = || bad(ID, words::refusal(Problem::NoScenario(id.to_owned())));
    let simulation = match Held::of(doc) {
        Held::Absent => return Err(none()),
        Held::Unreadable(why) => return Err(held::refusal(doc, why).into_engine(ID)),
        Held::Data(simulation) => simulation,
    };
    let (Some(settings), Some(head)) = (simulation.settings(id), simulation.scenarios().iter().find(|head| head.id == id)) else {
        return Err(none());
    };
    let mut answer = settings_json(&settings);
    if let Some(map) = answer.as_object_mut() {
        map.insert("scenario".to_owned(), json!(head.id));
        map.insert("inherits".to_owned(), json!(head.inherits));
        map.insert("output_of".to_owned(), json!(head.output_of));
        map.insert("kept".to_owned(), json!(simulation.kept(id)));
    }
    Ok(answer)
}

pub(super) fn add(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "simulation.scenario_add";
    let name = optional_text(p, "name", ID)?;
    let copy_of = optional_text(p, "copy_of", ID)?;
    edit(s, undo_label::NEW_SCENARIO, ID, |_, simulation| {
        let id = simulation.add_scenario(name, copy_of).map_err(|problem| bad(ID, words::refusal(problem)))?;
        let name = simulation.scenarios().iter().find(|head| head.id == id).map(|head| head.name.clone());
        Ok((json!({ "scenario": id, "name": name }), true))
    })
}

pub(super) fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "simulation.scenario_set";
    let id = required_text(p, "scenario", ID)?;
    edit(s, undo_label::SCENARIO_SETTINGS, ID, |_, simulation| {
        let refused = |problem: Problem| bad(ID, words::refusal(problem));
        let old = simulation.settings(id).ok_or_else(|| refused(Problem::NoScenario(id.to_owned())))?;
        // A time that is given as a plain number is in the unit the scenario has after the call.
        let changes = changes_of(p, &old, ID)?;
        let changed = simulation.set_settings(id, &changes).map_err(refused)?;
        Ok((json!({ "scenario": id, "changed": changed }), changed))
    })
}

pub(super) fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "simulation.scenario_delete";
    let id = required_text(p, "scenario", ID)?;
    edit(s, undo_label::DELETE_SCENARIO, ID, |_, simulation| {
        let changed = simulation.delete_scenario(id).map_err(|problem| bad(ID, words::refusal(problem)))?;
        Ok((json!({ "scenario": id }), changed))
    })
}

fn settings_json(settings: &Settings) -> Value {
    let span = |span: Option<diacraft_sim::Span>| span.map(|span| json!({ "constant": span.value, "unit": diacraft_bpsim::unit::write(span.unit) }));
    json!({
        "name": settings.name, "description": settings.description, "author": settings.author, "version": settings.version,
        "level": number_of(settings.level), "start": settings.start.map(date::write), "duration": span(settings.duration),
        "time_unit": diacraft_bpsim::unit::write(settings.time_unit), "currency": settings.currency, "seed": settings.seed,
        "replications": settings.replications, "warm_up": span(settings.warm_up),
    })
}

/// What `p` gives of the settings of a scenario that has `old`.
fn changes_of(p: &Value, old: &Settings, cmd: &str) -> Result<Changes> {
    let text = |key: &str| Ok::<_, crate::error::EngineError>(optional_text(p, key, cmd)?.map(str::to_owned));
    // A text given as null is taken out.
    let removable = |key: &str| if p.get(key).is_some_and(Value::is_null) { Ok(Some(String::new())) } else { text(key) };
    let time_unit = optional_text(p, "time_unit", cmd)?.map(|word| params::unit_of(word, cmd)).transpose()?;
    let base = time_unit.unwrap_or(old.time_unit);
    let span = |key: &str| p.get(key).map(|given| params::span(given, base, key, cmd)).transpose();
    let level = given_level(p, cmd)?;
    let start = match p.get("start") {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(at)) if at.is_empty() => Some(None),
        Some(Value::String(at)) => Some(Some(date::read(at).ok_or_else(|| bad(cmd, "`start` must be a date and time such as 2026-03-04T08:00:00"))?)),
        Some(_) => return Err(bad(cmd, "`start` must be a date and time, as text")),
    };
    let seed = match p.get("seed") {
        None | Some(Value::Null) => None,
        Some(seed) => Some(seed.as_i64().ok_or_else(|| bad(cmd, "`seed` must be a whole number of 64 bits"))?),
    };
    let replications = match p.get("replications") {
        None | Some(Value::Null) => None,
        Some(count) => Some(params::count(count, diacraft_bpsim::MAX_REPLICATIONS, Problem::Replications, cmd)?),
    };
    Ok(Changes {
        name: text("name")?,
        description: removable("description")?,
        author: removable("author")?,
        version: removable("version")?,
        level,
        start,
        duration: span("duration")?,
        time_unit,
        currency: text("currency")?,
        seed,
        replications,
        warm_up: span("warm_up")?,
    })
}
