//! The table of the results below the drawing: its tables and cells, sorting, the shapes of its rows, copying, exporting, the keyboard and the screen reader.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use diacraft_engine::data::{Cell as Read, Format, Source};
use diacraft_engine::simulation::Cell;
use diacraft_ui_egui::{FileHost, SavePicker, SaveRequest};
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable as _};
use serde_json::{Value, json};

use super::{Process, SIZE, act, element, open_the_view, state, to_the_end};
use crate::edit::text::editing::{edit_window_on, key};
use crate::host::file_host::{Memory, Page};
use crate::panes::panes::click_on;
use crate::support::{Rest, TempDir, Window, elements_named, press, run_command};

/// A picker that answers from a queue, and what it was asked.
struct Answers {
    asked: Arc<Mutex<Vec<SaveRequest>>>,
    picker: SavePicker,
}

/// The level of V3 with the costs of V4: the start event is `Start`, the task `A`.
fn vector_four() -> Process {
    let mut p = Process::one_clerk();
    let (start, task) = (p.start, p.task);
    for (id, name) in [(start, "Start"), (task, "A")] {
        super::run(&mut p.s, "shape.set_text", json!({"id": id, "text": name}));
    }
    p.set(json!({"ids": [task], "cost": 3}));
    p.set(json!({"resource": 1, "cost": 10, "unit_cost": 0.1}));
    p
}

/// A process of two tasks in a row, `A` done by the clerk and `B` by the manager, with two tokens a minute apart. The average waits are 29.5 and 30 minutes.
fn two_tasks() -> Process {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let spots = [("bpmn.start-event", "Start", 1.0), ("bpmn.task", "A", 3.5), ("bpmn.task", "B", 6.0), ("bpmn.end-event", "End", 9.0)];
    let ids = spots.map(|(master, name, x)| {
        let id = super::drop_at(&mut s, master, (x, 6.0));
        super::run(&mut s, "shape.set_text", json!({"id": id, "text": name}));
        id
    });
    for pair in ids.windows(2) {
        super::join(&mut s, pair[0], pair[1]);
    }
    let mut p = Process { s, start: ids[0], task: ids[1] };
    p.set(json!({"ids": [p.start], "arrivals": 2, "interval": {"constant": 1.0, "unit": "min"}}));
    for (task, name, minutes) in [(ids[1], "Clerk", 60.0), (ids[2], "Manager", 120.0)] {
        let resource = super::run(&mut p.s, "bpmn.resource_add", json!({"name": name}))["resource"].clone();
        p.set(json!({"resource": resource, "quantity": 1}));
        p.set(json!({"ids": [task], "time": {"constant": minutes, "unit": "min"}, "needs": {"all": [{"resource": resource, "quantity": 1}]}}));
    }
    p.level(3);
    p
}

/// A window on the drawing with the view on and a run that has ended.
fn run_of(p: Process) -> Window {
    let mut w = p.in_the_view();
    finish(&mut w);
    w
}

fn finish(w: &mut Window) {
    act(w, "start");
    to_the_end(w);
}

