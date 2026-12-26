//! The line of `simulate` as it is read, and the text it prints, apart from a drawing.

use diacraft_engine::simulation::{Measure, SheetColumn};

use super::*;
use crate::args::{Action, parse};

fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| (*word).to_owned()).collect()
}

fn read(line: &[&str]) -> Result<SimulateArgs, String> {
    match parse(&words(line))?.action {
        Action::Simulate(args) => Ok(args),
        other => panic!("not simulate: {other:?}"),
    }
}

fn args(file: &str) -> SimulateArgs {
    SimulateArgs { file: file.to_owned(), list: false, scenario: None, level: None, page: None, table: None, out: None }
}

#[test]
fn a_line_names_the_drawing_and_what_of_its_process_to_run() {
    assert_eq!(read(&["simulate", "d.bpmn"]), Ok(args("d.bpmn")));
    let asked = read(&["simulate", "d.diacraft", "--scenario", "Today", "--level", "3", "--page", "2", "--table", "RUN", "--out", "r.TSV"]);
    let wanted = SimulateArgs {
        scenario: Some("Today".to_owned()),
        level: Some(Level::Resources),
        page: Some(2),
        table: Some(TableName::Run),
        out: Some("r.TSV".to_owned()),
        ..args("d.diacraft")
    };
    assert_eq!(asked, Ok(wanted));
    assert_eq!(read(&["simulate", "d.diacraft", "--list"]), Ok(SimulateArgs { list: true, ..args("d.diacraft") }));
    assert_eq!(read(&["simulate", "d.diacraft", "--out", "r.XLSX"]).unwrap().out.as_deref(), Some("r.XLSX"));
}

#[test]
fn a_mistake_in_the_line_is_said_in_words() {
    for (line, wanted) in [
        (&["simulate"][..], "give the drawing's file"),
        (&["simulate", "d", "e"], "second file"),
        (&["simulate", "d", "--level", "0"], "--level must be 1, 2 or 3"),
        (&["simulate", "d", "--table", "element"], "--table must be processes, elements, resources or run"),
        (&["simulate", "d", "--out", "r.txt"], "--out must end in .xlsx, .csv or .tsv"),
        (&["simulate", "d", "--out", "r.xlsx", "--table", "run"], "--table is for a .csv or .tsv file"),
        (&["simulate", "d", "--list", "--page", "1"], "--list goes alone"),
    ] {
        let error = read(line).expect_err(wanted);
        assert!(error.contains(wanted), "{line:?}: {error}");
    }
}

#[test]
fn a_scenario_is_one_line_however_its_name_is_made() {
    let listed = [json!({"scenario": "S1", "level": 1, "name": "a\tb\nc\u{1b}[31md"}), json!({"scenario": "S2", "level": 3, "name": "x\u{202e}y"})];
    assert_eq!(scenario_lines(&listed), "S1\t1\ta b c [31md\nS2\t3\tx\\u202ey\n");
}

#[test]
fn a_name_of_the_drawing_reaches_a_table_without_a_control_character() {
    let column = |heading: &str| SheetColumn { heading: heading.to_owned(), measure: Measure::Words };
    let rows = vec![vec![Cell::Text("a\u{1b}[2J\tb".to_owned()), Cell::Count(3)]];
    let table = SimulationSheet { name: TableName::Elements, columns: vec![column("Name"), column("Count")], rows };
    assert_eq!(text_of(&table).ok().as_deref(), Some("Name\tCount\na [2J b\t3\n"));
}

#[test]
fn the_length_and_the_end_of_a_run_are_the_rows_of_its_table() {
    let text = |words: &str| Cell::Text(words.to_owned());
    let rows =
        [vec![text("Level"), text("Time analysis")], vec![text("Ended"), text("At the duration")], vec![text("Length (min)"), Cell::Time(89.5)]];
    let told: Vec<String> = rows.iter().filter_map(|row| length_or_end(row)).collect();
    assert_eq!(told, ["Ended: At the duration", "Length (min): 89.5"]);
}
