//! The action tags of a page's own sheet (with the page in the place of the shape): `shape.actions` with `page` and no
//! `id` answers them, their rows stand on their menus, `shape.run_action` runs a row of one, and the point of each is a place on the page.

use diacraft_doc::RowKey;
use diacraft_engine::Session;
use diacraft_engine::draw::actions::{MAX_TAGS, page_sheet_tags};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::{blank_session, run};

/// The tag `row` of the name `name` at (`x`, `y`) of the page, seated left and below, in `DisplayMode` `mode`.
fn tag(page: PageBuilder, row: &str, name: &str, (x, y): (&str, &str), mode: &str) -> PageBuilder {
    let key = || RowKey::name(row);
    [("TagName", name), ("X", x), ("Y", y), ("XJustify", "0"), ("YJustify", "2"), ("DisplayMode", mode)]
        .iter()
        .fold(page, |page, (cell, value)| page.row_cell("ActionTag", None, key(), cell, value))
}

/// The menu row `row` of the page's sheet, on the menu of the tags named `name` where one is given.
fn action(page: PageBuilder, row: &str, name: Option<&str>, formula: &str) -> PageBuilder {
    let key = || RowKey::name(row);
    let page = page.row_cell("Actions", None, key(), "Menu", row).row_formula("Actions", None, key(), "Action", formula, "0");
    match name {
        Some(name) => page.row_cell("Actions", None, key(), "TagName", name),
        None => page,
    }
}

fn page() -> PageBuilder {
    PageBuilder::new().name("Page-1").cell_u("PageWidth", "8.5", "IN").cell_u("PageHeight", "11", "IN")
}

