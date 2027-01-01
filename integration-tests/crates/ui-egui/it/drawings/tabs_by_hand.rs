//! The tabs of the drawings by hand: a drag into order, Escape and a drop off the row, `window.moveDrawing`, the All tabs button, the middle button, the tab's menu
//! with Close Others, the keys of a tab, and fingers.

use egui::accesskit::{Role, Toggled};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::canvas::touch::Hand;
use crate::drawings::strip::{SIZE, beside, cross_rect, drop_rectangle, front, new_view, state, tab_ids, tab_rect, windows_of};
use crate::edit::text::editing::{at, key, type_text};
use crate::support::{Rest, TempDir, Window, button, click, drawing_window, elements_named, input, move_to, press, run_command};

/// The numbers of the open drawings, in the order of the row.
fn numbers(w: &Window) -> Vec<u64> {
    state(w)["drawings"]["list"].as_array().unwrap().iter().map(|d| d["drawing"].as_u64().unwrap()).collect()
}

/// The whole tab of the window `view`, its cross with it.
fn whole(w: &Window, view: u64) -> Rect {
    tab_rect(w, view).union(cross_rect(w, view))
}

/// Three drawings, the first with two windows: the rows are `[1, 2]`, `[3]` and `[4]`, and the third drawing is in front.
fn three_drawings() -> Window {
    let mut w = drawing_window(SIZE);
    new_view(&mut w);
    beside(&mut w);
    beside(&mut w);
    assert_eq!((windows_of(&w), front(&w)), (vec![vec![1, 2], vec![3], vec![4]], (3, 4)));
    w
}

