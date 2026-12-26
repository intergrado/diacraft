//! The Design tab's Hand-Drawn button. The pointer is given to egui as a person's would be, and what is checked
//! is the document the engine's commands changed and what the controls show of it.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec::tab_by_label;
use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::edit_window;
use crate::features::operations::operations::hovered_words_where;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, elements_named, fast_window, press, run_command};

const BUTTON: &str = "ribbon.Design.HandDrawn";
const MENU_ROWS: [&str; 3] = ["SketchAllPages", "SketchNone", "SketchAddPaper"];

/// A new drawing on the Design tab, wide enough to show every group in full.
fn design_window() -> Window {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    w
}

/// The `SketchEnabled` of the drawing's root style, as the cell holds it.
fn root_sketch(w: &Window) -> Option<String> {
    let doc = w.state().session().document()?;
    Some(doc.style(0)?.sheet.cell("SketchEnabled")?.value.as_ref()?.text().to_owned())
}

/// Whether the button shows as pressed, as assistive technology reads it.
fn pressed(w: &Window) -> Option<Toggled> {
    w.get_by_label("Hand-Drawn").accesskit_node().toggled()
}

/// The mark of the open menu's row with the label `label`.
fn mark(w: &Window, label: &str) -> Option<Toggled> {
    w.get_by_label(label).accesskit_node().toggled()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// How many labels of the window read "No document open".
fn says_no_drawing(w: &Window) -> usize {
    w.query_all(By::new().role(Role::Label)).filter(|n| n.accesskit_node().value().is_some_and(|v| v == "No document open")).count()
}

fn open_menu(w: &mut Window) {
    press(w, &format!("{BUTTON}.menu"));
}

fn press_button(w: &mut Window) {
    press(w, &format!("{BUTTON}.main"));
    w.rest();
}

fn choose(w: &mut Window, row: &str) {
    open_menu(w);
    press(w, &format!("menu.{row}"));
    w.rest();
}

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

// ---- where it stands and what its menu holds -----------------------------------------------------------------------------------------------

#[test]
fn the_group_hand_drawn_stands_after_variants_with_one_split_button() {
    let tab = tab_by_label("Design").unwrap();
    let labels: Vec<&str> = tab.groups.iter().map(|g| g.label).collect();
    let after = labels.iter().position(|l| *l == "Variants").unwrap();
    assert_eq!(labels.get(after + 1), Some(&"Hand-Drawn"), "{labels:?}");

    let w = design_window();
    let button = rect_of(&w, BUTTON);
    let variants = rect_of(&w, "ribbon.Design.group.Variants");
    let group = rect_of(&w, "ribbon.Design.group.Hand-Drawn");
    let backgrounds = rect_of(&w, "ribbon.Design.group.Backgrounds");
    assert!(variants.right() <= group.left() && group.right() <= backgrounds.left(), "{variants:?} {group:?} {backgrounds:?}");
    assert!(group.contains_rect(button), "the button is in its group: {button:?} {group:?}");
    assert!(w.state().element(&format!("{BUTTON}.main")).is_some() && w.state().element(&format!("{BUTTON}.menu")).is_some(), "a split button");
}

#[test]
fn the_menu_holds_the_rows_in_their_order_and_none_for_one_page() {
    let mut w = design_window();
    open_menu(&mut w);
    let mut rows = elements_named(&w, "menu.");
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    let names: Vec<String> = rows.into_iter().map(|(name, ..)| name).collect();
    assert_eq!(names, MENU_ROWS.map(|row| format!("menu.{row}")), "the rows, top to bottom, and no item for one page");
    for label in ["Sketch All Pages", "No Sketch", "Add Paper"] {
        assert!(w.query_by_label(label).is_some(), "{label}");
    }
}

// ---- the button ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_press_draws_the_whole_drawing_by_hand_and_a_second_press_turns_it_plain() {
    let mut w = design_window();
    assert_eq!(pressed(&w), Some(Toggled::False), "a new drawing is plain");
    let steps = undo_steps(&w);

    press_button(&mut w);
    assert_eq!(root_sketch(&w).as_deref(), Some("1"));
    assert_eq!(pressed(&w), Some(Toggled::True));
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");

    press_button(&mut w);
    assert_eq!(root_sketch(&w).as_deref(), Some("0"));
    assert_eq!(pressed(&w), Some(Toggled::False));
    assert_eq!(undo_steps(&w), steps + 2);
}

