//! The menu items of a file's shape that call a command of the program by its number (vectors), through `shape.actions` and
//! `shape.run_action`.

use diacraft_doc::{Document, RowKey};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::{blank_session, run, snapshot};

/// The ids that open something in the window, with the word the item answers.
const OPENS: [(u32, &str); 9] = [
    (1009, "document_properties"),
    (1032, "field"),
    (1065, "format_line"),
    (1067, "format_text"),
    (1076, "page_setup"),
    (1227, "text_tool"),
    (1496, "page_width"),
    (1585, "hyperlinks"),
    (1619, "hyperlinks"),
];

/// A drawing with a rectangle whose menu has one row for each of the formulas `rows`, named, and so on.
fn open(rows: &[String]) -> Session {
    let mut shape = ShapeBuilder::new(1)
        .cell_u("Width", "2", "IN")
        .cell_u("Height", "1", "IN")
        .cell_u("PinX", "4", "IN")
        .cell_u("PinY", "4", "IN")
        .row_cell("User", None, RowKey::name("n"), "Value", "3");
    for (n, formula) in rows.iter().enumerate() {
        let row = || RowKey::name(&format!("R{n}"));
        shape = shape.row_cell("Actions", None, row(), "Menu", &format!("R{n}")).row_formula("Actions", None, row(), "Action", formula, "0");
    }
    let page = PageBuilder::new().name("Page-1").cell_u("PageWidth", "8.5", "IN").cell_u("PageHeight", "11", "IN").shape(shape);
    let doc: Document = DocBuilder::new().page(1, page).build();
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

fn items(s: &mut Session, id: u32) -> Vec<Value> {
    run(s, "shape.actions", json!({"id": id}))["items"].as_array().unwrap().clone()
}

fn choose(s: &mut Session, id: u32, row: &str) -> Value {
    run(s, "shape.run_action", json!({"id": id, "row": row}))
}

#[test]
fn an_item_that_opens_a_window_answers_its_word_and_writes_nothing() {
    let formulas: Vec<String> = OPENS.iter().map(|(id, _)| format!("DOCMD({id})")).collect();
    let mut s = open(&formulas);
    let listed = items(&mut s, 1);
    for (n, (id, word)) in OPENS.iter().enumerate() {
        assert_eq!((&listed[n]["enabled"], &listed[n]["effect"]), (&json!(true), &json!(word)), "{id}: {}", listed[n]);
        let before = snapshot(&s);
        let answer = choose(&mut s, 1, &format!("R{n}"));
        assert_eq!((&answer["effect"], &answer["opens"]), (&json!(word), &json!(word)), "{id}: {answer}");
        let after = snapshot(&s);
        assert_eq!((after.document, after.undo_steps, after.revision), (before.document, before.undo_steps, before.revision), "{id}");
    }
}

#[test]
fn an_id_without_a_command_of_ours_stays_greyed() {
    // 2270 makes a new item of a list: a rectangle is no lane and no phase.
    let mut s =
        open(&["DOCMD(1029)".to_owned(), "DOCMD(2499)".to_owned(), "DOCMD(2270)".to_owned(), "SETF(GETREF(User.n),1)+DOCMD(2270)".to_owned()]);
    for item in items(&mut s, 1) {
        assert_eq!(item["enabled"], false, "{item}");
        assert!(item["why"].as_str().is_some_and(|why| why.contains("no command for that number")), "{item}");
    }
    assert!(s.execute("shape.run_action", &json!({"id": 1, "row": "R2"})).is_err());
}

/// The writes go first and the last word opens.
#[test]
fn the_words_beside_writes_open_after_them_and_the_last_one_opens() {
    let mut s = open(&["SETF(GETREF(User.n),5)+DOCMD(1065)+DOCMD(1067)".to_owned()]);
    let steps = snapshot(&s).undo_steps;
    let answer = choose(&mut s, 1, "R0");
    assert_eq!((&answer["effect"], &answer["opens"], &answer["changed"]), (&json!("set_cells"), &json!("format_text"), &json!(true)), "{answer}");
    assert_eq!(run(&mut s, "sheet.cell", json!({"id": 1, "cell": "User.n"}))["value"], json!(5.0));
    let after = snapshot(&s);
    assert_eq!((after.undo_steps, after.next_undo.as_deref()), (steps + 1, Some("Shape Action")));
}

/// The lanes, or the phases, of the page's one structure, in their order.
fn parts(s: &mut Session, what: &str) -> Vec<u32> {
    let info = run(s, "swimlane.info", json!({}));
    info["structures"][0][what].as_array().unwrap().iter().map(|p| u32::try_from(p["id"].as_u64().unwrap()).unwrap()).collect()
}

/// A shape of the page takes a menu row `Before` that calls `DOCMD(2270)`.
fn takes_a_row(s: &mut Session, id: u32) {
    // A lane or a phase that holds no Actions section takes one; one that holds it already refuses a second.
    let _ = s.execute("sheet.add_section", &json!({"id": id, "section": "Actions"}));
    run(s, "sheet.add_row", json!({"id": id, "section": "Actions", "name": "Before"}));
    run(s, "sheet.set_cell", json!({"id": id, "cell": "Actions.Before.Menu", "formula": "\"Before\""}));
    run(s, "sheet.set_cell", json!({"id": id, "cell": "Actions.Before.Action", "formula": "DOCMD(2270)"}));
}

#[test]
fn an_item_of_a_lane_or_of_a_phase_makes_a_new_one_before_it() {
    let mut s = blank_session();
    run(&mut s, "swimlane.create", json!({"lanes": 3, "phases": 2}));
    for (what, at) in [("lanes", 1), ("phases", 1)] {
        let before = parts(&mut s, what);
        takes_a_row(&mut s, before[at]);
        let listed = items(&mut s, before[at]);
        let row = listed.iter().find(|item| item["row"] == "Before").unwrap();
        assert_eq!((&row["enabled"], &row["effect"]), (&json!(true), &json!("insert_before")), "{what}: {row}");
        let steps = snapshot(&s).undo_steps;
        choose(&mut s, before[at], "Before");
        let after = parts(&mut s, what);
        assert_eq!(after.len(), before.len() + 1, "{what}");
        assert_eq!((&after[..at], after[at + 1], snapshot(&s).undo_steps), (&before[..at], before[at], steps + 1), "{what}: {after:?}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(parts(&mut s, what), before, "{what}: one Undo gives them back");
    }
}
