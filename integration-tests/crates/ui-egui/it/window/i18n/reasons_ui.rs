//! Reasons and notes in the language of the window: why a command was refused, what an open or a save tells, and why a button is greyed, each with its names as they are.
//! What a program is answered stays English.
//!
//! The catalog is one of the test's own, which holds the few texts a test meets (nextest runs each test in a process of its own).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::across::{Carried, Target, words};
use diacraft_i18n::{Catalogs, install};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, Pos2, Shape};
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_with, edit_window, edit_window_with, key, type_text};
use crate::files::drawio_window::flow;
use crate::files::fixture;
use crate::files::save_note::vsdx_with_shape_data;
use crate::files::saving::{ctrl, ctrl_shift};
use crate::support::{Rest, TempDir, Window, call, controlled, fast_window, move_to, press, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

const GERMAN: &str = "@msg\t`{name}` is protected by GUARD and cannot be changed by a drag\t`{name}` ist mit GUARD geschützt\n\
    @msg\ta cell of the shape is protected by GUARD and cannot be changed by a drag\teine Zelle des Shapes ist mit GUARD geschützt\n\
    @msg\tthe page already has a layer named \"{name}\"\tauf der Seite gibt es schon ein Layer „{name}“\n\
    @msg\tnothing to undo\tnichts rückgängig zu machen\n\
    @msg\tno document open\tkeine Zeichnung ist offen\n\
    @msg\t{name} was opened as a new drawing. Save asks before it replaces {file}.\tNeue Zeichnung aus {name}. Speichern fragt, bevor es {file} ersetzt.\n";

/// The rows of three classes of a draw.io file's card and its first sentence, in German.
const GERMAN_CARD: &str = "@msg\t{name} was opened as a new drawing. Save asks before it replaces {name}.\tNeue Zeichnung aus {name}. Speichern fragt, bevor es {name} ersetzt.\n\
    @msgplural\t{n} connector end named no shape that the page holds and is left free|{n} connector ends named no shape that the page holds and are left free\t{n} Verbinderende bleibt frei|{n} Verbinderenden bleiben frei\n\
    @msgplural\t{n} cell named a parent that the page does not have and was moved to the first layer|{n} cells named a parent that the page does not have and were moved to the first layer\t{n} Zelle kam in den ersten Layer|{n} Zellen kamen in den ersten Layer\n\
    @msgplural\t{n} element of the file that DiaCraft does not know was skipped|{n} elements of the file that DiaCraft does not know were skipped\t{n} unbekanntes Element ausgelassen|{n} unbekannte Elemente ausgelassen\n";

/// Holds the texts of `catalog` as the only German ones.
fn with_german(catalog: &str) {
    let catalogs = install(Catalogs::from_owned("de", catalog));
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
}

/// Shows the window in German.
fn german(w: &mut Window) {
    run_command(w, "window.displayLanguage", json!({"code": "de"}));
    w.rest();
}

/// Every text the last frame painted.
fn painted(w: &Window) -> Vec<String> {
    fn open(shape: &Shape, into: &mut Vec<String>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| open(s, into)),
            Shape::Text(t) => into.push(t.galley.text().to_owned()),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        open(&clipped.shape, &mut found);
    }
    found
}

/// The pointer comes to rest on the control `name` from the page, long enough for a tip.
fn rest_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    move_to(w, Pos2::new(SIZE[0] / 2.0, SIZE[1] / 2.0 + 150.0));
    for _ in 0..3 {
        w.step();
    }
    move_to(w, at);
    for _ in 0..120 {
        w.step();
    }
}