fn undo_len(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// Puts the pointer down at `from` and takes it to `to` in steps, without letting it go.
fn press_and_move(w: &mut Window, from: Pos2, to: Pos2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
}

fn drag_tab(w: &mut Window, from: Pos2, to: Pos2) {
    press_and_move(w, from, to);
    button(w, to, false);
    w.rest();
}

fn escape(w: &mut Window) {
    for pressed in [true, false] {
        input(w, Event::Key { key: Key::Escape, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    }
}

/// The middle button at `pos`, down or up. As the system of Linux does, the press brings the primary selection with it.
fn middle(w: &mut Window, pos: Pos2, pressed: bool) {
    if pressed {
        w.input_mut().events.push(Event::MiddleClickPaste { pos, text: "zzz".to_owned() });
    }
    input(w, Event::PointerButton { pos, button: PointerButton::Middle, pressed, modifiers: Modifiers::NONE });
}

fn middle_click(w: &mut Window, pos: Pos2) {
    move_to(w, pos);
    middle(w, pos, true);
    middle(w, pos, false);
    w.rest();
}

fn right_click(w: &mut Window, pos: Pos2) {
    move_to(w, pos);
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.rest();
}

/// Opens the menu of the tab of `view` and presses its row `row`.
pub(crate) fn menu_row(w: &mut Window, view: u64, row: &str) {
    right_click(w, tab_rect(w, view).center());
    press(w, &format!("view-tab.{view}.menu.{row}"));
    w.rest();
}

/// The name of what has the keyboard.
fn focused(w: &Window) -> Option<String> {
    w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label())
}

fn focus_tab(w: &mut Window, label: &str) {
    w.get_by_role_and_label(Role::Tab, label).focus();
    w.rest();
    w.rest();
}

/// A tab let go past the middle of another drawing's tabs moves its drawing there with all its windows. The drawing in front stays in front, and nothing of a drawing
/// changes.
#[test]
fn a_dragged_tab_moves_its_drawing_with_its_windows() {
    let mut w = three_drawings();
    let before = (w.state().session().revision(), undo_len(&w));
    let from = tab_rect(&w, 1).center();
    let past = whole(&w, 3).center().x + 10.0;
    drag_tab(&mut w, from, pos2(past, from.y));
    assert_eq!((windows_of(&w), numbers(&w)), (vec![vec![3], vec![1, 2], vec![4]], vec![2, 1, 3]));
    assert_eq!(front(&w), (3, 4));
    assert_eq!((w.state().session().revision(), undo_len(&w)), before);
    let from = tab_rect(&w, 4).center();
    let first = whole(&w, 3).left() + 5.0;
    drag_tab(&mut w, from, pos2(first, from.y));
    assert_eq!(numbers(&w), [3, 2, 1], "the last drawing to the front of the row");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn escape_leaves_the_order() {
    let mut w = three_drawings();
    let shape = drop_rectangle(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    let from = tab_rect(&w, 1).center();
    let to = pos2(cross_rect(&w, 4).right() - 2.0, from.y);
    press_and_move(&mut w, from, to);
    escape(&mut w);
    button(&mut w, to, false);
    w.rest();
    assert_eq!(windows_of(&w), [vec![1, 2], vec![3], vec![4]]);
    assert_eq!(w.state().selection(), [shape], "the key was the drag's and not the drawing's");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A press that moves less than a drag, or rests long without moving, shows the tab and leaves the order.
#[test]
fn a_press_that_does_not_move_stays_a_press() {
    let mut w = three_drawings();
    let at = tab_rect(&w, 1).center();
    drag_tab(&mut w, at, at + vec2(3.0, 0.0));
    assert_eq!((front(&w), numbers(&w)), ((1, 1), vec![1, 2, 3]));
    let at = tab_rect(&w, 3).center();
    for _ in 0..3 {
        move_to(&mut w, at);
    }
    button(&mut w, at, true);
    for _ in 0..8 {
        w.step();
    }
    button(&mut w, at, false);
    w.rest();
    assert_eq!((front(&w), numbers(&w)), ((2, 3), vec![1, 2, 3]));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drag_off_the_row_changes_nothing_in_the_drawing() {
    let mut w = three_drawings();
    let shape = drop_rectangle(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    let before = (w.state().session().revision(), undo_len(&w), w.state().selection().to_vec(), windows_of(&w));
    let from = tab_rect(&w, 1).center();
    let off = at(&w, 6.0, 4.0);
    drag_tab(&mut w, from, off);
    assert_eq!((w.state().session().revision(), undo_len(&w), w.state().selection().to_vec(), windows_of(&w)), before);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn move_drawing_says_what_is_wrong() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    beside(&mut w);
    let revision = w.state().session().revision();
    let cases: [(Value, &str); 9] = [
        (json!({}), "missing `drawing`"),
        (json!({"drawing": 1}), "missing `to`"),
        (json!({"to": 1}), "missing `drawing`"),
        (json!({"drawing": "1", "to": 1}), "`drawing` must be a whole number"),
        (json!({"drawing": 1, "to": 0}), "`to` is a place from 1"),
        (json!({"drawing": 1, "to": -1}), "`to` must be a whole number"),
        (json!({"drawing": 1, "to": 1.5}), "`to` must be a whole number"),
        (json!({"drawing": 1, "to": "2"}), "`to` must be a whole number"),
        (json!({"drawing": 9, "to": 1}), "No drawing 9 is open: the window's state lists them under drawings."),
    ];
    for (params, words) in cases {
        let said = w.state_mut().execute("window.moveDrawing", &params).unwrap_err().to_string();
        assert!(said.contains(words), "{params}: {said}");
    }
    w.rest();
    assert_eq!(numbers(&w), [1, 2, 3]);
    run_command(&mut w, "window.moveDrawing", json!({"drawing": 1, "to": 99}));
    assert_eq!((numbers(&w), tab_ids(&w)), (vec![2, 3, 1], vec![2, 3, 1]), "a place past the end is the end");
    run_command(&mut w, "window.moveDrawing", json!({"drawing": 1, "to": 1}));
    run_command(&mut w, "window.moveDrawing", json!({"drawing": 3, "to": 2}));
    assert_eq!((numbers(&w), front(&w)), (vec![1, 3, 2], (3, 3)));
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn all_tabs_shows_when_the_row_scrolls_and_only_then() {
    // The row stands over the drawing area, beside the Shapes window: here it has room for four tabs at their narrowest, 96 points, and not for five.
    let mut w = drawing_window([700.0, 600.0]);
    for _ in 0..3 {
        beside(&mut w);
    }
    assert!(w.state().element("drawing-tabs.all").is_none(), "four tabs fit");
    beside(&mut w);
    assert!(w.state().element("drawing-tabs.all").is_some(), "five tabs scroll");
    beside(&mut w);
    press(&mut w, "drawing-tabs.all");
    w.rest();
    let mut rows = elements_named(&w, "drawing-tabs.all.window.");
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    let names: Vec<String> = rows.iter().map(|row| row.0.clone()).collect();
    assert_eq!(names, (1..=6).map(|view| format!("drawing-tabs.all.window.{view}")).collect::<Vec<_>>(), "in the order of the row");
    assert_eq!(w.get_by_role_and_label(Role::CheckBox, "Drawing6").accesskit_node().toggled(), Some(Toggled::True));
    assert_eq!(w.get_by_role_and_label(Role::CheckBox, "Drawing1").accesskit_node().toggled(), Some(Toggled::False));
    let first = rows[0].1.center();
    click(&mut w, first);
    w.rest();
    assert_eq!(front(&w), (1, 1), "a choice shows it");
    assert!(elements_named(&w, "drawing-tabs.all.window.").is_empty(), "and the list closes");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_middle_click_closes_the_tab_and_pastes_nothing() {
    let mut w = drawing_window(SIZE);
    new_view(&mut w);
    beside(&mut w);
    let shape = drop_rectangle(&mut w);
    run_command(&mut w, "window.editText", json!({"id": shape}));
    type_text(&mut w, "abc");
    let tab = tab_rect(&w, 1).center();
    middle_click(&mut w, tab);
    assert_eq!(windows_of(&w), [vec![2], vec![3]], "the middle button closes the tab as the cross does");
    run_command(&mut w, "window.showView", json!({"view": 2}));
    let doc = w.state().session_numbered(2).unwrap().document().unwrap();
    assert_eq!(diacraft_engine::draw::text_view(doc, 1, shape).unwrap().chars, "abc", "nothing was pasted");
    let (from, to) = (tab_rect(&w, 2).center(), tab_rect(&w, 3).center());
    move_to(&mut w, from);
    middle(&mut w, from, true);
    move_to(&mut w, to);
    middle(&mut w, to, false);
    w.rest();
    assert_eq!(windows_of(&w), [vec![2], vec![3]], "pressed on one tab and let go on another closes none");
    let changed = tab_rect(&w, 3).center();
    middle_click(&mut w, changed);
    assert!(w.state().prompt_open(), "a drawing with changes is asked about, as by the cross");
    assert_eq!(windows_of(&w), [vec![2], vec![3]]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Five drawings, of which the first, the second and the last have changes, and the fourth is the one Close Others keeps.
fn five_drawings() -> Window {
    let mut w = drawing_window(SIZE);
    drop_rectangle(&mut w);
    beside(&mut w);
    drop_rectangle(&mut w);
    beside(&mut w);
    beside(&mut w);
    beside(&mut w);
    drop_rectangle(&mut w);
    w
}

#[test]
fn close_others_asks_in_order_and_cancel_stops() {
    let mut w = five_drawings();
    menu_row(&mut w, 4, "Close Others");
    assert!(w.state().prompt_open());
    assert_eq!(front(&w).0, 1, "the first drawing of the row is asked about first");
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert!(w.state().prompt_open());
    assert_eq!((numbers(&w), front(&w).0), (vec![2, 3, 4, 5], 2));
    press(&mut w, "prompt.cancel");
    w.rest();
    assert!(!w.state().prompt_open());
    assert_eq!(numbers(&w), [2, 3, 4, 5], "Cancel stops there, and the drawing after is not closed");
    menu_row(&mut w, 4, "Close Others");
    assert_eq!(front(&w).0, 2);
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert_eq!((numbers(&w), front(&w).0), (vec![4, 5], 5), "the drawing with nothing to save went with no question");
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert_eq!((numbers(&w), front(&w)), (vec![4], (4, 4)));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn close_others_closes_the_other_windows_of_its_drawing() {
    let mut w = three_drawings();
    menu_row(&mut w, 2, "Close Others");
    assert!(!w.state().prompt_open());
    assert_eq!((numbers(&w), front(&w)), (vec![1], (1, 2)));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_tab_menu_closes_opens_and_copies() {
    let dir = TempDir::new("tab-menu");
    let file = dir.path().join("plan.vsdx");
    let mut w = three_drawings();
    let first = tab_rect(&w, 1).center();
    right_click(&mut w, first);
    let mut rows = elements_named(&w, "view-tab.1.menu.");
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    let got: Vec<(&str, bool)> = rows.iter().map(|row| (row.0.trim_start_matches("view-tab.1.menu."), row.2)).collect();
    assert_eq!(got, [("Close", true), ("Close Others", true), ("New Window", true), ("Copy Path", false)], "no file, no path");
    escape(&mut w);
    w.rest();
    assert_eq!(front(&w), (3, 4), "a right click shows nothing");
    menu_row(&mut w, 3, "New Window");
    assert_eq!((windows_of(&w), front(&w).0), (vec![vec![1, 2], vec![3, 5], vec![4]], 2));
    run_command(&mut w, "file.save_as", json!({"path": file}));
    let third = tab_rect(&w, 3).center();
    right_click(&mut w, third);
    let row = w.state().element("view-tab.3.menu.Copy Path").expect("the row").rect.center();
    move_to(&mut w, row);
    button(&mut w, row, true);
    button(&mut w, row, false);
    let path = w.state().session().drawing_path().unwrap().to_string_lossy().into_owned();
    let copied = w.output().platform_output.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(t) if *t == path));
    assert!(copied, "{path} is copied");
    w.rest();
    menu_row(&mut w, 5, "Close");
    assert_eq!(windows_of(&w), [vec![1, 2], vec![3], vec![4]]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The keyboard goes along the tabs, shows and closes them, reaches their crosses and their menu, and the All tabs button.
#[test]
fn the_keyboard_reaches_every_part_of_the_row() {
    let mut w = drawing_window(SIZE);
    new_view(&mut w);
    beside(&mut w);
    focus_tab(&mut w, "Drawing1:1");
    let mut seen = Vec::new();
    for pressed in [Key::ArrowRight, Key::ArrowRight, Key::ArrowRight, Key::ArrowLeft] {
        key(&mut w, pressed, Modifiers::NONE);
        seen.push(focused(&w).unwrap_or_default());
    }
    assert_eq!(seen, ["Drawing1:2", "Drawing2", "Drawing2", "Drawing1:2"]);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(front(&w), (1, 2), "Enter shows the tab");
    focus_tab(&mut w, "Drawing1:1");
    key(&mut w, Key::F10, Modifiers::SHIFT);
    assert!(w.state().element("view-tab.1.menu.Close").is_some(), "Shift+F10 opens its menu");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("view-tab.1.menu.Close").is_none());
    focus_tab(&mut w, "Drawing1:1");
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(focused(&w).as_deref(), Some("Close Drawing1:1"), "Tab goes on to the cross");
    let shape = drop_rectangle(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    focus_tab(&mut w, "*Drawing1:1");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(windows_of(&w), [vec![2], vec![3]], "Delete closes the tab");
    assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 1, "and no shape");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_keyboard_reaches_the_all_tabs_button() {
    let mut w = drawing_window([480.0, 600.0]);
    for _ in 0..4 {
        beside(&mut w);
    }
    focus_tab(&mut w, "Drawing5");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(focused(&w).as_deref(), Some("All tabs"));
    key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(focused(&w).as_deref(), Some("Drawing5"));
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(elements_named(&w, "drawing-tabs.all.window.").len(), 5);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A finger that drags scrolls the row and moves no tab; once a finger has touched the window, a tab and its cross are large enough for one.
#[test]
fn a_finger_scrolls_the_row() {
    let mut w = drawing_window([480.0, 600.0]);
    for _ in 0..6 {
        beside(&mut w);
    }
    let order = numbers(&w);
    let from = tab_rect(&w, 6).center();
    let before = tab_rect(&w, 6).left();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, from);
    for step in 1..=5 {
        hand.to(&mut w, 1, from + vec2(30.0 * step as f32, 0.0));
    }
    hand.up(&mut w, 1, from + vec2(150.0, 0.0));
    w.rest();
    assert!(tab_rect(&w, 6).left() > before + 60.0, "the row went with the finger: {before} to {}", tab_rect(&w, 6).left());
    assert_eq!((numbers(&w), front(&w)), (order, (7, 7)));
    let (tab, cross) = (tab_rect(&w, 6), cross_rect(&w, 6));
    assert!(cross.width() >= 43.5 && cross.height() >= 43.5 && tab.height() >= 43.5, "{tab:?} {cross:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A finger that rests on a tab has its menu, and a move from there carries the tab.
#[test]
fn a_finger_held_long_moves_a_tab() {
    let mut w = three_drawings();
    let from = tab_rect(&w, 1).center();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, from);
    for _ in 0..8 {
        w.step();
    }
    assert!(w.state().element("view-tab.1.menu.Close").is_some(), "a long press opens the menu");
    let to = pos2(cross_rect(&w, 4).right() - 2.0, from.y);
    for step in 1..=5 {
        hand.to(&mut w, 1, from + (to - from) * (step as f32 / 5.0));
    }
    assert!(w.state().element("view-tab.1.menu.Close").is_none(), "the move closes the menu");
    hand.up(&mut w, 1, to);
    w.rest();
    assert_eq!(numbers(&w), [2, 3, 1]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the row while a tab is dragged, written to the folder `VIEWS_SHOTS` names, for a person to look at, in a window 480 points wide and in one 1280 points
/// wide. Not a test of anything.
#[test]
#[ignore = "writes pictures of a dragged tab to VIEWS_SHOTS, for a person to look at"]
fn a_look_at_the_row_while_a_tab_is_dragged() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("VIEWS_SHOTS").expect("VIEWS_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for width in [480.0_f32, 1280.0] {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
            .with_clock(diacraft_ui_egui::clock::Clock::manual())
            .with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline());
        let mut w: Window = egui_kittest::Harness::builder().with_size([width, 600.0]).renderer(textures.clone()).build_eframe(|_| app);
        w.rest();
        new_view(&mut w);
        for _ in 0..3 {
            beside(&mut w);
        }
        run_command(&mut w, "window.showView", json!({"view": 1}));
        let from = tab_rect(&w, 1).center();
        press_and_move(&mut w, from, pos2(width * 0.6, from.y));
        save_png(&dir.join(format!("dragged-{width}.png")), paint(&w, &textures));
        assert_eq!(w.state().ui_panics(), 0);
    }
}
