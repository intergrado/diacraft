//! The buttons of action tags on the drawing: where they stand, when they show, what a press
//! opens, what lies on top and the option. The nine seats are the unit tests of `edit/action_tags/seat`; the menus are the engine's (`integration-tests/crates/engine/it/draw/actions`).

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use diacraft_doc::{Document, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_ui_egui::ControlRequest;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, Rect, Role, TouchPhase, vec2};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::canvas::touch::{Hand, settle};
use crate::edit::text::editing::{at, edit_window_on, key};
use crate::support::{Rest, TempDir, Window, button, click, controlled_with, move_to, press, run_command, send};

/// The shape of `id` is 2 by 1 in with its lower left corner at (3, 3.5) on the page.
fn boxed(id: u32) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id);
    for (cell, value) in [("Width", "2"), ("Height", "1"), ("PinX", "4"), ("PinY", "4"), ("LocPinX", "1"), ("LocPinY", "0.5")] {
        shape = shape.cell_u(cell, value, "IN");
    }
    shape
}

/// The tag `row` of the name `name` at the point (`x`, `y`) of the shape, seated by `seat`, shown by `mode`.
fn tag(shape: ShapeBuilder, row: &str, name: &str, (x, y): (&str, &str), seat: (&str, &str), mode: &str) -> ShapeBuilder {
    let key = || RowKey::name(row);
    [("TagName", name), ("X", x), ("Y", y), ("XJustify", seat.0), ("YJustify", seat.1), ("DisplayMode", mode)]
        .iter()
        .fold(shape, |shape, (cell, value)| shape.row_cell("ActionTag", None, key(), cell, value))
}

/// The menu row `row`, on the menu of the tags named `name` where one is given, which doubles the cell `cell`.
fn action(shape: ShapeBuilder, row: &str, name: Option<&str>, cell: &str) -> ShapeBuilder {
    let key = || RowKey::name(row);
    let shape = shape.row_cell("Actions", None, key(), "Menu", row).row_formula(
        "Actions",
        None,
        key(),
        "Action",
        &format!("SETF(GETREF({cell}),{cell}*2)"),
        "0",
    );
    match name {
        Some(name) => shape.row_cell("Actions", None, key(), "TagName", name),
        None => shape,
    }
}

/// A tag left and bottom at the lower left corner, in `DisplayMode` `mode`, with the row Grow, beside the row Plain of the shape's own.
fn usual(mode: &str) -> ShapeBuilder {
    let shape = tag(boxed(1), "First", "Tavrin", ("0", "0"), ("0", "2"), mode);
    action(action(shape, "Grow", Some("Tavrin"), "Width"), "Plain", None, "Height")
}

fn drawing(shape: ShapeBuilder, page: PageBuilder) -> Document {
    DocBuilder::new().page(1, page.shape(shape)).build()
}

fn page() -> PageBuilder {
    PageBuilder::new().name("Page-1").cell_u("PageWidth", "11", "IN").cell_u("PageHeight", "8.5", "IN")
}

fn window_on_page(shape: ShapeBuilder, page: PageBuilder) -> Window {
    let doc = drawing(shape, page);
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("build", |d| {
            d.pages = doc.pages.clone();
            Ok(())
        })
        .unwrap();
    edit_window_on(session, [1280.0, 900.0])
}

fn window_on(shape: ShapeBuilder) -> Window {
    window_on_page(shape, page())
}

fn select_it(w: &mut Window) {
    run_command(w, "edit.select", json!({"ids": [1]}));
}

/// The button of the tag `row` of shape 1, when it is drawn.
fn button_of(w: &Window, row: &str) -> Option<Rect> {
    w.state().element(&format!("action_tag.1.{row}")).map(|e| e.rect)
}

fn item(w: &Window, row: &str) -> Option<Rect> {
    w.state().element(&format!("menu.ShapeAction.{row}")).map(|e| e.rect)
}

fn close_to(a: Pos2, b: Pos2) -> bool {
    a.distance(b) < 0.6
}

