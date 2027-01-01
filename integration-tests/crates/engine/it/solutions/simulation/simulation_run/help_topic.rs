//! The example of the help topic "Simulate a process", made from its template by commands: every number that the topic prints is one that a run gives, at the three levels and with the second
//! clerk. When a run gives another number, the test names the line of the topic to mend.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{cell, minutes};
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::template::bpmn_pool::{ids_in_order, started, text_of};

const PATH: &str = "help/topics/shapes/process-simulation.md";

const TOPIC: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../help/topics/shapes/process-simulation.md"));

/// The page of the commands, whose example is the same drawing.
const COMMANDS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/commands/diagrams.md"));

const ARRIVALS: u32 = 100;

/// The minutes from one request to the next.
const INTERVAL: u32 = 30;

/// The percentage of the requests that are declined.
const DECLINED: u32 = 20;

/// What a clerk costs for each minute of work.
const COST: f64 = 0.5;

/// The two tasks that the clerk does.
const CLERKS_TASKS: [&str; 2] = ["Choose a supplier", "Place the order"];

/// A number that the topic prints, and where it says to find it: "**Elements**: Request declined, **Tokens completed**".
struct Printed {
    line: usize,
    table: &'static str,
    row: &'static str,
    column: &'static str,
    /// The number of each run, in the order of the columns of the topic's table.
    results: Vec<&'static str>,
}

/// The drawing of the topic, taken as far as one of its parts.
struct Example {
    s: Session,
    scenario: String,
}

impl Printed {
    fn of(line: usize, text: &'static str) -> Option<Printed> {
        let mut cells = cells_of(text)?.into_iter();
        let (table, rest) = cells.next()?.strip_prefix("**")?.split_once("**: ")?;
        let (row, column) = rest.strip_suffix("**")?.rsplit_once(", **")?;
        Some(Printed { line, table, row, column, results: cells.collect() })
    }

    fn place(&self) -> String {
        format!("{}, {}, {}", self.table, self.row, self.column)
    }

    /// What the window shows in this place of the results `answer`.
    fn given(&self, answer: &Json) -> String {
        let told = cell(answer, self.table, self.row, self.column);
        let number = told.as_f64().unwrap_or_else(|| panic!("{PATH}:{}: {} is no number: {told}", self.line, self.place()));
        match self.column {
            "Utilization" => format!("{:.1} %", number * 100.0),
            cost if cost.contains("cost") => {
                let cents = (number * 100.0).round() as u64;
                format!("{}.{:02}", thousands(cents / 100), cents % 100)
            }
            time if time.ends_with(" time") || time.starts_with("Waiting") || self.row == "Length" => duration(number),
            _ => thousands(number as u64),
        }
    }
}

impl Example {
    /// "A first run": the template, a scenario, the arrivals and the share of the requests that are declined.
    fn first_run() -> Example {
        let mut s = started("bpmn_purchase_request", "us");
        let scenario = scenario_of(&run(&mut s, "simulation.scenario_add", json!({})));
        let mut example = Example { s, scenario };
        example.set(&["Item needed"], json!({"arrivals": ARRIVALS}));
        example.set(&["No"], json!({"probability": f64::from(DECLINED) / 100.0}));
        example
    }

    /// "Add times": the interval, and the time of each task from the topic's own table.
    fn with_times() -> Example {
        let mut example = Example::first_run();
        example.change(json!({"level": 2}));
        example.set(&["Item needed"], json!({"interval": minutes(f64::from(INTERVAL))}));
        let times: Vec<(&str, f64)> = part("times")
            .into_iter()
            .filter_map(|(_, line)| match cells_of(line)?[..] {
                [task, time] => Some((task, time.strip_suffix(" min")?.parse().ok()?)),
                _ => None,
            })
            .filter(|(task, _)| !task.starts_with("**"))
            .collect();
        assert_eq!(times.len(), 6, "the topic gives a time to each task of the process");
        for (task, time) in times {
            example.set(&[task], json!({"time": minutes(time)}));
        }
        example
    }

