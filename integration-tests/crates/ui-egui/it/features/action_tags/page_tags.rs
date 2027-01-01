//! The buttons of the action tags of a page's own sheet (with the page in the place of the shape):
//! where they stand, when they show, what a press opens, what lies on top, the option and the key. Their menus and `shape.actions` are the engine's (`integration-tests/crates/engine`).

use diacraft_doc::{Document, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use egui::{Key, Modifiers, Pos2, Rect, Role, vec2};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::canvas::touch::{Hand, settle};
use crate::edit::text::editing::{at, edit_window_on, key};
use crate::support::{Rest, Window, button, click, move_to, run_command};

const COUNT: &str = "SETF(\"User.count\",User.count+1)";

/// A page 4 by 3 in, so that there is room around it at 100%. Its Auto Size is off, so that it keeps this size.
pub(super) fn page() -> PageBuilder {
    PageBuilder::new().name("Page-1").cell_u("PageWidth", "4", "IN").cell_u("PageHeight", "3", "IN").cell("DrawingResizeType", "2")
}

/// The tag `row` of the page's sheet, of the name `name` at (`x`, `y`) of the page, seated by `seat`, shown by `mode`.
pub(super) fn tag(page: PageBuilder, row: &str, name: &str, (x, y): (&str, &str), seat: (&str, &str), mode: &str) -> PageBuilder {
    let key = || RowKey::name(row);
    [("TagName", name), ("X", x), ("Y", y), ("XJustify", seat.0), ("YJustify", seat.1), ("DisplayMode", mode)]
        .iter()
        .fold(page, |page, (cell, value)| page.row_cell("ActionTag", None, key(), cell, value))
}

/// The menu row `row` of the page's sheet, on the menu of the tags named `name` where one is given, which runs `formula`.
pub(super) fn action(page: PageBuilder, row: &str, name: Option<&str>, formula: &str) -> PageBuilder {
    let key = || RowKey::name(row);
    let page = page.row_cell("Actions", None, key(), "Menu", row).row_formula("Actions", None, key(), "Action", formula, "0");
    match name {
        Some(name) => page.row_cell("Actions", None, key(), "TagName", name),
        None => page,
    }
}

/// A tag left and below the point (1, 1), in `DisplayMode` `mode`, with the row Grow, beside the row Plain of the page's own.
fn usual(mode: &str) -> PageBuilder {
    let page = tag(counted(), "First", "Tavrin", ("1", "1"), ("0", "2"), mode);
    action(action(page, "Grow", Some("Tavrin"), COUNT), "Plain", None, COUNT)
}

/// The page with `User.count` 1.
fn counted() -> PageBuilder {
    page().row_cell("User", None, RowKey::name("count"), "Value", "1")
}

/// A shape of `id`, 1 by 1 in with its lower left corner at (`x`, `y`) on the page.
fn square(id: u32, x: f64, y: f64) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id);
    for (cell, value) in [("Width", 1.0), ("Height", 1.0), ("PinX", x + 0.5), ("PinY", y + 0.5), ("LocPinX", 0.5), ("LocPinY", 0.5)] {
        shape = shape.cell_u(cell, &value.to_string(), "IN");
    }
    shape
}

fn document(pages: Vec<(u32, PageBuilder)>) -> Document {
    pages.into_iter().fold(DocBuilder::new(), |doc, (id, page)| doc.page(id, page)).build()
}

fn window_of(pages: Vec<(u32, PageBuilder)>) -> Window {
    let doc = document(pages);
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("build", |d| {
            d.pages = doc.pages.clone();
            Ok(())
        })
        .unwrap();
    edit_window_on(session, [1280.0, 900.0])
}

fn window_on(page: PageBuilder) -> Window {
    window_of(vec![(1, page)])
}

/// The button of the tag `row` of the page, when it is drawn.
fn button_of(w: &Window, row: &str) -> Option<Rect> {
    w.state().element(&format!("action_tag.page.{row}")).map(|e| e.rect)
}

