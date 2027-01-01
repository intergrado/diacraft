//! `diacraft-cli simulate`: the binary run over processes that are drawn by the engine's own commands, saved as `.diacraft` and read back. The figures are those of the vectors:
//! two tokens a minute apart, an hour of work and one clerk.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use diacraft_engine::Session;
use diacraft_engine::memory::Budget;
use serde_json::{Value, json};

use crate::{BIN, TempDir, cli, json_lines, s, text};

/// The headings of the table of the elements at level 3, as the `.tsv` file of an export has them.
const ELEMENTS: &str = "Name\tKind\tProcess\tSub-process\tTokens started\tTokens completed\tShortest time (min)\tLongest time (min)\tAverage time (min)\tTotal time (min)\t\
                        Waiting, shortest (min)\tWaiting, longest (min)\tWaiting, average (min)\tWaiting, deviation (min)\tWaiting, total (min)\tTotal fixed cost (USD)";

/// The rows under [`ELEMENTS`] for the drawing.
const ELEMENT_ROWS: [&str; 3] = [
    "Start\tStart event\tPage-1\t\t2\t2\t0\t0\t0\t0\t\t\t\t\t\t",
    "A\tTask\tPage-1\t\t2\t2\t60\t119\t89.5\t179\t0\t59\t29.5\t29.5\t59\t6",
    "End\tEnd event\tPage-1\t\t2\t2\t0\t0\t0\t0\t\t\t\t\t\t",
];

/// The lines of the file that `--out x.csv` writes for the elements, to the byte.
const ELEMENTS_CSV: &str = concat!(
    "\u{feff}Name,Kind,Process,Sub-process,Tokens started,Tokens completed,Shortest time (min),Longest time (min),Average time (min),",
    "Total time (min),\"Waiting, shortest (min)\",\"Waiting, longest (min)\",\"Waiting, average (min)\",\"Waiting, deviation (min)\",",
    "\"Waiting, total (min)\",Total fixed cost (USD)\r\n",
    "Start,Start event,Page-1,,2,2,0,0,0,0,,,,,,\r\n",
    "A,Task,Page-1,,2,2,60,119,89.5,179,0,59,29.5,29.5,59,6\r\n",
    "End,End event,Page-1,,2,2,0,0,0,0,,,,,,\r\n",
);

/// A drawing on whose pages a test puts BPMN shapes by commands.
struct Drawn {
    s: Session,
    /// The `ID` of the page that the next shape goes to.
    page: u64,
}

impl Drawn {
    fn new() -> Drawn {
        Drawn { s: diacraft_testkit::fixtures::landscape_session_on(Budget::private()), page: 1 }
    }

    /// Drops the master `bpmn.<master>` at (`x`, `y`) in inches and writes `name` on it, if it is not empty.
    fn step(&mut self, master: &str, name: &str, x: f64, y: f64) -> u64 {
        let params = json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": self.page, "x": x, "y": y});
        let id = run(&mut self.s, "shape.drop", params)["id"].as_u64().unwrap();
        if !name.is_empty() {
            run(&mut self.s, "shape.set_text", json!({"id": id, "page": self.page, "text": name}));
        }
        id
    }

    /// Joins `from` to `to` by a sequence flow.
    fn join(&mut self, from: u64, to: u64) {
        let flow = self.step("sequence-flow", "", 1.0, 1.0);
        for (end, id) in [("begin", from), ("end", to)] {
            run(&mut self.s, "connector.reconnect", json!({"id": flow, "page": self.page, "end": end, "target": {"id": id}}));
        }
    }

    fn set(&mut self, values: Value) {
        let mut params = values;
        // A resource's values are of no page.
        if params.get("ids").is_some() {
            params["page"] = json!(self.page);
        }
        run(&mut self.s, "simulation.set", params);
    }

    /// Saves the drawing as `name` in `dir`.
    fn saved(mut self, dir: &TempDir, name: &str) -> PathBuf {
        let path = dir.path(name);
        run(&mut self.s, "file.save_as", json!({"path": s(&path)}));
        path
    }
}

/// The text of the whole elements table: its headings and rows, each line with a line feed.
fn elements() -> String {
    std::iter::once(ELEMENTS).chain(ELEMENT_ROWS).map(|line| format!("{line}\n")).collect()
}

