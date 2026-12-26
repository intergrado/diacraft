//! `diacraft-cli simulate`: a run of the process on a page of a drawing, printed as a table of tab-separated text or written as a file, and the list of the drawing's scenarios.
//!
//! The drawing is opened by `file.open` in a session of this process, as `report` opens it. `simulation.check` takes the choices of the line and says which scenario, page and level they come to, and
//! what stops the run. A file is written by `simulation.export`. The table on standard output is the text of that export's `.tsv` file, of the same run made here, so a program reads one form from both.

use std::collections::HashMap;
use std::path::Path;

use diacraft_engine::prefs::hidden_escaped;
use diacraft_engine::simulation::{At, Cell, LeftOut, Level, NodeId, Note, Place, Run, SimulationSheet, TableName, prepare, sheet, tables};
use diacraft_engine::{Session, shown};
use serde_json::{Map, Value, json};

use crate::args::SimulateArgs;
use crate::convert::engine_words;
use crate::export::{no_such_page, refuse_the_drawing_itself};
use crate::open_notes::OpenNotes;
use crate::{Failure, say, write_answer, write_text};

/// The events of one step of a run.
const STEP: u32 = 200_000;

/// The most characters of a name in a line of standard error.
const MOST_NAME: usize = 80;

/// The most characters of the words of a finding, a note or a refusal.
const MOST_WORDS: usize = 1_000;

/// What the line asks to be run, as `simulation.check` settled it.
struct Asked {
    scenario: Option<String>,
    page: u32,
    level: Level,
}

pub fn run(args: SimulateArgs) -> Result<(), Failure> {
    let (mut session, opened) = open(&args.file)?;
    if args.list {
        return write_text(&scenario_lines(&scenarios(&mut session)?));
    }
    if let Some(out) = &args.out {
        refuse_the_drawing_itself(&args.file, out)?;
    }
    for sentence in opened.sentences() {
        say(std::io::stderr(), &format!("{sentence}\n"));
    }
    let asked = check(&mut session, &args)?;
    match args.out.as_deref() {
        Some(out) => write_file(&mut session, &args, &asked, out),
        None => print_table(&session, &args, &asked),
    }
}

/// The drawing open in a session of this process, and what its open left out. A template is the file itself.
fn open(file: &str) -> Result<(Session, OpenNotes), Failure> {
    let mut session = crate::new_session();
    let opened = session
        .execute("file.open", &json!({ "path": file, "edit_template": true }))
        .map_err(|e| Failure::Message(format!("cannot open the drawing: {}", engine_words(&e))))?;
    let name = Path::new(file).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    Ok((session, OpenNotes::of_answer(name, &opened)))
}

/// The answer of the command `id`, or `what` could not be done with the engine's words.
fn execute(session: &mut Session, id: &str, params: Map<String, Value>, what: &str) -> Result<Value, Failure> {
    session.execute(id, &Value::Object(params)).map_err(|e| Failure::Message(format!("{what}: {}", engine_words(&e))))
}

/// The scenarios of the drawing, in their order.
fn scenarios(session: &mut Session) -> Result<Vec<Value>, Failure> {
    let told = execute(session, "simulation.scenarios", Map::new(), "cannot read the scenarios")?;
    if let Some(why) = told["unreadable"].as_str() {
        return Err(Failure::Message(shown(why, MOST_WORDS)));
    }
    Ok(told["scenarios"].as_array().cloned().unwrap_or_default())
}

/// One line for each scenario: its id, its level and its name.
fn scenario_lines(list: &[Value]) -> String {
    let line = |scenario: &Value| {
        let text = |key: &str| one_line(scenario[key].as_str().unwrap_or_default());
        format!("{}\t{}\t{}\n", text("scenario"), scenario["level"], text("name"))
    };
    hidden_escaped(list.iter().map(line).collect())
}

/// The id of the scenario that `word` names: by its id, else by its name in any letter case.
fn scenario_id(session: &mut Session, word: &str) -> Result<String, Failure> {
    let list = scenarios(session)?;
    let by_id = list.iter().find(|scenario| scenario["scenario"] == word);
    let lower = word.to_lowercase();
    let by_name = || list.iter().find(|scenario| scenario["name"].as_str().is_some_and(|name| name.to_lowercase() == lower));
    let found = by_id.or_else(by_name).and_then(|scenario| scenario["scenario"].as_str());
    found.map(str::to_owned).ok_or_else(|| Failure::Message(format!("there is no scenario `{}`: --list names them", shown(word, MOST_NAME))))
}

