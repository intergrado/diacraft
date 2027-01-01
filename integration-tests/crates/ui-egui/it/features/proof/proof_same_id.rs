//! Two shapes on a page that hold one `ID`: the Spelling window shows and changes the shape the word is in, and a group reads each member by its `ID` once.

use diacraft_engine::Session;
use diacraft_engine::doc::{Owner, ShapeRef, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_proof::{Load, Sources};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape_with};
use diacraft_ui_egui::work;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::{click_at, drag_with, edit_window_with, frame_of, key};
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, click, run_command};
use diacraft_engine::draw::worked::Worked;

const WORDS: &[&str] = &["a", "cat", "dog", "good", "mat", "the"];
/// The `ID` both shapes hold.
const ID: u32 = 5;

fn box_of(pin_x: f64, text: &str) -> String {
    let cells = [("PinX", pin_x), ("PinY", 4.0), ("Width", 2.0), ("Height", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5)];
    let cells: String = cells.iter().map(|(name, value)| cell(name, &value.to_string())).collect();
    shape_with(ID, r#" Type="Shape""#, &format!("{cells}<Text>{text}</Text>"))
}

/// A window on a drawing of one page with two shapes of `ID` 5, at the left `first` and at the right `second`.
fn twins(first: &str, second: &str) -> (Window, TempDir) {
    let words = format!("{}\n{}\n", WORDS.len(), WORDS.join("\n"));
    let english = diacraft_engine::doc::lang::parse("en-US").unwrap();
    Sources::new(Load::Now).register(&english, b"SET UTF-8\n", words.as_bytes()).unwrap();
    let sheet = format!("{}{}", cell("PageWidth", "8.5"), cell("PageHeight", "11"));
    let page = PageSpec::new(1, "Page-1").sheet(&sheet).shapes(&(box_of(2.0, first) + &box_of(6.0, second)));
    let dir = TempDir::new("twins");
    let path = dir.file("twins.vsdx");
    std::fs::write(&path, VsdxBuilder::new().page(page).build()).unwrap();
    let mut w = edit_window_with([1280.0, 800.0], |app| app);
    run_command(&mut w, "file.open", json!({"path": path.to_str().unwrap()}));
    (w, dir)
}

/// The characters of each of the page's shapes, back to front.
fn texts(w: &Window) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let worked = Worked::new(doc);
    let count = doc.shapes_of(Owner::Page(page)).map_or(0, |shapes| shapes.len());
    (0..u32::try_from(count).unwrap())
        .map(|at| {
            shown_parts_with(&worked, &ShapeRef::top(Owner::Page(page), at))
                .iter()
                .filter_map(|part| if let TextPart::Chars(c) = part { Some(c.to_string()) } else { None })
                .collect()
        })
        .collect()
}

fn f7(w: &mut Window) {
    key(w, Key::F7, Modifiers::NONE);
    w.rest();
}

fn pick(w: &mut Window, name: &str) {
    let element = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).clone();
    assert!(element.enabled, "{name} is greyed");
    click(w, element.rect.center());
    w.rest();
}

fn word(w: &Window) -> Option<&str> {
    w.state().spelling_dialog_word()
}

#[test]
fn change_at_the_second_shape_of_an_id_changes_that_shape_alone() {
    let (mut w, _dir) = twins("teh good", "teh cat");
    f7(&mut w);
    assert_eq!(word(&w), Some("teh"));
    pick(&mut w, "spelling.ignore");
    assert_eq!(word(&w), Some("teh"), "the second shape's word");
    pick(&mut w, "spelling.change");
    assert_eq!(texts(&w), ["teh good", "the cat"]);
}

#[test]
fn delete_at_the_second_shape_of_an_id_deletes_in_that_shape_alone() {
    let (mut w, _dir) = twins("the the dog", "cat the the");
    f7(&mut w);
    pick(&mut w, "spelling.ignore");
    pick(&mut w, "spelling.delete");
    assert_eq!(texts(&w), ["the the dog", "cat the"]);
}

#[test]
fn the_window_shows_the_line_of_the_second_shape_and_opens_no_view_of_the_first() {
    let (mut w, _dir) = twins("teh good", "teh cat");
    f7(&mut w);
    assert_eq!(w.state().edited_text_shape(), Some(ID), "the first shape of the ID is open for reading");
    pick(&mut w, "spelling.ignore");
    w.get_by_label("teh cat");
    assert_eq!(w.state().edited_text_shape(), None, "no view of a shape that an ID alone would open");
    assert!(w.state().element("spelling.card").is_some());
}

