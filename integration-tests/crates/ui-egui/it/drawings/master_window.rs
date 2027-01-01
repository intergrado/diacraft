//! A master of the drawing in a window of its own: its tab beside the drawing's, the way back, its name, its
//! boxes and what cannot be done with it.

mod beside_the_drawing;
mod document_stencil;
mod looked_at;
mod number_reused;
mod saving;
mod sheets;

use diacraft_engine::draw::text_view;
use egui::accesskit::Role;
use egui::{Key, PointerButton};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use super::strip::{beside, cross_rect, front, new_view, show, state, tab_ids, tab_rect};
use crate::edit::clipboard::clipboard::right_click;
use crate::edit::text::editing::{at, key, type_text};
use crate::files::saving::{ctrl, ctrl_shift};
use crate::support::{Rest, Window, call, click, controlled, drawing_window, elements_named, input, press, run_command};

pub(super) const SIZE: [f32; 2] = [1200.0, 900.0];

/// What New Window says with a master window in front.
const ONE_WINDOW: &str = "A master has only one window: choose the drawing's window first.";

/// Puts a question or a dialog on the screen of a window.
type Raise = fn(&mut Window);

/// Drops a rectangle on the first page of the drawing in front and calls its master Box. → the master's `ID`.
pub(crate) fn a_box(w: &mut Window) -> u32 {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    let master = w.state().session().document().unwrap().masters.iter().next().map(|master| master.id).expect("a master");
    run_command(w, "master.properties", json!({"master": master, "name": "Box"}));
    master
}

/// A drawing with one shape of the master Box, in a window with one view of it. → the window and the master's `ID`.
pub(super) fn with_box() -> (Window, u32) {
    let mut w = drawing_window(SIZE);
    let master = a_box(&mut w);
    (w, master)
}

pub(crate) fn edit(w: &mut Window, master: u32) {
    run_command(w, "master.edit", json!({"master": master}));
}

/// The windows of the drawing in front: each with its id, its name and the document it shows.
pub(super) fn windows(w: &Window) -> Vec<(u64, String, String)> {
    let word = |of: &Value| of.as_str().unwrap().to_owned();
    let list = state(w)["views"]["list"].as_array().unwrap().clone();
    list.iter().map(|view| (view["view"].as_u64().unwrap(), word(&view["title"]), word(&view["document"]))).collect()
}

pub(super) fn window(id: u64, title: &str, document: &str) -> (u64, String, String) {
    (id, title.to_owned(), document.to_owned())
}

/// The entry of the window `view` in the state's list of views.
pub(super) fn entry(w: &Window, view: u64) -> Value {
    state(w)["views"]["list"].as_array().unwrap().iter().find(|v| v["view"] == view).cloned().unwrap_or_else(|| panic!("no window {view}"))
}

/// The page, the zoom and the boxes of a window.
fn shown(entry: &Value) -> [Value; 5] {
    ["page", "zoomPercent", "rulers", "grid", "guides"].map(|key| entry[key].clone())
}

/// The document that commands work on, by its id in `document.list`.
pub(super) fn active_document(w: &mut Window) -> String {
    let listed = w.state_mut().execute("document.list", &json!({})).unwrap();
    let active = listed["documents"].as_array().unwrap().iter().find(|d| d["active"] == true).cloned().expect("an active document");
    active["id"].as_str().unwrap().to_owned()
}

fn page_tabs(w: &Window) -> Vec<String> {
    let mut names: Vec<String> = ["page-tab.", "page-tabs."].iter().flat_map(|of| elements_named(w, of)).map(|(name, ..)| name).collect();
    names.sort();
    names
}

