//! The results as tables: their columns at each level, their rows and their cells.

use diacraft_sim::{
    Activity, Cell, Column, Ended, Flow, FlowRule, Gateway, Kind, Level, Model, Node, NodeData, NodeId, NodeResult, Note, NoteKind, Place, Process,
    ProcessId, ProcessResult, Resource, ResourceResult, Results, Run, Scenario, Spread, Table, TableName, Ticks, TimeUnit, Trigger, tables,
};

/// Each element of the model of [`orders`] by its place.
const START: usize = 0;
const WORK: usize = 1;
const CHOICE: usize = 2;
const DONE: usize = 3;
const NOBODY: usize = 4;

#[test]
fn each_level_has_its_tables_with_their_columns() {
    let (model, mut scenario) = orders();
    scenario.resources = vec![Resource { name: "Clerk".to_owned(), quantity: 1, fixed_cost: 0.0, unit_cost: 0.0 }];
    let heads = |level| {
        let results = nothing(&model, &scenario, level);
        let heading = |table: Table| (table.name.words(), table.columns.into_iter().map(Column::words).collect::<Vec<_>>());
        tables(&model, &scenario, &results).into_iter().map(heading).collect::<Vec<_>>()
    };
    let times = ["Shortest time", "Longest time", "Average time", "Total time"];
    let processes = ["Name", "Tokens created", "Tokens completed", "Reached an end event"];
    let elements = ["Name", "Kind", "Process", "Sub-process"];
    let run = ("Run", vec!["Item", "Value"]);

    let counted = [&elements[..], &["Tokens completed"]].concat();
    assert_eq!(heads(Level::Validation), [("Processes", processes.to_vec()), ("Elements", counted), run.clone()]);

    let timed = [&elements[..], &["Tokens started", "Tokens completed"], &times].concat();
    let summed = [&processes[..], &times].concat();
    assert_eq!(heads(Level::Time), [("Processes", summed.clone()), ("Elements", timed.clone()), run.clone()]);

    let waits = ["Waiting, shortest", "Waiting, longest", "Waiting, average", "Waiting, deviation", "Waiting, total", "Total fixed cost"];
    let waited = [&timed[..], &waits].concat();
    let resources = vec!["Name", "Quantity", "Utilization", "Uses", "Total fixed cost", "Total cost by time", "Total cost"];
    assert_eq!(heads(Level::Resources), [("Processes", summed), ("Elements", waited), ("Resources", resources), run]);
}

#[test]
fn an_element_nobody_reached_has_a_row_with_empty_times() {
    let (model, scenario) = orders();
    let results = nothing(&model, &scenario, Level::Resources);
    let row = row_of(&tables(&model, &scenario, &results), TableName::Elements, "Nobody");
    let mut expected = vec![text("Nobody"), text("Task"), text("Orders"), Cell::None, Cell::Count(0), Cell::Count(0)];
    // No time, no wait and no deviation, and the price times no work.
    expected.extend(std::iter::repeat_n(Cell::None, 9));
    expected.push(Cell::Money(0.0));
    assert_eq!(row, expected);
}

#[test]
fn the_figures_of_an_element_stand_in_its_row_in_the_unit_of_the_scenario() {
    let (model, scenario) = orders();
    let mut results = nothing(&model, &scenario, Level::Resources);
    let minute = |value: f64| Ticks::of(value, TimeUnit::Minute);
    let spread = |least: f64, most: f64, total: f64, average: f64, deviation: f64| Spread {
        count: 2,
        least: minute(least),
        most: minute(most),
        total: u128::from(minute(total).0),
        average: average * 60_000_000.0,
        deviation: deviation * 60_000_000.0,
    };
    results.nodes[WORK] = NodeResult {
        started: 3,
        completed: 2,
        time: spread(60.0, 119.0, 179.0, 89.5, 29.5),
        wait: spread(0.0, 59.0, 59.0, 29.5, 29.5),
        fixed_cost: 6.0,
    };
    let row = row_of(&tables(&model, &scenario, &results), TableName::Elements, "Check");
    let time = Cell::Time;
    let expected = vec![
        text("Check"),
        text("Task"),
        text("Orders"),
        Cell::None,
        Cell::Count(3),
        Cell::Count(2),
        time(60.0),
        time(119.0),
        time(89.5),
        time(179.0),
        time(0.0),
        time(59.0),
        time(29.5),
        time(29.5),
        time(59.0),
        Cell::Money(6.0),
    ];
    assert_eq!(row, expected);
}