/// A window on one group of `ID` 7 that holds `many` groups with no members, which all have `ID` 7 too.
fn groups_of_one_id(many: usize) -> (Window, TempDir) {
    let boxed = |x: f64, y: f64, w: f64, h: f64| {
        let cells = [("PinX", x), ("PinY", y), ("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0)];
        cells.iter().map(|(name, value)| cell(name, &value.to_string())).collect::<String>()
    };
    let inner: String = (0..many).map(|_| shape_with(7, r#" Type="Group""#, &boxed(1.0, 1.0, 1.0, 1.0))).collect();
    let group = shape_with(7, r#" Type="Group""#, &format!("{}<Shapes>{inner}</Shapes>", boxed(4.0, 5.0, 4.0, 4.0)));
    let sheet = format!("{}{}", cell("PageWidth", "8.5"), cell("PageHeight", "11"));
    let page = PageSpec::new(1, "Page-1").sheet(&sheet).shapes(&group);
    let dir = TempDir::new("one-id");
    let path = dir.file("one-id.vsdx");
    std::fs::write(&path, VsdxBuilder::new().page(page).build()).unwrap();
    let mut w = edit_window_with([1280.0, 800.0], |app| app);
    run_command(&mut w, "file.open", json!({"path": path.to_str().unwrap()}));
    (w, dir)
}

/// A window on one group of `ID` 7 with two members of `ID` 9 that are not groups, and a box of `ID` 5 beside it.
fn same_id_members() -> (Window, TempDir) {
    let members = [fixture::boxed(9, 1.0, 1.0, 1.0, 1.0), fixture::boxed(9, 3.0, 1.0, 1.0, 1.0)].concat();
    let group = fixture::group(7, &fixture::placed(2.0, 3.0, 4.0, 4.0), "", &members);
    let other = fixture::boxed(5, 8.0, 1.0, 1.0, 1.0);
    let bytes = fixture::page_with(&[group, other].concat());
    let dir = TempDir::new("same-id-members");
    let path = dir.file("members.vsdx");
    std::fs::write(&path, bytes).unwrap();
    let mut w = edit_window_with([1280.0, 800.0], |app| app);
    run_command(&mut w, "file.open", json!({"path": path.to_str().unwrap()}));
    (w, dir)
}

/// More than half a second of frames: the next click is not the second of a double click.
fn pause(w: &mut Window) {
    for _ in 0..40 {
        w.step();
    }
}

/// A group whose member is a group of its same `ID` stretches by its corner and one Undo puts it back.
#[test]
fn a_group_holding_a_group_of_its_id_is_stretched_by_its_corner_and_undo_puts_it_back() {
    let (mut w, _dir) = groups_of_one_id(1);
    click_at(&mut w, 3.0, 4.0);
    assert_eq!(w.state().selection(), [7], "a click on the group selects it");
    drag_with(&mut w, (6.0, 7.0), (7.0, 8.0), Modifiers::ALT);
    let (_, _, width, height) = frame_of(&w, 7);
    assert!((width - 5.0).abs() < 1e-6 && (height - 5.0).abs() < 1e-6, "the group is 5 by 5 inches: {width} by {height}");
    run_command(&mut w, "edit.undo", json!({}));
    let (_, _, width, height) = frame_of(&w, 7);
    assert!((width - 4.0).abs() < 1e-6 && (height - 4.0).abs() < 1e-6, "one undo gives 4 by 4 back: {width} by {height}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A click on a group that holds two thousand groups of its same `ID` selects it, with at most a few gathers for each member.
#[test]
fn a_click_on_a_group_holding_two_thousand_groups_of_its_id_takes_the_group_with_few_gathers() {
    const MANY: usize = 2_000;
    work::reset();
    let (mut w, _dir) = groups_of_one_id(MANY);
    click_at(&mut w, 3.0, 4.0);
    assert_eq!(w.state().selection(), [7], "a click at (3, 4) selects the group");
    let gathers = work::work().scene_gathers;
    assert!(gathers <= 4 * MANY, "{gathers} calls of gather_in for {MANY} members");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two members of one group have the same `ID` 9 and are not groups: the group is clicked, the first member is entered, the second is the group, and the corner stretches it.
#[test]
fn two_members_of_one_id_fill_one_group_and_the_group_stretches() {
    let (mut w, _dir) = same_id_members();
    click_at(&mut w, 3.5, 4.5);
    assert_eq!(w.state().selection(), [7], "a click on the group selects it");
    pause(&mut w);
    click_at(&mut w, 3.5, 4.5);
    assert_eq!(w.state().selection(), [9], "a second click on the first member selects that member");
    pause(&mut w);
    click_at(&mut w, 5.5, 4.5);
    assert_eq!(w.state().selection(), [7], "a click on the second member takes the group");
    let (_, _, width, height) = frame_of(&w, 7);
    assert!((width - 4.0).abs() < 1e-6 && (height - 4.0).abs() < 1e-6, "the group is 4 by 4: {width} by {height}");
    drag_with(&mut w, (6.0, 7.0), (7.0, 8.0), Modifiers::ALT);
    let (_, _, width, height) = frame_of(&w, 7);
    assert!((width - 5.0).abs() < 1e-6 && (height - 5.0).abs() < 1e-6, "the group's corner stretches it: {width} by {height}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The drawing of two members of one `ID`, saved after a move of another shape, still holds both members.
#[test]
fn a_group_with_two_members_of_one_id_keeps_both_in_the_saved_drawing() {
    let (mut w, dir) = same_id_members();
    run_command(&mut w, "shape.move", json!({"ids": [5], "dx": 0.5, "dy": 0.0}));
    let path = dir.file("moved.vsdx");
    w.state_mut().execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut again = Session::new();
    again.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let doc = again.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let group = page.shapes.iter().find(|shape| shape.id == 7).unwrap();
    let ids: Vec<u32> = group.children.iter().map(|shape| shape.id).collect();
    assert_eq!(ids, [9, 9], "the saved drawing holds both members");
    assert_eq!(w.state().ui_panics(), 0);
}
