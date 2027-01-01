//! The commands of a drawing's simulation: its scenarios, the values that each shape and resource has in them, and a run of the process on a page, documented in `docs/commands/diagrams.md`.
//!
//! Each command that writes is one undo step, and a call that changes nothing is none. A run writes nothing. What is read where is in `solutions/process/simulation.rs`.

mod export;
mod params;
mod rows_add;
mod run;
mod scenarios;
mod set;
mod values;

use diacraft_bpsim::Simulation;
use diacraft_doc::Document;
use diacraft_sim::Level;
use serde_json::Value;

use crate::Session;
use crate::cmd::params::required_ids;
use crate::cmd::{CommandSpec, has_document};
use crate::error::{Result, bad};
use crate::solutions::process::simulation::held::{self, Held};

/// The most shapes that one call of these commands takes.
const MOST_IDS: usize = 4_096;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    let mut specs = scenario_specs();
    specs.extend(value_specs());
    specs.extend(run_specs());
    specs
}

/// The commands of the scenarios.
fn scenario_specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "simulation.scenarios",
            "List Scenarios",
            ["Process", "Simulation"],
            None,
            "none",
            has_document,
            scenarios::list
        ),
        cmd!(
            query "simulation.scenario",
            "Scenario",
            ["Process", "Simulation"],
            None,
            "scenario: text, the id of the scenario, such as S1. Answers {scenario, name, description, author, version, level, start, duration, time_unit, currency, seed, replications, \
             warm_up, inherits, output_of, kept}: each setting as a run takes it, its own or that of the scenarios it takes values from, and kept names what is held and no run uses: calendars, \
             requests, extensions and properties",
            has_document,
            scenarios::one
        ),
        cmd!(
            "simulation.scenario_add",
            "New Scenario",
            ["Process", "Simulation"],
            None,
            "name: text, optional, 1 to 255 characters, not the name of another scenario letter case ignored (default the first free of Scenario 1, Scenario 2 and so on); copy_of: text, \
             optional, the id of a scenario whose values and settings the new one gets as its own. A drawing holds at most 64 scenarios. Answers {scenario, name}",
            has_document,
            scenarios::add
        ),
        cmd!(
            "simulation.scenario_set",
            "Scenario Settings",
            ["Process", "Simulation"],
            None,
            "scenario: text, the id of the scenario; name: text, optional, unlike the name of any other scenario; description: text, optional, at most 4096 characters, empty takes it out; \
             author: text, optional, at most 255 characters; version: text, optional, at most 255 characters; level: whole number, optional, 1 (arrivals and probabilities), 2 (times too) or \
             3 (resources and costs too); start: text, optional, a date and time such as 2026-03-04T08:00:00 in UTC, null takes it out; duration: number or object, optional, a time above \
             0 as simulation.set takes a constant, null takes it out; time_unit: text, optional, year, day, hour, min, s or ms. A time keeps its meaning and a cost for each time unit is \
             counted for the new one; currency: text, optional, three letters from A to Z, changes no number; seed: whole number, optional; replications: whole number, optional, 1 to 1000; \
             warm_up: number or object, optional, a time of 0 or more and shorter than the duration, null takes it out. Answers {scenario, changed}",
            has_document,
            scenarios::set
        ),
        cmd!(
            "simulation.scenario_delete",
            "Delete Scenario",
            ["Process", "Simulation"],
            None,
            "scenario: text, the id of the scenario. The scenarios that hold the results of its runs go with it. A scenario that another takes values from is kept and the call is refused. \
             Answers {scenario}",
            has_document,
            scenarios::delete
        ),
    ]
}

