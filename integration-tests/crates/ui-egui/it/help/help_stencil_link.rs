//! A press on a link to a stencil in a Help topic: the built-in stencil opens in the Shapes window, which comes into view, and Help stays where
//! it was. Driven frame by frame; the browser version's files come from a host of the test's own.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::stencil::store::Why;
use diacraft_ui_egui::{AssetHost, DiacraftApp, Fetch, StencilFetch};
use egui::accesskit::Role;
use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{edit_window, key};
use crate::help::help_pane::{Fake, click_on, drawn, help, home, open, packed, rect_of, revision, served, topic};
use crate::host::stencil_fetch::{self, file, has_tile, in_the_browser};
use crate::support::{Rest, Window, run_command, window};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// The first link opens Valves 1, the second Arrows.
const LINKS: &str = "Open [Pipes and Valves - Valves 1](stencil:valves-1) or [Arrow Shapes](stencil:arrows).\n";

const VALVES: &str = "Pipes and Valves - Valves 1";

/// A link to a stencil that is a file of its own: opening it in the browser waits for the file. A stencil that is built in opens at once, and only its tiles wait.
const FILE_LINK: &str = "Open [Flowers](stencil:crops-flowers).\n";

const FLOWERS: &str = "crops-flowers";

fn links(body: &str) -> Fetch {
    packed(&[home(), topic("links", "Links", "", body)])
}

/// The window with the help of [`links`] open on its topic.
fn with_links(body: &str) -> Window {
    let fake = Fake::serving(links(body));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"topic": "links"}));
    w
}

fn on_view(w: &mut Window) -> Option<String> {
    w.state_mut().current_stencil()
}

fn listed(w: &mut Window) -> Vec<String> {
    w.state_mut().stencil_list().iter().map(|s| s.id.clone()).collect()
}

fn collapsed(w: &Window) -> bool {
    w.state().window_state()["shapesCollapsed"] == json!(true)
}

/// The title row of the stencil is inside the part of the pane that shows the titles.
fn title_on_view(w: &Window, name: &str) -> bool {
    let row = format!("shapes.stencil.{name}");
    drawn(w, &row) && drawn(w, "shapes.titles") && rect_of(w, "shapes.titles").contains(rect_of(w, &row).center())
}

/// The accessible name of the control that has the keyboard.
fn focused(w: &Window) -> Option<String> {
    w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label())
}

/// Moves the keyboard to the link `words`.
fn focus_link(w: &mut Window, words: &str) {
    w.get_by_role_and_label(Role::Link, words).focus();
    w.rest();
}

// ------------------------------------------------------------------------------------------------ a press

