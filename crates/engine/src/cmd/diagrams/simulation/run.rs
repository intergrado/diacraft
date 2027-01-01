//! `simulation.check` and `simulation.run`: whether the process on a page can run, and what a run of it comes to. Neither writes to the drawing. The run
//! is also what `simulation.export` writes.

use diacraft_bpmn::model::Position;
use diacraft_doc::Document;
use diacraft_sim::{Ended, Level, NotRun, Progress, Results, Run, Weight, limits, tables};
use serde_json::{Value, json};

use super::{first_scenario, given_level, number_of, opened};
use crate::Session;
use crate::cmd::diagrams::process;
use crate::cmd::optional_text;
use crate::cmd::params::{optional_bool, optional_whole, page_or_first};
use crate::error::{Result, bad, failed};
use crate::solutions::process::graph::{ElementKind, ProcessGraph};
use crate::solutions::process::simulation::{Prepared, answer, prepare};

const CHECK: &str = "simulation.check";
const RUN: &str = "simulation.run";

/// The events of one step of a run. Between two steps a run can be ended.
const STEP: u64 = 200_000;

/// How many of the findings that stop a run are told in its refusal.
const MOST_TOLD: usize = 3;

/// A run that has ended, and what it was asked of.
pub(super) struct Ran {
    pub(super) scenario: Option<String>,
    pub(super) page: u32,
    pub(super) level: Level,
    pub(super) prepared: Prepared,
    pub(super) progress: Progress,
    pub(super) ended: Ended,
    pub(super) results: Results,
}

/// The process a call asks about.
struct Asked {
    scenario: Option<String>,
    page: u32,
    level: Level,
    prepared: Prepared,
}

pub(super) fn check(s: &mut Session, p: &Value) -> Result<Value> {
    let Asked { scenario, page, level, prepared } = asked(s, p, CHECK)?;
    let findings = diacraft_sim::check(&prepared.model, &prepared.scenario, level).map_err(|refusal| failed(CHECK, refusal.to_string()))?;
    Ok(json!({
        "scenario": scenario,
        "page": page,
        "level": number_of(level),
        "can_run": !findings.iter().any(|finding| finding.weight == Weight::Stops),
        "findings": answer::findings(&prepared, &findings),
        "notes": answer::notes(&prepared, &[]),
        "diagram_issues": process::open_issues(s.document_or(CHECK)?),
    }))
}

pub(super) fn run(s: &mut Session, p: &Value) -> Result<Value> {
    let with_tables = optional_bool(p, "tables", RUN)?.unwrap_or(true);
    let Ran { scenario, page, level, prepared, progress, ended, results } = ran(s, p, RUN)?;
    let unit = prepared.scenario.unit;
    let mut answer = json!({
        "scenario": scenario,
        "page": page,
        "level": number_of(level),
        "ended": answer::ended_word(ended),
        "length": { "value": results.at.in_unit(unit), "unit": diacraft_bpsim::unit::write(unit) },
        "created": progress.created,
        "completed": progress.completed,
        "events": progress.events,
        "notes": answer::notes(&prepared, &results.notes),
    });
    if let Some(answer) = answer.as_object_mut().filter(|_| with_tables) {
        answer.insert("tables".to_owned(), json!(answer::tables(&prepared, &tables(&prepared.model, &prepared.scenario, &results))));
    }
    Ok(answer)
}

/// The run that `p` asks of the command `cmd`, made to its end or to the number of events it gives. It takes `scenario`, `page`, `level` and `events`.
pub(super) fn ran(s: &Session, p: &Value, cmd: &str) -> Result<Ran> {
    let most = optional_whole(p, "events", cmd)?.map(u64::from);
    if most.is_some_and(|most| most > limits::MAX_EVENTS) {
        return Err(bad(cmd, "`events` must be a whole number from 0 to 20,000,000"));
    }
    let Asked { scenario, page, level, prepared } = asked(s, p, cmd)?;
    let mut run = Run::new(prepared.model.clone(), prepared.scenario.clone(), level).map_err(|why| failed(cmd, not_run(why)))?;
    let (progress, ended) = loop {
        let progress = run.progress();
        if let Some(ended) = progress.ended {
            break (progress, ended);
        }
        match u32::try_from(most.map_or(STEP, |most| most.saturating_sub(progress.events)).min(STEP)) {
            Ok(events) if events > 0 => {
                run.step(events);
            }
            _ => run.stop(),
        }
    };
    let results = run.results();
    Ok(Ran { scenario, page, level, prepared, progress, ended, results })
}

/// The process that `p` asks about, ready to run: with no scenario named the first that holds no results, if the drawing has one; with no level that of the scenario; with no page the first
/// with a start event.
fn asked(s: &Session, p: &Value, cmd: &str) -> Result<Asked> {
    let doc = s.document_or(cmd)?;
    let simulation = opened(doc, cmd)?;
    let scenario = optional_text(p, "scenario", cmd)?.map(str::to_owned).or_else(|| first_scenario(&simulation));
    let own = simulation.scenarios().iter().find(|head| Some(&head.id) == scenario.as_ref()).map(|head| head.level);
    let level = given_level(p, cmd)?.or(own).unwrap_or(Level::Validation);
    let is_named = p.get("page").is_some_and(|page| !page.is_null());
    let found = if is_named { None } else { first_with_start(doc) };
    let page = found.map_or_else(|| page_or_first(s, p, cmd), Ok)?;
    let prepared = prepare(doc, page, scenario.as_deref(), level).map_err(|problem| problem.into_engine(cmd))?;
    Ok(Asked { scenario, page, level, prepared })
}

/// The first page, in the order of the tabs, on which a start event stands.
fn first_with_start(doc: &Document) -> Option<u32> {
    let is_start = |kind: ElementKind| matches!(kind, ElementKind::Event { position: Position::Start | Position::StartNonInterrupting, .. });
    let has_start = |page: u32| ProcessGraph::read(doc, page).is_ok_and(|graph| graph.elements.iter().any(|element| is_start(element.kind)));
    doc.numbered_pages().map(|page| page.id).find(|page| has_start(*page))
}

/// Why there is no run, in the words of the first findings that stop it.
fn not_run(why: NotRun) -> String {
    match why {
        NotRun::Refused(refusal) => refusal.to_string(),
        NotRun::Stopped(findings) => {
            let stops: Vec<String> = findings.into_iter().filter(|finding| finding.weight == Weight::Stops).map(|finding| finding.words).collect();
            let told = stops.iter().take(MOST_TOLD).map(String::as_str).collect::<Vec<_>>().join(" ");
            let more = stops.len().saturating_sub(MOST_TOLD);
            let rest = if more > 0 { format!(" And {more} more: {CHECK} lists them all.") } else { String::new() };
            told + &rest
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/diagrams/simulation/run/tests.rs"]
mod tests;
