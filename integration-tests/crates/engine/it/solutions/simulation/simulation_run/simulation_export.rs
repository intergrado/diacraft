//! `simulation.export`: the tables of a run as a workbook, as CSV or as TSV (the figures).

use diacraft_data::{Cell, Format, Source, Table};
use serde_json::{Value as Json, json};

use super::{Drawn, one_clerk};
use crate::support::native_common::Dir;
use crate::{run, snapshot};

/// The file at `name` in `dir`, as the table of each sheet of a workbook with its name.
fn sheets(dir: &Dir, name: &str) -> Vec<(String, Table)> {
    let source = Source::open(Format::Xlsx, &dir.read(name)).unwrap();
    let names: Vec<String> = source.choices().iter().map(|choice| choice.name.clone()).collect();
    names.into_iter().enumerate().map(|(at, name)| (name, source.table(at, true).unwrap())).collect()
}

fn sheet<'a>(sheets: &'a [(String, Table)], name: &str) -> &'a Table {
    &sheets.iter().find(|(sheet, _)| sheet == name).unwrap_or_else(|| panic!("no sheet {name}")).1
}

/// The number of the column `column` in the row whose first cell is `row`.
fn number(table: &Table, row: &str, column: &str) -> f64 {
    let at = table.headers.iter().position(|heading| heading == column).unwrap_or_else(|| panic!("no {column} in {:?}", table.headers));
    let cells = table.rows.iter().find(|cells| cells[0] == Cell::Text(row.into())).unwrap_or_else(|| panic!("no row {row}"));
    match cells[at] {
        Cell::Number(number) => number,
        ref other => panic!("{row}, {column} is no number: {other:?}"),
    }
}

fn export(d: &mut Drawn, dir: &Dir, file: &str, more: Json) -> Json {
    let mut params = json!({"path": dir.path(file)});
    params.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    run(&mut d.s, "simulation.export", params)
}

/// The words of the refusal, after which the folder holds no file and the drawing is as it was.
fn refused(d: &mut Drawn, dir: &Dir, params: Json) -> String {
    let before = snapshot(&d.s);
    let error = d.s.execute("simulation.export", &params).expect_err("simulation.export").to_string();
    assert!(snapshot(&d.s) == before, "{params}");
    assert_eq!(dir.files(), Vec::<String>::new(), "{params}");
    error
}

fn text_of(dir: &Dir, name: &str) -> String {
    String::from_utf8(dir.read(name)).unwrap()
}

/// The drawing, as a page of a test that exports from it.
fn clerk() -> Drawn {
    Drawn { s: one_clerk().s, page: 1 }
}

/// A process of a start event with five arrivals, a task named `name` and an end event.
fn chain(name: &str) -> Drawn {
    let mut d = Drawn::new();
    let start = d.step("start-event", "Start", 1.0, 5.0);
    let task = d.step("task", name, 3.0, 5.0);
    let end = d.step("end-event", "End", 5.0, 5.0);
    d.row(&[start, task, end]);
    d.set(&[start], json!({"arrivals": 5}));
    d
}

#[test]
fn a_workbook_has_a_sheet_for_each_table_and_the_numbers_of_the_vectors() {
    let (mut d, dir) = (clerk(), Dir::new());
    let told = export(&mut d, &dir, "results.xlsx", json!({}));
    let counts =
        json!([{"name": "Processes", "rows": 1}, {"name": "Elements", "rows": 3}, {"name": "Resources", "rows": 3}, {"name": "Run", "rows": 5}]);
    assert_eq!((&told["format"], &told["tables"], &told["ended"], &told["notes"]), (&json!("xlsx"), &counts, &json!("done"), &json!([])));
    assert_eq!(told["path"], json!(dir.path("results.xlsx")));
    assert_eq!(told["bytes"], json!(dir.read("results.xlsx").len()));
    let sheets = sheets(&dir, "results.xlsx");
    assert_eq!(sheets.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["Processes", "Elements", "Resources", "Run"]);
    let elements = sheet(&sheets, "Elements");
    let headings = [
        "Name",
        "Kind",
        "Process",
        "Sub-process",
        "Tokens started",
        "Tokens completed",
        "Shortest time (min)",
        "Longest time (min)",
        "Average time (min)",
        "Total time (min)",
        "Waiting, shortest (min)",
        "Waiting, longest (min)",
        "Waiting, average (min)",
        "Waiting, deviation (min)",
        "Waiting, total (min)",
        "Total fixed cost (USD)",
    ];
    assert_eq!(elements.headers, headings);
    for (column, wanted) in [
        ("Waiting, shortest (min)", 0.0),
        ("Waiting, longest (min)", 59.0),
        ("Waiting, average (min)", 29.5),
        ("Waiting, deviation (min)", 29.5),
        ("Waiting, total (min)", 59.0),
        ("Total fixed cost (USD)", 6.0),
    ] {
        assert!((number(elements, "A", column) - wanted).abs() < 1e-9, "{column}");
    }
    let resources = sheet(&sheets, "Resources");
    let headings = ["Name", "Quantity", "Utilization", "Uses", "Total fixed cost (USD)", "Total cost by time (USD)", "Total cost (USD)"];
    assert_eq!(resources.headers, headings);
    assert_eq!(number(resources, "Clerk", "Utilization"), 1.0);
    for (column, wanted) in [("Total fixed cost (USD)", 20.0), ("Total cost by time (USD)", 12.0), ("Total cost (USD)", 32.0)] {
        assert!((number(resources, "Clerk", column) - wanted).abs() < 1e-9, "{column}");
    }
    assert!((number(resources, "Total", "Total cost (USD)") - 32.0).abs() < 1e-9);
    let run_table = sheet(&sheets, "Run");
    assert_eq!(number(run_table, "Length (min)", "Value"), 120.0);
}