fn run(session: &mut Session, id: &str, params: Value) -> Value {
    session.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// Start, A and End with the scenario "Today" (`S1`, level 3): two tokens a minute apart, an hour of work, one Clerk, a fixed cost of 3 for A, 10 for each use of the Clerk and 0.1 a
/// minute. Finance stands in the list of resources and is not used.
fn one_clerk() -> Drawn {
    let mut d = Drawn::new();
    let start = d.step("start-event", "Start", 1.0, 5.0);
    let task = d.step("task", "A", 3.5, 5.0);
    let end = d.step("end-event", "End", 6.0, 5.0);
    d.join(start, task);
    d.join(task, end);
    for name in ["Clerk", "Finance"] {
        run(&mut d.s, "bpmn.resource_add", json!({"name": name}));
    }
    run(&mut d.s, "simulation.scenario_add", json!({"name": "Today"}));
    run(&mut d.s, "simulation.scenario_set", json!({"scenario": "S1", "level": 3}));
    d.set(json!({"ids": [start], "arrivals": 2, "interval": {"constant": 1, "unit": "min"}}));
    let needs = json!({"all": [{"resource": 1, "quantity": 1}]});
    d.set(json!({"ids": [task], "time": {"constant": 60, "unit": "min"}, "cost": 3, "needs": needs}));
    d.set(json!({"resource": 1, "quantity": 1, "cost": 10, "unit_cost": 0.1}));
    d
}

/// The drawing of [`one_clerk`], saved.
fn saved_clerk(dir: &TempDir) -> PathBuf {
    one_clerk().saved(dir, "clerk.diacraft")
}

/// A run of `diacraft-cli simulate` over `file` with `more` after it.
fn simulate(file: &Path, more: &[&str]) -> Output {
    let args: Vec<&str> = ["simulate", s(file)].into_iter().chain(more.iter().copied()).collect();
    cli(&args, None)
}

/// Standard output of a run that ends well.
fn done(file: &Path, more: &[&str]) -> (String, String) {
    let ran = simulate(file, more);
    assert_eq!(ran.status.code(), Some(0), "{more:?}: {}", text(&ran.stderr));
    (text(&ran.stdout), text(&ran.stderr))
}

fn bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

#[test]
fn the_table_of_the_elements_is_printed_and_nothing_else() {
    let dir = TempDir::new("simulate-elements");
    let drawing = saved_clerk(&dir);
    let (out, err) = done(&drawing, &[]);
    assert_eq!(out, elements());
    assert_eq!(err, "Ended: When nothing was left to do\nLength (min): 120\n");
    assert_eq!(done(&drawing, &["--table", "elements"]).0, out, "elements is the default");
}

/// The text on standard output is that of the `.tsv` file of an export, with line feeds and no byte order mark.
#[test]
fn the_table_printed_is_the_one_an_export_writes_as_tsv() {
    let dir = TempDir::new("simulate-tsv");
    let drawing = saved_clerk(&dir);
    for table in ["processes", "elements", "resources", "run"] {
        let out = dir.path(&format!("{table}.tsv"));
        done(&drawing, &["--table", table, "--out", s(&out)]);
        let file = String::from_utf8(bytes(&out)).unwrap();
        let expected = file.strip_prefix('\u{feff}').unwrap().replace("\r\n", "\n");
        assert_eq!(done(&drawing, &["--table", table]).0, expected, "{table}");
    }
}

#[test]
fn the_other_tables_are_printed_by_name_in_any_case() {
    let dir = TempDir::new("simulate-tables");
    let drawing = saved_clerk(&dir);
    let resources = "Name\tQuantity\tUtilization (share)\tUses\tTotal fixed cost (USD)\tTotal cost by time (USD)\tTotal cost (USD)\n\
                     Clerk\t1\t1\t2\t20\t12\t32\n\
                     Finance\t1\t0\t0\t0\t0\t0\n\
                     Total\t\t\t\t20\t12\t32\n";
    assert_eq!(done(&drawing, &["--table", "Resources"]).0, resources);
    let (of_run, _) = done(&drawing, &["--table", "run"]);
    assert!(of_run.contains("\nLevel\tResource analysis\n") && of_run.contains("\nLength (min)\t120\n"), "{of_run}");
}

#[test]
fn a_file_is_written_by_the_end_of_its_path_and_two_runs_give_the_same_bytes() {
    let dir = TempDir::new("simulate-out");
    let drawing = saved_clerk(&dir);
    assert_eq!(done(&drawing, &[]).0, done(&drawing, &[]).0);

    let csv = dir.path("r.csv");
    let (line, err) = done(&drawing, &["--out", s(&csv)]);
    let line = &json_lines(line.as_bytes())[0];
    assert_eq!((&line["format"], &line["ended"], &line["tables"]), (&json!("csv"), &json!("done"), &json!([{"name": "Elements", "rows": 3}])));
    assert_eq!(err, "");
    assert_eq!(bytes(&csv), ELEMENTS_CSV.as_bytes());

    let book = dir.path("r.xlsx");
    let (line, _) = done(&drawing, &["--out", s(&book)]);
    let line = &json_lines(line.as_bytes())[0];
    assert_eq!(line["format"], json!("xlsx"));
    assert_eq!(line["tables"].as_array().unwrap().len(), 4, "a workbook has a sheet for each table: {line}");
    let first = bytes(&book);
    assert!(first.starts_with(b"PK") && line["bytes"] == json!(first.len()), "{line}");
    done(&drawing, &["--out", s(&book)]);
    assert_eq!(bytes(&book), first, "the same drawing gives the same bytes");

    let table = dir.path("table.TSV");
    done(&drawing, &["--table", "resources", "--out", s(&table)]);
    assert!(String::from_utf8(bytes(&table)).unwrap().contains("\tUtilization (share)\t"));
}

#[test]
fn a_level_given_takes_the_place_of_the_level_of_the_scenario() {
    let dir = TempDir::new("simulate-level");
    let drawing = saved_clerk(&dir);
    let (out, _) = done(&drawing, &["--level", "1"]);
    let expected =
        "Name\tKind\tProcess\tSub-process\tTokens completed\nStart\tStart event\tPage-1\t\t2\nA\tTask\tPage-1\t\t2\nEnd\tEnd event\tPage-1\t\t2\n";
    assert_eq!(out, expected);
    let ran = simulate(&drawing, &["--level", "1", "--table", "resources"]);
    assert_eq!(ran.status.code(), Some(1));
    assert!(text(&ran.stdout).is_empty());
    assert!(text(&ran.stderr).contains("no table of resources"), "{}", text(&ran.stderr));
}

#[test]
fn the_page_and_the_scenario_are_chosen_by_number_and_by_name_or_id() {
    let dir = TempDir::new("simulate-page");
    let mut d = one_clerk();
    let second = run(&mut d.s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap();
    d.page = second;
    let start = d.step("start-event", "Go", 1.0, 5.0);
    let task = d.step("task", "B", 3.5, 5.0);
    let end = d.step("end-event", "Done", 6.0, 5.0);
    d.join(start, task);
    d.join(task, end);
    d.set(json!({"ids": [start], "arrivals": 3}));
    run(&mut d.s, "simulation.scenario_add", json!({"name": "Fast", "copy_of": "S1"}));
    run(&mut d.s, "simulation.scenario_set", json!({"scenario": "S2", "level": 1}));
    let drawing = d.saved(&dir, "two.diacraft");

    let (first, _) = done(&drawing, &[]);
    assert!(first.contains("\nA\tTask\tPage-1\t"), "the first page with a start event: {first}");
    let (on_two, _) = done(&drawing, &["--page", "2"]);
    assert!(on_two.contains("\nB\tTask\tSecond\t\t3\t3\t"), "{on_two}");

    let (list, err) = done(&drawing, &["--list"]);
    assert_eq!(list, "S1\t3\tToday\nS2\t1\tFast\n");
    assert_eq!(err, "");
    let by_id = done(&drawing, &["--scenario", "S2"]).0;
    assert_eq!(done(&drawing, &["--scenario", "fast"]).0, by_id);
    assert!(!by_id.contains("Waiting"), "the scenario Fast is at level 1: {by_id}");

    for (more, words) in [(["--page", "9"], "there is no page 9"), (["--scenario", "Nope"], "there is no scenario `Nope`")] {
        let ran = simulate(&drawing, &more);
        assert_eq!(ran.status.code(), Some(1), "{more:?}: {}", text(&ran.stderr));
        assert!(text(&ran.stderr).contains(words), "{more:?}: {}", text(&ran.stderr));
        assert!(text(&ran.stdout).is_empty(), "{more:?}");
    }
}

#[test]
fn a_process_that_cannot_run_names_every_finding_that_stops_it_and_writes_no_file() {
    let dir = TempDir::new("simulate-findings");
    let mut d = Drawn::new();
    d.step("end-event", "Only", 3.0, 5.0);
    let drawing = d.saved(&dir, "none.diacraft");
    let out = dir.path("r.csv");
    for more in [vec![], vec!["--out", s(&out)]] {
        let ran = simulate(&drawing, &more);
        assert_eq!(ran.status.code(), Some(1), "{more:?}: {}", text(&ran.stderr));
        assert_eq!(text(&ran.stderr), "diacraft-cli: the process cannot run:\nPage-1: The process has no start event.\n", "{more:?}");
        assert!(text(&ran.stdout).is_empty(), "{more:?}");
    }
    assert!(!out.exists());
}

#[test]
fn a_finding_about_a_shape_names_its_page_and_the_shape() {
    let dir = TempDir::new("simulate-shape-finding");
    let mut d = Drawn::new();
    let start = d.step("start-event", "Check invoice", 1.0, 5.0);
    let end = d.step("end-event", "End", 4.0, 5.0);
    d.join(start, end);
    run(&mut d.s, "simulation.scenario_add", json!({"name": "Today"}));
    run(&mut d.s, "simulation.scenario_set", json!({"scenario": "S1", "level": 2}));
    d.set(json!({"ids": [start], "interval": {"constant": 1, "unit": "min"}}));
    let drawing = d.saved(&dir, "forever.diacraft");
    let ran = simulate(&drawing, &[]);
    assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stderr));
    let wanted = "Page-1, Check invoice: Check invoice never stops. Give it a number of arrivals, or give the scenario a duration.";
    assert!(text(&ran.stderr).lines().any(|line| line == wanted), "{}", text(&ran.stderr));
}