#[test]
fn the_figures_of_a_process_stand_in_its_row_with_the_total_time_of_its_activities() {
    let (model, scenario) = orders();
    let mut results = nothing(&model, &scenario, Level::Time);
    let minute = |value: f64| Ticks::of(value, TimeUnit::Minute);
    results.processes[0] = ProcessResult {
        created: 4,
        completed: 3,
        at_ends: 3,
        time: Spread {
            count: 3,
            least: minute(180.0),
            most: minute(240.0),
            total: u128::from(minute(630.0).0),
            average: 12_600_000_000.0,
            deviation: 0.0,
        },
        task_total: u128::from(minute(840.0).0),
    };
    results.nodes[WORK].time = Spread { count: 4, total: u128::from(minute(840.0).0), ..Spread::default() };
    let row = row_of(&tables(&model, &scenario, &results), TableName::Processes, "Orders");
    let expected = vec![
        text("Orders"),
        Cell::Count(4),
        Cell::Count(3),
        Cell::Count(3),
        Cell::Time(180.0),
        Cell::Time(240.0),
        Cell::Time(210.0),
        Cell::Time(840.0),
    ];
    assert_eq!(row, expected);
}

#[test]
fn a_process_without_a_figure_has_empty_times() {
    let (model, scenario) = orders();
    let results = nothing(&model, &scenario, Level::Time);
    let row = row_of(&tables(&model, &scenario, &results), TableName::Processes, "Orders");
    assert_eq!(row[4..], [Cell::None, Cell::None, Cell::None, Cell::None]);
}

#[test]
fn a_sub_process_and_what_it_holds_say_where_they_stand() {
    let (mut model, mut scenario) = orders();
    let around = add(&mut model, &mut scenario, None, "Pack", Kind::SubProcess(Activity::default()));
    add(&mut model, &mut scenario, Some(around), "Label", Kind::Activity(Activity::default()));
    let results = nothing(&model, &scenario, Level::Validation);
    let tables = tables(&model, &scenario, &results);
    let stands = |name| row_of(&tables, TableName::Elements, name).into_iter().skip(1).take(3).collect::<Vec<_>>();
    assert_eq!(stands("Pack"), [text("Sub-process"), text("Orders"), Cell::None]);
    assert_eq!(stands("Label"), [text("Task"), text("Orders"), text("Pack")]);
    let kinds: Vec<_> = rows(&tables, TableName::Elements).iter().take(4).map(|row| row[1].clone()).collect();
    assert_eq!(kinds, ["Start event", "Task", "Exclusive gateway", "End event"].map(text));
}

#[test]
fn the_resources_end_with_a_row_of_the_sums_of_their_costs() {
    let (model, mut scenario) = orders();
    let resource = |name: &str, quantity| Resource { name: name.to_owned(), quantity, fixed_cost: 0.0, unit_cost: 0.0 };
    scenario.resources = vec![resource("Clerk", 2), resource("Van", 0)];
    let mut results = nothing(&model, &scenario, Level::Resources);
    let used = |uses, utilization, fixed_cost, time_cost| ResourceResult {
        uses,
        utilization,
        fixed_cost,
        time_cost,
        total_cost: fixed_cost + time_cost,
        ..ResourceResult::default()
    };
    results.resources = vec![used(2, Some(0.5), 10.0, 2.0), used(0, None, 0.25, 0.0)];
    let tables = tables(&model, &scenario, &results);
    let money = Cell::Money;
    let clerk = vec![text("Clerk"), Cell::Count(2), Cell::Share(0.5), Cell::Count(2), money(10.0), money(2.0), money(12.0)];
    // With nothing available there is no utilization, which is not 0 %.
    let van = vec![text("Van"), Cell::Count(0), Cell::None, Cell::Count(0), money(0.25), money(0.0), money(0.25)];
    let sums = vec![text("Total"), Cell::None, Cell::None, Cell::None, money(10.25), money(2.0), money(12.25)];
    assert_eq!(rows(&tables, TableName::Resources), [clerk, van, sums]);
}

#[test]
fn the_run_table_has_a_row_for_each_note() {
    let (model, mut scenario) = orders();
    scenario.seed = 42;
    let note = |words: &str| Note { at: Place::Model, kind: NoteKind::Inside, words: words.to_owned() };
    let mut results = nothing(&model, &scenario, Level::Time);
    results.at = Ticks::of(90.0, TimeUnit::Minute);
    results.ended = Some(Ended::Duration);
    results.notes = vec![note("1 token was still in the process when the run ended."), note("Another.")];
    let tables = tables(&model, &scenario, &results);
    let pair = |item: &str, value: Cell| vec![text(item), value];
    let expected = [
        pair("Level", text("Time analysis")),
        pair("Ended", text("At the duration")),
        pair("Length", Cell::Time(90.0)),
        pair("Seed", text("42")),
        pair("Time unit", text("Minutes")),
        pair("Note", text("1 token was still in the process when the run ended.")),
        pair("Note", text("Another.")),
    ];
    assert_eq!(rows(&tables, TableName::Run), expected);
}

