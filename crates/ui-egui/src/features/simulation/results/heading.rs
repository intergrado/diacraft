//! The words of the headings of a table of results, those of its tabs among them.
//!
//! The catalogue keys them by the engine's own English words (`Column::words`, `TableName::words`), so a column that the engine adds needs its entry here.

use diacraft_engine::simulation::{Column, TableName};
use diacraft_i18n::{context_text, n_, nc_, text};

/// The words the engine writes into the table of the run, by their English: its items, the levels, how a run ended and the units of its time. Its notes are sentences of the
/// engine's own.
pub(super) const RUN_WORDS: [&str; 21] = [
    nc_!("simulation.results", "Level"),
    nc_!("simulation.results", "Ended"),
    nc_!("simulation.results", "Length"),
    nc_!("simulation.results", "Seed"),
    nc_!("simulation.results", "Time unit"),
    nc_!("simulation.results", "Note"),
    nc_!("simulation.results", "Process validation"),
    nc_!("simulation.results", "Time analysis"),
    nc_!("simulation.results", "Resource analysis"),
    nc_!("simulation.results", "When nothing was left to do"),
    nc_!("simulation.results", "At the duration"),
    nc_!("simulation.results", "By Stop"),
    nc_!("simulation.results", "At the limit of tokens"),
    nc_!("simulation.results", "At the limit of steps"),
    nc_!("simulation.results", "At the limit of time"),
    nc_!("simulation.results", "Milliseconds"),
    nc_!("simulation.results", "Seconds"),
    nc_!("simulation.results", "Minutes"),
    nc_!("simulation.results", "Hours"),
    nc_!("simulation.results", "Days"),
    nc_!("simulation.results", "Years"),
];

/// The words of a column's heading in the language of the window, without its unit.
pub(super) fn words(column: Column) -> &'static str {
    text(column_key(column))
}

/// The heading of a column as the person reads it: its words and the unit that `heading`, the heading of the sheet, has after its English ones.
pub(super) fn heading(column: Column, heading: &str) -> String {
    let unit = heading.strip_prefix(column.words()).unwrap_or_default();
    format!("{}{unit}", words(column))
}

/// The words of the tab of a table.
pub(super) fn tab(table: TableName) -> &'static str {
    context_text("simulation.results", table_key(table))
}

pub(super) fn column_key(column: Column) -> &'static str {
    match column {
        // i18n: The heading of a column of a table of the results of a simulation of a process: the name of an element, a process or a resource.
        Column::Name => n_!("Name"),
        // i18n: The heading of a column of a table of the results of a simulation of a process: what an element is, such as "Task".
        Column::Kind => n_!("Kind"),
        // i18n: The heading of a column of a table of the results of a simulation of a process: the process that an element is in.
        Column::Process => n_!("Process"),
        // i18n: The heading of a column of a table of the results of a simulation of a process: the sub-process that an element is in.
        Column::SubProcess => n_!("Sub-process"),
        // i18n: A token stands for one case, such as one order, that goes through a process. The heading of a column of a table of the results of a simulation.
        Column::Created => n_!("Tokens created"),
        // i18n: A token stands for one case that goes through a process. The heading of a column of a table of the results of a simulation.
        Column::Started => n_!("Tokens started"),
        // i18n: A token stands for one case that goes through a process. The heading of a column of a table of the results of a simulation.
        Column::Completed => n_!("Tokens completed"),
        // i18n: The heading of a column of a table of the results of a simulation: how many tokens came to an end event of a process.
        Column::AtEnds => n_!("Reached an end event"),
        // i18n: The heading of a column of a table of the results of a simulation: the shortest time that an activity took.
        Column::LeastTime => n_!("Shortest time"),
        // i18n: The heading of a column of a table of the results of a simulation: the longest time that an activity took.
        Column::MostTime => n_!("Longest time"),
        // i18n: The heading of a column of a table of the results of a simulation: the average time that an activity took.
        Column::AverageTime => n_!("Average time"),
        // i18n: The heading of a column of a table of the results of a simulation: the time of all the times an activity was done, added up.
        Column::TotalTime => n_!("Total time"),
        // i18n: The heading of a column of a table of the results of a simulation: the shortest time that a token waited for a person or a tool.
        Column::LeastWait => n_!("Waiting, shortest"),
        // i18n: The heading of a column of a table of the results of a simulation: the longest time that a token waited for a person or a tool.
        Column::MostWait => n_!("Waiting, longest"),
        // i18n: The heading of a column of a table of the results of a simulation: the average time that a token waited for a person or a tool.
        Column::AverageWait => n_!("Waiting, average"),
        // i18n: The heading of a column of a table of the results of a simulation: the standard deviation of the times that tokens waited.
        Column::WaitDeviation => n_!("Waiting, deviation"),
        // i18n: The heading of a column of a table of the results of a simulation: the times that tokens waited, added up.
        Column::TotalWait => n_!("Waiting, total"),
        // i18n: The heading of a column of a table of the results of a simulation: how many units of a person or a tool there are.
        Column::Quantity => n_!("Quantity"),
        // i18n: The heading of a column of a table of the results of a simulation: the share of the time that a person or a tool was busy.
        Column::Utilization => n_!("Utilization"),
        // i18n: The heading of a column of a table of the results of a simulation: how many times a person or a tool was taken for work.
        Column::Uses => n_!("Uses"),
        // i18n: The heading of a column of a table of the results of a simulation: the cost that is paid each time, added up.
        Column::FixedCost => n_!("Total fixed cost"),
        // i18n: The heading of a column of a table of the results of a simulation: the cost that is paid for the time of the work, added up.
        Column::TimeCost => n_!("Total cost by time"),
        // i18n: The heading of a column of a table of the results of a simulation: the whole cost of a person or a tool.
        Column::TotalCost => n_!("Total cost"),
        // i18n: The heading of the first column of the table about a simulation run itself: what a row tells of, such as its length.
        Column::Item => n_!("Item"),
        // i18n: The heading of the second column of the table about a simulation run itself: what a row says.
        Column::Value => n_!("Value"),
    }
}

fn table_key(table: TableName) -> &'static str {
    match table {
        // i18n: A tab over the results of a simulation: the table of the processes.
        TableName::Processes => n_!("Processes"),
        // i18n: A tab over the results of a simulation: the table of the elements of the processes, such as activities and events.
        TableName::Elements => n_!("Elements"),
        // i18n: A tab over the results of a simulation: the table of the people and tools.
        TableName::Resources => n_!("Resources"),
        // i18n: A tab over the results of a simulation: the table about the run itself, such as its length and how it ended.
        TableName::Run => nc_!("simulation.results", "Run"),
    }
}

/// `words` of a cell of the table of the run in the window's language; anything that is none of [`RUN_WORDS`] as it stands.
pub(super) fn run_word(words: &str) -> String {
    if RUN_WORDS.contains(&words) { context_text("simulation.results", words).to_owned() } else { words.to_owned() }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/results/heading/tests.rs"]
mod tests;