#[test]
fn a_run_that_ends_at_a_limit_ends_well_and_says_so() {
    let dir = TempDir::new("simulate-limit");
    let mut d = Drawn::new();
    let start = d.step("start-event", "Start", 1.0, 5.0);
    let end = d.step("end-event", "End", 4.0, 5.0);
    d.join(start, end);
    run(&mut d.s, "simulation.scenario_add", json!({"name": "Long"}));
    run(&mut d.s, "simulation.scenario_set", json!({"scenario": "S1", "level": 2}));
    d.set(json!({"ids": [start], "arrivals": 3, "interval": {"constant": 20000, "unit": "day"}}));
    let drawing = d.saved(&dir, "long.diacraft");
    let (out, err) = done(&drawing, &[]);
    assert!(out.starts_with("Name\t"), "{out}");
    assert!(err.contains("Ended: At the limit of time\n"), "{err}");
    let file = dir.path("r.csv");
    let (line, err) = done(&drawing, &["--out", s(&file)]);
    assert_eq!(json_lines(line.as_bytes())[0]["ended"], json!("limit_time"));
    assert!(err.contains("The run ended at the limit of time."), "{err}");
}

#[test]
fn mistakes_in_the_line_are_status_two_and_write_nothing() {
    let dir = TempDir::new("simulate-mistakes");
    let drawing = saved_clerk(&dir);
    let (d, csv, xlsx, pdf, bare) = (s(&drawing).to_owned(), dir.path("r.csv"), dir.path("r.xlsx"), dir.path("r.pdf"), dir.path("r"));
    let cases: [(&[&str], &str); 11] = [
        (&["simulate"], "give the drawing's file"),
        (&["simulate", &d, &d], "second file"),
        (&["simulate", &d, "--level", "4"], "--level must be 1, 2 or 3"),
        (&["simulate", &d, "--level", "two"], "--level must be 1, 2 or 3"),
        (&["simulate", &d, "--table", "costs"], "--table must be"),
        (&["simulate", &d, "--page", "0"], "--page"),
        (&["simulate", &d, "--out", s(&pdf)], "--out must end in"),
        (&["simulate", &d, "--out", s(&bare)], "--out must end in"),
        (&["simulate", &d, "--table", "run", "--out", s(&xlsx)], "--table is for"),
        (&["simulate", &d, "--list", "--level", "1"], "--list goes alone"),
        (&["simulate", &d, "--list", "--out", s(&csv)], "--list goes alone"),
    ];
    for (args, words) in cases {
        let ran = cli(args, None);
        assert_eq!(ran.status.code(), Some(2), "{args:?}: {}", text(&ran.stderr));
        assert!(text(&ran.stderr).contains(words), "{args:?}: {}", text(&ran.stderr));
        assert!(text(&ran.stdout).is_empty(), "{args:?}");
    }
    assert!(!csv.exists() && !xlsx.exists() && !pdf.exists() && !bare.exists());
}