fn item(w: &Window, row: &str) -> Option<Rect> {
    w.state().element(&format!("menu.ShapeAction.{row}")).map(|e| e.rect)
}

fn close_to(a: Pos2, b: Pos2) -> bool {
    a.distance(b) < 0.6
}

fn count(w: &mut Window) -> f64 {
    let answer = w.state_mut().execute("sheet.cell", &json!({"page": 1, "cell": "User.count"})).unwrap();
    answer["value"].as_f64().unwrap_or_else(|| panic!("{answer}"))
}

fn open_button(w: &mut Window, at: Pos2) {
    click(w, at);
    w.rest();
}

fn press_item(w: &mut Window, row: &str) {
    let pos = item(w, row).unwrap_or_else(|| panic!("{row} is not on the menu")).center();
    click(w, pos);
    w.rest();
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn selected(w: &Window) -> usize {
    w.state().window_state()["selection"].as_array().unwrap().len()
}

fn hover(w: &mut Window, pos: Pos2) {
    move_to(w, pos);
    w.rest();
}

#[test]
fn a_pages_tag_stands_at_its_point_at_every_zoom_and_keeps_its_size() {
    let mut w = window_on(usual("2"));
    for percent in [100, 150] {
        run_command(&mut w, "view.zoom", json!({"percent": percent}));
        let found = button_of(&w, "First").unwrap_or_else(|| panic!("no button at {percent}%"));
        let point = at(&w, 1.0, 1.0);
        assert!(close_to(found.right_top(), point), "{found:?} beside {point:?} at {percent}%");
        assert_eq!(found.size(), vec2(20.0, 20.0), "{percent}%");
    }
}

#[test]
fn a_pages_tag_with_both_justify_cells_0_stands_above_and_left_of_its_point() {
    let w = window_on(tag(page(), "First", "Tavrin", ("1", "1"), ("0", "0"), "2"));
    let found = button_of(&w, "First").expect("the button");
    let point = at(&w, 1.0, 1.0);
    assert!(close_to(found.right_bottom(), point), "{found:?} beside {point:?}");
}

#[test]
fn a_page_at_a_scale_seats_the_tag_at_the_point_of_the_drawing() {
    let page = page().cell_u("PageWidth", "8", "IN").cell_u("PageHeight", "6", "IN").cell("PageScale", "1").cell("DrawingScale", "2");
    let w = window_on(tag(page, "First", "Tavrin", ("2", "3"), ("2", "0"), "2"));
    let found = button_of(&w, "First").expect("the button");
    let point = at(&w, 1.0, 1.5);
    assert!(close_to(found.left_bottom(), point), "{found:?} beside {point:?}");
}

#[test]
fn a_disabled_tag_of_a_page_has_no_button() {
    let off = tag(usual("2"), "Off", "Ossel", ("3", "2"), ("2", "0"), "2").row_cell("ActionTag", None, RowKey::name("Off"), "Disabled", "1");
    let w = window_on(off);
    assert!(button_of(&w, "First").is_some());
    assert_eq!(button_of(&w, "Off"), None);
}

#[test]
fn a_pages_tag_far_outside_the_page_or_with_no_finite_place_has_no_button() {
    let far = tag(usual("2"), "Far", "Tavrin", ("1000000", "1"), ("2", "0"), "2");
    let w = window_on(tag(far, "Endless", "Tavrin", ("1.#INF", "1"), ("2", "0"), "2"));
    assert!(button_of(&w, "First").is_some());
    assert_eq!((button_of(&w, "Far"), button_of(&w, "Endless")), (None, None));
}

#[test]
fn a_pages_tag_of_mode_0_shows_while_the_pointer_is_over_the_paper_or_its_button() {
    let mut w = window_on(tag(counted(), "First", "Tavrin", ("0", "0"), ("0", "2"), "0"));
    let (paper, away) = (at(&w, 2.0, 2.0), at(&w, -1.0, 1.5));
    assert_eq!(button_of(&w, "First"), None, "the pointer is nowhere");
    hover(&mut w, paper);
    let found = button_of(&w, "First").expect("over the paper");
    hover(&mut w, found.center());
    assert!(button_of(&w, "First").is_some(), "over the button, off the paper");
    hover(&mut w, away);
    assert_eq!(button_of(&w, "First"), None, "off both");
}

#[test]
fn a_pages_tag_of_mode_1_never_shows_as_no_page_is_selected() {
    let page = tag(usual("1"), "Always", "Ossel", ("3", "2"), ("2", "0"), "2");
    let mut w = window_on(page.shape(square(1, 2.0, 0.0)));
    assert!(button_of(&w, "Always").is_some());
    assert_eq!(button_of(&w, "First"), None, "nothing selected");
    let paper = at(&w, 0.5, 2.5);
    hover(&mut w, paper);
    assert_eq!(button_of(&w, "First"), None, "the pointer on the paper");
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    assert_eq!(button_of(&w, "First"), None, "a shape selected");
}

#[test]
fn the_key_passes_over_a_pages_tag_of_mode_1() {
    let page = tag(usual("1"), "Second", "Ossel", ("3", "2"), ("2", "0"), "0");
    let mut w = window_on(action(page, "Shrink", Some("Ossel"), COUNT));
    for round in 0..2 {
        key(&mut w, Key::F10, Modifiers::ALT | Modifiers::SHIFT);
        assert!(item(&w, "Shrink").is_some() && item(&w, "Grow").is_none(), "the tag that can show, round {round}");
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
    let mut only = window_on(usual("1"));
    key(&mut only, Key::F10, Modifiers::ALT | Modifiers::SHIFT);
    assert_eq!(item(&only, "Grow"), None);
    assert_eq!(only.state().notice(), Some("There is no action tag here. Select a shape that has one."));
}

#[test]
fn no_button_of_a_page_shows_in_presentation_mode_with_another_tool_or_in_a_group_window() {
    let group = square(10, 2.0, 1.0).group().child(square(11, 0.0, 0.0));
    let mut w = window_on(usual("2").shape(group));
    assert!(button_of(&w, "First").is_some());
    run_command(&mut w, "tool.rectangle", json!({}));
    assert_eq!(button_of(&w, "First"), None, "the Rectangle tool");
    run_command(&mut w, "tool.pointer", json!({}));
    assert!(button_of(&w, "First").is_some());
    run_command(&mut w, "window.openGroup", json!({"id": 10, "page": 1}));
    assert_eq!(button_of(&w, "First"), None, "the window of a group");
    let mut presented = window_on(usual("2"));
    run_command(&mut presented, "window.presentation", json!({"on": true}));
    assert_eq!(button_of(&presented, "First"), None, "Presentation Mode");
}

#[test]
fn a_press_on_a_pages_button_runs_a_row_on_the_page_and_selects_and_moves_nothing() {
    // The button lies over the shape, which would otherwise be picked and dragged.
    let shape = square(1, 0.5, 0.5);
    let mut w = window_on(tag(usual("2"), "Over", "Tavrin", ("1", "1"), ("1", "1"), "2").shape(shape));
    let steps = w.state().session().history().unwrap().undo_len();
    let found = button_of(&w, "Over").expect("the button over the shape");
    open_button(&mut w, found.center());
    assert!(item(&w, "Grow").is_some(), "the menu of the tag");
    assert_eq!(item(&w, "Plain"), None, "and nothing of the page's own");
    assert_eq!(selected(&w), 0, "the press selected no shape");
    press_item(&mut w, "Grow");
    assert_eq!(count(&mut w), 2.0);
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 1, "one step");
}

#[test]
fn a_row_of_a_pages_tag_goes_to_the_page_it_names() {
    let first = action(tag(page(), "First", "Tavrin", ("1", "1"), ("2", "0"), "2"), "Away", Some("Tavrin"), "GOTOPAGE(\"Page-2\")");
    let mut w = window_of(vec![(1, first), (2, page().name("Page-2"))]);
    assert_eq!(w.state().window_state()["page"], json!(1));
    let found = button_of(&w, "First").expect("the button");
    open_button(&mut w, found.center());
    press_item(&mut w, "Away");
    assert_eq!(w.state().window_state()["page"], json!(2));
}

#[test]
fn a_shapes_tag_takes_a_press_before_a_pages_at_the_same_place_and_both_can_be_pressed() {
    let mut square = square(1, 1.0, 1.0);
    for (cell, value) in [("TagName", "Ossel"), ("X", "0"), ("Y", "0"), ("XJustify", "0"), ("YJustify", "2"), ("DisplayMode", "2")] {
        square = square.row_cell("ActionTag", None, RowKey::name("Own"), cell, value);
    }
    square = square.row_cell("Actions", None, RowKey::name("Shrink"), "Menu", "Shrink").row_cell(
        "Actions",
        None,
        RowKey::name("Shrink"),
        "TagName",
        "Ossel",
    );
    let mut w = window_on(usual("2").shape(square));
    let own = w.state().element("action_tag.1.Own").expect("the shape's button").rect;
    let page_button = button_of(&w, "First").expect("the page's button");
    assert!(!own.contains(page_button.center()), "{page_button:?} beside {own:?}");
    open_button(&mut w, own.center());
    assert!(item(&w, "Shrink").is_some() && item(&w, "Grow").is_none(), "the shape's rows");
    key(&mut w, Key::Escape, Modifiers::NONE);
    open_button(&mut w, page_button.center());
    assert!(item(&w, "Grow").is_some() && item(&w, "Shrink").is_none(), "the page's rows");
}

#[test]
fn two_tags_of_a_page_at_one_place_can_both_be_pressed() {
    let page = tag(usual("2"), "Second", "Ossel", ("1", "1"), ("0", "2"), "2");
    let mut w = window_on(action(page, "Shrink", Some("Ossel"), COUNT));
    let first = button_of(&w, "First").expect("the first");
    let second = button_of(&w, "Second").expect("the second");
    assert!(!first.contains(second.center()), "{first:?} and {second:?}");
    open_button(&mut w, first.center());
    assert!(item(&w, "Grow").is_some() && item(&w, "Shrink").is_none());
    key(&mut w, Key::Escape, Modifiers::NONE);
    open_button(&mut w, second.center());
    assert!(item(&w, "Shrink").is_some() && item(&w, "Grow").is_none());
}

#[test]
fn a_handle_of_the_selection_takes_a_press_before_a_pages_tag() {
    // The tag sits on the lower left corner of the shape, where the selection has a sizing handle.
    let page = tag(usual("2"), "Corner", "Tavrin", ("2", "1"), ("1", "1"), "2");
    let mut w = window_on(page.shape(square(1, 2.0, 1.0)));
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    assert!(button_of(&w, "Corner").is_some(), "the tag shows while the shape is selected");
    let corner = at(&w, 2.0, 1.0);
    for _ in 0..3 {
        move_to(&mut w, corner);
    }
    button(&mut w, corner, true);
    for step in 1..=5_u8 {
        move_to(&mut w, corner + vec2(-10.0 * f32::from(step), 0.0));
    }
    button(&mut w, corner + vec2(-50.0, 0.0), false);
    w.rest();
    let width = w.state_mut().execute("sheet.cell", &json!({"id": 1, "cell": "Width"})).unwrap()["value"].as_f64().unwrap();
    assert!(width > 1.0, "the handle resized the shape: {width}");
    assert_eq!(item(&w, "Grow"), None, "and no menu opened");
}

#[test]
fn the_pages_rows_of_tags_stand_on_the_empty_paper_menu_only_while_action_tags_are_off() {
    let never = tag(usual("2"), "Selected", "Ossel", ("3", "2"), ("2", "0"), "1");
    let mut w = window_on(action(never, "Shrink", Some("Ossel"), COUNT));
    run_command(&mut w, "window.developerMode", json!({"on": true}));
    let empty = at(&w, 3.0, 2.0);
    right_click(&mut w, empty);
    let plain = item(&w, "Plain").expect("the row with no tag");
    let sheet = w.state().element("menu.CanvasShowShapeSheet").expect("Show ShapeSheet in developer mode").rect;
    assert!(plain.bottom() <= sheet.top(), "the page's rows stand above Show ShapeSheet: {plain:?}, {sheet:?}");
    assert_eq!(item(&w, "Grow"), None, "a tag's row is not on the page's own menu");
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "window.showActionTags", json!({"on": false}));
    assert_eq!(button_of(&w, "First"), None, "no button");
    right_click(&mut w, empty);
    assert!(item(&w, "Plain").is_some() && item(&w, "Grow").is_some(), "both rows stand on the menu of empty paper");
    assert!(item(&w, "Shrink").is_some(), "those of a tag that never shows too");
    press_item(&mut w, "Grow");
    assert_eq!(count(&mut w), 2.0);
}