#[test]
fn a_process_with_5000_elements_gives_5000_rows() {
    let (mut model, mut scenario) = orders();
    let mut last = NodeId(u32::try_from(WORK).unwrap());
    while model.nodes.len() < 5_000 {
        let next = add(&mut model, &mut scenario, None, "Work", Kind::Activity(Activity::default()));
        join(&mut model, &mut scenario, last, next);
        last = next;
    }
    let results = Run::new(model.clone(), scenario.clone(), Level::Validation).unwrap().results();
    let tables = tables(&model, &scenario, &results);
    assert_eq!(rows(&tables, TableName::Elements).len(), 5_000);
}

#[test]
fn a_name_that_starts_with_an_equals_sign_comes_through_unchanged() {
    let (mut model, mut scenario) = orders();
    model.processes[0].name = "=cmd|'/c calc'!A1".to_owned();
    model.nodes[WORK].name = "=1+1".to_owned();
    scenario.resources = vec![Resource { name: "=SUM(A1:A9)".to_owned(), quantity: 1, fixed_cost: 0.0, unit_cost: 0.0 }];
    let mut results = nothing(&model, &scenario, Level::Resources);
    results.resources = vec![ResourceResult::default()];
    let tables = tables(&model, &scenario, &results);
    let cell = |name, row: usize, column: usize| rows(&tables, name).get(row).and_then(|cells| cells.get(column)).cloned();
    assert_eq!(cell(TableName::Processes, 0, 0), Some(text("=cmd|'/c calc'!A1")));
    assert_eq!(cell(TableName::Elements, WORK, 0), Some(text("=1+1")));
    assert_eq!(cell(TableName::Elements, WORK, 2), Some(text("=cmd|'/c calc'!A1")));
    assert_eq!(cell(TableName::Resources, 0, 0), Some(text("=SUM(A1:A9)")));
}

/// The process of the pool `Orders`: a start, the task `Check`, a choice, an end, and the task `Nobody`, to which no flow leads.
fn orders() -> (Model, Scenario) {
    let mut model = Model { processes: vec![Process { name: "Orders".to_owned() }], ..Model::default() };
    let mut scenario =
        Scenario { unit: TimeUnit::Minute, duration: None, warm_up: None, seed: 1, nodes: Vec::new(), flows: Vec::new(), resources: Vec::new() };
    let start = add(&mut model, &mut scenario, None, "Order received", Kind::Start(Trigger::None));
    let work = add(&mut model, &mut scenario, None, "Check", Kind::Activity(Activity::default()));
    let choice = add(&mut model, &mut scenario, None, "Good?", Kind::Gateway(Gateway::Exclusive));
    let done = add(&mut model, &mut scenario, None, "Done", Kind::End(Trigger::None));
    add(&mut model, &mut scenario, None, "Nobody", Kind::Activity(Activity::default()));
    scenario.nodes[START].arrivals = Some(1);
    for (from, to) in [(start, work), (work, choice), (choice, done)] {
        join(&mut model, &mut scenario, from, to);
    }
    assert_eq!([start, work, choice, done].map(|node| node.0), [START, WORK, CHOICE, DONE].map(|at| u32::try_from(at).unwrap()));
    assert_eq!(model.nodes.len(), NOBODY + 1);
    (model, scenario)
}

fn add(model: &mut Model, scenario: &mut Scenario, parent: Option<NodeId>, name: &str, kind: Kind) -> NodeId {
    model.nodes.push(Node { name: name.to_owned(), process: ProcessId(0), parent, kind });
    scenario.nodes.push(NodeData::default());
    NodeId(u32::try_from(model.nodes.len()).unwrap() - 1)
}

fn join(model: &mut Model, scenario: &mut Scenario, from: NodeId, to: NodeId) {
    model.flows.push(Flow { from, to, rule: FlowRule::Always });
    scenario.flows.push(None);
}

/// The results of a run of `model` at `level` in which nothing happened.
fn nothing(model: &Model, scenario: &Scenario, level: Level) -> Results {
    Results {
        level,
        at: Ticks::ZERO,
        ended: Some(Ended::Done),
        processes: vec![ProcessResult::default(); model.processes.len()],
        nodes: vec![NodeResult::default(); model.nodes.len()],
        flows: vec![0; model.flows.len()],
        resources: vec![ResourceResult::default(); if level == Level::Resources { scenario.resources.len() } else { 0 }],
        notes: Vec::new(),
    }
}

/// The rows of the table `name`, none where there is no such table.
fn rows(tables: &[Table], name: TableName) -> Vec<Vec<Cell>> {
    tables.iter().filter(|table| table.name == name).flat_map(|table| table.rows.clone()).collect()
}

/// The row of the table `name` whose first cell is `first`, empty where there is no such row.
fn row_of(tables: &[Table], name: TableName, first: &str) -> Vec<Cell> {
    rows(tables, name).into_iter().find(|row| row[0] == text(first)).unwrap_or_default()
}

fn text(words: &str) -> Cell {
    Cell::Text(words.to_owned())
}