fn width_of(w: &mut Window) -> f64 {
    let answer = w.state_mut().execute("sheet.cell", &json!({"id": 1, "cell": "Width"})).unwrap();
    answer["value"].as_f64().unwrap_or_else(|| panic!("{answer}"))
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

fn press_item(w: &mut Window, row: &str) {
    let pos = item(w, row).unwrap_or_else(|| panic!("{row} is not on the menu")).center();
    click(w, pos);
    w.rest();
}

/// A selected shape's tag stands left of and below the corner its point is at, as its cells say, 20 points square at every zoom.
#[test]
fn a_selected_shapes_tag_stands_left_of_its_point_and_keeps_its_size() {
    let mut w = window_on(usual("1"));
    assert_eq!(button_of(&w, "First"), None, "a tag of mode 1 shows while the shape is selected");
    select_it(&mut w);
    for percent in [100, 150] {
        run_command(&mut w, "view.zoom", json!({"percent": percent}));
        let found = button_of(&w, "First").unwrap_or_else(|| panic!("no button at {percent}%"));
        let corner = at(&w, 3.0, 3.5);
        assert!(close_to(found.right_top(), corner), "{found:?} beside {corner:?} at {percent}%");
        assert_eq!(found.size(), vec2(20.0, 20.0), "{percent}%");
    }
}

#[test]
fn a_tag_of_mode_2_shows_always_and_a_disabled_one_never() {
    let shape = tag(usual("2"), "Off", "Ossel", ("2", "1"), ("2", "0"), "2").row_cell("ActionTag", None, RowKey::name("Off"), "Disabled", "1");
    let mut w = window_on(shape);
    assert!(button_of(&w, "First").is_some());
    assert_eq!(button_of(&w, "Off"), None);
    select_it(&mut w);
    assert_eq!(button_of(&w, "Off"), None, "selected too");
}

#[test]
fn a_tag_of_mode_0_shows_while_the_pointer_is_over_the_shape_or_its_button() {
    let mut w = window_on(usual("0"));
    let (inside, away) = (at(&w, 4.0, 4.0), at(&w, 7.5, 6.0));
    assert_eq!(button_of(&w, "First"), None);
    move_to(&mut w, inside);
    w.rest();
    let found = button_of(&w, "First").expect("over the shape");
    move_to(&mut w, found.center());
    w.rest();
    assert!(button_of(&w, "First").is_some(), "over the button");
    move_to(&mut w, away);
    w.rest();
    assert_eq!(button_of(&w, "First"), None, "away from both");
}

#[test]
fn presentation_mode_shows_no_button() {
    let mut w = window_on(usual("2"));
    assert!(button_of(&w, "First").is_some());
    run_command(&mut w, "window.presentation", json!({"on": true}));
    assert_eq!(button_of(&w, "First"), None);
}

#[test]
fn a_tag_of_a_shape_on_a_hidden_layer_shows_no_button() {
    let layer = diacraft_doc::CellAddr::in_row("Layer", None, RowKey::Ix(0), "Visible");
    let hidden = page().set(layer, diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0")));
    let w = window_on_page(usual("2").cell("LayerMember", "0"), hidden);
    assert_eq!(button_of(&w, "First"), None);
}

#[test]
fn a_press_on_a_button_opens_the_tags_rows_and_choosing_one_is_one_step() {
    let mut w = window_on(usual("2"));
    let steps = w.state().session().history().unwrap().undo_len();
    let found = button_of(&w, "First").unwrap();
    click(&mut w, found.center());
    w.rest();
    assert!(item(&w, "Grow").is_some(), "the menu of the tag");
    assert_eq!(item(&w, "Plain"), None, "and nothing of the shape's own");
    assert!(w.state().window_state()["selection"].as_array().unwrap().is_empty(), "the press selected no shape");
    press_item(&mut w, "Grow");
    assert_eq!(width_of(&mut w), 4.0);
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 1);
    assert_eq!(item(&w, "Grow"), None, "the menu closed");
}

#[test]
fn a_finger_on_a_button_opens_its_menu() {
    let mut w = window_on(usual("2"));
    let found = button_of(&w, "First").unwrap();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, found.center());
    hand.up(&mut w, 1, found.center());
    settle(&mut w);
    assert!(item(&w, "Grow").is_some(), "the menu of the tag");
}

