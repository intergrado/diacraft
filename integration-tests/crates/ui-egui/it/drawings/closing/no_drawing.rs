//! The window after its last drawing was closed: Home with no drawing, every part of the window with nothing of the drawing that is gone, and New as from a start.

use super::*;

/// The sizes the window is looked at in: narrow and wide.
const SIZES: [[f32; 2]; 2] = [[480.0, 800.0], [1280.0, 900.0]];

/// The panes that are open when the drawing is closed.
const PANES: [&str; 6] = ["size_position", "format_shape", "comments", "shape_data", "drawing_explorer", "pan_zoom"];

/// A window of `size` whose drawing, with a page and a shape of names of their own and every pane open, was closed.
fn closed_window(size: [f32; 2]) -> Window {
    let mut w = crate::edit::text::editing::edit_window_with(size, |app| app);
    change(&mut w, 1);
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Gone page"}));
    for pane in PANES {
        run_command(&mut w, "window.pane", json!({"pane": pane, "shown": true}));
    }
    run_command(&mut w, "window.closeDrawing", json!({"discard": true}));
    w
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

#[test]
fn after_the_last_drawing_the_program_shows_home_with_no_drawing() {
    let mut w = window(None, &Asked::default());
    let sent = file_close(&mut w);
    assert!(!closes(&sent), "the program stays open: {sent:?}");
    assert_eq!((shapes(&w), w.state().window_state()["backstage"].clone()), (None, json!("Home")));
    assert_eq!((w.state().window_title(), w.state().status_text()), ("DiaCraft".to_owned(), "No document open".to_owned()));
    for greyed in ["Close", "Save", "Save As", "Print", "Info"] {
        assert!(!enabled(&w, &format!("backstage.{greyed}")), "{greyed} needs a drawing");
    }
    assert!(!closes(&press_to_the_end(&mut w, "backstage.Close")) && !w.state().prompt_open(), "a press on the greyed entry does nothing");

    press(&mut w, "backstage.tile.blank");
    w.rest();
    assert_eq!((shapes(&w), w.state().window_title()), (Some(0), "Drawing2 - DiaCraft".to_owned()), "New works");
    assert!(w.state().window_state()["backstage"].is_null());
    change(&mut w, 1);
    assert_eq!(drawings(&w).len(), 1, "it took the place that was empty");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Every tab of the ribbon and every pane, narrow and wide, with no drawing open: each is drawn, and nothing in it is of the drawing that was closed.
#[test]
fn every_part_of_the_window_stands_with_no_drawing() {
    for size in SIZES {
        let mut w = closed_window(size);
        run_command(&mut w, "window.backstage", json!({"page": "close"}));
        for tab in ["Home", "Insert", "Draw", "Design", "Data", "Process", "Review", "View", "Help"] {
            run_command(&mut w, "window.tab", json!({"tab": tab}));
            let gone = w.query_all_by_label_contains("Gone page").next();
            assert!(gone.is_none(), "{tab} at {size:?} shows a page of the drawing that was closed");
        }
        assert!(w.state().element("status.switch_windows").is_none_or(|button| !button.enabled), "there is no window to switch to");
        assert_eq!(w.state().window_state()["selection"], json!([]));
        assert_eq!(w.state().ui_panics(), 0, "{size:?}");
        run_command(&mut w, "file.new", json!({}));
        assert_eq!(shapes(&w), Some(0));
    }
}

/// Pictures of the window with no drawing, on Home and with the File view left, narrow and wide, written to the folder `CLOSE_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the window with no drawing to CLOSE_SHOTS"]
fn a_look_at_the_window_with_no_drawing() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("CLOSE_SHOTS").expect("CLOSE_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for size in SIZES {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(landscape_session(), None);
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        change(&mut w, 1);
        run_command(&mut w, "window.backstage", json!({"page": "Home"}));
        press(&mut w, "backstage.Close");
        save_png(&dir.join(format!("question-{}.png", size[0])), paint(&w, &textures));
        press(&mut w, "prompt.dont_save");
        w.rest();
        save_png(&dir.join(format!("home-{}.png", size[0])), paint(&w, &textures));
        run_command(&mut w, "window.backstage", json!({"page": "close"}));
        save_png(&dir.join(format!("no-drawing-{}.png", size[0])), paint(&w, &textures));
        assert_eq!(w.state().ui_panics(), 0);
    }
}
