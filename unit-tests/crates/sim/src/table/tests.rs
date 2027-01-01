use super::{Cell, Column, Table, TableName, tables};
use crate::test_support::{Draft, task};
use crate::{Ended, Kind, Level, Limit, NodeResult, ProcessResult, Results, Run, Ticks, TimeUnit, Trigger};

#[test]
fn a_table_has_as_many_cells_in_each_row_as_columns() {
    let (draft, ..) = Draft::sound();
    let run = Run::new(draft.model.clone(), draft.scenario.clone(), Level::Time).unwrap();
    let tables = tables(&draft.model, &draft.scenario, &run.results());
    for table in &tables {
        assert!(table.rows.iter().all(|row| row.len() == table.columns.len()), "{table:?}");
    }
    assert_eq!((tables[0].name.words(), &tables[0].rows[0][0]), ("Processes", &Cell::Text("Orders".to_owned())));
}

#[test]
fn names_and_headings_are_words() {
    let names = [TableName::Processes, TableName::Elements, TableName::Resources, TableName::Run].map(TableName::words);
    assert_eq!(names, ["Processes", "Elements", "Resources", "Run"]);
    assert_eq!((Column::AverageTime.words(), Column::AverageWait.words()), ("Average time", "Waiting, average"));
}

#[test]
fn the_run_table_says_how_the_run_went() {
    let told = |ended| value(&run_table(Draft::new(), ended), "Ended");
    let ends = [
        (Ended::Done, "When nothing was left to do"),
        (Ended::Duration, "At the duration"),
        (Ended::Stopped, "By Stop"),
        (Ended::Limit(Limit::Tokens), "At the limit of tokens"),
        (Ended::Limit(Limit::Events), "At the limit of steps"),
        (Ended::Limit(Limit::Time), "At the limit of time"),
    ];
    for (ended, words) in ends {
        assert_eq!(told(Some(ended)), Some(Cell::Text(words.to_owned())));
    }
    assert_eq!(told(None), Some(Cell::None), "a run that still goes on");
}

#[test]
fn the_run_table_tells_the_level_the_length_the_seed_and_the_time_unit() {
    let mut draft = Draft::new();
    draft.scenario.seed = u64::MAX;
    let table = run_table(draft, Some(Ended::Done));
    assert_eq!(value(&table, "Level"), Some(Cell::Text("Time analysis".to_owned())));
    assert_eq!(value(&table, "Length"), Some(Cell::Time(1.5)));
    // BPSim's seed is signed, and the person typed it so.
    assert_eq!(value(&table, "Seed"), Some(Cell::Text("-1".to_owned())));
    assert_eq!(value(&table, "Time unit"), Some(Cell::Text("Minutes".to_owned())));
    let units = [TimeUnit::Millisecond, TimeUnit::Second, TimeUnit::Minute, TimeUnit::Hour, TimeUnit::Day, TimeUnit::Year];
    let words = units.map(|unit| {
        let mut draft = Draft::new();
        draft.scenario.unit = unit;
        value(&run_table(draft, None), "Time unit")
    });
    assert_eq!(words, ["Milliseconds", "Seconds", "Minutes", "Hours", "Days", "Years"].map(|word| Some(Cell::Text(word.to_owned()))));
}

#[test]
fn each_element_is_told_by_its_kind() {
    let mut draft = Draft::new();
    draft.node("a", task());
    draft.node("b", Kind::Start(Trigger::Message));
    draft.node("c", Kind::Catch(Trigger::Timer));
    draft.node("d", Kind::Throw(Trigger::Signal("x".to_owned())));
    draft.node("e", Kind::End(Trigger::Error));
    let task_node = draft.node("f", task());
    draft.node("g", Kind::Boundary { on: task_node, trigger: Trigger::Timer, interrupts: true });
    let nodes = draft.model.nodes.len();
    let results = zeroed(&draft, Level::Validation, nodes);
    let elements = tables(&draft.model, &draft.scenario, &results).into_iter().filter(|table| table.name == TableName::Elements);
    let kinds: Vec<_> = elements.flat_map(|table| table.rows).map(|row| row[1].clone()).collect();
    let words = ["Task", "Start event", "Intermediate event", "Intermediate event", "End event", "Task", "Event on an edge"];
    assert_eq!(kinds, words.map(|word| Cell::Text(word.to_owned())));
}

/// Results of a run that did nothing at any element of `draft`.
fn zeroed(draft: &Draft, level: Level, nodes: usize) -> Results {
    Results {
        level,
        at: Ticks::of(1.5, draft.scenario.unit),
        ended: None,
        processes: vec![ProcessResult::default()],
        nodes: vec![NodeResult::default(); nodes],
        flows: Vec::new(),
        resources: Vec::new(),
        notes: Vec::new(),
    }
}

/// The table of the run of `draft` at level 2.
fn run_table(draft: Draft, ended: Option<Ended>) -> Table {
    let results = Results { ended, ..zeroed(&draft, Level::Time, 0) };
    tables(&draft.model, &draft.scenario, &results).into_iter().find(|table| table.name == TableName::Run).unwrap()
}

/// The value in the row of the table of the run that is about `item`, if there is such a row.
fn value(table: &Table, item: &str) -> Option<Cell> {
    table.rows.iter().find(|row| row[0] == Cell::Text(item.to_owned())).map(|row| row[1].clone())
}