#[test]
fn a_tap_takes_the_tag_it_is_on_or_the_nearest_within_reach() {
    let shape = tag(boxed(1), "First", "Tavrin", ("0", "0"), ("2", "0"), "2");
    let shape = tag(shape, "Second", "Ossel", ("0.25", "0"), ("2", "0"), "2");
    let shape = action(action(shape, "Grow", Some("Tavrin"), "Width"), "Shrink", Some("Ossel"), "Height");
    let mut w = window_on(shape);
    let first = button_of(&w, "First").expect("the first tag shows");
    let second = button_of(&w, "Second").expect("the second tag shows");
    let apart = first.center().distance(second.center());
    assert!((apart - 24.0).abs() < 0.05, "the tags stand 24 points apart: {apart}");
    let mut hand = Hand::new();
    hand.down(&mut w, 1, first.center());
    hand.up(&mut w, 1, first.center());
    settle(&mut w);
    assert!(item(&w, "Grow").is_some() && item(&w, "Shrink").is_none(), "a tap on the first opens the first");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(item(&w, "Grow"), None);
    let between = Pos2::new(first.right() + 3.0, first.center().y);
    hand.down(&mut w, 1, between);
    hand.up(&mut w, 1, between);
    settle(&mut w);
    assert!(item(&w, "Shrink").is_some() && item(&w, "Grow").is_none(), "a tap between them opens the nearer");
}

#[test]
fn the_shapes_own_menu_has_the_tags_rows_only_while_action_tags_are_off() {
    let mut w = window_on(usual("2"));
    let inside = at(&w, 4.0, 4.0);
    right_click(&mut w, inside);
    assert!(item(&w, "Plain").is_some());
    assert_eq!(item(&w, "Grow"), None, "a tag's row is not on the shape's own menu");
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "window.showActionTags", json!({"on": false}));
    assert_eq!(w.state().window_state()["showActionTags"], json!(false));
    assert_eq!(button_of(&w, "First"), None, "no button");
    right_click(&mut w, inside);
    assert!(item(&w, "Plain").is_some() && item(&w, "Grow").is_some(), "both rows stand in the shape's menu");
}

#[test]
fn a_handle_of_the_selection_takes_a_press_before_a_tag() {
    // The tag sits on the lower left corner, where the selection has a sizing handle.
    let shape = tag(boxed(1), "First", "Tavrin", ("0", "0"), ("1", "1"), "2");
    let mut w = window_on(action(shape, "Grow", Some("Tavrin"), "Width"));
    select_it(&mut w);
    let corner = at(&w, 3.0, 3.5);
    for _ in 0..3 {
        move_to(&mut w, corner);
    }
    button(&mut w, corner, true);
    for step in 1..=5_u8 {
        move_to(&mut w, corner + vec2(-10.0 * f32::from(step), 0.0));
    }
    button(&mut w, corner + vec2(-50.0, 0.0), false);
    w.rest();
    assert!(width_of(&mut w) > 2.0, "the handle resized the shape");
    assert_eq!(item(&w, "Grow"), None, "and no menu opened");
}

#[test]
fn the_key_opens_the_tags_of_the_shape_selected_one_after_the_other() {
    let shape = tag(usual("0"), "Second", "Ossel", ("2", "1"), ("2", "0"), "0");
    let mut w = window_on(action(shape, "Shrink", Some("Ossel"), "Height"));
    select_it(&mut w);
    assert_eq!(button_of(&w, "First"), None, "the pointer is elsewhere");
    key(&mut w, Key::F10, Modifiers::ALT | Modifiers::SHIFT);
    assert!(item(&w, "Grow").is_some() && item(&w, "Shrink").is_none(), "the first tag");
    assert_eq!(item(&w, "Plain"), None, "and not the shape's own menu");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(item(&w, "Grow"), None);
    key(&mut w, Key::F10, Modifiers::ALT | Modifiers::SHIFT);
    assert!(item(&w, "Shrink").is_some() && item(&w, "Grow").is_none(), "then the next one");
    press_item(&mut w, "Shrink");
    let height = w.state_mut().execute("sheet.cell", &json!({"id": 1, "cell": "Height"})).unwrap()["value"].as_f64();
    assert_eq!(height, Some(2.0));
}