/// The master opens in front, with a tab beside the drawing's, its one page and one page tab. A press on the drawing's tab shows the page and the zoom it had, and the row goes when the master's
/// window closes.
#[test]
fn a_master_opens_in_a_window_of_its_own_beside_the_drawings() {
    let (mut w, master) = with_box();
    run_command(&mut w, "page.add", json!({}));
    run_command(&mut w, "page.select", json!({"id": 2}));
    run_command(&mut w, "view.zoom", json!({"percent": 150}));
    let before = shown(&entry(&w, 1));
    assert_eq!(windows(&w), [window(1, "*Drawing1", "drawing")]);

    edit(&mut w, master);
    assert_eq!(windows(&w), [window(1, "*Drawing1", "drawing"), window(2, "Box (Document Stencil)", "master:1")]);
    assert_eq!((front(&w), tab_ids(&w)), ((1, 2), vec![1, 2]));
    assert_eq!(w.state().window_title(), "Box (Document Stencil) - DiaCraft");
    assert_eq!(page_tabs(&w), ["page-tab.1"], "one page, with no list of pages and no button that adds one");
    assert_eq!(shown(&entry(&w, 1)), before, "the drawing's window is as it was left");

    let drawing = tab_rect(&w, 1).center();
    click(&mut w, drawing);
    w.rest();
    assert_eq!((front(&w).1, active_document(&mut w)), (1, "drawing".to_owned()));
    assert_eq!(shown(&entry(&w, 1)), before);
    assert_eq!(state(&w)["page"], 2);
    assert!(page_tabs(&w).len() > 2, "the drawing has its page tabs: {:?}", page_tabs(&w));

    let of_the_master = tab_rect(&w, 2).center();
    click(&mut w, of_the_master);
    w.rest();
    assert_eq!((front(&w).1, active_document(&mut w)), (2, "master:1".to_owned()), "and the master is on view again");
    run_command(&mut w, "master.close", json!({"update": false}));
    assert_eq!(windows(&w), [window(1, "*Drawing1", "drawing")]);
    assert!(tab_ids(&w).is_empty(), "one window has no row of tabs");
    assert_eq!((shown(&entry(&w, 1)), w.state().ui_panics()), (before, 0));
}

/// In a window of another language the Document Stencil's title is read in that language: in the Shapes window, on the master's tab and in the title bar. A program reads the engine's.
#[test]
fn the_document_stencils_title_is_read_in_the_windows_language() {
    let (mut w, master) = with_box();
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    // The window is given the engine's entry for the Document Stencil, so that the Shapes window has its title's row.
    let entry = json!({"id": "document", "name": "Document Stencil", "builtin": false, "editable": true, "masters": []});
    w.state_mut().set_stencil_list(&json!({"stencils": [entry]}));
    w.rest();
    assert!(w.query_by_role_and_label(Role::Button, "Dokumentschablone").is_some(), "the title's row of the Shapes window");

    edit(&mut w, master);
    assert_eq!(windows(&w)[1], window(2, "Box (Dokumentschablone)", "master:1"));
    assert!(w.state().window_title().starts_with("Box (Dokumentschablone)"), "{}", w.state().window_title());
    let listed = w.state_mut().execute("document.list", &json!({})).unwrap();
    assert!(listed["documents"].as_array().unwrap().iter().any(|d| d["title"] == "Box (Document Stencil)"), "{listed}");
}

/// A program works on documents and knows nothing of windows: the window of the document it chooses comes to the front.
#[test]
fn the_window_of_the_document_a_program_chooses_comes_to_the_front() {
    let (mut w, tx) = controlled();
    let run = |w: &mut Window, command: &str, params: Value| {
        let answer = call(w, &tx, "engine.execute", json!({"command": command, "params": params}));
        w.rest();
        answer.unwrap_or_else(|e| panic!("`{command}` failed: {e}"))
    };
    run(&mut w, "file.new", json!({}));
    let master = a_box(&mut w);
    run_command(&mut w, "view.zoom", json!({"percent": 75}));
    run(&mut w, "master.edit", json!({"master": master}));
    assert_eq!((front(&w).1, windows(&w).len()), (2, 2));
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    run(&mut w, "document.activate", json!({"document": "drawing"}));
    assert_eq!((front(&w).1, entry(&w, 1)["zoomPercent"].clone()), (1, json!(75.0)));
    run(&mut w, "document.activate", json!({"document": "master:1"}));
    assert_eq!((front(&w).1, entry(&w, 2)["zoomPercent"].clone()), (2, json!(200.0)));
    run(&mut w, "document.activate", json!({"document": "drawing"}));
    run(&mut w, "master.edit", json!({"master": master}));
    assert_eq!((front(&w).1, windows(&w).len()), (2, 2), "a master that is open has one window");
    run(&mut w, "document.activate", json!({"document": "drawing"}));
    run(&mut w, "master.close", json!({"document": "master:1", "update": false}));
    assert_eq!((front(&w).1, windows(&w).len()), (1, 1), "a window behind closes with its document");
}