    /// "Add people and costs": one clerk, whom two tasks need.
    fn with_a_clerk() -> Example {
        let mut example = Example::with_times();
        example.change(json!({"level": 3}));
        run(&mut example.s, "bpmn.resource_add", json!({"name": "Clerk"}));
        example.set_clerks(json!({"quantity": 1, "unit_cost": COST}));
        example.set(&CLERKS_TASKS, json!({"needs": {"all": [{"resource": 1, "quantity": 1}]}}));
        example
    }

    /// "Compare two ways of working": a copy of the scenario with a second clerk, which is then the one that runs.
    fn copy_with_a_second_clerk(&mut self) {
        self.change(json!({"name": "One clerk"}));
        let copy = run(&mut self.s, "simulation.scenario_add", json!({"name": "Two clerks", "copy_of": self.scenario}));
        self.scenario = scenario_of(&copy);
        self.set_clerks(json!({"quantity": 2}));
    }

    /// Gives the shapes that hold the words `names` the values `values`.
    fn set(&mut self, names: &[&str], mut values: Json) {
        let d = doc(&self.s);
        let ids = ids_in_order(d);
        let id_of = |name: &&str| *ids.iter().find(|id| text_of(d, **id) == **name).unwrap_or_else(|| panic!("the drawing has no {name}"));
        values["ids"] = names.iter().map(id_of).collect();
        values["page"] = json!(1);
        values["scenario"] = json!(self.scenario);
        run(&mut self.s, "simulation.set", values);
    }

    fn set_clerks(&mut self, mut values: Json) {
        values["resource"] = json!(1);
        values["scenario"] = json!(self.scenario);
        run(&mut self.s, "simulation.set", values);
    }

    fn change(&mut self, mut settings: Json) {
        settings["scenario"] = json!(self.scenario);
        run(&mut self.s, "simulation.scenario_set", settings);
    }

    /// The answer of a run of the scenario at its own level.
    fn answer(&mut self) -> Json {
        run(&mut self.s, "simulation.run", json!({"scenario": self.scenario}))
    }
}

/// The cells of a line that is a row of a table.
fn cells_of(line: &str) -> Option<Vec<&str>> {
    Some(line.strip_prefix("| ")?.strip_suffix(" |")?.split(" | ").collect())
}

/// The lines of the part of the topic under the heading with the anchor `anchor`, with their numbers.
fn part(anchor: &str) -> Vec<(usize, &'static str)> {
    let lines = TOPIC.lines().enumerate().map(|(at, line)| (at + 1, line));
    let of_part: Vec<_> = lines.skip_while(|(_, line)| !line.ends_with(&format!("{{#{anchor}}}"))).collect();
    let end = of_part.iter().skip(1).position(|(_, line)| line.starts_with("## ")).map_or(of_part.len(), |at| at + 1);
    assert!(end > 1, "{PATH} has no part {anchor}");
    of_part[..end].to_vec()
}

/// `number` with a comma after each three digits, as the tables of results show a count.
fn thousands(number: u64) -> String {
    match number {
        0..1_000 => number.to_string(),
        _ => format!("{},{:03}", thousands(number / 1_000), number % 1_000),
    }
}

/// So many minutes as the tables of results show a time: in the longest unit that it holds and the next shorter one.
fn duration(minutes: f64) -> String {
    const UNITS: [(u64, &str); 4] = [(24 * 60 * 60, "d"), (60 * 60, "h"), (60, "min"), (1, "s")];
    let longest = |seconds: u64| UNITS.iter().position(|(unit, _)| seconds >= *unit).unwrap_or(2);
    let seconds = (minutes * 60.0).round() as u64;
    let step = UNITS.get(longest(seconds) + 1).map_or(1, |(unit, _)| *unit);
    let rounded = (seconds + step / 2) / step * step;
    let (unit, symbol) = UNITS[longest(rounded)];
    let whole = format!("{} {symbol}", rounded / unit);
    match UNITS.get(longest(rounded) + 1).map(|(next, symbol)| (rounded % unit / next, symbol)) {
        Some((rest, symbol)) if rest > 0 => format!("{whole} {rest} {symbol}"),
        _ => whole,
    }
}

