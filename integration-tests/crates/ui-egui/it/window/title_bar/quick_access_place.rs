//! The Quick Access Toolbar below the ribbon or hidden, and the menu of the arrow after it (
//! vector V8). The pointer and the keys are given to egui as a person's would be.

use std::sync::Arc;

use diacraft_ui_egui::prefs_host::MemoryHost;
use eframe::App;
use egui::accesskit::{Role, Toggled};
use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use super::quick_access::{KNOWN, bar, held_save_dialog, list_of, press, rect, right_click, set, start, usable, weight};
use crate::edit::text::editing::{click_at, drag_tile_to, drag_with, edit_window, frame_of, key, key_without_waiting, shape_ids, three_shapes};
use crate::ribbon::keytips::{WIDE, alt_tap, linux_window, linux_window_with, typed};
use crate::support::{Rest, Window, elements_named, move_to, run_command};

/// The row of a ribbon menu that moves the toolbar, chosen by a right click on Bold.
fn choose_place_by_the_ribbon_menu(w: &mut Window) {
    right_click(w, "ribbon.Home.Bold");
    press(w, "menu.RibbonQuickAccessBelow");
}

/// The row's rectangle, if the window drew it.
fn row(w: &Window) -> Option<Rect> {
    w.state().element("quick_access_row").map(|e| e.rect)
}

/// Whether the menu row or check box labelled `label` has its tick.
fn ticked(w: &Window, label: &str) -> bool {
    w.query_all(By::new().role(Role::CheckBox).label(label)).any(|node| node.accesskit_node().toggled() == Some(Toggled::True))
}

fn fold_or_unfold(w: &mut Window) {
    key(w, Key::F1, Modifiers::COMMAND);
}

