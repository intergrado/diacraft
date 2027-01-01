//! The headings of a table of results, with their units, and what each column measures.

use diacraft_sim::{Cell, Column, Table, TableName, TimeUnit};

use super::*;

fn headings(sheet: &SimulationSheet) -> Vec<&str> {
    sheet.columns.iter().map(|column| column.heading.as_str()).collect()
}

fn measures(sheet: &SimulationSheet) -> Vec<Measure> {
    sheet.columns.iter().map(|column| column.measure).collect()
}

#[test]
fn a_time_and_an_amount_of_money_name_their_units_in_the_heading() {
    let columns = vec![Column::Name, Column::Started, Column::AverageTime, Column::WaitDeviation, Column::Utilization, Column::TimeCost];
    let table = Table { name: TableName::Elements, columns, rows: Vec::new() };
    let made = sheet(&table, TimeUnit::Hour, "EUR");
    let wanted = ["Name", "Tokens started", "Average time (hour)", "Waiting, deviation (hour)", "Utilization", "Total cost by time (EUR)"];
    assert_eq!(headings(&made), wanted);
    use Measure::{Count, Money, Share, Time, Words};
    assert_eq!(measures(&made), [Words, Count, Time, Time, Share, Money]);
}

#[test]
fn a_share_says_that_it_is_one_where_it_stands_as_a_number() {
    let table = Table { name: TableName::Resources, columns: vec![Column::Quantity, Column::Utilization, Column::TotalCost], rows: Vec::new() };
    let made = sheet(&table, TimeUnit::Minute, "USD");
    assert_eq!(headings(&made), ["Quantity", "Utilization", "Total cost (USD)"]);
    assert_eq!(made.number_headings(), ["Quantity", "Utilization (share)", "Total cost (USD)"]);
}

#[test]
fn a_time_of_the_run_table_names_its_unit_beside_its_item() {
    let text = |words: &str| Cell::Text(words.to_owned());
    let rows = vec![vec![text("Level"), text("Time analysis")], vec![text("Length"), Cell::Time(120.0)]];
    let table = Table { name: TableName::Run, columns: vec![Column::Item, Column::Value], rows };
    let made = sheet(&table, TimeUnit::Minute, "USD");
    assert_eq!(made.rows[0], [text("Level"), text("Time analysis")]);
    assert_eq!(made.rows[1], [text("Length (min)"), Cell::Time(120.0)]);
    assert_eq!(headings(&made), ["Item", "Value"]);
}

#[test]
fn a_table_as_text_is_the_tsv_file_with_line_feeds_and_no_byte_order_mark() {
    let text = |words: &str| Cell::Text(words.to_owned());
    let rows = vec![vec![text("=1+1"), Cell::Time(89.5), Cell::Share(0.5)], vec![text("A"), Cell::None, Cell::Share(1.0)]];
    let table = Table { name: TableName::Elements, columns: vec![Column::Name, Column::AverageTime, Column::Utilization], rows };
    let made = sheet(&table, TimeUnit::Minute, "USD").tab_text().unwrap();
    assert_eq!(made, "Name\tAverage time (min)\tUtilization (share)\n'=1+1\t89.5\t0.5\nA\t\t1\n");
}