/// The same with the app built by `build` first, and the results shown.
fn run_in(p: Process, build: impl FnOnce(diacraft_ui_egui::DiacraftApp) -> diacraft_ui_egui::DiacraftApp) -> Window {
    let app = diacraft_ui_egui::DiacraftApp::new(p.s, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(build(app), SIZE);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    open_the_view(&mut w);
    finish(&mut w);
    w
}

/// The same in a window wide enough that every column of the table is in view.
fn run_in_a_wide_window(p: Process) -> Window {
    let mut w = edit_window_on(p.s, [3000.0, 900.0]);
    open_the_view(&mut w);
    finish(&mut w);
    w
}

fn table_of(w: &mut Window, table: &str) {
    run_command(w, "window.simulationResults", json!({"table": table}));
}

fn headings(w: &Window) -> Vec<String> {
    w.state().simulation_results_headings()
}

fn texts(w: &Window) -> Vec<Vec<String>> {
    w.state().simulation_results_texts()
}

/// The place of the column whose heading is `words`, a unit or a currency after it left out, else of the first whose heading begins with them.
fn column(w: &Window, words: &str) -> usize {
    let headings = headings(w);
    let is_whole = |heading: &String| heading.strip_prefix(words).is_some_and(|rest| rest.is_empty() || rest.starts_with(" ("));
    let whole = headings.iter().position(is_whole);
    whole.or_else(|| headings.iter().position(|heading| heading.starts_with(words))).unwrap_or_else(|| panic!("no column {words} in {headings:?}"))
}

/// The row whose first cell is `name`.
fn row_of(w: &Window, name: &str) -> Vec<String> {
    texts(w).into_iter().find(|row| row[0] == name).unwrap_or_else(|| panic!("no row {name} in {:?}", texts(w)))
}

fn shown(w: &Window, row: &str, heading: &str) -> String {
    row_of(w, row)[column(w, heading)].clone()
}

/// The names of the rows, in the order shown.
fn names(w: &Window) -> Vec<String> {
    texts(w).into_iter().map(|row| row[0].clone()).collect()
}

/// Whether a node of the accessibility tree has exactly these words as its label.
fn says(w: &Window, words: &str) -> bool {
    w.query_all_by_label(words).next().is_some()
}

fn selection(w: &Window) -> Value {
    w.state().window_state()["selection"].clone()
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

fn has(w: &Window, name: &str) -> bool {
    element(w, name).is_some()
}

/// The id in the element name of the row whose first cell is `name`, at the level of the shown order.
fn row_id(w: &Window, name: &str) -> usize {
    w.state().simulation_results_row_ids()[names(w).iter().position(|n| n == name).unwrap()]
}

fn click_row(w: &mut Window, name: &str) {
    let id = row_id(w, name);
    click_on(w, &format!("simulation.results.row.{id}"));
}

/// A click with Ctrl on the row whose first cell is `name`, which chooses the row or takes it out of those chosen.
fn ctrl_click_row(w: &mut Window, name: &str) {
    let id = row_id(w, name);
    let at = w.state().element(&format!("simulation.results.row.{id}")).unwrap().rect.center();
    crate::edit::text::editing::hold(w, Modifiers::COMMAND);
    crate::support::click(w, at);
    crate::edit::text::editing::hold(w, Modifiers::NONE);
    w.rest();
}

/// The text a Ctrl+C put on the clipboard.
fn copied(w: &mut Window) -> String {
    w.input_mut().events.push(Event::Copy);
    w.step();
    let out = w.output().platform_output.commands.iter().find_map(|command| match command {
        egui::OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    });
    w.rest();
    out.unwrap_or_else(|| panic!("nothing was copied"))
}

/// The sheets of the workbook at `bytes`: each name with its headings and rows.
fn sheets(bytes: &[u8]) -> Vec<(String, Vec<String>, Vec<Vec<Read>>)> {
    let source = Source::open(Format::Xlsx, bytes).unwrap();
    let names: Vec<String> = source.choices().iter().map(|choice| choice.name.clone()).collect();
    let read = |(at, name): (usize, String)| {
        let table = source.table(at, true).unwrap();
        (name, table.headers, table.rows)
    };
    names.into_iter().enumerate().map(read).collect()
}

/// Whether the cell of the window is the cell of the workbook.
fn same(window: &Cell, book: &Read) -> bool {
    match (window, book) {
        (Cell::None, Read::Blank) => true,
        (Cell::Text(a), Read::Text(b)) => a.as_str() == &**b,
        (Cell::Count(a), Read::Number(b)) => (*a as f64 - b).abs() < 1e-9,
        (Cell::Time(a) | Cell::Money(a) | Cell::Share(a), Read::Number(b)) => (a - b).abs() < 1e-9,
        _ => false,
    }
}

/// With the costs: the cells of the window are the cells of the workbook that `simulation.export` writes.
#[test]
fn the_cells_of_vector_three_with_the_costs_of_vector_four_are_those_of_the_workbook() {
    let dir = TempDir::new("sim-results-book");
    let mut w = run_of(vector_four());
    assert_eq!(state(&w)["results"], true, "the end of a run shows them");
    assert_eq!(state(&w)["table"], "elements");
    let waits = ["Waiting, shortest", "Waiting, longest", "Waiting, average", "Waiting, deviation", "Waiting, total"];
    let told: Vec<String> = waits.iter().map(|heading| shown(&w, "A", heading)).collect();
    assert_eq!(told, ["0 min", "59 min", "29 min 30 s", "29 min 30 s", "59 min"]);
    assert!(says(&w, "A, Waiting, average, 29.5 min"), "a cell has a name, its column and its exact number");
    assert!(says(&w, "A, Total fixed cost, 6 USD"));
    table_of(&mut w, "resources");
    let clerk = ["Utilization", "Total fixed cost", "Total cost by time", "Total cost"].map(|heading| shown(&w, "Clerk", heading));
    assert_eq!(clerk, ["100.0 %", "20.00", "12.00", "32.00"]);
    let path = dir.file("results.xlsx");
    w.state_mut().execute("simulation.export", &json!({"path": path})).unwrap();
    let book = sheets(&std::fs::read(path).unwrap());
    assert_eq!(book.len(), 4);
    for (name, book_headings, rows) in book {
        table_of(&mut w, &name.to_lowercase());
        assert_eq!(headings(&w), book_headings, "{name}");
        let cells = w.state().simulation_results_cells();
        assert_eq!(cells.len(), rows.len(), "{name}");
        for (at, (window, book)) in cells.iter().zip(&rows).enumerate() {
            assert_eq!(window.len(), book.len(), "{name}, row {at}");
            assert!(window.iter().zip(book).all(|(a, b)| same(a, b)), "{name}, row {at}: {window:?} and {book:?}");
        }
    }
}

/// A person in Germany reads the numbers as every other number of the window. What is copied for another program keeps the point.
#[test]
fn the_tables_write_numbers_as_the_person_does_and_a_copy_has_the_point() {
    let mut p = vector_four();
    p.set(json!({"resource": 1, "cost": 1_234.5}));
    let mut w = run_in(p, |app| app.with_number_region("de-DE"));
    assert!(says(&w, "A, Waiting, average, 29,5 min"), "the exact number of a cell");
    table_of(&mut w, "resources");
    let clerk = ["Utilization", "Total fixed cost", "Total cost by time"].map(|heading| shown(&w, "Clerk", heading));
    assert_eq!(clerk, ["100,0 %", "2.469,00", "12,00"]);
    click_row(&mut w, "Clerk");
    let text = copied(&mut w);
    assert!(text.contains("2469") && !text.contains("2.469"), "{text}");
}

#[test]
fn the_first_level_has_no_columns_of_time_and_no_table_of_resources() {
    let w = run_of(Process::with_arrivals(3));
    assert_eq!(headings(&w), ["Name", "Kind", "Process", "Sub-process", "Tokens completed"]);
    assert!(has(&w, "simulation.results.tab.elements") && has(&w, "simulation.results.tab.processes") && has(&w, "simulation.results.tab.run"));
    assert!(!has(&w, "simulation.results.tab.resources"));
    let mut w = w;
    let why = w.state_mut().execute("window.simulationResults", &json!({"table": "resources"})).unwrap_err().to_string();
    assert!(why.contains("resources"), "{why}");
}

/// The cell of a resource that was never there is empty, and says why.
#[test]
fn a_resource_of_quantity_zero_has_an_empty_cell_that_says_none_available() {
    let mut p = vector_four();
    p.set(json!({"resource": 1, "quantity": 0}));
    let mut w = run_of(p);
    table_of(&mut w, "resources");
    assert_eq!(shown(&w, "Clerk", "Utilization"), "");
    assert!(says(&w, "Clerk, Utilization, none available"));
    assert!(has(&w, "simulation.results.notes"), "the token that waits for ever is a note");
    click_on(&mut w, "simulation.results.notes");
    assert!(w.query_all_by_label_contains("never come free").next().is_some(), "the fold shows the notes");
}

/// Up, down, the order of the process again. Empty cells stand last in both directions.
#[test]
fn a_heading_sorts_up_then_down_then_gives_the_order_of_the_process_again() {
    let mut w = run_in_a_wide_window(two_tasks());
    let first = names(&w);
    let empties: Vec<String> = first.iter().filter(|name| *name == "Start" || *name == "End").cloned().collect();
    click_on(&mut w, "simulation.results.heading.Waiting, average");
    assert_eq!((state(&w)["sort"].clone(), state(&w)["descending"].clone()), (json!("Waiting, average"), json!(false)));
    let up = names(&w);
    assert_eq!(&up[..2], ["A", "B"]);
    assert_eq!(&up[2..], &empties[..], "the empty ones keep their order");
    click_on(&mut w, "simulation.results.heading.Waiting, average");
    assert_eq!(state(&w)["descending"], true);
    let down = names(&w);
    assert_eq!(&down[..2], ["B", "A"]);
    assert_eq!(&down[2..], &empties[..], "empty cells are last in both directions");
    click_on(&mut w, "simulation.results.heading.Waiting, average");
    assert_eq!((state(&w)["sort"].clone(), names(&w)), (Value::Null, first));
}

#[test]
fn the_heading_that_is_sorted_says_so_and_the_command_sorts_the_same_way() {
    let mut w = run_in_a_wide_window(two_tasks());
    run_command(&mut w, "window.simulationResults", json!({"sort": "waiting, average", "descending": true}));
    assert_eq!(&names(&w)[..2], ["B", "A"]);
    assert!(says(&w, "Waiting, average (min), sorted descending"), "the arrow is said in words");
    run_command(&mut w, "window.simulationResults", json!({"sort": null}));
    assert_eq!(state(&w)["sort"], Value::Null);
    let why = w.state_mut().execute("window.simulationResults", &json!({"sort": "weight"})).unwrap_err().to_string();
    assert!(why.contains("weight"), "{why}");
}

/// The row's click and Enter show the page of the shape and select it.
#[test]
fn enter_on_a_row_shows_the_page_and_selects_the_shape() {
    let mut p = vector_four();
    let task = p.task;
    let elsewhere = super::run(&mut p.s, "page.add", json!({"name": "Elsewhere"}))["id"].clone();
    let mut w = run_of(p);
    run_command(&mut w, "page.select", json!({"id": elsewhere}));
    assert_eq!(w.state().window_state()["page"], elsewhere);
    click_row(&mut w, "A");
    assert_eq!((w.state().window_state()["page"].clone(), selection(&w)), (json!(1), json!([task])));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(selection(&w), json!([task]), "the row clicked has the keyboard");
}

/// A shape selected on the page marks its row.
#[test]
fn a_shape_selected_on_the_page_marks_its_row() {
    let p = vector_four();
    let task = p.task;
    let mut w = run_of(p);
    assert!(w.state().simulation_results_marked().is_empty());
    run_command(&mut w, "edit.select", json!({"ids": [task]}));
    assert_eq!(w.state().simulation_results_marked(), [row_id(&w, "A")]);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert!(w.state().simulation_results_marked().is_empty());
}

#[test]
fn a_row_of_a_shape_that_is_gone_says_so_and_shows_nothing() {
    let mut p = Process::with_arrivals(3);
    let extra = super::drop_at(&mut p.s, "bpmn.task", (4.5, 3.0));
    super::run(&mut p.s, "shape.set_text", json!({"id": extra, "text": "Extra"}));
    let mut w = run_of(p);
    // The text and the drop were the last two steps.
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "edit.undo", json!({}));
    click_row(&mut w, "Extra");
    assert!(notice(&w).contains("no longer in the drawing"), "{}", notice(&w));
    assert!(says(&w, "Extra, no longer in the drawing"));
    assert_ne!(selection(&w), json!([extra]));
}

/// An element of a sub-process page that two shapes use has two rows, and each name says through which.
#[test]
fn the_names_of_two_rows_of_one_shape_say_through_which_sub_process() {
    let mut w = run_of(two_uses_of_one_page());
    let mut inner: Vec<String> = names(&w).into_iter().filter(|name| name.starts_with("Inner")).collect();
    inner.sort();
    assert_eq!(inner, ["Inner (in Check)", "Inner (in Pay)"]);
    assert!(names(&w).contains(&"Check".to_owned()), "a name that is used once has no word");
    let first = names(&w).into_iter().position(|name| name == "Inner (in Check)").unwrap();
    let id = w.state().simulation_results_row_ids()[first];
    click_on(&mut w, &format!("simulation.results.row.{id}"));
    assert_ne!(w.state().window_state()["page"], json!(1), "the row shows the page of the sub-process");
}

/// The process Start, Check, Pay, End, whose two tasks lead to one sub-process page that holds In, Inner and Out.
fn two_uses_of_one_page() -> Process {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let spots = [("bpmn.start-event", "Start", 1.0), ("bpmn.task", "Check", 3.5), ("bpmn.task", "Pay", 6.0), ("bpmn.end-event", "End", 9.0)];
    let ids = spots.map(|(master, name, x)| named(&mut s, 1, master, name, x));
    for pair in ids.windows(2) {
        super::join(&mut s, pair[0], pair[1]);
    }
    let target = super::run(&mut s, "process.create_subprocess", json!({"id": ids[1], "page": 1}))["target"].as_u64().unwrap();
    super::run(&mut s, "process.link_subprocess", json!({"ids": [ids[2]], "to": target, "page": 1}));
    let target = u32::try_from(target).unwrap();
    let inner = [("bpmn.start-event", "In", 2.0), ("bpmn.task", "Inner", 4.5), ("bpmn.end-event", "Out", 7.0)];
    let inner = inner.map(|(master, name, x)| named(&mut s, target, master, name, x));
    for pair in inner.windows(2) {
        let flow = named(&mut s, target, "bpmn.sequence-flow", "", 1.0);
        for (end, id) in [("begin", pair[0]), ("end", pair[1])] {
            super::run(&mut s, "connector.reconnect", json!({"id": flow, "page": target, "end": end, "target": {"id": id}}));
        }
    }
    let mut p = Process { s, start: ids[0], task: ids[1] };
    p.set(json!({"ids": [p.start], "arrivals": 2, "interval": {"constant": 1.0, "unit": "min"}}));
    p.level(1);
    p
}

/// Drops `master` on the page `page` and gives it `name`.
fn named(s: &mut diacraft_engine::Session, page: u32, master: &str, name: &str, x: f64) -> u32 {
    let told = super::run(s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": page, "x": x, "y": 4.0}));
    let id = u32::try_from(told["id"].as_u64().unwrap()).unwrap();
    if !name.is_empty() {
        super::run(s, "shape.set_text", json!({"id": id, "page": page, "text": name}));
    }
    id
}

/// Copy of the rows chosen: tab-separated, with headings, a text that a spreadsheet would run guarded.
#[test]
fn copy_of_two_rows_has_the_headings_and_guards_a_formula() {
    let mut p = Process::with_arrivals(3);
    let task = p.task;
    super::run(&mut p.s, "shape.set_text", json!({"id": task, "text": "=1+1"}));
    let mut w = run_of(p);
    // The click gives the table the keyboard. The same click with Ctrl leaves no row chosen.
    click_row(&mut w, "=1+1");
    ctrl_click_row(&mut w, "=1+1");
    let all = copied(&mut w);
    assert_eq!(all.lines().count(), 1 + names(&w).len(), "with no row chosen, all of them: {all}");
    click_row(&mut w, "=1+1");
    let other = names(&w).into_iter().find(|name| name != "=1+1").unwrap();
    ctrl_click_row(&mut w, &other);
    let two = copied(&mut w);
    let lines: Vec<&str> = two.lines().collect();
    assert_eq!(lines.len(), 3, "{two}");
    assert_eq!(lines[0], "Name\tKind\tProcess\tSub-process\tTokens completed");
    assert!(lines[1..].iter().any(|line| line.starts_with("'=1+1\t")), "{two}");
    assert!(notice(&w).starts_with("Copied 2 rows"), "{}", notice(&w));
}

fn answers(paths: Vec<Option<std::path::PathBuf>>) -> Answers {
    let asked: Arc<Mutex<Vec<SaveRequest>>> = Arc::default();
    let kept = Arc::clone(&asked);
    let paths = Mutex::new(VecDeque::from(paths));
    let picker: SavePicker = Arc::new(move |request: SaveRequest| {
        kept.lock().unwrap().push(request);
        paths.lock().unwrap().pop_front().flatten()
    });
    Answers { asked, picker }
}

fn export(w: &mut Window) {
    press(w, "simulation.results.export");
    w.rest();
}

#[test]
fn export_offers_three_kinds_and_writes_the_table_shown() {
    let dir = TempDir::new("sim-results-kinds");
    let [book, csv, tsv] = ["run.xlsx", "run.csv", "run.tsv"].map(|name| dir.file(name));
    let Answers { asked, picker } = answers(vec![Some(book.clone()), Some(csv.clone()), Some(tsv.clone()), None]);
    let mut w = run_in(vector_four(), |app| app.with_results_picker(picker));
    export(&mut w);
    let request = asked.lock().unwrap()[0].clone();
    let labels: Vec<&str> = request.kinds.iter().map(|kind| kind.label).collect();
    assert_eq!(labels, ["Workbook (.xlsx)", "CSV file (.csv)", "Text, tab-separated (.tsv)"]);
    assert_eq!(request.name, "Drawing1 - Scenario 1.xlsx", "the drawing and the scenario");
    assert_eq!(sheets(&std::fs::read(&book).unwrap()).len(), 4);
    assert!(notice(&w).contains("run.xlsx") && notice(&w).contains("4 tables"), "{}", notice(&w));
    table_of(&mut w, "resources");
    export(&mut w);
    let text = std::fs::read_to_string(&csv).unwrap();
    assert!(text.starts_with("\u{feff}Name,Quantity,Utilization (share),"), "{text}");
    assert!(notice(&w).contains("Resources") && notice(&w).contains("2 rows"), "{}", notice(&w));
    export(&mut w);
    assert!(std::fs::read_to_string(&tsv).unwrap().starts_with("\u{feff}Name\tQuantity\t"));
    let written = notice(&w);
    export(&mut w);
    assert_eq!(notice(&w), written, "Cancel says nothing and writes nothing");
    assert_eq!(asked.lock().unwrap().len(), 4);
}

#[test]
fn a_file_that_cannot_be_written_is_said() {
    let dir = TempDir::new("sim-results-unwritable");
    let Answers { picker, .. } = answers(vec![Some(dir.file("missing/folder/run.xlsx"))]);
    let mut w = run_in(vector_four(), |app| app.with_results_picker(picker));
    export(&mut w);
    let said = w.state().open_error().unwrap_or_default().to_owned();
    assert!(said.contains("run.xlsx was not exported"), "{said}");
}

/// The numbers would be other after an edit, so the person is asked first.
#[test]
fn export_after_an_edit_asks_first() {
    let dir = TempDir::new("sim-results-old");
    let file = dir.file("old.xlsx");
    let Answers { asked, picker } = answers(vec![Some(file.clone())]);
    let mut w = run_in(vector_four(), |app| app.with_results_picker(picker));
    run_command(&mut w, "edit.undo", json!({}));
    assert!(says(&w, "The drawing has changed since this run."));
    export(&mut w);
    assert!(asked.lock().unwrap().is_empty(), "no dialog before the answer");
    press(&mut w, "simulation.results.ask.cancel");
    w.rest();
    assert!(!has(&w, "simulation.results.ask.export") && asked.lock().unwrap().is_empty());
    export(&mut w);
    press(&mut w, "simulation.results.ask.export");
    w.rest();
    assert_eq!(asked.lock().unwrap().len(), 1);
    assert!(file.exists());
}

/// Run again makes a new run of the drawing as it is.
#[test]
fn run_again_is_offered_after_an_edit() {
    let mut w = run_of(vector_four());
    assert!(!has(&w, "simulation.results.runAgain"));
    run_command(&mut w, "edit.undo", json!({}));
    assert!(has(&w, "simulation.results.runAgain"));
    press(&mut w, "simulation.results.runAgain");
    to_the_end(&mut w);
    assert!(!has(&w, "simulation.results.runAgain"));
    assert_eq!(state(&w)["old"], false);
}

/// A stopped run is exported with as many events as it did.
#[test]
fn export_of_a_stopped_run_gives_its_numbers() {
    let dir = TempDir::new("sim-results-stopped");
    let file = dir.file("stopped.xlsx");
    let Answers { picker, .. } = answers(vec![Some(file.clone())]);
    let mut p = Process::one_clerk();
    let start = p.start;
    p.set(json!({"ids": [start], "arrivals": 200}));
    let app = diacraft_ui_egui::DiacraftApp::new(p.s, None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
        .with_results_picker(picker);
    let mut w = crate::support::fast_window(app, SIZE);
    w.rest();
    open_the_view(&mut w);
    w.state_mut().set_simulation_portion(7, 1);
    act(&mut w, "start");
    for _ in 0..6 {
        w.step();
    }
    act(&mut w, "stop");
    w.rest();
    assert_eq!(state(&w)["results"], true, "a run that is stopped shows its results");
    table_of(&mut w, "elements");
    let in_window = w.state().simulation_results_cells();
    export(&mut w);
    let book = sheets(&std::fs::read(file).unwrap());
    let run = &book.iter().find(|(name, ..)| name == "Run").unwrap().2;
    assert!(run.iter().any(|row| row[1].display() == "By Stop"), "{run:?}");
    let elements = &book.iter().find(|(name, ..)| name == "Elements").unwrap().2;
    assert!(in_window.iter().zip(elements).all(|(a, b)| a.iter().zip(b).all(|(a, b)| same(a, b))), "{in_window:?} and {elements:?}");
}

/// In the browser the window asks for the name and hands the file over.
#[test]
fn in_the_browser_the_file_is_handed_over() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = run_in(vector_four(), |app| app.with_file_host(host));
    export(&mut w);
    assert!(w.state().name_card_open(), "the window asks for the name");
    press(&mut w, "name_card.save");
    w.rest();
    assert!(page.delivered_names().iter().any(|name| name.ends_with(".xlsx")), "{:?}", page.delivered_names());
}

#[test]
fn close_hides_the_results_and_the_button_and_the_command_show_them() {
    let mut w = run_of(vector_four());
    assert!(has(&w, "simulation.results"));
    press(&mut w, "simulation.results.close");
    w.rest();
    assert_eq!(state(&w)["results"], false);
    assert!(!has(&w, "simulation.results"));
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    press(&mut w, "ribbon.Process.SimulationResults");
    w.rest();
    assert!(has(&w, "simulation.results"));
    run_command(&mut w, "window.simulationResults", json!({"shown": false}));
    assert!(!has(&w, "simulation.results"));
    run_command(&mut w, "window.simulationResults", json!({"table": "processes"}));
    assert!(has(&w, "simulation.results"), "a table that is asked for is shown");
    assert_eq!(state(&w)["table"], "processes");
}

#[test]
fn before_a_run_the_panel_says_that_there_are_no_results() {
    let mut w = vector_four().in_the_view();
    run_command(&mut w, "window.simulationResults", json!({"shown": true}));
    assert!(says(&w, "Not run yet."));
    assert!(!has(&w, "simulation.results.export"));
    let why = w.state_mut().execute("window.simulationResults", &json!({"table": "run"})).unwrap_err().to_string();
    assert!(why.contains("no results"), "{why}");
}

/// The line above the table: the scenario, the level, the length and how it ended.
#[test]
fn the_line_above_the_table_tells_the_level_the_length_and_the_end() {
    let w = run_of(vector_four());
    let summary = w.state().simulation_results_summary();
    assert!(summary.contains("Resource analysis"), "{summary}");
    assert!(summary.contains("2 h"), "{summary}");
    assert!(summary.contains("nothing was left"), "{summary}");
}

/// Only the rows in view are laid out.
#[test]
fn five_thousand_rows_lay_out_only_those_in_view() {
    let mut w = run_of(vector_four());
    w.state_mut().pad_simulation_results(5_000);
    w.step();
    w.step();
    assert_eq!(w.state().simulation_results_texts().len(), 5_000);
    let drawn = elements_named(&w, "simulation.results.row.").len();
    assert!(drawn > 0 && drawn < 60, "{drawn} rows were laid out");
}

/// The name of what has the keyboard.
fn keyboard(w: &Window) -> String {
    let mut focused = w.query_all(By::new().predicate(|node| node.is_focused()));
    focused.next().and_then(|node| node.accesskit_node().label()).unwrap_or_default()
}

#[test]
fn f6_reaches_the_table_the_arrows_move_in_it_and_escape_gives_the_page_back() {
    let mut w = run_of(vector_four());
    let grid = "Elements table, 3 rows";
    let mut reached = false;
    for _ in 0..30 {
        key(&mut w, Key::F6, Modifiers::NONE);
        if keyboard(&w) == grid {
            reached = true;
            break;
        }
    }
    assert!(reached, "F6 never reached the table");
    assert!(w.get_by_role_and_label(Role::Grid, grid).accesskit_node().is_focused());
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(selection(&w).as_array().map(Vec::len), Some(1), "Enter shows the shape of the current row");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_ne!(keyboard(&w), grid);
}

#[test]
fn the_table_has_a_grid_column_headings_and_cells_for_a_screen_reader() {
    let w = run_of(vector_four());
    for (role, name) in [(Role::Grid, "Elements table, 3 rows"), (Role::ColumnHeader, "Waiting, average (min)"), (Role::Tab, "Resources")] {
        assert!(w.query_all_by_role_and_label(role, name).next().is_some(), "{role:?} {name}");
    }
    let cell = w.query_all_by_role_and_label(Role::GridCell, "A, Waiting, average, 29.5 min").next();
    assert!(cell.is_some());
}

/// The drawing keeps a third of the height when both panels below it are open.
#[test]
fn the_results_stand_above_the_external_data_window() {
    let mut w = run_of(vector_four());
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    let results = element(&w, "simulation.results").unwrap();
    let data = element(&w, "externaldata").unwrap();
    assert!(results.height() > 90.0, "the headings and a row are in view: {results:?}");
    assert!(results.bottom() <= data.top() + 1.0, "{results:?} above {data:?}");
    let canvas = element(&w, "canvas").unwrap();
    let band = data.bottom() - canvas.top();
    assert!(canvas.height() >= band / 3.0 - 1.0, "{canvas:?} in {band}");
}

#[test]
fn the_view_closed_takes_the_results_with_it() {
    let mut w = run_of(vector_four());
    run_command(&mut w, "window.simulation", json!({"on": false}));
    assert!(!has(&w, "simulation.results"));
}

// Several drawings. Export of the results is the window's: its Save dialog, the dialog that is up and the file that is being written stay with the window.

/// Clicks Save on the card that asks for the name, and gives no frame more: the file is not written yet.
fn save_the_card(w: &mut Window) {
    let at = w.state().element("name_card.save").expect("the card is drawn").rect.center();
    crate::support::click(w, at);
}

/// A window of the browser on the drawing of V3, with a second drawing behind it and Save clicked on the card of its results. → the window and the view of the second drawing.
fn saving_with_a_drawing_behind(page: &Arc<Page>) -> (Window, u32) {
    let host: Arc<dyn FileHost> = Arc::clone(page) as Arc<dyn FileHost>;
    let mut w = run_in(vector_four(), |app| app.with_file_host(host));
    let view = w.state_mut().open_behind(diacraft_testkit::fixtures::landscape_session()).expect("a second drawing fits");
    w.rest();
    export(&mut w);
    save_the_card(&mut w);
    assert!(w.state().exporting_simulation_results(), "the file is not written yet");
    (w, view)
}

fn a_workbook_was_handed_over(w: &Window, page: &Page) {
    assert!(!w.state().exporting_simulation_results());
    assert!(page.delivered_names().iter().any(|name| name.ends_with(".xlsx")), "{:?}", page.delivered_names());
    assert!(notice(w).contains(".xlsx"), "{}", notice(w));
}

#[test]
fn the_results_of_a_second_drawing_are_exported() {
    let dir = TempDir::new("sim-results-second");
    let file = dir.file("second.xlsx");
    let Answers { asked, picker } = answers(vec![Some(file.clone())]);
    let first = diacraft_testkit::fixtures::landscape_session();
    let app = diacraft_ui_egui::DiacraftApp::new(first, None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
        .with_results_picker(picker);
    let mut w = crate::support::fast_window(app, SIZE);
    w.rest();
    let view = w.state_mut().open_behind(vector_four().s).expect("a second drawing fits");
    w.rest();
    run_command(&mut w, "window.showView", json!({"view": view}));
    open_the_view(&mut w);
    finish(&mut w);
    export(&mut w);
    assert_eq!(asked.lock().unwrap().len(), 1, "the Save dialog of the second drawing");
    assert_eq!(sheets(&std::fs::read(&file).unwrap()).len(), 4);
    assert!(notice(&w).contains("second.xlsx"), "{}", notice(&w));
}

#[test]
fn an_export_under_way_ends_with_another_drawing_in_front() {
    let _memory = Memory::on();
    let page = Page::new();
    let (mut w, view) = saving_with_a_drawing_behind(&page);
    w.state_mut().execute("window.showView", &json!({"view": view})).unwrap();
    assert!(w.state().exporting_simulation_results(), "the export is the window's, so it goes on");
    w.rest();
    a_workbook_was_handed_over(&w, &page);
}

#[test]
fn closing_the_drawing_whose_results_are_being_written_ends_no_export() {
    let _memory = Memory::on();
    let page = Page::new();
    let (mut w, _) = saving_with_a_drawing_behind(&page);
    w.state_mut().execute("window.closeDrawing", &json!({"discard": true})).unwrap();
    assert!(w.state().exporting_simulation_results(), "the export is the window's, so it goes on");
    w.rest();
    a_workbook_was_handed_over(&w, &page);
    assert_eq!(w.state().ui_panics(), 0);
}
