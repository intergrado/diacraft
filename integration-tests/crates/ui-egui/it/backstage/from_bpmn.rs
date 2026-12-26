//! The block "From a BPMN file" of File, Info: what it says of a drawing that holds settings of other programs or technical details of a BPMN file, the button that takes them
//! out, and nothing for a drawing that holds neither.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::work;
use egui::Key;
use egui::accesskit::Role;
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, type_text};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, fast_window, fast_window_at_with, move_to, press, run_command};

/// What a setting of the tests says that nobody may read.
const SECRET: &str = "s3cret";

/// The name of the button's control.
const BUTTON: &str = "doc-properties.settings.remove";

const HEADING: &str = "From a BPMN file";
const LABEL: &str = "Remove Settings of Other Programs";
const GOES: &str = "Shapes and texts stay as they are. The other program will not find its settings again.";
const TAIL: &str = "No page shows them, and they may hold a password.";
/// The button's words when the drawing holds technical details.
const BROUGHT: &str = "Remove What the BPMN File Brought";

const ACME: &str = "http://acme.example/schema/1.0";
const TOOL: &str = "http://tool.example/x";

/// A BPMN file with `elements` tasks, each with a setting of every namespace of `namespaces`.
fn file_of(elements: usize, namespaces: &[String]) -> String {
    let settings: String = namespaces.iter().enumerate().map(|(at, uri)| format!(r#"<x{at}:a xmlns:x{at}="{uri}">{SECRET}</x{at}:a>"#)).collect();
    let tasks: String = (0..elements)
        .map(|at| format!(r#"<bpmn:task id="T{at}" name="Pay {at}"><bpmn:extensionElements>{settings}</bpmn:extensionElements></bpmn:task>"#))
        .collect();
    format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?><bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" id="D" targetNamespace="http://example.com/n">"#,
            r#"<bpmn:process id="P">{}</bpmn:process></bpmn:definitions>"#
        ),
        tasks
    )
}

/// [`file_of`] of the namespaces as they stand.
fn settings_file(elements: usize, namespaces: &[&str]) -> String {
    let namespaces: Vec<String> = namespaces.iter().map(|uri| (*uri).to_owned()).collect();
    file_of(elements, &namespaces)
}

/// The same with a technical detail on each task, a start quantity, which no shape shows.
fn detailed_file(elements: usize, namespaces: &[&str]) -> String {
    let file = settings_file(elements, namespaces).replace("<bpmn:extensionElements></bpmn:extensionElements>", "");
    file.replace("<bpmn:task ", r#"<bpmn:task startQuantity="2" "#)
}

/// The application with the BPMN file `text` open.
fn app_with(text: &str) -> DiacraftApp {
    let dir = TempDir::new("from-bpmn");
    let path = dir.file("m.bpmn");
    std::fs::write(&path, text).unwrap();
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer())
}

/// The application with the BPMN file of [`file_of`] open.
fn app_of(elements: usize, namespaces: &[&str]) -> DiacraftApp {
    app_with(&settings_file(elements, namespaces))
}

/// A window on the drawing of `app` with the Info page on view.
fn info_on(app: DiacraftApp) -> Window {
    let mut w = fast_window(app, [1280.0, 1000.0]);
    w.rest();
    info(&mut w);
    w
}

fn info_of(elements: usize, namespaces: &[&str]) -> Window {
    info_on(app_of(elements, namespaces))
}

fn info(w: &mut Window) {
    run_command(w, "window.backstage", json!({"page": "Info"}));
}

/// The words of every label and button of the window.
fn words(w: &Window) -> Vec<String> {
    let labels = w.query_all(By::new().role(Role::Label)).filter_map(|node| node.accesskit_node().value());
    let buttons = w.query_all(By::new().role(Role::Button)).filter_map(|node| node.accesskit_node().label());
    labels.chain(buttons).collect()
}

/// The sentence of the block: the one label that ends as it does.
fn sentence(w: &Window) -> Option<String> {
    words(w).into_iter().find(|words| words.ends_with(TAIL))
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// Presses the button and draws until the window settles.
fn take_out(w: &mut Window) {
    press(w, BUTTON);
    w.rest();
}

#[test]
fn the_sentence_says_how_many_elements_and_whose_the_settings_are() {
    let many: Vec<String> = (0..25).map(|at| format!("http://p{at}.example/schema")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    for (elements, namespaces, said) in [
        (1, &[ACME][..], "1 element holds settings of another program: acme.example."),
        (4, &[ACME][..], "4 elements hold settings of another program: acme.example."),
        (1, &[ACME, TOOL][..], "1 element holds settings of 2 other programs: acme.example and tool.example."),
        (4, &[ACME, TOOL, "urn:third:x"][..], "4 elements hold settings of 3 other programs: acme.example, tool.example and third."),
        (4, &many[..], "4 elements hold settings of 25 other programs: p0.example, p1.example, p2.example and 22 more."),
    ] {
        let w = info_of(elements, namespaces);
        assert_eq!(sentence(&w), Some(format!("{said} {TAIL}")), "{elements} elements, {} programs", namespaces.len());
        let said = words(&w);
        for wanted in [HEADING, GOES, LABEL] {
            assert!(said.iter().any(|words| words == wanted), "{wanted:?} is missing: {said:?}");
        }
        assert!(w.state().element(BUTTON).is_some_and(|button| button.enabled));
    }
}

#[test]
fn the_tip_gives_the_whole_namespaces_and_nothing_says_a_value() {
    let mut w = info_of(2, &[ACME, TOOL]);
    let said = sentence(&w).unwrap();
    let at = w.query_all(By::new().role(Role::Label)).find(|node| node.accesskit_node().value() == Some(said.clone())).unwrap().rect().center();
    for _ in 0..90 {
        move_to(&mut w, at);
    }
    let shown = words(&w);
    assert!(shown.iter().any(|words| *words == format!("{ACME}\n{TOOL}")), "the tip lists the namespaces: {shown:?}");
    take_out(&mut w);
    for words in shown.into_iter().chain(words(&w)).chain([format!("{:?}", w.state().session().journal())]) {
        assert!(!words.contains(SECRET), "{words}");
    }
}

#[test]
fn one_click_takes_the_settings_out_says_so_and_one_undo_brings_the_block_back() {
    let mut w = info_of(4, &[ACME]);
    let before = sentence(&w);
    let count = steps(&w);
    take_out(&mut w);
    assert_eq!(steps(&w), count + 1, "one step");
    let taken = "Taken out of 4 elements. Undo brings them back.";
    assert!(words(&w).iter().any(|words| words == taken), "{:?}", words(&w));
    assert_eq!((sentence(&w), w.state().element(BUTTON).is_some()), (None, false));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(sentence(&w), before, "the block is back");
    assert!(w.state().element(BUTTON).is_some());
    assert!(!words(&w).iter().any(|words| words == taken));
}

#[test]
fn details_alone_and_both_are_said_and_one_click_takes_them_out() {
    let details = "4 elements hold technical details, such as the date of a timer, a message or the mark that a process can be run.";
    for (namespaces, takes, taken) in [
        (&[][..], "technical details (4 elements)", "details of 4 elements"),
        (&[ACME][..], "settings of other programs (4 elements), technical details (4 elements)", "settings of 4 elements, details of 4 elements"),
    ] {
        let mut w = info_on(app_with(&detailed_file(4, namespaces)));
        let line = format!("Takes out: {takes}. Shapes and texts stay as they are. A BPMN file saved afterwards no longer holds them.");
        let said = words(&w);
        for wanted in [HEADING, BROUGHT, details, line.as_str()] {
            assert!(said.iter().any(|words| words == wanted), "{wanted:?} is missing: {said:?}");
        }
        assert!(!said.iter().any(|words| words == LABEL || words == GOES), "{said:?}");
        let settings = sentence(&w);
        assert_eq!(settings.is_some(), !namespaces.is_empty());
        let described: Vec<String> = settings.into_iter().chain([details.to_owned()]).collect();
        assert_eq!(w.get_by_label(BROUGHT).accesskit_node().description(), Some(described.join(" ")));
        let count = steps(&w);
        take_out(&mut w);
        assert_eq!(steps(&w), count + 1, "one step");
        let told = format!("Taken out: {taken}. Undo brings them back.");
        assert!(words(&w).contains(&told), "{:?}", words(&w));
        assert!(w.state().element(BUTTON).is_none());
        run_command(&mut w, "edit.undo", json!({}));
        assert!(words(&w).iter().any(|words| words == details), "the block is back");
    }
}

#[test]
fn one_element_with_details_is_said_in_the_singular() {
    let w = info_on(app_with(&detailed_file(1, &[])));
    let said = words(&w);
    let details = "1 element holds technical details, such as the date of a timer, a message or the mark that a process can be run.";
    assert!(said.iter().any(|words| words == details), "{said:?}");
}

#[test]
fn what_was_taken_out_is_not_said_again_after_the_page_was_left() {
    let mut w = info_of(1, &[ACME]);
    take_out(&mut w);
    assert!(words(&w).iter().any(|words| words == "Taken out of 1 element. Undo brings them back."));
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    info(&mut w);
    let said = words(&w);
    assert!(!said.iter().any(|words| words.starts_with("Taken out") || words == HEADING), "{said:?}");
}

#[test]
fn a_title_typed_and_not_sent_is_a_step_of_its_own_before_the_removal() {
    let mut w = info_of(1, &[ACME]);
    let count = steps(&w);
    press(&mut w, "doc-properties.title");
    type_text(&mut w, "Pay run");
    assert_eq!(steps(&w), count, "the title is not sent yet");
    take_out(&mut w);
    assert_eq!(steps(&w), count + 2);
    run_command(&mut w, "edit.undo", json!({}));
    let title = w.state().session().document().unwrap().title.clone();
    assert!(title.contains("Pay run"), "one undo brings the settings back and leaves the title: {title:?}");
    assert!(sentence(&w).is_some());
}

#[test]
fn a_drawing_without_settings_has_the_page_it_had() {
    let mut blank = edit_window([1280.0, 1000.0]);
    info(&mut blank);
    let said = words(&blank);
    assert!(!said.iter().any(|words| words == HEADING || words == LABEL || words == GOES || words.ends_with(TAIL)), "{said:?}");
    assert!(blank.state().element(BUTTON).is_none());
    // The same drawing with its settings and without them: the block is the whole difference.
    let mut w = info_of(1, &[ACME]);
    let block = [HEADING.to_owned(), LABEL.to_owned(), GOES.to_owned(), sentence(&w).unwrap()];
    let mut with = words(&w);
    with.retain(|words| !block.contains(words));
    take_out(&mut w);
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    info(&mut w);
    assert_eq!(of_the_page(words(&w)), of_the_page(with));
}

/// `said` without the words of the title bar that tell of the step that took the settings out: the title with its star, and Undo with the step's name.
fn of_the_page(mut said: Vec<String>) -> Vec<String> {
    said.retain(|words| !words.ends_with(" - DiaCraft") && words != "Undo" && *words != format!("Undo {LABEL}"));
    said
}

#[test]
fn the_engine_is_asked_once_for_a_revision_and_not_in_each_frame() {
    work::reset();
    let mut w = info_of(2, &[ACME]);
    for _ in 0..30 {
        w.step();
    }
    assert_eq!(work::work().info_inspects, 1);
    run_command(&mut w, "document.set_properties", json!({"title": "Pay run"}));
    for _ in 0..30 {
        w.step();
    }
    assert_eq!(work::work().info_inspects, 2, "the drawing changed");
}

/// Whether the control whose name is `name` has the keyboard.
fn focused(w: &Window, name: &'static str) -> bool {
    w.get_by_label(name).accesskit_node().is_focused()
}

#[test]
fn tab_reaches_the_button_after_the_custom_properties_and_reads_the_sentence_as_its_description() {
    let mut w = info_of(2, &[ACME]);
    let said = sentence(&w).unwrap();
    let reached = (0..80).any(|_| {
        w.key_press(Key::Tab);
        w.step();
        focused(&w, "Custom Properties...")
    });
    assert!(reached, "Tab reaches the button of the custom properties");
    w.key_press(Key::Tab);
    w.step();
    assert!(focused(&w, LABEL), "the next Tab reaches the button of the settings");
    assert_eq!(w.get_by_label(LABEL).accesskit_node().description(), Some(said));
}

/// At 360 points the words wrap and the button stays whole inside the page, in both looks, with settings alone and with details too. With `FROM_BPMN_SHOTS` set to a folder the frames are painted
/// there for a person to look at.
#[test]
fn a_narrow_page_keeps_the_button_whole_in_both_looks() {
    let shots = std::env::var_os("FROM_BPMN_SHOTS").map(std::path::PathBuf::from);
    let files = [("settings", settings_file(4, &[ACME])), ("both", detailed_file(4, &[ACME]))];
    for ((name, file), width) in files.iter().flat_map(|file| [360.0_f32, 1280.0].map(|width| (file, width))) {
        for theme in ["light", "dark"] {
            let textures = Textures::default();
            let mut w = fast_window_at_with(app_with(file), [width, 1000.0], 1.0, textures.clone());
            w.rest();
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            info(&mut w);
            let button = w.state().element(BUTTON).expect("the button is drawn").rect;
            // The page's body begins past the rail and its margin, and ends before the margin at the right.
            assert!(button.left() >= 124.0 && button.right() <= width - 24.0, "{width} {theme}: {button:?}");
            assert!(button.bottom() <= 1000.0, "{width} {theme}: {button:?}");
            if let Some(dir) = &shots {
                std::fs::create_dir_all(dir).unwrap();
                save_png(&dir.join(format!("from-bpmn-{name}-{theme}-{width}.png")), paint(&w, &textures));
            }
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}

/// A tip, a name of a control and the state a program reads say nothing of a value.
#[test]
fn the_controls_of_the_page_say_no_value() {
    let w = info_of(3, &[ACME]);
    let names: Vec<String> = w.state().elements().iter().map(|element| element.name.clone()).collect();
    assert!(names.iter().any(|name| name == BUTTON), "{names:?}");
    let state: Value = json!(names);
    assert!(!state.to_string().contains(SECRET), "{state}");
}