#[test]
fn undo_after_the_first_press_leaves_the_button_not_pressed() {
    let mut w = design_window();
    press_button(&mut w);
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(pressed(&w), Some(Toggled::False));
}

#[test]
fn a_drawing_that_has_the_cell_set_shows_the_button_as_pressed_and_another_drawing_does_not() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.execute("document.sketch", &json!({"on": true})).unwrap();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window(app, [1600.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    assert_eq!(pressed(&w), Some(Toggled::True), "the drawing opened with the cell set");

    run_command(&mut w, "file.new", json!({}));
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    assert_eq!(pressed(&w), Some(Toggled::False), "another drawing has no cell");
}

#[test]
fn a_switch_made_by_the_command_shows_on_the_button_at_the_next_frame() {
    let mut w = design_window();
    run_command(&mut w, "document.sketch", json!({"on": true}));
    w.rest();
    assert_eq!(pressed(&w), Some(Toggled::True));
}

// ---- the menu --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn sketch_all_pages_and_no_sketch_switch_the_drawing_and_the_one_that_holds_has_the_mark() {
    let mut w = design_window();
    open_menu(&mut w);
    assert_eq!(mark(&w, "No Sketch"), Some(Toggled::True), "a plain drawing: No Sketch holds");
    assert_eq!(mark(&w, "Sketch All Pages"), None);
    press(&mut w, "menu.SketchAllPages");
    w.rest();
    assert_eq!(root_sketch(&w).as_deref(), Some("1"));
    assert_eq!(pressed(&w), Some(Toggled::True), "Pressed after Sketch All Pages");

    open_menu(&mut w);
    assert_eq!(mark(&w, "Sketch All Pages"), Some(Toggled::True));
    assert_eq!(mark(&w, "No Sketch"), None);
    press(&mut w, "menu.SketchNone");
    w.rest();
    assert_eq!(root_sketch(&w).as_deref(), Some("0"));
    assert_eq!(pressed(&w), Some(Toggled::False), "Not pressed after No Sketch");
}

/// Sketch All Pages reaches the pages a press of the button would, and a second choice of it changes nothing.
#[test]
fn a_row_that_already_holds_makes_no_step() {
    let mut w = design_window();
    choose(&mut w, "SketchAllPages");
    let steps = undo_steps(&w);
    choose(&mut w, "SketchAllPages");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(pressed(&w), Some(Toggled::True));
}

// ---- the paper -------------------------------------------------------------------------------------------------------------------------------

#[test]
fn add_paper_turns_to_remove_paper_on_that_page_only_and_works_with_the_sketch_off() {
    let mut w = design_window();
    let first = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let second = w.state_mut().execute("page.add", &json!({})).unwrap()["id"].as_u64().unwrap() as u32;
    run_command(&mut w, "page.select", json!({"id": first}));
    w.rest();

    choose(&mut w, "SketchAddPaper");
    assert_eq!(w.state().paper_caption(), "Remove Paper");
    open_menu(&mut w);
    assert!(w.query_by_label("Remove Paper").is_some() && w.query_by_label("Add Paper").is_none());
    assert_eq!(root_sketch(&w), None, "The paper leaves the sketch alone");
    assert_eq!(pressed(&w), Some(Toggled::False));
    press(&mut w, &format!("{BUTTON}.menu"));

    run_command(&mut w, "page.select", json!({"id": second}));
    w.rest();
    open_menu(&mut w);
    assert!(w.query_by_label("Add Paper").is_some(), "the next page has no paper");
    press(&mut w, &format!("{BUTTON}.menu"));

    run_command(&mut w, "page.select", json!({"id": first}));
    w.rest();
    choose(&mut w, "SketchAddPaper");
    assert_eq!(w.state().paper_caption(), "Add Paper", "Remove Paper took it off");
}

// ---- what it says ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_status_bar_has_the_engines_words_for_a_shape_that_keeps_its_own_setting() {
    let mut w = design_window();
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 2.0, "y": 3.0})).unwrap();
    let id = dropped["id"].as_u64().unwrap();
    run_command(&mut w, "sheet.set_cell", json!({"id": id, "page": page, "cell": "SketchEnabled", "formula": "0"}));
    w.rest();
    press_button(&mut w);
    assert_eq!(w.state().notice(), Some("1 shape keeps its own sketch setting"));
}