/// Two windows of the drawing and one of a master: the keys go round the three, the master's after the drawing's whichever was opened first, and New Window is greyed with the master in front.
#[test]
fn the_keys_go_round_the_masters_window_too_and_it_has_no_second_one() {
    let (mut w, master) = with_box();
    edit(&mut w, master);
    show(&mut w, 1);
    new_view(&mut w);
    let documents = [window(1, "*Drawing1:1", "drawing"), window(3, "*Drawing1:2", "drawing"), window(2, "Box (Document Stencil)", "master:1")];
    assert_eq!(windows(&w), documents);
    assert_eq!(tab_ids(&w), [1, 3, 2]);
    let mut seen = Vec::new();
    for _ in 0..3 {
        key(&mut w, Key::F6, ctrl());
        seen.push(front(&w).1);
    }
    assert_eq!(seen, [2, 1, 3]);
    key(&mut w, Key::F6, ctrl_shift());
    key(&mut w, Key::F6, ctrl_shift());
    assert_eq!(front(&w).1, 2, "and back");

    assert_eq!(w.state().command_enabled("window.newView"), Err(ONE_WINDOW.to_owned()));
    let words = w.state_mut().execute("window.newView", &json!({})).unwrap_err().to_string();
    assert!(words.contains(ONE_WINDOW), "{words}");
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    assert!(!w.state().element("ribbon.View.WindowNew").unwrap().enabled);
    let tab = tab_rect(&w, 2).center();
    for pressed in [true, false] {
        input(&mut w, egui::Event::PointerButton { pos: tab, button: PointerButton::Secondary, pressed, modifiers: egui::Modifiers::NONE });
    }
    w.rest();
    assert!(!w.state().element("view-tab.2.menu.New Window").unwrap().enabled, "nor by the tab's menu");
    assert_eq!(windows(&w).len(), 3);
}

/// The most windows of a drawing are its own: the windows of its masters are counted apart.
#[test]
fn a_masters_window_takes_no_place_among_the_drawings() {
    let (mut w, master) = with_box();
    edit(&mut w, master);
    show(&mut w, 1);
    for _ in 0..7 {
        new_view(&mut w);
    }
    assert_eq!(windows(&w).len(), 9);
    let words = w.state_mut().execute("window.newView", &json!({})).unwrap_err().to_string();
    assert!(words.contains("8 windows of this drawing are open"), "{words}");
}

/// The star is of the document: a change in the master marks its window and leaves the drawing's name as it is, and a change of the drawing the other way round.
#[test]
fn each_window_has_the_star_of_its_own_document() {
    let dir = crate::support::TempDir::new("master-star");
    let (mut w, master) = with_box();
    run_command(&mut w, "file.save_as", json!({"path": dir.file("plan.diacraft")}));
    edit(&mut w, master);
    let names = |w: &Window| windows(w).into_iter().map(|(_, title, _)| title).collect::<Vec<_>>();
    assert_eq!(names(&w), ["plan.diacraft", "Box (Document Stencil)"]);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[0.1, 0.1], [0.4, 0.4]]}));
    assert_eq!(names(&w), ["plan.diacraft", "*Box (Document Stencil)"]);
    w.get_by_label("*Box (Document Stencil)");
    show(&mut w, 1);
    assert_eq!(names(&w), ["plan.diacraft", "*Box (Document Stencil)"], "with the drawing in front too");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(names(&w), ["*plan.diacraft", "*Box (Document Stencil)"], "an Undo there is the drawing's");
}