#[test]
fn the_key_on_a_group_member_with_no_tag_of_its_own_says_so() {
    let tagged = action(tag(boxed(2), "First", "Tavrin", ("0", "0"), ("2", "0"), "2"), "Grow", Some("Tavrin"), "Width");
    let group = boxed(1).group().child(tagged).child(boxed(3));
    let mut w = window_on(group);
    w.state_mut().select(&[3]);
    assert_eq!(w.state().selection(), [3], "the plain member is selected");
    key(&mut w, Key::F10, Modifiers::ALT | Modifiers::SHIFT);
    assert_eq!(w.state().notice(), Some("The shape has no action tag."));
    assert_eq!(item(&w, "Grow"), None, "no menu of another member opened");
}

/// A drawing file that holds `shape` on one page.
fn saved(dir: &TempDir, name: &str, shape: ShapeBuilder) -> PathBuf {
    let doc = drawing(shape, page());
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("build", |d| {
            d.pages = doc.pages.clone();
            Ok(())
        })
        .unwrap();
    let path = dir.file(name);
    session.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    path
}

/// Opens `path` as the window does (the control channel's `file.open`), and waits for the answer.
fn open(w: &mut Window, tx: &Sender<ControlRequest>, path: &Path) {
    let answer = send(tx, "engine.execute", json!({"command": "file.open", "params": {"path": path.to_str().unwrap()}}));
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(30) {
        w.step();
        if let Ok(reply) = answer.try_recv() {
            reply.unwrap();
            w.rest();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the file was not opened in 30 s");
}

/// Another drawing has the same page and shape ids and starts its revisions again: its own tags show, and none of the drawing before it.
#[test]
fn a_drawing_opened_in_place_of_another_shows_its_own_tags() {
    let dir = TempDir::new("action-tags-open");
    let tagged = saved(&dir, "tagged.diacraft", usual("2"));
    let plain = saved(&dir, "plain.diacraft", boxed(1));
    let (mut w, tx) = controlled_with(|app| app.with_inline_pictures(bundled_drawer()));
    open(&mut w, &tx, &tagged);
    let revision = w.state().session().revision();
    assert!(button_of(&w, "First").is_some());
    open(&mut w, &tx, &plain);
    assert_eq!(w.state().session().revision(), revision, "the revision is the same: only the drawing differs");
    assert_eq!(button_of(&w, "First"), None, "no button of the drawing before");
    open(&mut w, &tx, &tagged);
    assert_eq!(w.state().session().revision(), revision);
    assert!(button_of(&w, "First").is_some(), "and the tags of the drawing opened");
}

#[test]
fn a_tag_with_no_row_says_so_in_its_menu() {
    let mut w = window_on(tag(boxed(1), "First", "Tavrin", ("0", "0"), ("0", "2"), "2"));
    let found = button_of(&w, "First").unwrap();
    click(&mut w, found.center());
    w.rest();
    assert!(w.query_by_label("This tag has no actions.").is_some());
}

#[test]
fn a_screen_reader_finds_the_button_by_the_tags_words() {
    let shape = usual("2").row_cell("ActionTag", None, RowKey::name("First"), "Description", "Widen the box");
    let w = window_on(shape);
    w.get_by_role_and_label(Role::Button, "Widen the box");
}

#[test]
fn the_box_of_options_hides_the_buttons() {
    let mut w = window_on(usual("2"));
    assert!(button_of(&w, "First").is_some());
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    for _ in 0..40 {
        let the_box = w.state().element("options.showActionTags").expect("the box is drawn").rect;
        let ok = w.state().element("options.ok").unwrap().rect;
        if the_box.bottom() <= ok.top() - 8.0 {
            break;
        }
        move_to(&mut w, egui::pos2(the_box.center().x, ok.top() - 60.0));
        w.input_mut().events.push(egui::Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, -40.0),
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: MouseWheelSource::Unknown,
        });
        for _ in 0..12 {
            w.step();
        }
        w.rest();
    }
    press(&mut w, "options.showActionTags");
    press(&mut w, "options.ok");
    w.rest();
    assert_eq!(w.state().window_state()["showActionTags"], json!(false));
    assert_eq!(button_of(&w, "First"), None);
}
