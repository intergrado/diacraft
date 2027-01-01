//! The menu items of a file's shape that follow a link or go to a page, and the rows of a tag,
//! through `shape.actions` and `shape.run_action`.

use diacraft_doc::{Document, RowKey};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::{blank_session, run, snapshot};

/// A drawing of the pages `Page-1`, `Ridge`, `Tolvane` and a second `Ridge`, with a shape on the first whose menu has one row for each of the formulas `rows`, named, and so on.
fn open(rows: &[&str]) -> Session {
    open_with(rows, |shape| shape)
}

fn open_with(rows: &[&str], build: impl FnOnce(ShapeBuilder) -> ShapeBuilder) -> Session {
    let mut shape = ShapeBuilder::new(1)
        .cell_u("Width", "2", "IN")
        .cell_u("Height", "1", "IN")
        .cell_u("PinX", "4", "IN")
        .cell_u("PinY", "4", "IN")
        .row_cell("User", None, RowKey::name("n"), "Value", "3")
        .row_formula("User", None, RowKey::name("target"), "Value", "\"https://example.net/a\"", "https://example.net/a");
    for (n, formula) in rows.iter().enumerate() {
        let row = || RowKey::name(&format!("R{n}"));
        shape = shape.row_cell("Actions", None, row(), "Menu", &format!("R{n}")).row_formula("Actions", None, row(), "Action", formula, "0");
    }
    let page = |name: &str| PageBuilder::new().name(name).cell_u("PageWidth", "8.5", "IN").cell_u("PageHeight", "11", "IN");
    let doc: Document =
        DocBuilder::new().page(1, page("Page-1").shape(build(shape))).page(2, page("Ridge")).page(3, page("Tolvane")).page(4, page("Ridge")).build();
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

fn items(s: &mut Session) -> Vec<Value> {
    run(s, "shape.actions", json!({"id": 1}))["items"].as_array().unwrap().clone()
}

fn choose(s: &mut Session, row: &str) -> Value {
    run(s, "shape.run_action", json!({"id": 1, "row": row}))
}

/// Chooses a row that must be refused, with the drawing and its history left as they were. → the words.
fn refused(s: &mut Session, row: &str) -> String {
    let before = snapshot(s);
    let words = s.execute("shape.run_action", &json!({"id": 1, "row": row})).unwrap_err().to_string();
    let after = snapshot(s);
    assert_eq!((after.document, after.undo_steps, after.revision), (before.document, before.undo_steps, before.revision), "{row}: {words}");
    words
}

/// The item answers where a click on such a link goes, and nothing is opened or changed by a program.
#[test]
fn an_item_that_follows_a_link_answers_where_a_click_would_go() {
    let mut s = open(&[
        "HYPERLINK(\"https://example.net/sheet\")",
        "HYPERLINK(\"https://example.net\",\"part\",\"\",TRUE)",
        "HYPERLINK(\"\",\"Tolvane\")",
        "IF(User.n>2,HYPERLINK(\"mailto:someone@example.net\"),HYPERLINK(\"https://example.net/no\"))",
    ]);
    for item in items(&mut s) {
        assert_eq!((&item["enabled"], &item["effect"]), (&json!(true), &json!("follow_link")), "{item}");
    }
    let before = snapshot(&s);
    let answer = choose(&mut s, "R0");
    assert_eq!((&answer["effect"], &answer["changed"]), (&json!("follow_link"), &json!(false)), "{answer}");
    assert_eq!(
        (&answer["follow"]["kind"], &answer["follow"]["url"], &answer["follow"]["new_window"]),
        (&json!("web"), &json!("https://example.net/sheet"), &json!(false)),
        "{answer}"
    );
    let answer = choose(&mut s, "R1");
    assert_eq!((&answer["follow"]["url"], &answer["follow"]["new_window"]), (&json!("https://example.net#part"), &json!(true)), "{answer}");
    let answer = choose(&mut s, "R2");
    assert_eq!((&answer["follow"]["kind"], &answer["follow"]["target_page"]), (&json!("page"), &json!(3)), "{answer}");
    let answer = choose(&mut s, "R3");
    assert_eq!(answer["follow"]["kind"], "mail", "{answer}");
    let after = snapshot(&s);
    assert_eq!((after.document, after.undo_steps, after.revision), (before.document, before.undo_steps, before.revision));
}

/// A file, a path, another program's scheme and a line break are refused in the words of a link, and nothing starts.
#[test]
fn an_item_that_would_open_a_file_or_a_program_is_refused() {
    let mut s = open(&[
        "HYPERLINK(\"C:\\Tools\\zarp.cmd\")",
        "HYPERLINK(\"javascript:alert(1)\")",
        "HYPERLINK(\"https://exa%0Ample.net\")",
        "HYPERLINK(\"\")",
    ]);
    for row in ["R0", "R1", "R2"] {
        let words = refused(&mut s, row);
        assert!(words.contains("not followed"), "{row}: {words}");
    }
    // Neither an address nor a sub-address: nothing to follow, and nothing to say.
    let answer = choose(&mut s, "R3");
    assert!(answer["follow"].is_null(), "{answer}");
}

/// The first page of the name is where the item goes; a name no page has is said and never becomes an address.
#[test]
fn an_item_goes_to_the_first_page_of_the_name_and_never_to_an_address() {
    let mut s = open(&["GOTOPAGE(\"Ridge\")", "GOTOPAGE(\"Delta\")", "GOTOPAGE(\"\")"]);
    let answer = choose(&mut s, "R0");
    assert_eq!((&answer["follow"]["kind"], &answer["follow"]["target_page"]), (&json!("page"), &json!(2)), "{answer}");
    for row in ["R1", "R2"] {
        let words = refused(&mut s, row);
        assert!(words.contains("no page of this drawing") && !words.contains("https"), "{row}: {words}");
    }
}

/// The writes are made first, the link is what the drawing says by then, and a link that is refused beside writes is a note.
#[test]
fn a_link_beside_writes_follows_them_and_a_refused_one_is_said() {
    let mut s = open(&[
        "SETF(GETREF(User.n),9)+HYPERLINK(\"https://example.net\")",
        "SETF(GETREF(User.target),\"\"\"https://example.net/b\"\"\")+HYPERLINK(User.target)",
        "SETF(GETREF(User.n),8)+HYPERLINK(\"C:\\x\")",
    ]);
    let steps = snapshot(&s).undo_steps;
    let answer = choose(&mut s, "R0");
    assert_eq!(
        (&answer["effect"], &answer["changed"], &answer["follow"]["url"]),
        (&json!("set_cells"), &json!(true), &json!("https://example.net")),
        "{answer}"
    );
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    let answer = choose(&mut s, "R1");
    assert_eq!(answer["follow"]["url"], "https://example.net/b", "{answer}");
    let answer = choose(&mut s, "R2");
    assert!(answer["follow"].is_null() && answer["notes"].to_string().contains("not followed"), "{answer}");
    assert_eq!(run(&mut s, "sheet.cell", json!({"id": 1, "cell": "User.n"}))["value"], json!(8.0));
}

/// A row of a tag is on the menu of that tag or on none.
#[test]
fn a_row_of_a_tag_is_not_on_the_shapes_menu() {
    let mut s = open_with(&["SETF(GETREF(User.n),1)", "SETF(GETREF(User.n),2)", "SETF(GETREF(User.n),3)"], |shape| {
        shape.row_cell("Actions", None, RowKey::name("R1"), "TagName", "Tavrin").row_cell("Actions", None, RowKey::name("R2"), "TagName", "Ossel")
    });
    assert_eq!(items(&mut s).iter().map(|i| i["row"].as_str().unwrap().to_owned()).collect::<Vec<_>>(), ["R0"]);
    // A row of a tag runs as any other row: with action tags off a window shows it on the shape's menu.
    choose(&mut s, "R1");
    assert_eq!(run(&mut s, "sheet.cell", json!({"id": 1, "cell": "User.n"}))["value"], json!(2.0));
}