/// A master's window opens with the rulers and without the grid. Its boxes are its own, are kept while the drawing is in front, and change nothing in the drawing.
#[test]
fn a_masters_window_has_rulers_no_grid_and_boxes_of_its_own() {
    let (mut w, master) = with_box();
    run_command(&mut w, "view.rulers", json!({"on": false}));
    let of = |w: &Window, view: u64| ["rulers", "grid"].map(|key| entry(w, view)[key].as_bool().unwrap());
    edit(&mut w, master);
    assert_eq!((of(&w, 1), of(&w, 2)), ([false, true], [true, false]));
    run_command(&mut w, "view.grid", json!({"on": true}));
    run_command(&mut w, "view.rulers", json!({"on": false}));
    run_command(&mut w, "view.pageBreaks", json!({"on": true}));
    assert_eq!((of(&w, 1), of(&w, 2)), ([false, true], [false, true]));
    show(&mut w, 1);
    assert_eq!((state(&w)["rulers"].clone(), state(&w)["grid"].clone(), state(&w)["pageBreaks"].clone()), (json!(false), json!(true), json!(false)));
    let held = w.state_mut().execute("window.settings", &json!({})).unwrap();
    assert_eq!((&held["rulers"], &held["grid"]), (&json!(false), &json!(true)), "the drawing holds its own");
    show(&mut w, 2);
    assert_eq!(state(&w)["pageBreaks"], json!(true));
    run_command(&mut w, "master.close", json!({"update": false}));
    assert_eq!((of(&w, 1), state(&w)["pageBreaks"].clone()), ([false, true], json!(false)));
}

/// What was typed in a shape of the drawing is in the drawing when a master opens, and what was typed in the master is in the master when the drawing comes to the front.
#[test]
fn text_that_is_typed_goes_to_the_document_it_was_typed_in() {
    let (mut w, master) = with_box();
    let text_of = |w: &Window| {
        let doc = w.state().session().document().unwrap();
        let shape = doc.pages.get(0).unwrap().shapes.iter().next().unwrap().id;
        (shape, text_view(doc, 1, shape).unwrap().chars)
    };
    let (shape, _) = text_of(&w);
    run_command(&mut w, "window.editText", json!({"id": shape}));
    type_text(&mut w, "drawn");
    edit(&mut w, master);
    assert_eq!(state(&w)["editingText"], json!(false));
    let (inner, text) = text_of(&w);
    assert_eq!(text, "", "the master has none of it");
    run_command(&mut w, "window.editText", json!({"id": inner}));
    type_text(&mut w, "of the master");
    let drawing = tab_rect(&w, 1).center();
    click(&mut w, drawing);
    w.rest();
    assert_eq!(text_of(&w), (shape, "drawn".to_owned()));
    show(&mut w, 2);
    assert_eq!(text_of(&w), (inner, "of the master".to_owned()));
}

/// What is selected stays with its window: the shape of the drawing, whose page has the number of the master's, is selected again when the drawing comes back.
#[test]
fn each_window_keeps_what_is_selected_in_it() {
    let (mut w, master) = with_box();
    for x in [5.0, 7.0] {
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 3.0}));
    }
    let last = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
    run_command(&mut w, "edit.select", json!({"ids": [last]}));
    edit(&mut w, master);
    assert_eq!(state(&w)["selection"], json!([]), "nothing is selected in the master's window");
    run_command(&mut w, "edit.selectAll", json!({}));
    let inner = state(&w)["selection"].clone();
    show(&mut w, 1);
    assert_eq!(state(&w)["selection"], json!([last]));
    show(&mut w, 2);
    assert_eq!(state(&w)["selection"], inner);
}

/// The window of a group of the drawing's page stays while a master is in front, whose page has no such group.
#[test]
fn the_window_of_a_group_stays_while_a_master_is_in_front() {
    let (mut w, master) = with_box();
    let made = |w: &mut Window, x: f64| {
        let made = w.state_mut().execute("shape.draw", &json!({"page": 1, "tool": "rectangle", "points": [[x, 5.0], [x + 1.0, 6.0]]})).unwrap();
        made["id"].clone()
    };
    let ids = [made(&mut w, 2.0), made(&mut w, 4.0)];
    let group = w.state_mut().execute("shape.group", &json!({"page": 1, "ids": ids})).unwrap()["id"].clone();
    run_command(&mut w, "window.openGroup", json!({"id": group, "page": 1}));
    edit(&mut w, master);
    run_command(&mut w, "edit.selectAll", json!({}));
    let documents: Vec<String> = windows(&w).into_iter().map(|(.., document)| document).collect();
    assert_eq!(documents, ["drawing", "group", "master:1"]);
    run_command(&mut w, "master.close", json!({"update": false}));
    assert_eq!((windows(&w).len(), front(&w).1), (2, 2), "the group's window, which was in front before, is again");
}