// ---- no drawing, narrow windows, KeyTips ---------------------------------------------------------------------------------------------------

#[test]
fn with_no_drawing_open_the_button_is_quiet_and_says_why() {
    let app = DiacraftApp::new(Session::new(), None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window(app, [1600.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    let main = format!("{BUTTON}.main");
    for part in [main.clone(), format!("{BUTTON}.menu")] {
        assert!(w.state().element(&part).is_some_and(|e| !e.enabled), "{part} is drawn and quiet");
    }
    // The tip of the quiet button says why, in the words the status line has too: one label more once the pointer rests on it.
    let before = says_no_drawing(&w);
    hovered_words_where(&mut w, &main, |_| false);
    assert_eq!(says_no_drawing(&w), before + 1, "the tip says why");
}

#[test]
fn at_narrow_widths_the_group_is_reached_and_its_button_works() {
    for width in [800.0_f32, 1100.0, 1600.0] {
        let mut w = edit_window([width, 900.0]);
        run_command(&mut w, "window.tab", json!({"tab": "Design"}));
        if w.state().element(&format!("{BUTTON}.main")).is_none() && w.state().element(BUTTON).is_none() {
            press(&mut w, "ribbon.Design.fold.GroupHandDrawn");
            w.rest();
        }
        let part = if w.state().element(&format!("{BUTTON}.main")).is_some() { format!("{BUTTON}.main") } else { BUTTON.to_owned() };
        press(&mut w, &part);
        w.rest();
        assert_eq!(root_sketch(&w).as_deref(), Some("1"), "{width}: a press draws by hand");
    }
}

/// Pictures of the Design tab at 800, 1,100 and 1,600 points in both looks, with the button pressed and its menu open, and of a flowchart drawn by hand, written to the
/// folder `SKETCH_BUTTON_SHOTS` names, for a person to look at.
#[test]
#[ignore = "writes pictures of the Design tab to SKETCH_BUTTON_SHOTS, for a person to look at"]
fn a_look_at_the_hand_drawn_button() {
    let dir = std::path::PathBuf::from(std::env::var_os("SKETCH_BUTTON_SHOTS").expect("SKETCH_BUTTON_SHOTS names the folder to write to"));
    let _keep = TempDir::new("sketch-button-look");
    for theme in ["light", "dark"] {
        for width in [800.0_f32, 1100.0, 1600.0] {
            let textures = Textures::default();
            let mut session = Session::new();
            session.execute("file.new", &json!({})).unwrap();
            let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
            let mut w =
                egui_kittest::Harness::builder().with_size([width, 700.0]).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
                    app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
                });
            w.rest();
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            for (master, x, y) in [("process", 2.0, 8.0), ("decision", 2.0, 6.0), ("process", 2.0, 4.0)] {
                let _ = w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y}));
            }
            let _ = w.state_mut().execute("connector.add", &json!({"from": {"id": 1}, "to": {"id": 2}, "page": 1}));
            let _ = w.state_mut().execute("connector.add", &json!({"from": {"id": 2}, "to": {"id": 3}, "page": 1}));
            run_command(&mut w, "window.tab", json!({"tab": "Design"}));
            run_command(&mut w, "view.zoom", json!({"percent": 75}));
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{}-{name}.png", width as u32)), paint(w, &textures));
            shot(&w, "plain");
            let part = |w: &Window| {
                if w.state().element(&format!("{BUTTON}.main")).is_some() { format!("{BUTTON}.main") } else { BUTTON.to_owned() }
            };
            if w.state().element(&format!("{BUTTON}.main")).is_none() && w.state().element(BUTTON).is_none() {
                press(&mut w, "ribbon.Design.fold.GroupHandDrawn");
                w.rest();
                shot(&w, "fold-card");
            }
            let name = part(&w);
            press(&mut w, &name);
            w.rest();
            shot(&w, "pressed");
            if w.state().element(&format!("{BUTTON}.menu")).is_some() {
                press(&mut w, &format!("{BUTTON}.menu"));
                w.rest();
                shot(&w, "menu");
            }
        }
    }
}