fn assert_close(a: (f64, f64), b: (f64, f64), why: &str) {
    assert!((a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01, "{why}: {a:?} and {b:?}");
}

/// The page point in the middle of the drawing area.
fn middle(w: &Window) -> (f64, f64) {
    let at = w.state().canvas_middle().expect("the page has been drawn");
    w.state().page_point_at(at).expect("the page has been drawn")
}

/// Below the ribbon the toolbar is a row of 32 points, the drawing area gives them up and keeps its page point, and the title bar has no toolbar. Folded, the
/// row stands under the tab row. Hidden, the drawing area has its height again, Ctrl+S still saves and the ribbon's menu offers Show.
#[test]
fn v8_the_row_below_the_ribbon_takes_thirty_two_points_and_hide_gives_them_back() {
    let (answer, held) = held_save_dialog();
    let mut w = linux_window_with(WIDE, |app| app.with_save_picker(held));
    let (canvas, in_middle) = (rect(&w, "canvas"), middle(&w));
    let name_left = rect(&w, "titlebar.name").left();
    choose_place_by_the_ribbon_menu(&mut w);

    let below = row(&w).expect("the row is drawn");
    assert!((below.height() - 32.0).abs() < 0.5, "the row is 32 points: {below:?}");
    assert!(below.top() >= rect(&w, "ribbon.collapse").bottom(), "under the ribbon's body");
    let shrunk = rect(&w, "canvas");
    assert!((shrunk.top() - canvas.top() - 32.0).abs() < 0.5, "the drawing area starts 32 points lower: {canvas:?} {shrunk:?}");
    assert!((canvas.height() - shrunk.height() - 32.0).abs() < 0.5, "and is that much shorter");
    assert_close(middle(&w), in_middle, "the same page point is in the middle");
    for name in ["qat.Save", "qat.Undo", "qat.Redo", "qat.customize"] {
        let button = rect(&w, name);
        assert!(button.top() >= below.top() && button.bottom() <= below.bottom(), "{name} is in the row, not on the title bar: {button:?}");
    }
    assert!(rect(&w, "titlebar.name").left() < name_left, "the title bar gives the room to the name");
    right_click(&mut w, "ribbon.Home.Bold");
    assert!(w.query_by_label("Show Quick Access Toolbar Above the Ribbon").is_some(), "the row reads Above");
    key(&mut w, Key::Escape, Modifiers::NONE);

    fold_or_unfold(&mut w);
    let folded = row(&w).expect("the row is drawn while the ribbon is folded");
    assert!(folded.top() < below.top(), "it moves up to the tab row");
    assert!(folded.top() - rect(&w, "tab.Home").bottom() < 8.0, "under the tab row: {folded:?}");
    fold_or_unfold(&mut w);

    right_click(&mut w, "ribbon.Home.Bold");
    press(&mut w, "menu.RibbonHideQuickAccess");
    assert!(row(&w).is_none(), "hidden: no row");
    assert!(elements_named(&w, "qat.").is_empty(), "and no toolbar and no arrow: {:?}", elements_named(&w, "qat."));
    assert!((rect(&w, "canvas").height() - canvas.height()).abs() < 0.5, "the drawing area has its height again");
    key_without_waiting(&mut w, Key::S, Modifiers::COMMAND);
    assert!(w.state().save_dialog_open(), "Ctrl+S still saves");
    drop(answer);
    w.rest();
    assert_eq!(w.state().ui_panics(), 0);
}

/// With the ribbon folded by Ctrl+F1, Alt and H show the Home tab under the tab row, over the toolbar's row, and Bold there works. The row's buttons have their
/// KeyTips under them.
#[test]
fn below_with_a_folded_ribbon_the_home_tab_lies_over_the_row_and_bold_works() {
    let mut w = linux_window(WIDE);
    let ids = three_shapes(&mut w);
    run_command(&mut w, "window.quickAccess", json!({"below": true}));
    fold_or_unfold(&mut w);
    let toolbar = row(&w).expect("the row is drawn");
    alt_tap(&mut w);
    assert!(rect(&w, "keytip.1").center().y > rect(&w, "qat.Save").center().y, "the KeyTip stands under its button");
    typed(&mut w, Key::H, "h");
    assert!(rect(&w, "ribbon.Home.Font").top() < toolbar.bottom(), "the tab opens under the tab row, over the toolbar's row");
    press(&mut w, "ribbon.Home.Bold");
    assert_eq!(weight(&w, ids[2]), (true, false), "Bold on the tab over the row works");
}

/// With a ShapeSheet open the rows are the ribbon, the toolbar and the formula bar, in this order.
#[test]
fn below_with_a_shapesheet_open_the_rows_are_the_ribbon_the_toolbar_and_the_formula_bar() {
    let mut w = linux_window(WIDE);
    let ids = three_shapes(&mut w);
    run_command(&mut w, "window.quickAccess", json!({"below": true}));
    run_command(&mut w, "window.shapesheet", json!({"of": "shape", "id": ids[0], "page": 1}));
    let toolbar = row(&w).expect("the row is drawn");
    assert!(rect(&w, "ribbon.collapse").bottom() <= toolbar.top(), "under the ribbon");
    assert!(rect(&w, "sheet.bar.accept").top() >= toolbar.bottom(), "and over the formula bar: {toolbar:?}");
}

/// The arrow ticks Spelling on and off, Undo off (Ctrl+Z still works), and every button off, and the menu stays open meanwhile. The arrow stays.
#[test]
fn the_arrow_ticks_commands_on_and_off_and_stays_when_every_button_is_gone() {
    let mut w = linux_window(WIDE);
    let ids = three_shapes(&mut w);
    press(&mut w, "qat.customize");
    for name in ["New", "Open", "Save", "Print", "Undo", "Redo", "Spelling", "Find"] {
        assert!(w.state().element(&format!("menu.QuickAccess{name}")).is_some(), "{name} is in the list");
    }
    assert!(ticked(&w, "Save") && ticked(&w, "Undo") && ticked(&w, "Redo") && !ticked(&w, "Spelling"));
    assert!(usable(&w, "menu.QuickAccessMore"), "it opens its page of Options");

    press(&mut w, "menu.QuickAccessSpelling");
    assert_eq!(list_of(&w), ["file.save", "edit.undo", "edit.redo", "Spelling"], "ticked");
    assert!(ticked(&w, "Spelling"), "the menu stays open, with the tick");
    press(&mut w, "menu.QuickAccessSpelling");
    assert_eq!(list_of(&w), ["file.save", "edit.undo", "edit.redo"], "unticked");

    press(&mut w, "menu.QuickAccessUndo");
    assert_eq!(bar(&w), ["qat.Save", "qat.Redo"], "Undo is off the toolbar");
    press(&mut w, "menu.QuickAccessSave");
    press(&mut w, "menu.QuickAccessRedo");
    assert!(bar(&w).is_empty(), "every button is gone");
    assert!(w.state().element("qat.customize").is_some(), "and the arrow stays");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("menu.QuickAccessNew").is_none(), "Escape closes the menu");
    key(&mut w, Key::Z, Modifiers::COMMAND);
    assert_eq!(shape_ids(&w).len(), ids.len() - 1, "Ctrl+Z still works");
}