/// To the byte.
#[test]
fn csv_writes_one_table_of_the_vectors_byte_for_byte() {
    let (mut d, dir) = (clerk(), Dir::new());
    let told = export(&mut d, &dir, "elements.csv", json!({}));
    assert_eq!(told["tables"], json!([{"name": "Elements", "rows": 3}]));
    let elements = concat!(
        "\u{feff}Name,Kind,Process,Sub-process,Tokens started,Tokens completed,Shortest time (min),Longest time (min),Average time (min),",
        "Total time (min),\"Waiting, shortest (min)\",\"Waiting, longest (min)\",\"Waiting, average (min)\",\"Waiting, deviation (min)\",",
        "\"Waiting, total (min)\",Total fixed cost (USD)\r\n",
        "Start,Start event,Page-1,,2,2,0,0,0,0,,,,,,\r\n",
        "A,Task,Page-1,,2,2,60,119,89.5,179,0,59,29.5,29.5,59,6\r\n",
        "End,End event,Page-1,,2,2,0,0,0,0,,,,,,\r\n",
    );
    assert_eq!(text_of(&dir, "elements.csv"), elements);
    let told = export(&mut d, &dir, "resources.tsv", json!({"table": "resources"}));
    assert_eq!((&told["format"], &told["tables"]), (&json!("tsv"), &json!([{"name": "Resources", "rows": 3}])));
    let resources = concat!(
        "\u{feff}Name\tQuantity\tUtilization (share)\tUses\tTotal fixed cost (USD)\tTotal cost by time (USD)\tTotal cost (USD)\r\n",
        "Clerk\t1\t1\t2\t20\t12\t32\r\n",
        "Finance\t1\t0\t0\t0\t0\t0\r\n",
        "Total\t\t\t\t20\t12\t32\r\n",
    );
    assert_eq!(text_of(&dir, "resources.tsv"), resources);
}

#[test]
fn a_text_file_takes_its_form_from_format_and_the_currency_and_the_events_are_those_of_the_run() {
    let (mut d, dir) = (clerk(), Dir::new());
    run(&mut d.s, "simulation.scenario_set", json!({"scenario": "S1", "currency": "EUR"}));
    let told = export(&mut d, &dir, "costs.txt", json!({"format": "csv", "table": "resources"}));
    assert_eq!(told["format"], json!("csv"));
    assert!(text_of(&dir, "costs.txt").contains("Total cost (EUR)\r\n"));
    let told = export(&mut d, &dir, "stopped.csv", json!({"table": "run", "events": 1}));
    assert_eq!(told["ended"], json!("stopped"));
    assert!(text_of(&dir, "stopped.csv").contains("Ended,By Stop\r\n"));
    export(&mut d, &dir, "shouted.CSV", json!({}));
    assert!(text_of(&dir, "shouted.CSV").starts_with("\u{feff}Name,Kind,"));
}