/// The commands of the values.
fn value_specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "simulation.values",
            "Simulation Values",
            ["Process", "Simulation"],
            None,
            "scenario: text, optional, the id of the scenario (default the first one that holds no results, and a drawing without one answers from its rows and the defaults). Answers \
             {scenario, values, unread, more}: values are {page, id, resource, kind, takes} with each value the element takes as {value, from}, where from is scenario, inherited, shape or \
             default, and takes names those values in their order. A time is {constant, unit} or a distribution with its numbers and unit, and needs are {all} or {any} of {resource, quantity}. unread are {page, id, resource, \
             parameter, what}. At most 4096 elements are answered, and more says that there are others; page: whole number, optional, the one page answered (default every page); ids: \
             array of whole numbers, optional, 1 to 4096 shapes of one page, answered alone; resource: whole number, optional, the one resource answered, by its number; level: whole \
             number, optional, 1 to 3, for which each answer also lists as missing the values of that level and below that come from a default alone.",
            has_document,
            values::values
        ),
        cmd!(
            "simulation.set",
            "Set Simulation Values",
            ["Process", "Simulation"],
            None,
            "scenario: text, optional, the id of the scenario (default the first one that holds no results, and a drawing without one gets one in the same step); page: whole number, optional, \
             the page of the shapes (default the first page that holds them all); ids: array of whole numbers, optional, 1 to 4096 events, activities or sequence flows, each of which must \
             take every value given; resource: whole number, optional, the number of the resource that the values are for; arrivals: whole number, optional, 0 to 1000000000, of a start event or an \
             activity with no incoming flow; probability: number, optional, 0 to 1, of a sequence flow or an event attached to an activity; interval: number or object, optional, the time \
             from one arrival to the next, or until an event happens; time: number or object, optional, the processing time of an activity without content. A time is a number in the \
             scenario's time unit, {constant, unit}, or {distribution, unit} with the distribution's numbers: beta, binomial, erlang, gamma, log_normal, negative_exponential, normal, \
             poisson, triangular, truncated_normal, uniform, user (points of {probability, value}, and discrete) or weibull, with mean, standard_deviation, min, max, mode, shape, scale, k, \
             probability and trials; cost: number, optional, the fixed cost of an activity or a resource; needs: object, optional, {all} or {any} of {resource, quantity}; quantity: whole \
             number, optional, how many units of a resource there are; unit_cost: number, optional, what a resource costs for each time unit. null takes the scenario's own value out. The \
             first fault refuses the whole call. Answers {scenario, changed}",
            has_document,
            set::set
        ),
        cmd!(
            "simulation.rows_add",
            "Add Simulation Rows",
            ["Process", "Simulation"],
            None,
            "ids: array of whole numbers, 1 to 4096 shapes of one page. Each activity gets the Shape Data rows Processing Time and Fixed Cost, and each sequence flow Probability (%), \
             empty, after its last row. A shape that has a row keeps it; page: whole number, optional, the page of the shapes (default the first page that holds them all). Answers {page, \
             changed, added, skipped}: added counts the rows made and skipped the shapes of other kinds",
            has_document,
            rows_add::rows_add
        ),
    ]
}

/// The commands of a run.
fn run_specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "simulation.check",
            "Check Simulation",
            ["Process", "Simulation"],
            None,
            "scenario: text, optional, the id of the scenario (default the first one that holds no results, and a drawing without one is checked with its rows and the defaults); page: whole \
             number, optional, the page the run starts from (default the first page with a start event); level: whole number, optional, 1 (arrivals and probabilities), 2 (times too) or 3 \
             (resources and costs too) (default the scenario's own level, and 1 without a scenario). Answers {scenario, page, level, can_run, findings, notes, diagram_issues}: findings are \
             {weight, kind, page, id, resource, words}, where weight is stops (there is no run), missing (the run takes a default) or warns, and notes are {kind, page, id, resource, \
             parameter, words} of flows and values that a run leaves out. diagram_issues is the number of open issues of the last Check Diagram, null when the drawing was never checked, and \
             stops no run",
            has_document,
            run::check
        ),
        cmd!(
            query "simulation.run",
            "Run Simulation",
            ["Process", "Simulation"],
            None,
            "scenario: text, optional, the id of the scenario, as simulation.check takes it; page: whole number, optional, the page the run starts from (default the first page with a start event); \
             level: whole number, optional, 1, 2 or 3, as simulation.check takes it (default the scenario's own level, and 1 without a scenario); events: whole number, optional, 0 to 20000000, \
             stops the run after that many events (default none, the run goes to its end); tables: true or false, optional, whether the tables are answered (default true). Checks the process \
             and runs it to its end in this one call, which can take many seconds for a million tokens. Nothing is written to the drawing. Answers {scenario, page, level, ended, length, \
             created, completed, events, notes, tables}, where ended is done, duration, stopped, limit_tokens, limit_events or limit_time, length is {value, unit}, and tables are {name, \
             columns, rows} of the processes, the elements, the resources and the run, each row a list of values in the order of the columns, times in the scenario's time unit and shares from \
             0 to 1. Refused in words when a finding of simulation.check stops the run",
            has_document,
            run::run
        ),
        cmd!(
            "simulation.export",
            "Export Simulation Results",
            ["Process", "Simulation"],
            None,
            "path: text, the file to write, whose name ends in .xlsx, .csv or .tsv, or in .txt with format csv or tsv, and which is not the drawing's own file. Another end is refused. The file is written whole or not at all; \
             format: text, optional, xlsx, csv or tsv (default by the end of path, which it may not contradict). A workbook (xlsx) has a sheet for each table of the run, and csv and tsv have one table; \
             table: text, optional, only with csv and tsv, processes, elements, resources or run (default elements); scenario: text, optional, the id of the scenario, as simulation.run takes it; \
             page: whole number, optional, the page the run starts from, as simulation.run takes it; level: whole number, optional, 1, 2 or 3, as simulation.run takes it; \
             events: whole number, optional, 0 to 20000000, stops the run after that many events, so that a run a person stopped is made again. Answers {path, format, tables, bytes, ended, \
             notes}, where tables are {name, rows} of the tables written and notes are those of the check and of the run, and then of texts that were cut or got a quote before them because a \
             spreadsheet would run them. The numbers are those of simulation.run. Times stand in the scenario's time unit and amounts of money in its currency, both named in the headings. A \
             share is a percentage with one decimal shown in a workbook and a number from 0 to 1 in csv and tsv, whose heading then ends in (share). The file is at most 64 MiB. Nothing is \
             written to the drawing and no undo step is made",
            has_document,
            export::export
        ),
    ]
}