fn open(page: PageBuilder) -> Session {
    let page = page.row_cell("User", None, RowKey::name("count"), "Value", "1").shape(ShapeBuilder::new(1).cell_u("Width", "1", "IN"));
    let doc = DocBuilder::new().page(1, page).build();
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

/// The page with two tags named `Tavrin`, a row of theirs, a plain row and a row whose tag does not exist.
fn tagged() -> PageBuilder {
    let page = tag(tag(page(), "First", "Tavrin", ("1", "2"), "1"), "Second", "Tavrin", ("3", "4"), "2");
    let count = "SETF(\"User.count\",User.count+1)";
    action(action(action(page, "Plain", None, count), "Tagged", Some("Tavrin"), count), "Orphan", Some("Ossel"), count)
}

fn asked(s: &mut Session, params: Value) -> Value {
    run(s, "shape.actions", params)
}

fn labels(items: &Value) -> Vec<&str> {
    items.as_array().unwrap().iter().map(|item| item["label"].as_str().unwrap()).collect()
}

fn count(s: &mut Session) -> f64 {
    run(s, "sheet.cell", json!({"page": 1, "cell": "User.count"}))["value"].as_f64().unwrap()
}

#[test]
fn a_pages_tags_are_answered_with_their_cells_and_their_rows() {
    let mut s = open(tagged().row_cell("ActionTag", None, RowKey::name("First"), "Description", "What to do"));
    let answer = asked(&mut s, json!({"page": 1}));
    assert_eq!(labels(&answer["items"]), ["Plain"], "a row with a TagName is on the menu of the empty page no more");
    let tags = answer["tags"].as_array().unwrap();
    assert_eq!(tags.len(), 2, "{answer}");
    for tag in tags {
        assert_eq!(labels(&tag["items"]), ["Tagged"], "two tags of one TagName show the same rows");
    }
    let first = &tags[0];
    assert_eq!(
        (&first["row"], &first["tag_name"], &first["description"], &first["display_mode"], &first["disabled"], &tags[1]["shows"]),
        (&json!("First"), &json!("Tavrin"), &json!("What to do"), &json!(1), &json!(false), &json!(true))
    );
    assert_eq!(first["shows"], json!(false), "a page cannot be selected, so mode 1 never shows on one");
    assert_eq!((&first["x"], &first["y"], &first["x_justify"], &first["y_justify"]), (&json!(1.0), &json!(2.0), &json!(0), &json!(2)));
}

#[test]
fn all_lists_every_row_of_the_page_as_the_menu_shows_them_with_action_tags_off() {
    let mut s = open(tagged());
    let answer = asked(&mut s, json!({"page": 1, "all": true}));
    assert_eq!(labels(&answer["items"]), ["Plain", "Tagged", "Orphan"]);
    assert_eq!(answer["tags"].as_array().map(Vec::len), Some(2), "the tags are told all the same: {answer}");
}

#[test]
fn a_disabled_tag_of_a_page_does_not_show() {
    let off = tag(page(), "First", "Tavrin", ("1", "1"), "2").row_cell("ActionTag", None, RowKey::name("First"), "Disabled", "1");
    let mut s = open(off);
    let answer = asked(&mut s, json!({"page": 1}));
    assert_eq!((&answer["tags"][0]["disabled"], &answer["tags"][0]["shows"]), (&json!(true), &json!(false)), "{answer}");
}

#[test]
fn a_page_without_a_tag_answers_none_and_a_row_of_a_missing_tag_is_on_no_menu() {
    let mut s = open(action(page(), "Orphan", Some("Ossel"), "SETF(\"User.count\",5)"));
    let answer = asked(&mut s, json!({"page": 1}));
    assert_eq!((labels(&answer["items"]), answer["tags"].clone()), (Vec::new(), json!([])));
}

#[test]
fn a_row_of_a_tag_of_a_page_runs_without_an_id() {
    let mut s = open(tagged());
    let ran = run(&mut s, "shape.run_action", json!({"page": 1, "row": "Tagged"}));
    assert_eq!((&ran["id"], &ran["effect"], &ran["changed"]), (&Value::Null, &json!("set_cells"), &json!(true)), "{ran}");
    assert_eq!(count(&mut s), 2.0);
}

#[test]
fn a_row_of_a_tag_that_needs_a_shape_is_greyed_and_an_invisible_row_is_refused() {
    let rows = action(tag(page(), "First", "Tavrin", ("1", "1"), "2"), "Forward", Some("Tavrin"), "DOCMD(1045)");
    let rows = action(rows, "Gone", None, "SETF(\"User.count\",5)").row_cell("Actions", None, RowKey::name("Gone"), "Invisible", "1");
    let mut s = open(rows);
    let item = asked(&mut s, json!({"page": 1}))["tags"][0]["items"][0].clone();
    assert_eq!((&item["label"], &item["enabled"]), (&json!("Forward"), &json!(false)));
    assert!(item["why"].as_str().is_some_and(|why| why.contains("needs a shape")), "{item}");
    let refused = s.execute("shape.run_action", &json!({"page": 1, "row": "Gone"})).unwrap_err().to_string();
    assert!(refused.contains("not on the page's menu"), "{refused}");
}

#[test]
fn a_page_at_a_scale_gives_the_point_of_its_tag_in_the_papers_inches() {
    let page = tag(page(), "First", "Tavrin", ("4", "2"), "2").cell("PageScale", "1").cell("DrawingScale", "2");
    let s = open(page);
    let tags = page_sheet_tags(s.document().unwrap(), 1);
    assert_eq!(tags.len(), 1, "{tags:?}");
    assert_eq!(tags[0].at, Some((2.0, 1.0)), "{tags:?}");
}

#[test]
fn a_tag_of_a_page_with_no_finite_place_has_none_and_is_still_told() {
    let page = tag(tag(page(), "Far", "Tavrin", ("1.#INF", "1"), "2"), "Near", "Tavrin", ("1", "1"), "2");
    let mut s = open(page);
    let tags = page_sheet_tags(s.document().unwrap(), 1);
    let places: Vec<(&str, bool)> = tags.iter().map(|own| (own.tag.row.as_str(), own.at.is_some())).collect();
    assert_eq!(places, [("Far", false), ("Near", true)]);
    assert_eq!(asked(&mut s, json!({"page": 1}))["tags"].as_array().map(Vec::len), Some(2));
}

#[test]
fn no_more_tags_of_a_page_are_read_than_of_a_shape() {
    let page = (0..MAX_TAGS + 8).fold(page(), |page, n| tag(page, &format!("Row{n:02}"), "Tavrin", ("1", "1"), "2"));
    let s = open(page);
    assert_eq!(page_sheet_tags(s.document().unwrap(), 1).len(), MAX_TAGS);
}

#[test]
fn a_shape_answers_its_own_tags_and_none_of_the_pages() {
    let mut s = open(tagged());
    let answer = asked(&mut s, json!({"id": 1}));
    assert_eq!((labels(&answer["items"]), answer["tags"].clone()), (Vec::new(), json!([])), "{answer}");
}
