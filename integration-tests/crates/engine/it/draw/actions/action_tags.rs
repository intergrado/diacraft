//! Action tags: the rows of a tag are on its menu and not
//! on the shape's own, `shape.actions` tells the tags, and `shape.run_action` runs a row of a tag as any other. Where the buttons stand is the window's (`integration-tests/crates/ui-egui`).

use std::collections::HashSet;
use std::f64::consts::FRAC_PI_2;

use diacraft_doc::{Document, RowKey};
use diacraft_engine::Session;
use diacraft_engine::draw::actions::{PageTag, page_has_tags, page_tags};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::{blank_session, run};

/// A shape 2 by 1 in with its lower left corner at (3, 3) on the page.
fn boxed(id: u32) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .cell_u("Width", "2", "IN")
        .cell_u("Height", "1", "IN")
        .cell_u("PinX", "4", "IN")
        .cell_u("PinY", "3.5", "IN")
        .cell_u("LocPinX", "1", "IN")
        .cell_u("LocPinY", "0.5", "IN")
}

/// The tag `row` with the `TagName` `name` at (`x`, `y`) of the shape, seated left and bottom, in `DisplayMode` `mode`.
fn tag(shape: ShapeBuilder, row: &str, name: &str, x: &str, y: &str, mode: &str) -> ShapeBuilder {
    let key = || RowKey::name(row);
    shape
        .row_cell("ActionTag", None, key(), "TagName", name)
        .row_cell("ActionTag", None, key(), "X", x)
        .row_cell("ActionTag", None, key(), "Y", y)
        .row_cell("ActionTag", None, key(), "XJustify", "0")
        .row_cell("ActionTag", None, key(), "YJustify", "2")
        .row_cell("ActionTag", None, key(), "DisplayMode", mode)
}

/// A menu row of the name `row`, with `TagName` `name` where one is given.
fn action(shape: ShapeBuilder, row: &str, name: Option<&str>) -> ShapeBuilder {
    let key = || RowKey::name(row);
    let shape = shape.row_cell("Actions", None, key(), "Menu", row);
    match name {
        Some(name) => shape.row_cell("Actions", None, key(), "TagName", name),
        None => shape,
    }
}

fn page() -> PageBuilder {
    PageBuilder::new().name("Page-1").cell_u("PageWidth", "8.5", "IN").cell_u("PageHeight", "11", "IN")
}

fn open(doc: Document) -> Session {
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

fn one(shape: ShapeBuilder) -> Session {
    open(DocBuilder::new().page(1, page().shape(shape)).build())
}

/// The shape with two tags named `Tavrin`, a row of theirs, a plain row and a row whose tag does not exist.
fn tagged() -> ShapeBuilder {
    let shape = tag(tag(boxed(1), "First", "Tavrin", "0", "0", "1"), "Second", "Tavrin", "2", "1", "2");
    action(action(action(shape, "Plain", None), "Tagged", Some("Tavrin")), "Orphan", Some("Ossel"))
}

fn asked(s: &mut Session, params: Value) -> Value {
    run(s, "shape.actions", params)
}

fn labels(items: &Value) -> Vec<&str> {
    items.as_array().unwrap().iter().map(|item| item["label"].as_str().unwrap()).collect()
}

#[test]
fn a_row_of_a_tag_is_on_the_menu_of_its_tags_and_not_on_the_shapes_own() {
    let mut s = one(tagged());
    let answer = asked(&mut s, json!({"id": 1}));
    assert_eq!(labels(&answer["items"]), ["Plain"], "a row with a TagName is on the shape's menu no more");
    let tags = answer["tags"].as_array().unwrap();
    assert_eq!(tags.len(), 2);
    for tag in tags {
        assert_eq!(labels(&tag["items"]), ["Tagged"], "two tags of one TagName show the same rows");
    }
    assert_eq!(labels(&asked(&mut s, json!({"id": 1, "all": true}))["items"]), ["Plain", "Tagged", "Orphan"]);
}

#[test]
fn a_row_whose_tag_does_not_exist_is_on_no_menu() {
    let mut s = one(action(boxed(1), "Orphan", Some("Ossel")));
    let answer = asked(&mut s, json!({"id": 1}));
    assert_eq!((labels(&answer["items"]), answer["tags"].clone()), (Vec::new(), json!([])));
}

#[test]
fn a_tag_with_a_blank_name_has_a_blank_menu() {
    let mut s = one(action(tag(boxed(1), "Bare", "", "0", "0", "2"), "Plain", None));
    let answer = asked(&mut s, json!({"id": 1}));
    assert_eq!(labels(&answer["items"]), ["Plain"]);
    assert_eq!(answer["tags"][0]["items"], json!([]));
}

#[test]
fn the_command_tells_each_tag_its_cells_and_whether_it_shows() {
    let shape = tag(boxed(1), "First", "Tavrin", "0.5", "0.25", "1")
        .row_cell("ActionTag", None, RowKey::name("First"), "XJustify", "2")
        .row_cell("ActionTag", None, RowKey::name("First"), "YJustify", "1")
        .row_cell("ActionTag", None, RowKey::name("First"), "Description", "What to do");
    let off = tag(shape, "Second", "Ossel", "0", "0", "2").row_cell("ActionTag", None, RowKey::name("Second"), "Disabled", "1");
    let mut s = one(off);
    let answer = asked(&mut s, json!({"id": 1}));
    let (first, second) = (&answer["tags"][0], &answer["tags"][1]);
    assert_eq!(
        (&first["row"], &first["tag_name"], &first["description"], &first["display_mode"], &first["disabled"], &first["shows"]),
        (&json!("First"), &json!("Tavrin"), &json!("What to do"), &json!(1), &json!(false), &json!(true))
    );
    assert_eq!((&first["x"], &first["y"], &first["x_justify"], &first["y_justify"]), (&json!(0.5), &json!(0.25), &json!(2), &json!(1)));
    assert_eq!((&second["disabled"], &second["shows"]), (&json!(true), &json!(false)));
}

#[test]
fn a_tag_of_a_shape_on_a_hidden_or_locked_layer_does_not_show() {
    for (cell, value, layer_row) in [("Visible", "0", 0), ("Lock", "1", 0)] {
        let shape = tag(boxed(1), "First", "Tavrin", "0", "0", "2").cell("LayerMember", "0");
        let page = page().set(diacraft_doc::CellAddr::in_row("Layer", None, RowKey::Ix(layer_row), "Name"), text_cell("L"));
        let page = page.set(diacraft_doc::CellAddr::in_row("Layer", None, RowKey::Ix(layer_row), cell), text_cell(value));
        let mut s = open(DocBuilder::new().page(1, page.shape(shape)).build());
        let answer = asked(&mut s, json!({"id": 1}));
        assert_eq!(answer["tags"][0]["shows"], json!(false), "{cell}");
    }
}

fn text_cell(value: &str) -> diacraft_doc::Cell {
    diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(value))
}