#[test]
fn the_key_opens_the_pages_tags_one_after_the_other_while_no_shape_is_selected() {
    let page = tag(usual("0"), "Second", "Ossel", ("3", "2"), ("2", "0"), "0");
    let mut w = window_on(action(page, "Shrink", Some("Ossel"), COUNT));
    assert_eq!(button_of(&w, "First"), None, "the pointer is elsewhere");
    key(&mut w, Key::F10, Modifiers::ALT | Modifiers::SHIFT);
    assert!(item(&w, "Grow").is_some() && item(&w, "Shrink").is_none(), "the first tag");
    assert_eq!(item(&w, "Plain"), None, "and not the page's own menu");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(item(&w, "Grow"), None);
    key(&mut w, Key::F10, Modifiers::ALT | Modifiers::SHIFT);
    assert!(item(&w, "Shrink").is_some() && item(&w, "Grow").is_none(), "then the next one");
}

#[test]
fn the_key_speaks_only_where_neither_a_shape_nor_the_page_has_a_tag() {
    let mut w = window_on(counted().shape(square(1, 1.0, 1.0)));
    key(&mut w, Key::F10, Modifiers::ALT | Modifiers::SHIFT);
    assert_eq!(w.state().notice(), Some("There is no action tag here. Select a shape that has one."));
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    key(&mut w, Key::F10, Modifiers::ALT | Modifiers::SHIFT);
    assert_eq!(w.state().notice(), Some("The shape has no action tag."));
}

#[test]
fn a_background_pages_tags_show_on_its_own_window_alone() {
    let front = page().back_page(2);
    let behind = tag(page().name("Behind").background(), "First", "Tavrin", ("1", "1"), ("0", "2"), "2");
    let mut w = window_of(vec![(1, front), (2, behind)]);
    assert_eq!(button_of(&w, "First"), None, "on the page in front");
    run_command(&mut w, "page.select", json!({"id": 2}));
    assert!(button_of(&w, "First").is_some(), "on the background's own window");
}

#[test]
fn a_finger_on_a_pages_button_opens_its_menu() {
    let mut w = window_on(usual("2"));
    let found = button_of(&w, "First").unwrap();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, found.center());
    hand.up(&mut w, 1, found.center());
    settle(&mut w);
    assert!(item(&w, "Grow").is_some(), "the menu of the tag");
}

#[test]
fn a_screen_reader_finds_a_pages_button_by_the_tags_words() {
    let page = usual("2").row_cell("ActionTag", None, RowKey::name("First"), "Description", "Count one up");
    let w = window_on(page);
    w.get_by_role_and_label(Role::Button, "Count one up");
}
