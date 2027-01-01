//! The menu items of a page's own rows: `shape.actions` and `shape.run_action` with `page` and no `id`.

use diacraft_doc::{Document, RowKey};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::{blank_session, run, snapshot};

/// The rows of the page's menu, each a name and its `Action`.
const ROWS: [(&str, &str); 6] = [
    ("Count", "SETF(\"User.count\",User.count+1)"),
    ("Wider", "SETF(\"PageWidth\",PageWidth*2)+SETF(\"User.count\",PageWidth)"),
    ("Setup", "DOCMD(1076)"),
    ("Forward", "DOCMD(1045)"),
    ("Away", "HYPERLINK(\"https://example.net\")"),
    ("Tagged", "SETF(\"User.count\",0)"),
];

/// A drawing of one page, 8.5 by 11 in, with `User.count` 1, the rows of [`ROWS`] and a shape.
fn open() -> Session {
    let mut page = PageBuilder::new().name("Page-1").cell_u("PageWidth", "8.5", "IN").cell_u("PageHeight", "11", "IN");
    page = page.row_cell("User", None, RowKey::name("count"), "Value", "1");
    for (name, formula) in ROWS {
        let row = || RowKey::name(name);
        page = page.row_cell("Actions", None, row(), "Menu", name).row_formula("Actions", None, row(), "Action", formula, "0");
    }
    page = page.row_cell("Actions", None, RowKey::name("Tagged"), "TagName", "Tavrin");
    let doc: Document = DocBuilder::new().page(1, page.shape(ShapeBuilder::new(1).cell_u("Width", "1", "IN"))).build();
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

fn items(s: &mut Session) -> Vec<Value> {
    run(s, "shape.actions", json!({"page": 1}))["items"].as_array().unwrap().clone()
}

fn choose(s: &mut Session, row: &str) -> Value {
    run(s, "shape.run_action", json!({"page": 1, "row": row}))
}

fn number(s: &mut Session, cell: &str) -> f64 {
    run(s, "sheet.cell", json!({"page": 1, "cell": cell}))["value"].as_f64().unwrap()
}

#[test]
fn a_pages_own_rows_are_listed_with_their_effects_and_a_row_of_a_shape_alone_is_greyed() {
    let mut s = open();
    let listed = items(&mut s);
    let seen: Vec<(&str, bool, &str)> =
        listed.iter().map(|i| (i["row"].as_str().unwrap(), i["enabled"].as_bool().unwrap(), i["effect"].as_str().unwrap_or(""))).collect();
    assert_eq!(
        seen,
        [
            ("Count", true, "set_cells"),
            ("Wider", true, "set_cells"),
            ("Setup", true, "page_setup"),
            ("Forward", false, ""),
            ("Away", true, "follow_link")
        ]
    );
    assert!(listed[3]["why"].as_str().is_some_and(|why| why.contains("needs a shape")), "{}", listed[3]);
}

#[test]
fn a_pages_item_reads_the_pages_cells_and_writes_them_in_one_step() {
    let mut s = open();
    let steps = snapshot(&s).undo_steps;
    let answer = choose(&mut s, "Count");
    assert_eq!((&answer["id"], &answer["changed"]), (&Value::Null, &json!(true)), "{answer}");
    assert_eq!((number(&mut s, "User.count"), snapshot(&s).undo_steps), (2.0, steps + 1));
    choose(&mut s, "Wider");
    assert_eq!((number(&mut s, "PageWidth"), number(&mut s, "User.count")), (17.0, 17.0));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((number(&mut s, "PageWidth"), number(&mut s, "User.count")), (8.5, 2.0));
    let opened = choose(&mut s, "Setup");
    assert_eq!(opened["opens"], "page_setup", "{opened}");
    let away = choose(&mut s, "Away");
    assert_eq!(away["follow"]["url"], "https://example.net", "{away}");
}

#[test]
fn a_row_needs_a_page_or_a_shape_and_an_unknown_row_is_said() {
    let mut s = open();
    let words = |s: &mut Session, command: &str, params: Value| s.execute(command, &params).unwrap_err().to_string();
    let neither = words(&mut s, "shape.actions", json!({}));
    assert!(neither.contains("`id` or `page`"), "{neither}");
    let unknown = words(&mut s, "shape.run_action", json!({"page": 1, "row": "Gone"}));
    assert!(unknown.contains("no menu row"), "{unknown}");
    assert_eq!(choose(&mut s, "Tagged")["changed"], json!(true), "a row of a tag's menu runs as any other");
    let absent = words(&mut s, "shape.actions", json!({"page": 9}));
    assert!(absent.contains("no page"), "{absent}");
    assert_eq!(run(&mut s, "shape.actions", json!({"id": 1}))["items"], json!([]), "the shape has no rows of its own");
}