/// The menu opens by keys: the arrow takes the focus, Space opens it, the arrow keys move in it and Enter chooses.
#[test]
fn the_arrows_menu_opens_and_is_chosen_from_by_keys_alone() {
    let mut w = linux_window(WIDE);
    w.get_by_label("Customize Quick Access Toolbar").focus();
    w.step();
    key(&mut w, Key::Space, Modifiers::NONE);
    assert!(w.state().element("menu.QuickAccessNew").is_some(), "Space opened the menu");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(list_of(&w), ["file.save", "edit.undo", "edit.redo", "file.new"], "New, the first row");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(list_of(&w).last().map(String::as_str), Some("window.openView"), "Open, the next one");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("menu.QuickAccessNew").is_none());
    assert_eq!(w.state().ui_panics(), 0);
}

/// The place row and the hide row of the arrow's menu and the toolbar's menu move the toolbar below and above and hide it, and their captions follow.
#[test]
fn the_arrows_menu_and_the_toolbars_menu_move_the_toolbar_and_hide_it() {
    let mut w = linux_window(WIDE);
    press(&mut w, "qat.customize");
    assert!(w.query_by_label("Show Below the Ribbon").is_some());
    press(&mut w, "menu.QuickAccessListBelow");
    assert!(row(&w).is_some(), "below");
    press(&mut w, "qat.customize");
    assert!(w.query_by_label("Show Above the Ribbon").is_some(), "the row reads Above");
    press(&mut w, "menu.QuickAccessListBelow");
    assert!(row(&w).is_none(), "above again");

    right_click(&mut w, "qat.Save");
    press(&mut w, "menu.QuickAccessBelow");
    assert!(row(&w).is_some());
    right_click(&mut w, "qat.Save");
    press(&mut w, "menu.QuickAccessHide");
    assert!(row(&w).is_none() && elements_named(&w, "qat.").is_empty(), "hidden");
    right_click(&mut w, "ribbon.Home.Bold");
    assert!(!usable(&w, "menu.RibbonQuickAccessBelow"), "a hidden toolbar has no place to move to");
}

/// Hidden stays hidden after a restart, and Show in the ribbon's menu brings the toolbar back with its buttons.
#[test]
fn a_hidden_toolbar_stays_hidden_after_a_restart_and_the_ribbons_menu_shows_it() {
    let host = Arc::new(MemoryHost::default());
    let mut first = start(&host, [1920.0, 900.0]);
    press(&mut first, "qat.customize");
    press(&mut first, "menu.QuickAccessListHide");
    assert!(elements_named(&first, "qat.").is_empty());
    // The window ends and saves the settings.
    first.state_mut().on_exit();

    let mut second = start(&host, [1920.0, 900.0]);
    assert!(elements_named(&second, "qat.").is_empty(), "no toolbar after the restart");
    right_click(&mut second, "ribbon.Home.Bold");
    assert!(second.query_by_label("Show Quick Access Toolbar").is_some());
    press(&mut second, "menu.RibbonHideQuickAccess");
    assert_eq!(bar(&second), ["qat.Save", "qat.Undo", "qat.Redo"]);
}