/// The windows of a drawing behind keep their documents: a master that is on view there is on view again when its drawing comes to the front, and each of its tabs is reached from another drawing.
#[test]
fn a_master_of_a_drawing_behind_is_reached_by_its_tab() {
    let (mut w, master) = with_box();
    edit(&mut w, master);
    beside(&mut w);
    assert_eq!((front(&w), tab_ids(&w)), ((2, 3), vec![1, 2, 3]));
    w.get_by_label("Box (Document Stencil)");
    show(&mut w, 1);
    assert_eq!((front(&w), active_document(&mut w)), ((1, 1), "drawing".to_owned()));
    show(&mut w, 3);
    show(&mut w, 2);
    assert_eq!((front(&w), active_document(&mut w)), ((1, 2), "master:1".to_owned()));
}

/// The cross of a master's window that has no change closes it at once. A program closes it with `master.close`, which says what becomes of the changes.
#[test]
fn a_masters_window_with_no_change_closes_with_no_question() {
    let (mut w, master) = with_box();
    edit(&mut w, master);
    let words = w.state_mut().execute("window.closeView", &json!({})).unwrap_err().to_string();
    assert!(words.contains("Close it with master.close, and say whether to update the master."), "{words}");
    let words = w.state_mut().execute("window.closeView", &json!({"view": 2})).unwrap_err().to_string();
    assert!(words.contains("master.close"), "{words}");
    let only = w.state_mut().execute("window.closeView", &json!({"view": 1})).unwrap_err().to_string();
    assert!(only.contains("This is the drawing's only window, and it stays open."), "{only}");

    let cross = cross_rect(&w, 2).center();
    click(&mut w, cross);
    w.rest();
    assert!(!w.state().prompt_open());
    assert_eq!(windows(&w), [window(1, "*Drawing1", "drawing")]);

    // By the key, and by the row of Switch Windows.
    edit(&mut w, master);
    key(&mut w, Key::F4, ctrl());
    assert_eq!((windows(&w).len(), w.state().prompt_open()), (1, false));
    edit(&mut w, master);
    press(&mut w, "status.switch_windows");
    press(&mut w, "status.close_window");
    w.rest();
    assert_eq!((windows(&w).len(), w.state().prompt_open()), (1, false));
}

/// The one page of a master is named by its tab and nothing more: no menu, no name to be typed and no place to be dragged to.
#[test]
fn the_page_tab_of_a_master_has_no_commands() {
    let (mut w, master) = with_box();
    edit(&mut w, master);
    let tab = w.state().element("page-tab.1").unwrap().rect.center();
    for pressed in [true, false] {
        input(&mut w, egui::Event::PointerButton { pos: tab, button: PointerButton::Secondary, pressed, modifiers: egui::Modifiers::NONE });
    }
    w.rest();
    assert!(elements_named(&w, "page-menu.").is_empty());
    click(&mut w, tab);
    click(&mut w, tab);
    w.rest();
    assert!(w.state().element("page-tab.rename").is_none());
}