/// Fails with the line of each number of the part `anchor` that is not the one that the run in its column gives.
fn assert_printed(anchor: &str, count: usize, answers: &[&Json]) {
    let printed: Vec<Printed> = part(anchor).into_iter().filter_map(|(line, text)| Printed::of(line, text)).collect();
    assert_eq!(printed.len(), count, "the rows of results in the part {anchor} of {PATH}");
    let mut wrong = Vec::new();
    for one in &printed {
        assert_eq!(one.results.len(), answers.len(), "{PATH}:{}: a number for each run", one.line);
        for (said, answer) in one.results.iter().zip(answers) {
            let given = one.given(answer);
            if *said != given {
                wrong.push(format!("{PATH}:{}: {}: the topic says {said}, and a run gives {given}", one.line, one.place()));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Fails unless the part `anchor` of the topic says each of `words`.
fn assert_says(anchor: &str, words: &[String]) {
    let part = part(anchor);
    let missing: Vec<&String> = words.iter().filter(|words| !part.iter().any(|(_, line)| line.contains(words.as_str()))).collect();
    assert!(missing.is_empty(), "{PATH}:{}: the part {anchor} does not say {missing:#?}", part[0].0);
}

/// The answers of the two scenarios at the third level.
fn one_clerk_and_two() -> [Json; 2] {
    let mut example = Example::with_a_clerk();
    let one = example.answer();
    example.copy_with_a_second_clerk();
    [one, example.answer()]
}

fn scenario_of(answer: &Json) -> String {
    answer["scenario"].as_str().unwrap().to_owned()
}

#[test]
fn the_first_run_of_the_topic_gives_the_counts_that_it_prints() {
    let told = Example::first_run().answer();
    assert_eq!(told["level"], 1);
    assert_printed("first-run", 4, &[&told]);
    assert_says(
        "first-run",
        &[
            format!("type {ARRIVALS} in **Arrivals**"),
            format!("type {DECLINED} for **No**"),
            format!("**Yes** gets the other {} %", 100 - DECLINED),
            format!("Simulation finished: {} tokens came in and {} completed.", told["created"], told["completed"]),
        ],
    );
}

#[test]
fn the_times_that_the_topic_adds_give_the_times_that_it_prints() {
    let told = Example::with_times().answer();
    assert_eq!(told["level"], 2);
    assert_printed("times", 3, &[&told]);
    assert_says("times", &[format!("type {INTERVAL} in **Arrival interval**"), format!("A request comes in every {INTERVAL} minutes.")]);
}

#[test]
fn the_page_of_the_commands_gives_the_numbers_of_the_same_example() {
    let [one, two] = one_clerk_and_two();
    let clerk = |column: &str| cell(&one, "Resources", "Clerk", column).as_f64().unwrap();
    let length = |answer: &Json| answer["length"]["value"].as_f64().unwrap();
    let (first, share, cost) = (length(&one), clerk("Utilization"), clerk("Total cost"));
    for words in [
        format!("The run answers a `length` of {first} min and a row for Clerk with a `Utilization` of {share:.3} and a `Total cost` of {cost}."),
        format!("a run of `S2` at level 3 answers a `length` of {} min.", length(&two)),
    ] {
        assert!(COMMANDS.contains(&words), "docs/commands/diagrams.md does not say: {words}");
    }
    assert_eq!((&one["scenario"], &two["scenario"]), (&json!("S1"), &json!("S2")));
}

#[test]
fn one_clerk_and_two_give_the_results_that_the_topic_prints_side_by_side() {
    let [one, two] = one_clerk_and_two();
    assert_eq!((&one["level"], &two["level"]), (&json!(3), &json!(3)));
    assert_printed("compare", 6, &[&one, &two]);

    let average = |answer: &Json| duration(cell(answer, "Processes", "Company", "Average time").as_f64().unwrap());
    let without_waits = average(&Example::with_times().answer());
    assert_says(
        "people-and-costs",
        &[
            format!("A request takes {} on average, and {without_waits} without the waits.", average(&one)),
            format!("type 1 as **Quantity** and {COST} as **Cost (USD) per minute**"),
        ],
    );
    assert_says("compare", &["type 2 as the **Quantity** of Clerk".to_owned()]);
    for task in CLERKS_TASKS {
        assert_eq!(cell(&two, "Elements", task, "Waiting, longest").as_f64(), Some(0.0), "with two clerks no request waits, says {PATH}: {task}");
    }
}