/// A narrow window with the toolbar below and thirty entries keeps one line, puts what does not fit in More Controls and overlaps nothing.
#[test]
fn a_narrow_window_with_thirty_entries_below_keeps_one_line_and_has_more_controls() {
    let mut w = linux_window([480.0, 360.0]);
    set(&mut w, &KNOWN[..30]);
    run_command(&mut w, "window.quickAccess", json!({"below": true}));
    let toolbar = row(&w).expect("the row is drawn");
    let mut drawn = elements_named(&w, "qat.");
    drawn.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
    assert!(drawn.iter().any(|(name, ..)| name == "qat.more"), "{drawn:?}");
    for (name, at, _) in &drawn {
        assert!(at.top() >= toolbar.top() && at.bottom() <= toolbar.bottom(), "{name} is on the row's one line: {at:?}");
        assert!(at.right() <= 480.5, "{name} is inside the window: {at:?}");
    }
    assert!(drawn.windows(2).all(|pair| pair[0].1.right() <= pair[1].1.left() + 0.5), "no two overlap: {drawn:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// With the row shown, a click, a drag and a drop on the page reach the points they aim at.
#[test]
fn a_click_a_drag_and_a_drop_reach_the_right_points_with_the_row_shown() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "window.quickAccess", json!({"below": true}));
    let ids = three_shapes(&mut w);
    click_at(&mut w, 3.0, 6.0);
    assert_eq!(w.state().selection(), [ids[0]], "the click selects the rectangle");
    drag_with(&mut w, (3.0, 6.0), (3.5, 6.5), Modifiers::NONE);
    let (x, y, width, height) = frame_of(&w, ids[0]);
    assert!((x + width / 2.0 - 3.5).abs() < 0.15 && (y + height / 2.0 - 6.5).abs() < 0.15, "dragged to ({}, {})", x + width / 2.0, y + height / 2.0);
    drag_tile_to(&mut w, "Rectangle", 6.04, 4.54);
    let made: Vec<u32> = shape_ids(&w).into_iter().filter(|id| !ids.contains(id)).collect();
    assert_eq!(made.len(), 1, "one shape for one drop");
    let (x, y, width, height) = frame_of(&w, made[0]);
    assert!((x + width / 2.0 - 6.0).abs() < 0.15 && (y + height / 2.0 - 4.5).abs() < 0.15, "dropped at ({}, {})", x + width / 2.0, y + height / 2.0);
}

/// Presentation Mode shows the page alone: no toolbar row, and none of the title bar.
#[test]
fn presentation_mode_shows_no_row() {
    let mut w = linux_window(WIDE);
    run_command(&mut w, "window.quickAccess", json!({"below": true}));
    assert!(row(&w).is_some());
    run_command(&mut w, "window.presentation", json!({"on": true}));
    assert!(row(&w).is_none() && elements_named(&w, "qat.").is_empty());
}

/// F1 over the ribbon with the row below opens the same topic as with the toolbar on the title bar: the row does not stretch the title bar over the ribbon.
#[test]
fn f1_over_the_ribbon_is_not_the_title_bars_with_the_row_below() {
    let topic = |below: bool| {
        let mut w = linux_window(WIDE);
        run_command(&mut w, "window.quickAccess", json!({"below": below}));
        let at = rect(&w, "ribbon.Home.caption.GroupClipboard").center();
        for _ in 0..3 {
            move_to(&mut w, at);
        }
        w.rest();
        key(&mut w, Key::F1, Modifiers::NONE);
        w.state().window_state()["help"]["context"].clone()
    };
    let (above, below) = (topic(false), topic(true));
    assert_eq!(above, below, "the row does not make the ribbon the title bar");
    assert_ne!(below, "window:title_bar");
}