#[test]
fn a_refused_command_is_said_in_the_status_bar_in_the_language_of_the_window() {
    with_german(GERMAN);
    let mut w = edit_window(SIZE);
    run_command(&mut w, "page.size", json!({"page": 1, "width": 8, "height": 6}));
    run_command(&mut w, "view.fitPage", json!({}));
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 3.0})).unwrap();
    run_command(&mut w, "sheet.set_cell", json!({"id": dropped["id"], "page": 1, "cell": "PinX", "formula": "GUARD(4)"}));
    german(&mut w);
    // The left edge of the page dragged an inch inwards would carry the shape, which the GUARD on its pin forbids.
    drag_with(&mut w, (0.0, 1.0), (1.0, 1.0), Modifiers::COMMAND);
    let said = w.state().notice().expect("the status bar says why").to_owned();
    assert!(said.ends_with("ist mit GUARD geschützt."), "{said}");
    assert!(!said.contains("protected"), "{said}");
}

#[test]
fn the_error_of_a_dialog_is_translated_and_the_name_in_it_stays() {
    with_german(GERMAN);
    let mut w = edit_window(SIZE);
    run_command(&mut w, "layer.add", json!({"name": "Pump room"}));
    german(&mut w);
    run_command(&mut w, "window.layerProperties", json!({}));
    press(&mut w, "layers.new");
    w.rest();
    type_text(&mut w, "Pump room");
    press(&mut w, "new_layer.ok");
    w.rest();
    assert_eq!(w.state().layers_dialog_error(), Some("auf der Seite gibt es schon ein Layer „Pump room“"));
}

#[test]
fn the_tip_of_a_greyed_button_says_why_in_the_language_of_the_window() {
    with_german(GERMAN);
    let mut w = edit_window(SIZE);
    german(&mut w);
    rest_on(&mut w, "qat.Undo");
    let texts = painted(&w);
    assert!(texts.iter().any(|t| t == "Nichts rückgängig zu machen"), "{texts:?}");
    assert_eq!(w.state().command_enabled("edit.undo"), Err("nothing to undo".to_owned()), "a program reads it in English");
}

#[test]
fn the_card_of_an_opened_file_is_translated_and_the_file_keeps_its_name() {
    with_german(GERMAN);
    let dir = TempDir::new("reasons-open");
    let path = fixture::write(dir.path(), "Pump plan.drawio", &flow());
    let mut w = edit_window_with(SIZE, |app| app.with_file_picker(Arc::new(move || Some(path.clone()))));
    german(&mut w);
    key(&mut w, Key::F12, ctrl());
    w.rest();
    let card = w.state().import_note().map(<[String]>::to_vec).unwrap_or_default();
    let first = card.first().unwrap_or_else(|| panic!("the open says something: {:?}", w.state().open_error()));
    assert!(first.starts_with("Neue Zeichnung aus Pump plan") && first.contains("Speichern fragt"), "{card:?}");
}

/// What the engine says a save of the drawing at `source` as `target` carries: the English of the card.
fn said_of_a_save(source: &Path, target: &Path) -> Vec<String> {
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": source.to_str().unwrap()})).unwrap();
    let saved: Value = session.execute("file.save_as", &json!({"path": target.to_str().unwrap()})).unwrap();
    words(Target::Odg, &Carried::from_json(&saved["carried"]).expect("a save says what it carries"))
}

#[test]
fn the_card_of_a_save_is_translated_sentence_by_sentence() {
    let dir = TempDir::new("reasons-save");
    let source = fixture::write(dir.path(), "data.vsdx", &vsdx_with_shape_data());
    let english = said_of_a_save(&source, &dir.file("oracle.odg"));
    assert!(!english.is_empty(), "the save leaves something out");
    let rows: String = english.iter().enumerate().map(|(n, said)| format!("@msg\t{}\tSatz {n}.\n", said.replace('\\', "\\\\"))).collect();
    with_german(&rows);
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": source.to_str().unwrap()})).unwrap();
    let to: PathBuf = dir.file("out.odg");
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_save_picker(Arc::new(move |_| Some(to.clone())));
    let mut w = fast_window(app, SIZE);
    w.rest();
    german(&mut w);
    key(&mut w, Key::S, ctrl_shift());
    w.rest();
    let expected: Vec<String> = (0..english.len()).map(|n| format!("Satz {n}.")).collect();
    assert_eq!(w.state().save_note(), Some(expected.as_slice()), "{english:?}");
}

