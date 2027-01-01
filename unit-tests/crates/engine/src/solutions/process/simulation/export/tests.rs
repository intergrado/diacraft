//! The bytes of a file of results: a workbook or delimited text, with the guard, the cut and the cap.

use diacraft_data::{Cell as Read, Format, Separator, Source};
use diacraft_sim::{Cell, TableName};

use super::*;
use crate::solutions::process::simulation::sheet::{Measure, SheetColumn, SimulationSheet};

fn sheet_of(name: &str, share: f64) -> SimulationSheet {
    let column = |heading: &str, measure| SheetColumn { heading: heading.to_owned(), measure };
    SimulationSheet {
        name: TableName::Elements,
        columns: vec![column("Name", Measure::Words), column("Utilization", Measure::Share)],
        rows: vec![vec![Cell::Text(name.to_owned()), Cell::Share(share)], vec![Cell::Text("Total".to_owned()), Cell::None]],
    }
}

fn words(problem: Problem) -> String {
    problem.into_engine("simulation.export").to_string()
}

#[test]
fn delimited_text_quotes_a_name_with_a_comma_a_quote_and_a_line_feed() {
    let made = delimited(&sheet_of("a, \"b\"\nc", 0.5), Separator::Comma, 1 << 20).unwrap();
    let wanted = "\u{feff}Name,Utilization (share)\r\n\"a, \"\"b\"\"\nc\",0.5\r\nTotal,\r\n";
    assert_eq!(String::from_utf8(made.bytes).unwrap(), wanted);
    assert_eq!((made.cut_texts, made.guarded_texts), (0, 0));
}

#[test]
fn a_text_that_starts_like_a_formula_is_guarded_in_text_and_is_a_text_in_a_workbook() {
    let sheet = sheet_of("=1+1", 1.0);
    let made = delimited(&sheet, Separator::Tab, 1 << 20).unwrap();
    assert_eq!(String::from_utf8(made.bytes).unwrap(), "\u{feff}Name\tUtilization (share)\r\n'=1+1\t1\r\nTotal\t\r\n");
    assert_eq!(made.guarded_texts, 1);
    let book = workbook(&[sheet], 1 << 20).unwrap();
    assert_eq!(book.guarded_texts, 0);
    let read = Source::open(Format::Xlsx, &book.bytes).unwrap().table(0, true).unwrap();
    assert_eq!(read.headers, ["Name", "Utilization"]);
    assert_eq!(read.rows[0], [Read::Text("=1+1".into()), Read::Number(1.0)]);
}

#[test]
fn a_text_longer_than_a_cell_holds_is_cut_and_counted() {
    let sheet = sheet_of(&"x".repeat(40_000), 0.25);
    assert_eq!(delimited(&sheet, Separator::Comma, 1 << 20).unwrap().cut_texts, 1);
    assert_eq!(workbook(&[sheet], 1 << 20).unwrap().cut_texts, 1);
}

#[test]
fn a_file_past_the_limit_is_refused_and_says_the_limit() {
    let sheet = sheet_of("A", 0.25);
    let told = words(delimited(&sheet, Separator::Comma, 10).unwrap_err());
    assert!(told.contains("limit of 10 bytes"), "{told}");
    let told = words(workbook(&[sheet], 100).unwrap_err());
    assert!(told.contains("limit of 100 bytes"), "{told}");
}
