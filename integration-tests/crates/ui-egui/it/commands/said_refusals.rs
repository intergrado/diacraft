//! A press the engine refuses says why in the status bar, and does not pass for one that did nothing: the buttons of the panes and of the External Data window, which stay
//! on screen once the last drawing is closed and the File view is left.

use serde_json::json;

use crate::edit::text::editing::edit_window;
use crate::panes::panes::click_on;
use crate::support::{TempDir, Window, run_command};

/// A command and its parameters, run while the drawing is still open.
type Opening = (&'static str, serde_json::Value);

/// What is open, what is pressed in turn, and the command that is refused.
type Refusal<'a> = (&'a [Opening], &'a [&'a str], &'a str);

/// A window in which `open` opened what the test presses, then lost its drawing and left the File view: every command that needs a drawing is refused.
fn without_a_drawing(open: &[Opening]) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    for (id, params) in open {
        run_command(&mut w, id, params.clone());
    }
    run_command(&mut w, "window.closeDrawing", json!({"discard": true}));
    run_command(&mut w, "window.backstage", json!({"page": "close"}));
    w
}

fn shown(pane: &str) -> Opening {
    ("window.pane", json!({"pane": pane, "shown": true}))
}

fn docked_with(pane: &str, with: &str) -> Opening {
    ("window.paneDock", json!({"pane": pane, "with": with}))
}

fn external_data(dock: &str) -> Opening {
    ("window.externalData", json!({"shown": true, "dock": dock}))
}

#[test]
fn a_press_on_a_pane_that_is_refused_says_why() {
    let two = [shown("size_position"), shown("pan_zoom")];
    let tabbed = [shown("size_position"), shown("pan_zoom"), docked_with("pan_zoom", "size_position")];
    let (below, right) = ([external_data("bottom")], [external_data("right")]);
    let cases: [Refusal<'_>; 9] = [
        (&two[..1], &["pane.size_position.close"], "window.pane"),
        (&tabbed, &["pane.tab.size_position"], "window.paneTab"),
        (&two, &["pane.pan_zoom.menu", "pane.menu.share.size_position"], "window.paneDock"),
        (&two, &["pane.pan_zoom.menu", "pane.menu.up"], "window.paneMove"),
        (&two[..1], &["pane.size_position.menu", "pane.menu.float"], "window.paneFloat"),
        (&below, &["externaldata.close"], "window.externalData"),
        (&below, &["externaldata.menu", "externaldata.menu.float"], "window.paneFloat"),
        (&below, &["externaldata.menu", "externaldata.menu.right"], "window.externalData"),
        (&right, &["pane.external_data.menu", "externaldata.menu.bottom"], "window.externalData"),
    ];
    let mut silent = Vec::new();
    for (open, presses, command) in cases {
        let mut w = without_a_drawing(open);
        for name in presses {
            click_on(&mut w, name);
        }
        let said = w.state().notice().unwrap_or_default();
        if said != "No document open." {
            silent.push(format!("{presses:?} ({command}): {said:?}"));
        }
        assert_eq!(w.state().ui_panics(), 0, "{presses:?}");
    }
    assert!(silent.is_empty(), "these presses did not say why they did nothing: {silent:#?}");
}

/// The Convert to Group command says its own refusal, so the card that sends it for a shape of a stencil has nothing to add.
#[test]
fn convert_to_group_of_a_picture_that_cannot_be_converted_says_why() {
    let dir = TempDir::new("refused-convert");
    let file = dir.file("a.png");
    std::fs::write(&file, diacraft_testkit::scenejson_media::png()).unwrap();
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.insertPicture", json!({"path": file.to_str().unwrap()}));
    click_on(&mut w, "ribbon.Home.ObjectsGroupMenu");
    click_on(&mut w, "menu.ObjectsConvertToGroup");
    assert!(w.state().element("breakmaster.ok").is_none(), "the question is for a shape of a stencil only");
    let said = w.state().notice().unwrap_or_default();
    assert!(said.contains("only SVG, EMF, WMF and StarView"), "{said:?}");
}