/// The `ID` of the page that `--page` counts as `number`.
fn page_id(session: &Session, number: usize) -> Result<u32, Failure> {
    let doc = session.document().ok_or_else(|| no_such_page(0, number))?;
    Ok(doc.page_numbered(number).ok_or_else(|| no_such_page(doc.pages.len(), number))?.id)
}

/// What the line asks to be run, or the findings that stop it.
fn check(session: &mut Session, args: &SimulateArgs) -> Result<Asked, Failure> {
    let mut params = Map::new();
    if let Some(word) = &args.scenario {
        params.insert("scenario".to_owned(), Value::from(scenario_id(session, word)?));
    }
    if let Some(level) = args.level {
        params.insert("level".to_owned(), Value::from(number_of(level)));
    }
    if let Some(number) = args.page {
        params.insert("page".to_owned(), Value::from(page_id(session, number)?));
    }
    let told = execute(session, "simulation.check", params, "cannot simulate")?;
    let asked =
        asked_of(&told).ok_or_else(|| Failure::Message("internal error: the check told no page or level (please report this bug)".to_owned()))?;
    if told["can_run"] == Value::Bool(true) { Ok(asked) } else { Err(cannot_run(session, &asked, &told)) }
}

/// The scenario, the page and the level of an answer of `simulation.check`.
fn asked_of(told: &Value) -> Option<Asked> {
    let level = match told["level"].as_u64()? {
        1 => Level::Validation,
        2 => Level::Time,
        3 => Level::Resources,
        _ => return None,
    };
    let page = u32::try_from(told["page"].as_u64()?).ok()?;
    Some(Asked { scenario: told["scenario"].as_str().map(str::to_owned), page, level })
}

fn number_of(level: Level) -> u32 {
    match level {
        Level::Validation => 1,
        Level::Time => 2,
        Level::Resources => 3,
    }
}

/// Every finding that stops the run, one a line, by its page and its shape.
fn cannot_run(session: &Session, asked: &Asked, told: &Value) -> Failure {
    let names = element_names(session, asked);
    let stops = told["findings"].as_array().into_iter().flatten().filter(|finding| finding["weight"] == "stops");
    let lines: Vec<String> = stops.map(|finding| finding_line(session, asked, &names, finding)).collect();
    Failure::Message(format!("the process cannot run:\n{}", lines.join("\n")))
}

/// The names of the elements of the process, by page and shape: none when they cannot be had, and then the lines name no shape.
fn element_names(session: &Session, asked: &Asked) -> HashMap<(u32, u32), String> {
    let Some(doc) = session.document() else { return HashMap::new() };
    let Ok(prepared) = prepare(doc, asked.page, asked.scenario.as_deref(), asked.level) else { return HashMap::new() };
    let named = prepared.model.nodes.iter().enumerate().filter(|(_, node)| !node.name.is_empty());
    let placed = named.filter_map(|(at, node)| match prepared.place(At::Node(NodeId(u32::try_from(at).ok()?))) {
        Some(Place::Shape { page, id }) => Some(((page, id), node.name.clone())),
        _ => None,
    });
    placed.collect()
}

/// `Page-1, Check invoice: words`, or `Page-1: words` for a finding about no shape.
fn finding_line(session: &Session, asked: &Asked, names: &HashMap<(u32, u32), String>, finding: &Value) -> String {
    let number = |key: &str| finding[key].as_u64().and_then(|number| u32::try_from(number).ok());
    let page = number("page").unwrap_or(asked.page);
    let page_name = session.document().and_then(|doc| doc.page(page)).map_or_else(String::new, |page| shown(&page.name, MOST_NAME));
    let words = shown(finding["words"].as_str().unwrap_or_default(), MOST_WORDS);
    match number("id").and_then(|id| names.get(&(page, id))) {
        Some(name) => format!("{page_name}, {}: {words}", shown(name, MOST_NAME)),
        None => format!("{page_name}: {words}"),
    }
}