#[test]
fn a_drawing_that_cannot_be_opened_is_status_one_in_words() {
    let dir = TempDir::new("simulate-missing");
    let ran = simulate(&dir.path("missing.vsdx"), &[]);
    assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stderr));
    assert!(text(&ran.stderr).contains("cannot open the drawing"), "{}", text(&ran.stderr));
}

/// A BPMN file is opened as any drawing is. One written without a simulation gives a run no arrivals, and the run is refused in words.
#[test]
fn a_bpmn_file_is_opened_and_checked_as_any_drawing() {
    let dir = TempDir::new("simulate-bpmn");
    let drawing = saved_clerk(&dir);
    let model = dir.path("clerk.bpmn");
    let open = format!(r#"{{"path":{}}}"#, serde_json::to_string(s(&drawing)).unwrap());
    let export = format!(r#"{{"path":{},"simulation":false}}"#, serde_json::to_string(s(&model)).unwrap());
    let written = cli(&["run", "--cmd", "file.open", "--params", &open, "--cmd", "file.export", "--params", &export], None);
    assert!(written.status.success(), "{}", text(&written.stderr));
    let ran = simulate(&model, &[]);
    let said = text(&ran.stderr);
    assert_eq!(ran.status.code(), Some(1), "{said}");
    assert!(said.contains("the process cannot run:\n"), "{said}");
    assert!(said.contains(": No token arrives. Give a start event its arrivals.\n"), "{said}");
    assert!(text(&ran.stdout).is_empty());
}

#[test]
fn a_reader_that_closes_standard_output_early_is_no_failure() {
    let dir = TempDir::new("simulate-closed");
    let drawing = saved_clerk(&dir);
    let mut child = Command::new(BIN)
        .args(["simulate", s(&drawing)])
        .env("DIACRAFT_NO_PREFS", "1")
        .env_remove("RUST_LOG")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let ran = child.wait_with_output().unwrap();
    assert_eq!(ran.status.code(), Some(0), "{}", text(&ran.stderr));
}

/// `run` and `mcp` need nothing of their own: the commands of a run are commands.
#[test]
fn run_runs_the_simulation_and_mcp_lists_its_commands() {
    let dir = TempDir::new("simulate-run");
    let drawing = saved_clerk(&dir);
    let open = format!(r#"{{"path":{}}}"#, serde_json::to_string(s(&drawing)).unwrap());
    let ran = cli(&["run", "--cmd", "file.open", "--params", &open, "--cmd", "simulation.run"], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let lines = json_lines(&ran.stdout);
    assert_eq!(lines[1]["result"]["length"], json!({"value": 120.0, "unit": "min"}));

    let request =
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "command_list", "arguments": {"filter": "simulation."}}});
    let ran = cli(&["mcp", "--headless"], Some(format!("{request}\n").as_bytes()));
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let reply = &json_lines(&ran.stdout)[0];
    let listed: Vec<Value> = serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    for (id, parameter) in [("simulation.run", "scenario"), ("simulation.check", "level"), ("simulation.export", "path")] {
        let command = listed.iter().find(|command| command["id"] == id).unwrap_or_else(|| panic!("{id} is not listed: {reply}"));
        assert!(command["params"].as_str().unwrap().contains(parameter), "{command}");
    }
}

/// A drawing of another program is read by its contents, whatever its name, and opens as a new drawing with no file. The file it was read from is still never written.
#[test]
fn the_results_are_never_written_over_the_imported_drawing_they_are_of() {
    let dir = TempDir::new("simulate-import");
    let input = dir.path("clerk.csv");
    std::fs::rename(one_clerk().saved(&dir, "clerk.drawio"), &input).unwrap();
    let bytes = std::fs::read(&input).unwrap();
    let ran = cli(&["simulate", s(&input), "--out", s(&input)], None);
    assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stdout));
    assert!(text(&ran.stderr).contains("--out is the drawing itself"), "{}", text(&ran.stderr));
    assert_eq!(std::fs::read(&input).unwrap(), bytes);
}
