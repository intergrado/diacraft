use diacraft_engine::simulation::{Column, TableName};

use super::*;

const COLUMNS: [Column; 25] = [
    Column::Name,
    Column::Kind,
    Column::Process,
    Column::SubProcess,
    Column::Created,
    Column::Started,
    Column::Completed,
    Column::AtEnds,
    Column::LeastTime,
    Column::MostTime,
    Column::AverageTime,
    Column::TotalTime,
    Column::LeastWait,
    Column::MostWait,
    Column::AverageWait,
    Column::WaitDeviation,
    Column::TotalWait,
    Column::Quantity,
    Column::Utilization,
    Column::Uses,
    Column::FixedCost,
    Column::TimeCost,
    Column::TotalCost,
    Column::Item,
    Column::Value,
];

/// The catalogue keys a heading by the engine's English words, so that the window, Copy and a file name a column alike.
#[test]
fn each_column_has_its_entry_under_the_words_of_the_engine() {
    for column in COLUMNS {
        assert_eq!(column_key(column), column.words(), "{column:?}");
    }
    for table in [TableName::Processes, TableName::Elements, TableName::Resources, TableName::Run] {
        assert_eq!(table_key(table), table.words(), "{table:?}");
    }
}

#[test]
fn a_heading_keeps_the_unit_of_the_sheet() {
    assert_eq!(heading(Column::AverageWait, "Waiting, average (min)"), "Waiting, average (min)");
    assert_eq!(heading(Column::Quantity, "Quantity"), "Quantity");
}
