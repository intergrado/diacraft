//! The right-click menus of Drawing Explorer, the layers that open and F2 on a shape (the "Read" line): rows are right-clicked and
//! keys typed as a person's would be, and what is checked is the drawing they changed through commands and the rows the pane drew.

use egui::{Key, Modifiers, Rect};
use serde_json::{Value, json};

use diacraft_doc::{Cell, CellAddr, Value as CellValue};
use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::work;

use crate::edit::text::editing::{edit_window, edit_window_on, key, type_text};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, elements_named, fast_window_with, move_to, press, run_command};

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn right_click(w: &mut Window, name: &str) {
    let r = rect_of(w, name);
    let to = egui::pos2(r.right() - 12.0, r.center().y);
    move_to(w, to);
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton {
            pos: to,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        w.step();
    }
    w.rest();
}

fn pick(w: &mut Window, name: &str) {
    let r = rect_of(w, name);
    click(w, egui::pos2(r.right() - 12.0, r.center().y));
    w.rest();
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

/// The name box is open over the row `row`.
fn assert_box_in(w: &Window, row: &str) {
    let (row, name) = (rect_of(w, row), rect_of(w, "explorer.name"));
    assert!(row.contains(name.center()), "{row:?} holds {name:?}");
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn shape_name(w: &Window, id: u32) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().name.as_deref().map(str::to_owned)
}

fn has_shape(w: &Window, id: u32) -> bool {
    w.state().session().document().unwrap().find_shape(diacraft_doc::Owner::Page(1), id).is_some()
}

fn shape_text(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    diacraft_engine::draw::shown_text_view(doc, 1, id).map(|v| v.chars).unwrap_or_default()
}

fn layer(w: &mut Window, index: usize) -> Value {
    w.state_mut().execute("layer.list", &json!({"page": 1})).unwrap()["layers"][index].clone()
}

fn open_tree(w: &mut Window) {
    run_command(w, "window.pane", json!({"pane": "drawing_explorer", "shown": true}));
    run_command(w, "window.explorerBranch", json!({"branch": "page", "page": 1, "open": true}));
    run_command(w, "window.explorerBranch", json!({"branch": "shapes", "page": 1, "open": true}));
    run_command(w, "window.explorerBranch", json!({"branch": "layers", "page": 1, "open": true}));
}

/// Four rectangles (`ID` 1 to 4), the last two grouped as `ID` 5, and a layer "Held" with `ID` 2 and 3, the group member 3 on it, and a layer "Empty".
fn four_and_layers() -> Window {
    four_and_layers_in(edit_window([1280.0, 900.0]))
}

/// The drawing of [`four_and_layers`] in the window `w`, the tree open down to its shapes and layers.
fn four_and_layers_in(mut w: Window) -> Window {
    for i in 0..4u32 {
        let x = 1.0 + f64::from(i) * 2.0;
        run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, 4.0], [x + 1.0, 5.0]]}));
    }
    run_command(&mut w, "layer.add", json!({"page": 1, "name": "Empty"}));
    run_command(&mut w, "layer.add", json!({"page": 1, "name": "Held"}));
    run_command(&mut w, "layer.assign", json!({"page": 1, "ids": [2, 3], "layers": ["Held"]}));
    run_command(&mut w, "shape.group", json!({"ids": [3, 4], "page": 1}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    open_tree(&mut w);
    w
}

/// The tops of the menu's rows that are drawn, by the part of their name after `explorer.menu.`, in the order they are seen.
fn menu_rows(w: &Window) -> Vec<String> {
    let mut rows = elements_named(w, "explorer.menu.");
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    rows.into_iter().map(|(name, _, _)| name.trim_start_matches("explorer.menu.").to_owned()).collect()
}

#[test]
fn a_shapes_menu_offers_its_five_rows_and_selects_the_shape() {
    let mut w = four_and_layers();
    right_click(&mut w, "explorer.shape.1.1");
    assert_eq!(menu_rows(&w), ["data", "layer", "delete", "sheet", "rename"]);
    assert_eq!(state(&w)["selection"], json!([1]), "the row's shape is the one the menu is about");
    for row in ["data", "layer", "delete", "sheet", "rename"] {
        assert!(enabled(&w, &format!("explorer.menu.{row}")), "{row}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn shape_data_and_layer_of_a_shapes_menu_open_the_pane_and_the_dialog() {
    let mut w = four_and_layers();
    right_click(&mut w, "explorer.shape.1.1");
    press(&mut w, "explorer.menu.data");
    w.rest();
    let panes = state(&w)["panes"].to_string();
    assert!(panes.contains("shape_data"), "{panes}");
    right_click(&mut w, "explorer.shape.1.1");
    press(&mut w, "explorer.menu.layer");
    w.rest();
    assert!(w.state().assign_layer_open(), "Layer... opens Assign to Layer");
    assert_eq!(state(&w)["selection"], json!([1]));
}

#[test]
fn delete_shape_of_a_shapes_menu_deletes_that_shape_in_one_step() {
    let mut w = four_and_layers();
    let steps = w.state().session().history().unwrap().undo_len();
    right_click(&mut w, "explorer.shape.1.1");
    press(&mut w, "explorer.menu.delete");
    w.rest();
    assert!(!has_shape(&w, 1), "the shape is gone: {:?}", w.state().notice());
    assert!(has_shape(&w, 2));
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 1);
    assert!(w.state().element("explorer.shape.1.1").is_none(), "and its row");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn rename_and_show_shapesheet_of_a_shapes_menu() {
    let mut w = four_and_layers();
    right_click(&mut w, "explorer.shape.1.1");
    press(&mut w, "explorer.menu.rename");
    w.rest();
    assert!(w.state().element("explorer.name").is_some(), "the box is open over the row");
    type_text(&mut w, "Box");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(shape_name(&w, 1).as_deref(), Some("Box"));
    right_click(&mut w, "explorer.shape.1.1");
    press(&mut w, "explorer.menu.sheet");
    w.rest();
    assert_eq!(state(&w)["sheet"]["tabs"][0]["sheet"], json!({"kind": "shape", "page": 1, "id": 1}), "{}", state(&w)["sheet"]);
}

/// A shape that may not be selected has no Shape Data, Layer... or Delete Shape, and says why; it can still be renamed and its sheet opened.
#[test]
fn the_rows_of_a_shape_that_cannot_be_selected_are_gray() {
    let mut w = four_and_layers();
    run_command(&mut w, "layer.set", json!({"page": 1, "layer": "Held", "lock": true}));
    right_click(&mut w, "explorer.shape.1.2");
    assert_eq!(menu_rows(&w), ["data", "layer", "delete", "sheet", "rename"]);
    for row in ["data", "layer", "delete"] {
        assert!(!enabled(&w, &format!("explorer.menu.{row}")), "{row}");
    }
    for row in ["sheet", "rename"] {
        assert!(enabled(&w, &format!("explorer.menu.{row}")), "{row}");
    }
    assert!(w.state().notice().is_some_and(|n| n.contains("locked")), "the right click says why: {:?}", w.state().notice());
    press(&mut w, "explorer.menu.delete");
    w.rest();
    assert!(has_shape(&w, 2), "a gray row does nothing");
}

/// Enter writes what is typed: the whole name was selected, so it is replaced. The shape's text stays.
#[test]
fn f2_on_a_shapes_row_opens_the_name_box_with_all_of_the_name_selected() {
    let mut w = four_and_layers();
    run_command(&mut w, "shape.set_text", json!({"id": 1, "page": 1, "text": "Words"}));
    pick(&mut w, "explorer.shape.1.1");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_box_in(&w, "explorer.shape.1.1");
    assert_eq!(state(&w)["editingText"], json!(false), "F2 in the tree edits no text of the page");
    type_text(&mut w, "Box");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(shape_name(&w, 1).as_deref(), Some("Box"));
    assert_eq!(shape_text(&w, 1), "Words");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn f2_renames_a_member_of_a_group_in_its_own_row() {
    let mut w = four_and_layers();
    run_command(&mut w, "window.explorerBranch", json!({"branch": "group", "page": 1, "shape": 5, "open": true}));
    run_command(&mut w, "window.explorerBranch", json!({"branch": "shapes", "page": 1, "shape": 5, "open": true}));
    pick(&mut w, "explorer.shape.1.3");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_box_in(&w, "explorer.shape.1.3");
    type_text(&mut w, "Inner");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(shape_name(&w, 3).as_deref(), Some("Inner"), "{:?}", w.state().notice());
}

#[test]
fn f2_on_a_row_of_a_shape_on_another_page_renames_it_and_stays_on_the_page() {
    let mut w = four_and_layers();
    run_command(&mut w, "page.add", json!({"name": "Page-2"}));
    pick(&mut w, "explorer.shape.1.1");
    run_command(&mut w, "page.select", json!({"id": 2}));
    // The row still holds the keyboard.
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_box_in(&w, "explorer.shape.1.1");
    type_text(&mut w, "Far");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!((state(&w)["page"].clone(), shape_name(&w, 1).as_deref()), (json!(2), Some("Far")));
}

#[test]
fn f2_keeps_the_box_and_says_why_when_the_name_is_taken() {
    let mut w = four_and_layers();
    run_command(&mut w, "shape.rename", json!({"id": 2, "page": 1, "name": "Taken"}));
    pick(&mut w, "explorer.shape.1.1");
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Taken");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_box_in(&w, "explorer.shape.1.1");
    assert_eq!(shape_name(&w, 1), None);
    assert!(w.state().notice().is_some_and(|n| !n.is_empty()), "the status bar says why");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("explorer.name").is_none());
}

/// A lock on the text is no lock on the name.
#[test]
fn f2_renames_a_shape_whose_text_is_locked() {
    let mut w = four_and_layers();
    run_command(&mut w, "sheet.set_cell", json!({"page": 1, "id": 1, "cell": "LockTextEdit", "formula": "1"}));
    pick(&mut w, "explorer.shape.1.1");
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Kept");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(shape_name(&w, 1).as_deref(), Some("Kept"), "{:?}", w.state().notice());
    assert_eq!(state(&w)["editingText"], json!(false));
}

/// F2 is a rename on a shape's row as on every other, and the row says nothing of its own.
#[test]
fn a_shapes_row_has_no_tip_of_its_own() {
    let mut w = four_and_layers();
    let r = rect_of(&w, "explorer.shape.1.1");
    move_to(&mut w, egui::pos2(r.right() - 12.0, r.center().y));
    for _ in 0..120 {
        w.step();
    }
    use egui_kittest::kittest::Queryable;
    assert!(w.query_by_label_contains("F2").is_none(), "no tip");
}

/// Shift+F10 and the Menu key open the menu of the row that has the keyboard, so that Rename is reached without a pointer.
#[test]
fn the_menu_key_opens_the_menu_of_the_focused_row() {
    let mut w = four_and_layers();
    for (pressed, modifiers) in [(Key::F10, Modifiers::SHIFT), (Key::Menu, Modifiers::NONE)] {
        pick(&mut w, "explorer.shape.1.1");
        key(&mut w, pressed, modifiers);
        assert_eq!(menu_rows(&w), ["data", "layer", "delete", "sheet", "rename"], "{pressed:?}");
        key(&mut w, Key::Escape, Modifiers::NONE);
        assert!(menu_rows(&w).is_empty());
    }
}

/// A layer opens and lists its shapes by name, a member of a group among them; an empty layer has no arrow.
#[test]
fn a_layer_opens_and_lists_its_shapes_by_name() {
    let mut w = four_and_layers();
    run_command(&mut w, "shape.rename", json!({"id": 2, "page": 1, "name": "Zeta"}));
    let layers = elements_named(&w, "explorer.layer.1.");
    assert_eq!(layers.len(), 2);
    assert!(w.state().element("explorer.toggle.layer.1.0").is_none(), "Empty has nothing to show");
    assert!(w.state().element("explorer.toggle.layer.1.1").is_some(), "Held opens");
    assert!(elements_named(&w, "explorer.layershape.").is_empty(), "closed at first");
    press(&mut w, "explorer.toggle.layer.1.1");
    w.rest();
    let mut shapes = elements_named(&w, "explorer.layershape.1.1.");
    shapes.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    let names: Vec<String> = shapes.iter().map(|s| s.0.clone()).collect();
    // Sheet.3 before Zeta: 3 sits in the group, and is on the layer.
    assert_eq!(names, ["explorer.layershape.1.1.3", "explorer.layershape.1.1.2"]);
    // A row under a layer is a shape's row: a click selects, F2 renames it in that row.
    pick(&mut w, "explorer.layershape.1.1.2");
    assert_eq!(state(&w)["selection"], json!([2]));
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_box_in(&w, "explorer.layershape.1.1.2");
    type_text(&mut w, "Yard");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(shape_name(&w, 2).as_deref(), Some("Yard"), "{:?}", w.state().notice());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_layer_is_opened_by_the_command_too() {
    let mut w = four_and_layers();
    run_command(&mut w, "window.explorerBranch", json!({"branch": "layer", "page": 1, "layer": 1, "open": true}));
    assert_eq!(elements_named(&w, "explorer.layershape.1.1.").len(), 2);
    run_command(&mut w, "window.explorerBranch", json!({"branch": "layer", "page": 1, "layer": 1}));
    assert!(elements_named(&w, "explorer.layershape.").is_empty());
}

#[test]
fn a_layers_menu_shows_and_hides_it_and_makes_it_active() {
    let mut w = four_and_layers();
    right_click(&mut w, "explorer.layer.1.1");
    assert_eq!(menu_rows(&w), ["visible", "active", "deletelayer", "rename"]);
    press(&mut w, "explorer.menu.visible");
    w.rest();
    assert_eq!(layer(&mut w, 1)["visible"], json!(false));
    right_click(&mut w, "explorer.layer.1.1");
    press(&mut w, "explorer.menu.visible");
    w.rest();
    assert_eq!(layer(&mut w, 1)["visible"], json!(true));
    right_click(&mut w, "explorer.layer.1.1");
    press(&mut w, "explorer.menu.active");
    w.rest();
    assert_eq!(layer(&mut w, 1)["active"], json!(true));
    run_command(&mut w, "layer.set", json!({"page": 1, "layer": "Held", "lock": true}));
    right_click(&mut w, "explorer.layer.1.1");
    assert!(!enabled(&w, "explorer.menu.active"), "a locked layer cannot be active");
    assert!(enabled(&w, "explorer.menu.visible"));
}

#[test]
fn delete_layer_of_a_layers_menu_keeps_its_shapes_and_rename_opens_the_box() {
    let mut w = four_and_layers();
    right_click(&mut w, "explorer.layer.1.1");
    press(&mut w, "explorer.menu.rename");
    w.rest();
    type_text(&mut w, "Kept");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(layer(&mut w, 1)["name"], json!("Kept"));
    let steps = w.state().session().history().unwrap().undo_len();
    right_click(&mut w, "explorer.layer.1.0");
    press(&mut w, "explorer.menu.deletelayer");
    w.rest();
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 1);
    assert!(has_shape(&w, 1) && has_shape(&w, 2) && has_shape(&w, 3));
    assert_eq!(elements_named(&w, "explorer.layer.1.").len(), 1);
}

/// Ctrl+Z gives a layer deleted from its menu back, with its shapes on it.
#[test]
fn undo_gives_a_deleted_layer_back_with_its_shapes() {
    let mut w = four_and_layers();
    right_click(&mut w, "explorer.layer.1.1");
    press(&mut w, "explorer.menu.deletelayer");
    w.rest();
    assert_eq!(elements_named(&w, "explorer.layer.1.").len(), 1);
    key(&mut w, Key::Z, Modifiers::COMMAND);
    assert_eq!((layer(&mut w, 1)["name"].clone(), layer(&mut w, 1)["shapes"].clone()), (json!("Held"), json!(2)));
    assert_eq!(elements_named(&w, "explorer.layer.1.").len(), 2);
}

/// A layer of 5,000 shapes opens without a wait: its shapes are read in parts, a few hundred a frame, and are all listed in the end.
#[test]
fn a_layer_of_five_thousand_shapes_is_read_in_parts() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("layer.add", &json!({"page": 1, "name": "Many"})).unwrap();
    session
        .edit("test: five thousand shapes on a layer", |doc| {
            if let Some(page) = doc.pages.get_mut(0) {
                let page = std::sync::Arc::make_mut(page);
                for id in 1..=5_000u32 {
                    let mut shape = diacraft_doc::Shape::new(id);
                    std::sync::Arc::make_mut(&mut shape.sheet)
                        .set_cell(&CellAddr::direct("LayerMember"), Cell::constant(CellValue::from_text("0")))
                        .unwrap();
                    page.shapes.push(std::sync::Arc::new(shape));
                }
            }
            Ok(())
        })
        .unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    run_command(&mut w, "window.pane", json!({"pane": "drawing_explorer", "shown": true}));
    run_command(&mut w, "window.explorerBranch", json!({"branch": "page", "page": 1, "open": true}));
    work::reset();
    w.state_mut().execute("window.explorerBranch", &json!({"branch": "layers", "page": 1, "open": true})).unwrap();
    w.step();
    let first = work::work().explorer_layer_read;
    assert!(first > 0 && first <= 1_000, "a part in the first frame: {first}");
    assert!(w.state().element("explorer.layer.1.0").is_some(), "the layer is listed before all of it is read");
    w.state_mut().execute("window.explorerBranch", &json!({"branch": "layer", "page": 1, "layer": 0, "open": true})).unwrap();
    w.step();
    assert!(work::work().explorer_layer_read <= 2_000, "one part a frame");
    assert!(elements_named(&w, "explorer.layershape.1.0.").len() < 60, "rows out of view are not drawn");
    for _ in 0..20 {
        w.step();
    }
    assert_eq!(work::work().explorer_layer_read, 5_000, "every shape once");
    assert!(!elements_named(&w, "explorer.layershape.1.0.").is_empty());
    assert_eq!(w.state().ui_panics(), 0);
}

/// The rows of the menu of the row `name`, which is closed again.
fn rows_of(w: &mut Window, name: &str) -> Vec<String> {
    right_click(w, name);
    let rows = menu_rows(w);
    key(w, Key::Escape, Modifiers::NONE);
    rows
}

/// Opens the menu of the row `name` and presses its row `row`.
fn choose(w: &mut Window, name: &str, row: &str) {
    right_click(w, name);
    press(w, &format!("explorer.menu.{row}"));
    w.rest();
}

/// Pages 1 and 2 and a background page, with page 1 on view.
fn three_pages() -> Window {
    let mut w = four_and_layers();
    run_command(&mut w, "page.add", json!({"name": "Page-2"}));
    run_command(&mut w, "page.add", json!({"name": "Back", "background": true}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    w.rest();
    w
}

fn pages(w: &Window) -> usize {
    w.state().session().document().unwrap().pages.len()
}

#[test]
fn every_menu_has_its_rows_in_order() {
    let mut w = three_pages();
    for (row, rows) in [
        ("explorer.drawing", &["properties", "protect", "sheet"][..]),
        ("explorer.branch.foreground_pages", &["insertpage", "reorderpages"]),
        ("explorer.branch.background_pages", &["insertpage", "reorderpages"]),
        ("explorer.page.1", &["pagesetup", "rulergrid", "deletepage", "sheet"]),
        ("explorer.shape.1.1", &["data", "layer", "delete", "sheet", "rename"]),
        ("explorer.layers.1", &["layerproperties"]),
        ("explorer.layer.1.1", &["visible", "active", "deletelayer", "rename"]),
    ] {
        assert_eq!(rows_of(&mut w, row), rows, "{row}");
    }
    // A folder of styles has Define Styles, a style has its own three rows, and the Masters folder New Master and Show Document Stencil.
    assert_eq!(rows_of(&mut w, "explorer.branch.styles"), ["definestyles"]);
    assert_eq!(rows_of(&mut w, "explorer.branch.masters"), ["newmaster", "documentstencil"]);
    run_command(&mut w, "window.explorerBranch", json!({"branch": "styles", "open": true}));
    let style = elements_named(&w, "explorer.style.").remove(0).0;
    assert_eq!(rows_of(&mut w, &style), ["definestyles", "deletestyle", "sheet"]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_menu_key_opens_the_menu_of_a_focused_page_row() {
    let mut w = three_pages();
    pick(&mut w, "explorer.page.1");
    key(&mut w, Key::F10, Modifiers::SHIFT);
    assert_eq!(menu_rows(&w), ["pagesetup", "rulergrid", "deletepage", "sheet"]);
}

#[test]
fn properties_of_the_drawings_menu_opens_the_info_page() {
    let mut w = four_and_layers();
    choose(&mut w, "explorer.drawing", "properties");
    assert_eq!(state(&w)["backstage"], json!("Info"), "{:?}", w.state().notice());
}

#[test]
fn insert_page_of_a_page_folder_opens_page_setup_for_a_new_page_of_its_kind() {
    let mut w = three_pages();
    for (folder, kind) in [("foreground_pages", "foreground"), ("background_pages", "background")] {
        choose(&mut w, &format!("explorer.branch.{folder}"), "insertpage");
        let draft = state(&w)["pageSetupDraft"].clone();
        assert_eq!((draft["new"].clone(), draft["type"].clone()), (json!(kind), json!(kind)), "{folder}: {draft}");
        run_command(&mut w, "window.pageSetup", json!({"close": true}));
        w.rest();
    }
    assert_eq!(pages(&w), 3, "nothing is added before OK");
}

#[test]
fn reorder_pages_of_a_page_folder_opens_the_dialog() {
    let mut w = three_pages();
    choose(&mut w, "explorer.branch.foreground_pages", "reorderpages");
    assert_eq!(state(&w)["reorderPages"], json!(true), "{:?}", w.state().notice());
}

#[test]
fn page_setup_of_a_pages_menu_sets_up_that_page_and_keeps_the_page_on_view() {
    let mut w = three_pages();
    choose(&mut w, "explorer.page.2", "pagesetup");
    assert_eq!(state(&w)["pageSetup"], json!("Page Size"), "{:?}", w.state().notice());
    assert_eq!(state(&w)["pageSetupDraft"]["page"], json!(2));
    assert_eq!(state(&w)["page"], json!(1));
}

#[test]
fn ruler_and_grid_of_a_pages_menu_goes_to_that_page() {
    let mut w = three_pages();
    choose(&mut w, "explorer.page.2", "rulergrid");
    assert_eq!(state(&w)["page"], json!(2), "{:?}", w.state().notice());
    assert_eq!(state(&w)["rulerGrid"]["page"], json!(2));
}

#[test]
fn delete_page_of_a_pages_menu_deletes_it_and_is_gray_for_the_last_one() {
    let mut w = three_pages();
    choose(&mut w, "explorer.page.2", "deletepage");
    assert_eq!(pages(&w), 2, "{:?}", w.state().notice());
    assert!(w.state().element("explorer.page.2").is_none());
    right_click(&mut w, "explorer.page.1");
    assert!(!enabled(&w, "explorer.menu.deletepage"), "one page that is no background stays");
}

#[test]
fn layer_properties_of_a_layers_folder_goes_to_its_page() {
    let mut w = three_pages();
    run_command(&mut w, "page.select", json!({"id": 2}));
    choose(&mut w, "explorer.layers.1", "layerproperties");
    assert_eq!(state(&w)["page"], json!(1), "{:?}", w.state().notice());
    assert_eq!(state(&w)["layerProperties"], json!(true));
}

/// Pictures of the menus, an open layer and the borders of the dock, in the light and the dark theme, for a person to look at.
#[test]
#[ignore = "writes pictures of the Drawing Explorer's menus and the dock borders to EXPLORER_SHOTS, for a person to look at"]
fn a_look_at_the_menus_and_the_borders() {
    let dir = std::path::PathBuf::from(std::env::var_os("EXPLORER_SHOTS").expect("EXPLORER_SHOTS names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let mut w = fast_window_with(app, [1280.0, 700.0], textures.clone());
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let mut w = four_and_layers_in(w);
        run_command(&mut w, "window.explorerBranch", json!({"branch": "layer", "page": 1, "layer": 1, "open": true}));
        save_png(&dir.join(format!("explorer-layers-{theme}.png")), paint(&w, &textures));
        right_click(&mut w, "explorer.shape.1.1");
        save_png(&dir.join(format!("explorer-shape-menu-{theme}.png")), paint(&w, &textures));
        key(&mut w, Key::Escape, Modifiers::NONE);
        right_click(&mut w, "explorer.layer.1.1");
        save_png(&dir.join(format!("explorer-layer-menu-{theme}.png")), paint(&w, &textures));
        key(&mut w, Key::Escape, Modifiers::NONE);
        for (row, name) in [
            ("explorer.drawing", "drawing"),
            ("explorer.branch.foreground_pages", "pages"),
            ("explorer.page.1", "page"),
            ("explorer.layers.1", "layers"),
        ] {
            right_click(&mut w, row);
            save_png(&dir.join(format!("explorer-{name}-menu-{theme}.png")), paint(&w, &textures));
            key(&mut w, Key::Escape, Modifiers::NONE);
        }
        run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
        let border = rect_of(&w, "panes.border.0").center();
        move_to(&mut w, border);
        for _ in 0..3 {
            w.step();
        }
        save_png(&dir.join(format!("dock-border-{theme}.png")), paint(&w, &textures));
        click(&mut w, border);
        w.rest();
        for _ in 0..3 {
            key(&mut w, Key::ArrowDown, Modifiers::NONE);
        }
        save_png(&dir.join(format!("dock-border-moved-{theme}.png")), paint(&w, &textures));
    }
}