/// The menu of the paper in a master's window has the rows of the paper but those about pages and comments: a master has one page, which is no page of the drawing, and holds no comment. The menu of
/// a shape there has no Add Comment either, and New Comment is greyed. The drawing's window has them all.
#[test]
fn the_menus_of_a_masters_window_name_no_page_and_no_comment() {
    let (mut w, master) = with_box();
    let rows = |w: &Window| -> Vec<String> {
        let names = elements_named(w, "menu.Canvas").into_iter().map(|(name, ..)| name);
        names.filter(|name| ["Page", "Comment"].iter().any(|word| name.contains(word))).collect()
    };
    let on_paper = |w: &mut Window| {
        let area = w.state().element("canvas").unwrap().rect;
        right_click(w, area.left_top() + egui::vec2(6.0, 6.0));
    };
    on_paper(&mut w);
    assert_eq!(rows(&w), ["menu.CanvasCopyPageExcalidraw", "menu.CanvasCopyPageMermaid", "menu.CanvasAddComment"]);
    key(&mut w, Key::Escape, egui::Modifiers::NONE);

    edit(&mut w, master);
    on_paper(&mut w);
    assert_eq!(rows(&w), Vec::<String>::new());
    let kept = ["menu.CanvasCut", "menu.CanvasCopy", "menu.CanvasPaste", "menu.CanvasPasteSpecial", "menu.CanvasHyperlink"];
    assert!(kept.iter().all(|name| w.state().element(name).is_some()), "{:?}", elements_named(&w, "menu."));
    key(&mut w, Key::Escape, egui::Modifiers::NONE);
    let size = w.state_mut().current_page_size();
    let middle = at(&w, size.0 / 2.0, size.1 / 2.0);
    right_click(&mut w, middle);
    assert!(w.state().element("menu.CanvasGroupMenu").is_some() || elements_named(&w, "menu.").len() > kept.len(), "the menu of the shape");
    assert_eq!(rows(&w), Vec::<String>::new());
    key(&mut w, Key::Escape, egui::Modifiers::NONE);
    let why = w.state().command_enabled("window.newComment").unwrap_err();
    assert_eq!(why, "A master holds no comments: choose the drawing's window first.");
    show(&mut w, 1);
    assert_eq!(w.state().command_enabled("window.newComment"), Ok(()));
}

/// The question of a master's window and the card before a save are about what is on view: no window comes to the front under them, of the drawing or of another one, and nor does one under a dialog
/// about a shape, whose `ID` may be another shape's in the other document. A program's New is refused.
#[test]
fn no_window_comes_to_the_front_under_a_question_or_a_dialog() {
    let up: [(&str, Raise); 3] = [
        ("card_update_master", |w| key(w, Key::F4, ctrl())),
        ("card_save_leaves_out", |w| key(w, Key::S, ctrl())),
        ("protection", |w| {
            run_command(w, "edit.selectAll", json!({}));
            run_command(w, "window.protection", json!({}));
        }),
    ];
    for (dialog, open) in up {
        let (mut w, master) = with_box();
        edit(&mut w, master);
        run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[0.1, 0.1], [0.4, 0.4]]}));
        open(&mut w);
        let button = format!("dialog.help.{dialog}");
        assert!(w.state().element(&button).is_some(), "{dialog} is up");
        w.state_mut().open_behind(diacraft_testkit::fixtures::landscape_session()).expect("a second drawing fits");
        for (command, params) in [("window.showView", json!({"view": 1})), ("window.previousView", json!({})), ("window.nextView", json!({}))] {
            let words = w.state_mut().execute(command, &params).unwrap_err().to_string();
            assert!(words.contains("Finish or close what is open first."), "{dialog}, {command}: {words}");
        }
        let words = w.state_mut().execute("file.new", &json!({})).unwrap_err().to_string();
        assert!(words.contains("A master window"), "{dialog}: {words}");
        w.rest();
        assert!(w.state().element(&button).is_some(), "{dialog} is up still");
        assert_eq!((front(&w), active_document(&mut w)), ((1, 2), "master:1".to_owned()), "{dialog}");
    }
}

/// A group inside a master opens in no window of its own: a master has one window.
#[test]
fn a_group_of_a_master_opens_in_no_window() {
    let (mut w, master) = with_box();
    edit(&mut w, master);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[0.1, 0.1], [0.4, 0.4]]}));
    let ids: Vec<u32> = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    let group = w.state_mut().execute("shape.group", &json!({"page": 1, "ids": ids})).unwrap()["id"].clone();
    w.rest();
    run_command(&mut w, "edit.select", json!({"ids": [group]}));
    assert_eq!(w.state().command_enabled("window.openGroup"), Err(ONE_WINDOW.to_owned()));
    let words = w.state_mut().execute("window.openGroup", &json!({"id": group, "page": 1})).unwrap_err().to_string();
    assert!(words.contains(ONE_WINDOW), "{words}");
    assert_eq!(windows(&w).len(), 2);
}