/// Runs the process to its end and prints the table asked for, the elements without `--table`; what a person should know goes to standard error.
fn print_table(session: &Session, args: &SimulateArgs, asked: &Asked) -> Result<(), Failure> {
    let doc = session.document().ok_or_else(|| Failure::Message("cannot open the drawing: it holds no document".to_owned()))?;
    let prepared = prepare(doc, asked.page, asked.scenario.as_deref(), asked.level).map_err(|p| Failure::Message(shown(&p.message, MOST_WORDS)))?;
    let mut run = Run::new(prepared.model.clone(), prepared.scenario.clone(), asked.level)
        .map_err(|_| Failure::Message("the process cannot run".to_owned()))?;
    while run.progress().ended.is_none() {
        run.step(STEP);
    }
    let results = run.results();
    let made = tables(&prepared.model, &prepared.scenario, &results);
    let sheets: Vec<SimulationSheet> = made.iter().map(|table| sheet(table, prepared.scenario.unit, &prepared.currency)).collect();
    let wanted = args.table.unwrap_or(TableName::Elements);
    let table = sheets.iter().find(|sheet| sheet.name == wanted).ok_or_else(|| no_table(wanted))?;
    write_text(&text_of(table)?)?;
    for line in run_lines(&sheets, &prepared.notes, &results.notes) {
        say(std::io::stderr(), &format!("{line}\n"));
    }
    Ok(())
}

/// Why nothing is printed of a table that the run has not.
fn no_table(wanted: TableName) -> Failure {
    let name = wanted.words().to_lowercase();
    Failure::Message(format!("the run has no table of {name}: a table with no row is left out, and resources have one at level 3"))
}

/// The table as text for standard output: a control character of a name is a blank, and a character that shows nothing is written as an escape, as in the program's other lines.
fn text_of(table: &SimulationSheet) -> Result<String, Failure> {
    let mut table = table.clone();
    for cell in table.rows.iter_mut().flatten() {
        if let Cell::Text(text) = cell {
            *text = one_line(text);
        }
    }
    table.tab_text().map(hidden_escaped).map_err(|why| Failure::Message(shown(&why, MOST_WORDS)))
}

/// `text` with a blank in place of each control character.
fn one_line(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect()
}

/// The length of the run, how it ended and the notes, one a line.
fn run_lines(sheets: &[SimulationSheet], left_out: &[LeftOut], notes: &[Note]) -> Vec<String> {
    let of_run = sheets.iter().find(|sheet| sheet.name == TableName::Run);
    let mut lines: Vec<String> = of_run.into_iter().flat_map(|sheet| &sheet.rows).filter_map(|row| length_or_end(row)).collect();
    let words = left_out.iter().map(|note| &note.words).chain(notes.iter().map(|note| &note.words));
    lines.extend(words.map(|words| format!("Note: {}", shown(words, MOST_WORDS))));
    lines
}

/// The line of a row of the table of the run that tells its length or how it ended.
fn length_or_end(row: &[Cell]) -> Option<String> {
    match row {
        [Cell::Text(item), Cell::Time(number)] => Some(format!("{item}: {number}")),
        [Cell::Text(item), Cell::Text(words)] if item == "Ended" => Some(format!("{item}: {words}")),
        _ => None,
    }
}

/// Writes the file at `out` by `simulation.export`, prints its answer as one JSON line, and says on standard error that the run ended at a limit and what the notes are.
fn write_file(session: &mut Session, args: &SimulateArgs, asked: &Asked, out: &str) -> Result<(), Failure> {
    let mut params = Map::new();
    params.insert("path".to_owned(), Value::from(out));
    params.insert("page".to_owned(), Value::from(asked.page));
    params.insert("level".to_owned(), Value::from(number_of(asked.level)));
    if let Some(scenario) = &asked.scenario {
        params.insert("scenario".to_owned(), Value::from(scenario.as_str()));
    }
    if let Some(table) = args.table {
        params.insert("table".to_owned(), Value::from(table.words().to_lowercase()));
    }
    let answer = execute(session, "simulation.export", params, "cannot write the results")?;
    write_answer(&answer)?;
    if let Some(limit) = answer["ended"].as_str().and_then(|ended| ended.strip_prefix("limit_")) {
        let limit = if limit == "events" { "steps" } else { limit };
        say(std::io::stderr(), &format!("The run ended at the limit of {limit}.\n"));
    }
    for note in answer["notes"].as_array().into_iter().flatten() {
        say(std::io::stderr(), &format!("Note: {}\n", shown(note["words"].as_str().unwrap_or_default(), MOST_WORDS)));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-cli/src/simulate/tests.rs"]
mod tests;