/// The control channel of a German window answers as that of an English one: the reason a command is off, and the refusal of one that ran.
#[test]
fn a_program_that_drives_a_german_window_is_answered_in_english() {
    with_german(GERMAN);
    let (mut w, tx) = controlled();
    german(&mut w);
    let list = call(&mut w, &tx, "engine.commands", json!({})).unwrap();
    let inspect = list.as_array().unwrap().iter().find(|c| c["id"] == "document.inspect").cloned().unwrap();
    assert_eq!(inspect["disabled_reason"], "no document open");
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new"})).unwrap();
    let add = json!({"command": "layer.add", "params": {"name": "Pump room"}});
    call(&mut w, &tx, "engine.execute", add.clone()).unwrap();
    let refused = call(&mut w, &tx, "engine.execute", add).unwrap_err();
    assert!(refused.contains("the page already has a layer named \"Pump room\""), "{refused}");
}

/// A reason inside a reason is looked up too: a master that cannot be used says why in the language of the window, and its name stays.
#[test]
fn a_reason_inside_a_reason_is_looked_up() {
    with_german(
        "@msg\tmaster `{named}` cannot be used: {why}\tDas Master-Shape `{named}` ist nicht zu brauchen: {why}\n@msg\tshape {id} went away\tShape {id} ist weg\n",
    );
    let mut w = edit_window(SIZE);
    german(&mut w);
    let said = diacraft_i18n::reason("master `Pipe` cannot be used: shape 4 went away");
    assert_eq!(said, "Das Master-Shape `Pipe` ist nicht zu brauchen: Shape 4 ist weg");
}

/// A diagram whose card says three things: an end that names no shape, a cell whose parent is not there and an element DiaCraft does not know.
fn three_things() -> Vec<u8> {
    let cells = [
        "<mxCell id=\"a\" value=\"\" style=\"\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"40\" y=\"40\" width=\"80\" height=\"40\" as=\"geometry\"/></mxCell>",
        "<mxCell id=\"x\" value=\"\" style=\"\" edge=\"1\" parent=\"1\" source=\"nobody\" target=\"a\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>",
        "<mxCell id=\"y\" value=\"\" style=\"\" vertex=\"1\" parent=\"missing\"><mxGeometry x=\"10\" y=\"10\" width=\"20\" height=\"20\" as=\"geometry\"/></mxCell>",
        // An element beside the cell of a wrapper: one that stands among the cells is a cell itself.
        "<object id=\"z\" label=\"\"><mxCell style=\"\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"160\" y=\"40\" width=\"20\" height=\"20\" as=\"geometry\"/></mxCell><mystery/></object>",
    ]
    .concat();
    diacraft_testkit::mxfile::mxfile(&[diacraft_testkit::mxfile::plain_page("Page-1", &cells)]).into_bytes()
}

#[test]
fn every_sentence_of_the_card_of_a_drawio_file_with_three_classes_is_said_in_german() {
    with_german(GERMAN_CARD);
    let dir = TempDir::new("reasons-three");
    let path = fixture::write(dir.path(), "Pump plan.drawio", &three_things());
    let mut w = edit_window_with(SIZE, |app| app.with_file_picker(Arc::new(move || Some(path.clone()))));
    german(&mut w);
    key(&mut w, Key::F12, ctrl());
    w.rest();
    let card = w.state().import_note().map(<[String]>::to_vec).unwrap_or_default();
    assert_eq!(card.len(), 4, "{card:?} {:?}", w.state().open_error());
    assert_eq!(card[0], "Neue Zeichnung aus Pump plan.drawio. Speichern fragt, bevor es Pump plan.drawio ersetzt.");
    for said in ["1 Verbinderende bleibt frei.", "1 Zelle kam in den ersten Layer.", "1 unbekanntes Element ausgelassen."] {
        assert!(card.iter().any(|part| part == said), "{said} not in {card:?}");
    }
}