#[test]
fn a_press_opens_the_stencil_and_help_keeps_its_topic_and_its_place() {
    let filler = "Text.\n\n".repeat(60);
    let body = format!("{filler}## Mid {{#mid}}\n\n{LINKS}\n{filler}");
    let fake = Fake::serving(links(&body));
    let mut w = served(&fake, |app| app);
    open(&mut w, json!({"topic": "links", "anchor": "mid"}));
    let at: Rect = rect_of(&w, "help.link.0");
    assert!(!listed(&mut w).contains(&"valves-1".to_owned()), "not open yet");
    let before = revision(&w);
    click_on(&mut w, "help.link.0");
    assert_eq!(on_view(&mut w).as_deref(), Some("valves-1"));
    assert!(title_on_view(&w, VALVES), "its title is on view");
    assert_eq!(help(&w)["topic"].as_str(), Some("links"));
    assert_eq!(rect_of(&w, "help.link.0"), at, "the pane has not scrolled");
    assert_eq!(revision(&w), before, "the drawing is as it was");
    assert_eq!(w.state().notice(), None);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_second_press_opens_nothing_twice_and_brings_the_stencil_to_the_front() {
    let mut w = with_links(LINKS);
    let first = on_view(&mut w).expect("a stencil is on view");
    click_on(&mut w, "help.link.0");
    let once = listed(&mut w);
    run_command(&mut w, "window.stencil", json!({ "stencil": first }));
    assert_eq!(on_view(&mut w).as_deref(), Some(first.as_str()));
    click_on(&mut w, "help.link.0");
    assert_eq!(on_view(&mut w).as_deref(), Some("valves-1"), "it comes to the front");
    assert_eq!(listed(&mut w), once, "nothing was opened again");
    assert_eq!(listed(&mut w).iter().filter(|id| *id == "valves-1").count(), 1);
}

#[test]
fn a_shapes_window_that_was_minimised_comes_into_view() {
    let mut w = with_links(LINKS);
    run_command(&mut w, "window.shapes", json!({"shown": false}));
    assert!(collapsed(&w) && !drawn(&w, "shapes.titles"));
    click_on(&mut w, "help.link.0");
    assert!(!collapsed(&w), "the Shapes window is back");
    assert!(title_on_view(&w, VALVES));
}

#[test]
fn enter_and_space_press_it_and_a_screen_reader_hears_a_link_with_the_topics_text() {
    for pressed in [Key::Enter, Key::Space] {
        let mut w = with_links(LINKS);
        focus_link(&mut w, VALVES);
        key(&mut w, pressed, Modifiers::NONE);
        assert_eq!(on_view(&mut w).as_deref(), Some("valves-1"), "{pressed:?}");
        assert_eq!(focused(&w).as_deref(), Some(VALVES), "the keyboard stays in Help after {pressed:?}");
    }
}

#[test]
fn the_link_says_what_it_does() {
    let w = with_links(LINKS);
    let said = w.get_by_role_and_label(Role::Link, VALVES).accesskit_node().description().unwrap_or_default().to_string();
    assert_eq!(said, "Open this stencil in the Shapes window");
}

#[test]
fn a_stencil_this_build_does_not_know_is_text_and_no_link() {
    let mut w = with_links("[Later](stencil:from-a-later-release) and [Valves](stencil:valves-1).\n");
    assert!(drawn(&w, "help.link.0") && !drawn(&w, "help.link.1"), "one link");
    w.get_by_label_contains("Later");
    click_on(&mut w, "help.link.0");
    assert_eq!(on_view(&mut w).as_deref(), Some("valves-1"), "the link there is is the other one");
}

#[test]
fn the_shapes_window_topic_opens_valves_1() {
    let mut w = edit_window(SIZE);
    open(&mut w, json!({"topic": "shapes-window"}));
    focus_link(&mut w, "Open Pipes and Valves - Valves 1");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(on_view(&mut w).as_deref(), Some("valves-1"));
}

// ------------------------------------------------------------------------------------------------ no drawing

#[test]
fn with_no_drawing_open_the_window_says_why_and_opens_nothing() {
    let fake = Fake::serving(links(LINKS));
    let host: Arc<dyn AssetHost> = fake.clone();
    let mut w = window(DiacraftApp::new(Session::new(), None).with_asset_host(host), SIZE);
    w.rest();
    run_command(&mut w, "window.shapes", json!({"shown": false}));
    open(&mut w, json!({"topic": "links"}));
    click_on(&mut w, "help.link.0");
    assert_eq!(w.state().notice(), Some("No document open."));
    assert!(collapsed(&w), "nothing moved");
    assert!(!listed(&mut w).contains(&"valves-1".to_owned()));
}

// ------------------------------------------------------------------------------------------------ the browser version

/// The browser's page with a blank drawing: the stencil files come through `stencils`, the help through `fake`.
fn browser(stencils: &Arc<stencil_fetch::Fake>, fake: &Arc<Fake>) -> Window {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let host: Arc<dyn AssetHost> = fake.clone();
    window(DiacraftApp::new(session, None).with_stencil_host(stencils.clone()).with_asset_host(host), SIZE)
}

#[test]
fn a_stencil_whose_file_has_not_come_says_it_is_loading_and_opens_when_it_is_here() {
    in_the_browser(|| {
        let stencils = Arc::new(stencil_fetch::Fake::default());
        let fake = Fake::serving(links(FILE_LINK));
        let mut w = browser(&stencils, &fake);
        open(&mut w, json!({"topic": "links"}));
        click_on(&mut w, "help.link.0");
        assert_eq!(w.state().notice(), Some("Loading Flowers…"));
        assert!(w.state().element("shapes.loading").is_some(), "the gallery says it is loading");
        assert_eq!(on_view(&mut w).as_deref(), Some(FLOWERS), "listed at once by its title");
        // A second press while it is on its way asks for nothing more.
        click_on(&mut w, "help.link.0");
        for _ in 0..3 {
            w.step();
        }
        assert_eq!(stencils.wanted(FLOWERS), 1);
        stencils.answer(FLOWERS, file(FLOWERS));
        w.rest();
        assert!(has_tile(&w) && w.state().element("shapes.loading").is_none(), "its tiles are there");
        assert_eq!(on_view(&mut w).as_deref(), Some(FLOWERS));
        assert_eq!(w.state().notice(), None);
        assert_eq!(help(&w)["topic"].as_str(), Some("links"));
    });
}

#[test]
fn a_file_that_could_not_be_had_is_told() {
    in_the_browser(|| {
        let stencils = Arc::new(stencil_fetch::Fake::default());
        let fake = Fake::serving(links(FILE_LINK));
        let mut w = browser(&stencils, &fake);
        open(&mut w, json!({"topic": "links"}));
        click_on(&mut w, "help.link.0");
        stencils.answer(FLOWERS, StencilFetch::Failed(Why::Server(404)));
        w.rest();
        let said = w.state().notice().unwrap_or_default().to_owned();
        assert!(said.contains("404"), "{said}");
        assert!(w.state().element("shapes.failed").is_some(), "and the Shapes window says so");
        assert_eq!(help(&w)["topic"].as_str(), Some("links"));
    });
}