#[test]
fn a_tag_of_a_master_is_the_instances_and_its_rows_run_as_any_other() {
    let master = action(tag(boxed(5), "First", "Tavrin", "0", "0", "2"), "Grow", Some("Tavrin")).row_formula(
        "Actions",
        None,
        RowKey::name("Grow"),
        "Action",
        "SETF(GETREF(Width),Width*2)",
        "0",
    );
    let doc = DocBuilder::new()
        .master(2, MasterBuilder::new().name("Tagged").shape(master))
        .page(1, page().shape(boxed(1).master(2).master_shape(5)))
        .build();
    let mut s = open(doc);
    let answer = asked(&mut s, json!({"id": 1}));
    assert_eq!((labels(&answer["items"]), labels(&answer["tags"][0]["items"])), (Vec::new(), vec!["Grow"]));
    let ran = run(&mut s, "shape.run_action", json!({"id": 1, "row": "Grow"}));
    assert_eq!((&ran["effect"], &ran["changed"]), (&json!("set_cells"), &json!(true)), "{ran}");
}

/// The one tag of the page of `s`, with where it stands.
fn placed(s: &Session, wanted: u32) -> PageTag {
    let doc = s.document().unwrap();
    let mut found = page_tags(doc, 1, &HashSet::from([wanted]));
    assert_eq!(found.len(), 1, "{found:?}");
    found.remove(0)
}

fn close(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!((got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9, "{what}: {got:?}, not {want:?}");
}

/// The point of a tag goes through the shape's pose, and the tag's numbers are no page coordinates.
#[test]
fn the_point_of_a_tag_is_the_shapes_own_point_on_the_page() {
    let shape = tag(
        ShapeBuilder::new(1).cell("Width", "2").cell("Height", "1").cell("PinX", "3").cell("PinY", "4").cell("LocPinX", "1").cell("LocPinY", "1"),
        "First",
        "Tavrin",
        "0.5",
        "0.25",
        "2",
    );
    let s = one(shape);
    close(placed(&s, 1).at, (2.5, 3.25), "TAG");
}

#[test]
fn the_point_of_a_tag_turns_and_flips_with_its_shape() {
    // The corner (0, 0) of a 2 by 1 box pinned at its middle (4, 3.5): turned by a quarter it is at (4.5, 2.5), flipped across it is at (5, 3).
    let corner = || tag(boxed(1), "First", "Tavrin", "0", "0", "2");
    let turned = one(corner().cell("Angle", &FRAC_PI_2.to_string()));
    close(placed(&turned, 1).at, (4.5, 2.5), "turned");
    let flipped = one(corner().cell("FlipX", "1"));
    close(placed(&flipped, 1).at, (5.0, 3.0), "flipped");
}

#[test]
fn a_tag_of_a_member_of_a_group_is_placed_through_the_group_and_known_by_the_top_shape() {
    let member = tag(
        ShapeBuilder::new(2)
            .cell("Width", "1")
            .cell("Height", "1")
            .cell("PinX", "0.5")
            .cell("PinY", "0.5")
            .cell("LocPinX", "0.5")
            .cell("LocPinY", "0.5"),
        "First",
        "Tavrin",
        "0",
        "0",
        "2",
    );
    let group = boxed(1).group().child(member);
    let s = one(group);
    let found = placed(&s, 1);
    assert_eq!((found.shape, found.root), (2, 1));
    close(found.at, (3.0, 3.0), "the member's corner is the group's");
    assert!(page_tags(s.document().unwrap(), 1, &HashSet::from([2])).is_empty(), "a member is asked by its top shape");
}

#[test]
fn a_page_at_a_scale_gives_the_point_in_the_papers_inches() {
    let shape = tag(boxed(1), "First", "Tavrin", "2", "1", "2");
    let page = page().cell("PageScale", "1").cell("DrawingScale", "2").shape(shape);
    let s = open(DocBuilder::new().page(1, page).build());
    close(placed(&s, 1).at, (2.5, 2.0), "drawing units are halved on paper");
}

#[test]
fn a_page_without_a_tag_says_so() {
    let none = one(action(boxed(1), "Plain", None));
    assert!(!page_has_tags(none.document().unwrap(), 1));
    let some = one(tag(boxed(1), "First", "Tavrin", "0", "0", "2"));
    assert!(page_has_tags(some.document().unwrap(), 1));
}