#[test]
fn a_run_at_level_1_has_no_time_columns_and_no_resources() {
    let (mut d, dir) = (chain("Pack"), Dir::new());
    let told = export(&mut d, &dir, "level.xlsx", json!({"level": 1}));
    let names: Vec<&str> = told["tables"].as_array().unwrap().iter().map(|table| table["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Processes", "Elements", "Run"]);
    let sheets = sheets(&dir, "level.xlsx");
    assert_eq!(sheet(&sheets, "Elements").headers, ["Name", "Kind", "Process", "Sub-process", "Tokens completed"]);
    assert_eq!(sheet(&sheets, "Processes").headers, ["Name", "Tokens created", "Tokens completed", "Reached an end event"]);
    std::fs::remove_file(dir.path("level.xlsx")).unwrap();
    let words = refused(&mut d, &dir, json!({"path": dir.path("none.csv"), "level": 1, "table": "resources"}));
    assert!(words.contains("no table of resources"), "{words}");
}

#[test]
fn a_name_that_starts_like_a_formula_is_text_in_a_workbook_and_guarded_in_csv() {
    let (mut d, dir) = (chain("=1+1"), Dir::new());
    export(&mut d, &dir, "named.xlsx", json!({"level": 1}));
    let sheets = sheets(&dir, "named.xlsx");
    assert_eq!(sheet(&sheets, "Elements").rows[1][0], Cell::Text("=1+1".into()));
    let told = export(&mut d, &dir, "named.csv", json!({"level": 1}));
    assert!(text_of(&dir, "named.csv").contains("\r\n'=1+1,Task,"));
    assert_eq!(told["notes"].as_array().unwrap().len(), 1, "{told}");
    assert_eq!(told["notes"][0]["kind"], json!("guarded_text"));
}

#[test]
fn a_name_with_a_comma_and_a_quote_is_quoted_and_a_line_feed_is_a_blank() {
    let (mut d, dir) = (chain("a, \"b\"\nc"), Dir::new());
    export(&mut d, &dir, "named.csv", json!({"level": 1}));
    assert!(text_of(&dir, "named.csv").contains("\r\n\"a, \"\"b\"\" c\",Task,"), "{}", text_of(&dir, "named.csv"));
}

#[test]
fn a_call_that_cannot_be_written_says_why_and_leaves_no_file() {
    let (mut d, dir) = (chain("Pack"), Dir::new());
    for (params, wanted) in [
        (json!({}), "path"),
        (json!({"path": dir.path("results")}), "must end in .xlsx, .csv or .tsv"),
        (json!({"path": dir.path("results.pdf")}), "must end in .xlsx, .csv or .tsv"),
        (json!({"path": dir.path("results.pdf"), "format": "ods"}), "there is no format"),
        (json!({"path": dir.path("results.pdf"), "format": "csv"}), "must end in .xlsx, .csv or .tsv"),
        (json!({"path": dir.path("results.diacraft"), "format": "xlsx"}), "must end in .xlsx, .csv or .tsv"),
        (json!({"path": dir.path("results"), "format": "tsv"}), "must end in .xlsx, .csv or .tsv"),
        (json!({"path": dir.path("results.txt")}), "must end in .xlsx, .csv or .tsv"),
        (json!({"path": dir.path("results.txt"), "format": "xlsx"}), "must end in .xlsx, .csv or .tsv"),
        (json!({"path": dir.path("results.xlsx"), "format": "csv"}), "does not go with"),
        (json!({"path": dir.path("results.csv"), "table": "costs"}), "`table` must be processes, elements, resources or run"),
        (json!({"path": dir.path("results.xlsx"), "table": "elements"}), "`table` goes with csv or tsv"),
        (json!({"path": dir.path("no-such-folder/results.csv")}), "could not be saved"),
        (json!({"path": dir.path("results.csv"), "scenario": "S9"}), "S9"),
        (json!({"path": dir.path("results.csv"), "events": 20_000_001}), "`events`"),
    ] {
        let words = refused(&mut d, &dir, params.clone());
        assert!(words.contains(wanted), "{params}: {words}");
    }
}

#[test]
fn the_same_drawing_gives_the_same_bytes_and_stays_as_it_was() {
    let (mut d, dir) = (clerk(), Dir::new());
    let before = snapshot(&d.s);
    for (first, second) in [("a.xlsx", "b.xlsx"), ("a.csv", "b.csv")] {
        export(&mut d, &dir, first, json!({}));
        export(&mut d, &dir, second, json!({}));
        assert_eq!(dir.read(first), dir.read(second), "{first}");
    }
    let after = snapshot(&d.s);
    assert_eq!((after.document, after.revision), (before.document, before.revision));
    assert_eq!((after.undo_steps, after.next_undo), (before.undo_steps, before.next_undo));
}
