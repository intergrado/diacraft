//! The menu of Link to Existing: the pages of the drawing, Browse to Other Document and Edit Link.

use std::path::PathBuf;
use std::sync::Arc;

use diacraft_ui_egui::FilePicker;
use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use super::drawing::{drawn, execute, page_named, pages, press, process_tab, process_window, rect, select, shape, undo_label};
use crate::edit::text::editing::edit_window_with;
use crate::support::{Rest, Window, elements_named, move_to, run_command};

const LINK: &str = "ribbon.Process.SubprocessLinkToExisting";
const BROWSE: &str = "menu.SubprocessBrowseToOtherDocument";
const EDIT: &str = "menu.SubprocessEditLink";

fn page(w: &mut Window, name: &str) -> u32 {
    execute(w, "page.add", json!({"name": name}));
    execute(w, "page.select", json!({"id": 1}));
    page_named(w, name)
}

/// Whether a row of the menu named `name` is ticked. (A page tab of the same name is a node too, and is not ticked.)
fn ticked(w: &Window, name: &str) -> bool {
    w.query_all_by_label(name).any(|node| node.accesskit_node().toggled() == Some(Toggled::True))
}

#[test]
fn the_menu_lists_the_foreground_pages_but_the_one_on_view_and_ticks_one() {
    let mut w = process_window();
    let id = shape(&mut w, "rectangle", (4.0, 5.0), "Pick");
    let two = page(&mut w, "Two");
    execute(&mut w, "page.add", json!({"name": "Back", "background": true}));
    execute(&mut w, "page.select", json!({"id": 1}));
    let three = page(&mut w, "Three");
    let back = page_named(&w, "Back");
    select(&mut w, &[id]);
    press(&mut w, LINK);
    assert!(w.query_by_label("Pages in This Document").is_some());
    let listed: Vec<String> = elements_named(&w, "menu.SubprocessPage.").into_iter().map(|(name, ..)| name).collect();
    assert_eq!(listed, [format!("menu.SubprocessPage.{two}"), format!("menu.SubprocessPage.{three}")]);
    assert!(!listed.contains(&format!("menu.SubprocessPage.{back}")) && !listed.contains(&"menu.SubprocessPage.1".to_owned()));
    assert!(!ticked(&w, "Two") && !ticked(&w, "Three"), "nothing is linked yet");
    press(&mut w, &format!("menu.SubprocessPage.{two}"));
    press(&mut w, LINK);
    assert!(ticked(&w, "Two"), "the page linked is ticked");
    assert!(!ticked(&w, "Three"));
}

#[test]
fn a_page_is_ticked_only_when_every_shape_selected_links_to_it() {
    let mut w = process_window();
    let a = shape(&mut w, "rectangle", (3.0, 5.0), "A");
    let b = shape(&mut w, "rectangle", (6.0, 5.0), "B");
    let two = page(&mut w, "Two");
    execute(&mut w, "process.link_subprocess", json!({"ids": [a], "to": two, "page": 1}));
    select(&mut w, &[a, b]);
    press(&mut w, LINK);
    assert!(!ticked(&w, "Two"));
    press(&mut w, &format!("menu.SubprocessPage.{two}"));
    press(&mut w, LINK);
    assert!(ticked(&w, "Two"));
}

#[test]
fn the_menu_says_no_other_page_in_a_drawing_of_one() {
    let mut w = process_window();
    let id = shape(&mut w, "rectangle", (4.0, 5.0), "Pick");
    select(&mut w, &[id]);
    press(&mut w, LINK);
    assert!(w.query_by_label("No other page").is_some());
    assert!(elements_named(&w, "menu.SubprocessPage.").is_empty());
    assert!(drawn(&w, BROWSE) && drawn(&w, EDIT));
}

#[test]
fn the_list_of_60_pages_scrolls() {
    let mut w = process_window();
    let id = shape(&mut w, "rectangle", (4.0, 5.0), "Pick");
    for n in 0..60 {
        execute(&mut w, "page.add", json!({"name": format!("Step {n}")}));
    }
    execute(&mut w, "page.select", json!({"id": 1}));
    let last = page_named(&w, "Step 59");
    let first = page_named(&w, "Step 0");
    select(&mut w, &[id]);
    press(&mut w, LINK);
    let row = format!("menu.SubprocessPage.{last}");
    let window_bottom = 900.0;
    assert!(rect(&w, &row).bottom() > window_bottom, "the list is longer than the window");
    let over = rect(&w, &format!("menu.SubprocessPage.{first}")).center();
    move_to(&mut w, over);
    w.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -5000.0),
        modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
    });
    for _ in 0..30 {
        w.step();
    }
    w.rest();
    assert!(rect(&w, &row).bottom() <= window_bottom, "and scrolls to its end: {:?}", rect(&w, &row));
}

#[test]
fn edit_link_is_grey_without_a_link_and_opens_the_hyperlinks_dialog_with_one() {
    let mut w = process_window();
    let a = shape(&mut w, "rectangle", (3.0, 5.0), "A");
    let b = shape(&mut w, "rectangle", (6.0, 5.0), "B");
    let two = page(&mut w, "Two");
    select(&mut w, &[a]);
    press(&mut w, LINK);
    assert!(!w.state().element(EDIT).unwrap().enabled, "no link yet");
    press(&mut w, &format!("menu.SubprocessPage.{two}"));
    press(&mut w, LINK);
    assert!(w.state().element(EDIT).unwrap().enabled);
    press(&mut w, EDIT);
    assert!(drawn(&w, "links.ok") || w.query_by_label("Hyperlinks").is_some(), "the dialog is open");
    execute(&mut w, "window.hyperlinks", json!({"close": true}));
    select(&mut w, &[a, b]);
    press(&mut w, LINK);
    assert!(!w.state().element(EDIT).unwrap().enabled, "grey with more than one shape");
}

#[test]
fn browse_to_other_document_adds_the_file_as_a_link() {
    let picked: FilePicker = Arc::new(|| Some(PathBuf::from("/drawings/other.vsdx")));
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_link_file_picker(picked));
    process_tab(&mut w);
    let id = shape(&mut w, "rectangle", (4.0, 5.0), "Pick");
    select(&mut w, &[id]);
    press(&mut w, LINK);
    assert!(w.state().element(BROWSE).unwrap().enabled);
    press(&mut w, BROWSE);
    for _ in 0..50 {
        w.rest();
        if !w.state().link_file_dialog_open() {
            break;
        }
    }
    w.rest();
    let links = execute(&mut w, "hyperlink.list", json!({"id": id, "page": 1}));
    assert_eq!(links["links"][0]["address"], "/drawings/other.vsdx", "{links}");
    assert_eq!(undo_label(&w), "Insert Hyperlinks");
    assert_eq!(pages(&w), ["Page-1"]);
}

#[test]
fn browse_is_grey_where_there_is_no_file_dialog() {
    let mut w = process_window();
    let id = shape(&mut w, "rectangle", (4.0, 5.0), "Pick");
    select(&mut w, &[id]);
    run_command(&mut w, "page.add", json!({}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    select(&mut w, &[id]);
    press(&mut w, LINK);
    assert!(!w.state().element(BROWSE).unwrap().enabled);
}