/// The simulation of `doc`, an empty one for a drawing that has none.
fn opened(doc: &Document, cmd: &str) -> Result<Simulation> {
    match Held::of(doc) {
        Held::Absent => Ok(held::empty_for(doc)),
        Held::Unreadable(why) => Err(held::refusal(doc, why).into_engine(cmd)),
        Held::Data(simulation) => Ok(simulation),
    }
}

/// The shape numbers that `ids` holds, 1 to [`MOST_IDS`] of them.
fn ids_of(p: &Value, cmd: &str) -> Result<Vec<u32>> {
    let count = p.get("ids").and_then(Value::as_array).map(Vec::len);
    if count.is_some_and(|count| !(1..=MOST_IDS).contains(&count)) {
        return Err(bad(cmd, format!("`ids` must hold between 1 and {MOST_IDS} shape ids")));
    }
    required_ids(p, "ids", cmd)
}

/// The id of the first scenario that holds no results of a run.
fn first_scenario(simulation: &Simulation) -> Option<String> {
    simulation.scenarios().iter().find(|head| head.output_of.is_none()).map(|head| head.id.clone())
}

/// The level that `p` gives, if it gives one.
fn given_level(p: &Value, cmd: &str) -> Result<Option<Level>> {
    match p.get("level") {
        None | Some(Value::Null) => Ok(None),
        Some(level) => match level.as_u64() {
            Some(1) => Ok(Some(Level::Validation)),
            Some(2) => Ok(Some(Level::Time)),
            Some(3) => Ok(Some(Level::Resources)),
            _ => Err(bad(cmd, "`level` must be 1, 2 or 3")),
        },
    }
}

fn number_of(level: Level) -> u32 {
    match level {
        Level::Validation => 1,
        Level::Time => 2,
        Level::Resources => 3,
    }
}

/// One undo step `label` that edits the simulation: `change` says what it answers and whether it changed anything. Nothing is written when it did not.
fn edit(s: &mut Session, label: &str, cmd: &str, change: impl FnOnce(&Document, &mut Simulation) -> Result<(Value, bool)>) -> Result<Value> {
    s.edit_if(label, |doc| {
        let mut simulation = opened(doc, cmd)?;
        let (mut answer, changed) = change(doc, &mut simulation)?;
        let changed = changed && held::put(doc, simulation).map_err(|problem| problem.into_engine(cmd))?;
        if let Some(said) = answer.get_mut("changed") {
            *said = Value::Bool(changed);
        }
        Ok((answer, changed))
    })
}
