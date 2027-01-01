//! The names of the steps of arranging, pages and the other tabs, with the ribbon's buttons pressed, the dialogs filled in and the keys of the
//! page tabs pressed, as a person would.

use egui::Key;
use serde_json::json;

use crate::edit::text::editing::{edit_window, key, shape_ids};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, press, run_command};

fn last(w: &Window) -> String {
    w.state().session().history().and_then(|h| h.next_undo_label()).unwrap_or_default().to_owned()
}

/// Presses the control `name` and lets the window come to rest.
fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn drop_at(w: &mut Window, x: f64, y: f64) -> u32 {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}));
    *shape_ids(w).last().unwrap()
}

/// Two rectangles out of line with each other, selected.
fn two_rectangles() -> (Window, u32, u32) {
    let mut w = edit_window([1600.0, 900.0]);
    let (a, b) = (drop_at(&mut w, 3.0, 6.0), drop_at(&mut w, 6.0, 4.0));
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    (w, a, b)
}

#[test]
fn align_and_auto_align_and_space_name_what_they_did() {
    let (mut w, a, b) = two_rectangles();
    hit(&mut w, "ribbon.Home.AlignGallery");
    hit(&mut w, "menu.AlignShapesRight");
    assert_eq!(last(&w), "Align Right");
    // Auto Align & Space lines up shapes that a connector joins.
    run_command(&mut w, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    hit(&mut w, "ribbon.Home.PositionMenu");
    hit(&mut w, "menu.AutoAlignAndSpace");
    assert_eq!(last(&w), "Auto Align and Space");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn protection_s_ok_and_the_callout_and_picture_of_insert_take_their_names() {
    let (mut w, a, _) = two_rectangles();
    run_command(&mut w, "edit.select", json!({"ids": [a]}));
    run_command(&mut w, "window.protection", json!({}));
    press(&mut w, "protection.box.width");
    press(&mut w, "protection.ok");
    w.rest();
    assert_eq!(last(&w), "Protection Properties");
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    hit(&mut w, "ribbon.Insert.CalloutGallery");
    hit(&mut w, "menu.callout.speech_box");
    assert_eq!(last(&w), "Drop Callout");
    let path = std::env::temp_dir().join(format!("diacraft-ui-undo-names-{}.svg", std::process::id()));
    std::fs::write(&path, "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"96\" height=\"96\"><rect width=\"96\" height=\"96\"/></svg>").unwrap();
    run_command(&mut w, "window.insertPicture", json!({"path": path.to_str().unwrap()}));
    std::fs::remove_file(&path).unwrap();
    assert_eq!(last(&w), "Insert");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn page_down_and_page_up_name_next_page_and_previous_page_and_a_tab_go_to_page() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    let steps = |w: &Window| w.state().session().history().map_or(0, |h| h.undo_len());
    let first = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    run_command(&mut w, "page.select", json!({"id": first}));
    let before = steps(&w);
    key(&mut w, Key::PageDown, ctrl());
    assert_eq!((last(&w).as_str(), steps(&w)), ("Next Page", before + 1));
    assert_ne!(w.state_mut().current_page(), Some(first), "the next tab");
    // No page follows the last: nothing turns and no step is made.
    key(&mut w, Key::PageDown, ctrl());
    assert_eq!(steps(&w), before + 1, "no wrap");
    key(&mut w, Key::PageUp, ctrl());
    assert_eq!((last(&w).as_str(), steps(&w)), ("Previous Page", before + 2));
    assert_eq!(w.state_mut().current_page(), Some(first));
    key(&mut w, Key::PageUp, ctrl());
    assert_eq!(steps(&w), before + 2, "no wrap before the first");
    // The tab of the second page is Go To Page, as before.
    let second = w.state().session().document().unwrap().pages.get(1).unwrap().id;
    press(&mut w, &format!("page-tab.{second}"));
    w.rest();
    assert_eq!(last(&w), "Go To Page");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn orientation_and_the_page_setup_dialog_take_their_names() {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    hit(&mut w, "ribbon.Design.PageOrientation");
    hit(&mut w, "menu.PageOrientationPortrait");
    assert_eq!(last(&w), "Page Orientation");
    // One thing changed in the dialog, which is one command: the step is still the dialog's.
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Properties"}));
    hit(&mut w, "pagesetup.units");
    hit(&mut w, "pagesetup.units.Points");
    hit(&mut w, "pagesetup.ok");
    assert_eq!(last(&w), "Page Setup");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn replace_all_with_two_matches_is_replace() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_at(&mut w, 4.0, 5.0);
    run_command(&mut w, "shape.set_text", json!({"id": a, "text": "one one"}));
    run_command(&mut w, "window.find", json!({"mode": "replace", "what": "one", "with": "two"}));
    hit(&mut w, "find.replace_all");
    assert_eq!(last(&w), "Replace");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the pictures a person looks at --------------------------------------------------------------------------------------------------------------------------------------------------------

/// Pictures of the list beside Undo with the names of steps, in each theme, written to the folder `UNDO_NAMES_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the list beside Undo to UNDO_NAMES_DUMP, for a person to look at"]
fn a_look_at_the_names_in_the_list_beside_undo() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("UNDO_NAMES_DUMP").expect("UNDO_NAMES_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, 720.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let (a, b) = (drop_at(&mut w, 3.0, 5.0), drop_at(&mut w, 6.0, 5.0));
        run_command(&mut w, "shape.resize", json!({"id": a, "x": 2.0, "y": 4.0, "width": 2.0, "height": 1.0}));
        run_command(&mut w, "shape.move", json!({"ids": [a, b], "dx": 0.5, "dy": 0.0}));
        run_command(&mut w, "shape.rotate", json!({"ids": [a], "by": 30}));
        run_command(&mut w, "shape.format", json!({"ids": [a], "fill": "#3c78d8"}));
        run_command(&mut w, "shape.format", json!({"ids": [a], "weight": 3}));
        run_command(&mut w, "shape.align", json!({"ids": [a, b], "how": "top"}));
        run_command(&mut w, "page.orientation", json!({"page": 1, "orientation": "portrait"}));
        hit(&mut w, "qat.Undo.list");
        save_png(&dir.join(format!("{theme}-undo-list.png")), paint(&w, &textures));
    }
}
