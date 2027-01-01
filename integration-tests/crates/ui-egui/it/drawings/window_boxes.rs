//! The five boxes of View (Ruler, Grid, Page Breaks, Guides and Connection Points) of each window of a drawing: a box turned changes its window alone, the file keeps the boxes of
//! the first window, and a new window takes them from the window it is opened from.

use std::path::PathBuf;

use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::theme::Tokens;
use diacraft_ui_egui::work;
use egui::{Color32, Key, Modifiers, Rect, pos2};
use serde_json::{Value, json};

use super::group_windows::{Plan, refused};
use super::side_by_side::{painted_in, strip, tile};
use super::strip::{beside, front, new_view, show, state};
use crate::edit::guides::guides::{add_guide, element_center, guides, near, press_and_drag};
use crate::edit::text::editing::{at, click_at, key};
use crate::files::fixture;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, button, drag, drawing_window, fast_window_with, move_to, run_command};

const SIZE: [f32; 2] = [1200.0, 800.0];

/// The five boxes as the window's state names them.
const KEYS: [&str; 5] = ["rulers", "grid", "guides", "pageBreaks", "connectionPoints"];

/// A new drawing's boxes, in the order of [`KEYS`].
const NEW: [bool; 5] = [true, true, true, false, false];

/// The entry of the window `view` in the state's list of views.
fn entry(w: &Window, view: u64) -> Value {
    state(w)["views"]["list"].as_array().unwrap().iter().find(|v| v["view"] == view).cloned().unwrap_or_else(|| panic!("no window {view}"))
}

/// The boxes the keys of the state's top level tell: those of the window in front.
fn front_boxes(w: &Window) -> [bool; 5] {
    let state = state(w);
    KEYS.map(|k| state[k].as_bool().unwrap_or_else(|| panic!("no `{k}`")))
}

/// The boxes of the window `view`, read with it in front, and the window that was in front back in front.
fn boxes(w: &mut Window, view: u64) -> [bool; 5] {
    let was = front(w).1;
    show(w, view);
    let five = front_boxes(w);
    show(w, was);
    five
}

/// Turns the box of the command `command` to `on` in the window `view`, which comes to the front.
fn turn(w: &mut Window, view: u64, command: &str, on: bool) {
    show(w, view);
    run_command(w, command, json!({"on": on}));
}

/// What the drawing holds of the five boxes, in the order of [`KEYS`].
fn held(w: &mut Window) -> [bool; 5] {
    let settings = w.state_mut().execute("window.settings", &json!({})).unwrap();
    let pages = w.state_mut().execute("page_breaks.settings", &json!({})).unwrap();
    let flag = |of: &Value, key: &str| of[key].as_bool().unwrap_or_else(|| panic!("no `{key}` in {of}"));
    [flag(&settings, "rulers"), flag(&settings, "grid"), flag(&settings, "guides"), flag(&pages, "on"), flag(&settings, "connection_points")]
}

/// What the tile of the window `view` shows under its strip in the last frame.
fn under_strip(w: &Window, view: u64) -> String {
    let (whole, strip) = (tile(w, view), strip(w, view));
    painted_in(w, Rect::from_min_max(pos2(whole.left(), strip.bottom()), whole.max))
}

/// How often `colour` stands in what was painted.
fn count_of(painted: &str, colour: Color32) -> usize {
    painted.matches(&format!("{colour:?}")).count()
}

fn tokens(w: &Window) -> Tokens {
    if state(w)["theme"] == "dark" { Tokens::dark() } else { Tokens::light() }
}

/// A drawing of one shape, a vertical guide at x = 4 and a page two sheets across, in two windows side by side, with the second in front.
fn two_windows() -> Window {
    let mut w = drawing_window(SIZE);
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    w.rest();
    add_guide(&mut w, "vertical", 4.0);
    run_command(&mut w, "page.size", json!({"width": 20.0, "height": 7.5}));
    new_view(&mut w);
    run_command(&mut w, "window.arrangeAll", json!({}));
    w
}

/// Each box turned in one of two windows side by side changes that window's state and picture, and nothing of the other: neither its state nor what its tile paints.
#[test]
fn a_box_turned_changes_the_window_in_front_and_no_other() {
    let mut w = two_windows();
    let turns = [("view.rulers", false), ("view.grid", false), ("view.guides", false), ("view.pageBreaks", true), ("view.connectionPoints", true)];
    for (at, (command, on)) in turns.into_iter().enumerate() {
        let (other, own) = (under_strip(&w, 1), under_strip(&w, 2));
        let others = KEYS.map(|k| entry(&w, 1)[k].clone());
        run_command(&mut w, command, json!({"on": on}));
        assert_eq!(front_boxes(&w)[at], on, "{command}: the top of the state is the window in front's");
        assert!(under_strip(&w, 1) == other, "{command}: the other window's picture is as it was");
        assert!(under_strip(&w, 2) != own, "{command}: the window in front shows it");
        assert_eq!(entry(&w, 2)[KEYS[at]], json!(on), "{command}: the list tells the box of the window in front");
        assert_eq!(KEYS.map(|k| entry(&w, 1)[k].clone()), others, "{command}: the other window keeps its boxes");
    }
    assert_eq!(boxes(&mut w, 1), NEW);
    assert_eq!(boxes(&mut w, 2), [false, false, false, true, true]);
    // A window with rulers off has its whole tile for the drawing, and the tiles are as wide as one another.
    let width = |w: &Window, view: u64| entry(w, view)["rect"][2].as_f64().unwrap();
    assert!(near(width(&w, 2) - width(&w, 1), 22.0, 1.0), "the rulers' room is the tile's own: {} and {}", width(&w, 1), width(&w, 2));
    // AutoConnect stays the drawing's.
    turn(&mut w, 2, "view.autoConnect", false);
    let second = state(&w)["autoConnect"].clone();
    show(&mut w, 1);
    assert_eq!(state(&w)["autoConnect"], second);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window that is not in front is painted by its own boxes: its grid, rulers, guides and page breaks follow them.
#[test]
fn a_window_behind_is_painted_by_its_own_boxes() {
    let mut w = two_windows();
    let t = tokens(&w);
    turn(&mut w, 2, "view.pageBreaks", true);
    show(&mut w, 1);
    let shown = under_strip(&w, 2);
    assert!(count_of(&shown, t.page_break) > 0, "the page breaks of the window behind are painted");
    assert!(count_of(&shown, t.guide_line) > 0, "and its guide");
    assert_eq!(count_of(&under_strip(&w, 1), t.page_break), 0, "the window in front has none");
    for command in ["view.pageBreaks", "view.guides"] {
        turn(&mut w, 2, command, false);
    }
    show(&mut w, 1);
    let hidden = under_strip(&w, 2);
    assert_eq!((count_of(&hidden, t.page_break), count_of(&hidden, t.guide_line)), (0, 0), "as its boxes say, and the other window's guide shows");
    assert!(count_of(&under_strip(&w, 1), t.guide_line) > 0);
    // The grid is one mesh of many lines, and each ruler has many ticks and numbers: what is painted is much shorter without them.
    for command in ["view.grid", "view.rulers"] {
        let with = under_strip(&w, 2).len();
        turn(&mut w, 2, command, false);
        show(&mut w, 1);
        let without = under_strip(&w, 2).len();
        assert!(without + 1_000 < with, "{command}: {without} of {with} characters painted behind");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// What the rulers of the window `view` show: the ticks and numbers in the two strips above and left of its drawing area.
fn rulers_of(w: &Window, view: u64) -> String {
    let rect = entry(w, view)["rect"].clone();
    let [left, top, width, height] = [0, 1, 2, 3].map(|at| rect[at].as_f64().unwrap() as f32);
    let above = Rect::from_min_max(pos2(left, top - 22.0), pos2(left + width, top)).expand(0.5);
    let beside = Rect::from_min_max(pos2(left - 22.0, top), pos2(left, top + height)).expand(0.5);
    painted_in(w, above) + &painted_in(w, beside)
}

/// Two windows side by side keep their own rulers: each paints the ticks and numbers of its own view, and what one paints does not change with the rulers of the other.
#[test]
fn two_windows_side_by_side_keep_their_own_rulers() {
    let mut w = drawing_window(SIZE);
    new_view(&mut w);
    run_command(&mut w, "window.arrangeAll", json!({}));
    run_command(&mut w, "view.zoom", json!({"percent": 150}));
    let (first, second) = (rulers_of(&w, 1), rulers_of(&w, 2));
    assert!(!first.is_empty() && !second.is_empty() && first != second, "each window has rulers of its own zoom");
    for _ in 0..3 {
        w.step();
    }
    assert!(rulers_of(&w, 1) == first && rulers_of(&w, 2) == second, "a still frame paints each the same again");
    run_command(&mut w, "view.rulers", json!({"on": false}));
    assert!(rulers_of(&w, 1) == first, "the other window's rulers are as they were");
    assert!(rulers_of(&w, 2) != second, "the rulers of this one are gone");
    run_command(&mut w, "view.rulers", json!({"on": true}));
    assert!(rulers_of(&w, 1) == first && rulers_of(&w, 2) == second, "and back as they were");
    assert_eq!(w.state().ui_panics(), 0);
}

/// New Window copies the boxes of the window it is opened from, whichever that is.
#[test]
fn a_new_window_takes_the_boxes_of_the_window_it_is_opened_from() {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "view.grid", json!({"on": false}));
    new_view(&mut w);
    assert_eq!(front_boxes(&w), [true, false, true, false, false]);
    run_command(&mut w, "view.rulers", json!({"on": false}));
    run_command(&mut w, "view.connectionPoints", json!({"on": true}));
    new_view(&mut w);
    assert_eq!(front_boxes(&w), [false, false, true, false, true], "the third is as the second, which opened it");
    show(&mut w, 1);
    new_view(&mut w);
    assert_eq!(front_boxes(&w), [true, false, true, false, false], "the fourth is as the first");
    assert_eq!(boxes(&mut w, 2), [false, false, true, false, true], "and no window changed");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Guides hidden in one window are neither selected nor dragged there, and can be dragged in the other. A drag out of a ruler shows the guides of its window alone.
#[test]
fn guides_hidden_in_one_window_are_dragged_in_the_other() {
    let mut w = two_windows();
    let guide = guides(&w)[0].id;
    run_command(&mut w, "view.guides", json!({"on": false}));
    click_at(&mut w, 4.0, 6.0);
    assert_eq!(w.state().selected_guide_id(), None, "hidden in this window");
    show(&mut w, 1);
    click_at(&mut w, 4.0, 6.0);
    assert_eq!(w.state().selected_guide_id(), Some(guide));
    let from = at(&w, 4.0, 6.0);
    let by = at(&w, 6.0, 6.0) - from;
    drag(&mut w, from, by);
    w.rest();
    assert!(near(guides(&w)[0].at, 6.0, 0.1), "dragged in the window that shows it: {:?}", guides(&w));
    // Off in both: a drag from the top ruler in the second shows them there alone.
    run_command(&mut w, "view.guides", json!({"on": false}));
    show(&mut w, 2);
    let ruler = element_center(&w, "canvas.ruler.top");
    let to = at(&w, 8.0, 5.0);
    press_and_drag(&mut w, ruler, to);
    button(&mut w, to, false);
    w.rest();
    assert_eq!(guides(&w).len(), 2, "the drag made a guide");
    assert!(front_boxes(&w)[2], "and shows the guides of its window");
    assert!(!boxes(&mut w, 1)[2], "and of no other");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The file keeps the boxes of the first window: a box turned in another window changes nothing in it, and one turned in the first is written. A file that opens with a box off
/// and is saved again, with a second window open, is the same file.
#[test]
fn the_file_keeps_the_boxes_of_the_first_window() {
    let dir = TempDir::new("winboxes-file");
    let file = dir.file("boxes.vsdx");
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "view.grid", json!({"on": false}));
    run_command(&mut w, "file.save_as", json!({"path": file}));
    let saved = std::fs::read(&file).unwrap();
    new_view(&mut w);
    turn(&mut w, 2, "view.rulers", false);
    turn(&mut w, 2, "view.pageBreaks", true);
    assert!(!w.state().is_dirty(), "a box of another window is not the drawing's");
    assert_eq!(held(&mut w), [true, false, true, false, false]);
    run_command(&mut w, "file.save", json!({}));
    assert!(std::fs::read(&file).unwrap() == saved, "the file's own bytes");
    // A second program works on a copy of the file: one that saved over the file of this window would have changed it behind its back.
    let copy = dir.file("copy.vsdx");
    std::fs::write(&copy, &saved).unwrap();
    let mut again = drawing_window(SIZE);
    run_command(&mut again, "file.open", json!({"path": copy}));
    assert_eq!(front_boxes(&again), [true, false, true, false, false]);
    new_view(&mut again);
    assert_eq!(front_boxes(&again), [true, false, true, false, false]);
    assert!(!again.state().is_dirty());
    run_command(&mut again, "file.save", json!({}));
    assert!(std::fs::read(&copy).unwrap() == saved, "opened, shown twice and saved again: the same bytes");
    // In the first window the box is written.
    turn(&mut w, 1, "view.guides", false);
    assert!(w.state().is_dirty());
    assert_eq!(held(&mut w), [true, false, false, false, false]);
    run_command(&mut w, "file.save", json!({}));
    let mut after = drawing_window(SIZE);
    run_command(&mut after, "file.open", json!({"path": file}));
    assert_eq!(front_boxes(&after), [true, false, false, false, false]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Closing the first window writes nothing. The next is the first: a box turned in it later writes all its boxes as they stand.
#[test]
fn when_the_first_window_closes_the_next_one_is_the_first() {
    let mut w = drawing_window(SIZE);
    new_view(&mut w);
    turn(&mut w, 2, "view.grid", false);
    turn(&mut w, 2, "view.pageBreaks", true);
    run_command(&mut w, "window.closeView", json!({"view": 1}));
    assert!(!w.state().is_dirty(), "closing writes nothing");
    assert_eq!(held(&mut w), NEW);
    assert_eq!(front_boxes(&w), [true, false, true, true, false]);
    run_command(&mut w, "view.rulers", json!({"on": false}));
    assert!(w.state().is_dirty());
    assert_eq!(held(&mut w), [false, false, true, true, false], "all its boxes, as they stand");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A program's `window.settings.set` and `page_breaks.set` change the drawing, and the first window shows them, the others not. Undo and redo leave every box.
#[test]
fn a_programs_setting_is_shown_by_the_first_window_alone() {
    let mut w = two_windows();
    let guide = guides(&w)[0].id;
    show(&mut w, 1);
    click_at(&mut w, 4.0, 6.0);
    assert_eq!(w.state().selected_guide_id(), Some(guide));
    show(&mut w, 2);
    run_command(&mut w, "window.settings.set", json!({"rulers": false, "guides": false}));
    run_command(&mut w, "page_breaks.set", json!({"on": true}));
    let (first, second) = ([false, true, false, true, false], NEW);
    assert_eq!((boxes(&mut w, 1), boxes(&mut w, 2)), (first, second));
    show(&mut w, 1);
    assert_eq!(w.state().selected_guide_id(), None, "hidden guides are not selected");
    assert!(!w.state().canvas_report().rulers);
    show(&mut w, 2);
    key(&mut w, Key::Z, Modifiers::COMMAND);
    key(&mut w, Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!((boxes(&mut w, 1), boxes(&mut w, 2)), (first, second));
    // A window that is the first and does not show what the drawing holds shows what a program names.
    turn(&mut w, 2, "view.grid", false);
    run_command(&mut w, "window.closeView", json!({"view": 1}));
    run_command(&mut w, "window.settings.set", json!({"grid": true}));
    assert!(front_boxes(&w)[1], "the grid is named, so the first window shows it");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The windows of each drawing keep their boxes across a switch to another, whose windows have their own. A drawing put in the place of one shows what it holds, not the
/// boxes of the window that stayed.
#[test]
fn each_drawing_keeps_the_boxes_of_its_windows() {
    let mut w = drawing_window(SIZE);
    new_view(&mut w);
    turn(&mut w, 2, "view.connectionPoints", true);
    beside(&mut w);
    let other = front(&w).1;
    assert_eq!(front_boxes(&w), NEW, "a new drawing");
    run_command(&mut w, "view.rulers", json!({"on": false}));
    assert_eq!(boxes(&mut w, 1), NEW);
    assert_eq!(boxes(&mut w, 2), [true, true, true, false, true]);
    assert_eq!(boxes(&mut w, other), [false, true, true, false, false]);
    show(&mut w, 2);
    run_command(&mut w, "file.new", json!({}));
    assert_eq!(state(&w)["views"]["list"].as_array().unwrap().len(), 1);
    assert_eq!(front(&w).1, 2, "the drawing nobody had changed gave way, and the window in front stayed");
    // The blank drawing of File, New has its grid off, which the drawing in the window did not.
    let made = held(&mut w);
    assert_eq!(made, [true, false, true, false, false]);
    assert_eq!(front_boxes(&w), made);
    assert_eq!(boxes(&mut w, other), [false, true, true, false, false]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window of a group is never the first. With every window of the page closed, a box turned in it writes nothing, and the next window of the page shows what a program set
/// meanwhile, the boxes of the group's window for the rest.
#[test]
fn a_window_of_a_group_is_never_the_first() {
    let mut p = Plan::opened();
    let w = &mut p.w;
    run_command(w, "window.closeView", json!({"view": 1}));
    let drawing = held(w);
    assert_eq!(drawing, [true, false, true, false, false], "the plan turned the grid off");
    run_command(w, "view.rulers", json!({"on": false}));
    run_command(w, "view.connectionPoints", json!({"on": true}));
    assert_eq!(held(w), drawing, "a box turned writes nothing");
    run_command(w, "window.settings.set", json!({"grid": true, "connection_points": false}));
    run_command(w, "window.newView", json!({}));
    assert_eq!(front_boxes(w), [false, true, true, false, false], "what the program named, and the group's window's rulers");
    // The new window of the page is the first: a box turned in it writes all its boxes.
    run_command(w, "view.connectionPoints", json!({"on": true}));
    assert_eq!(held(w), [false, true, true, false, true]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window of the page opened from the window of a group takes that window's boxes, but the drawing's guides and page breaks, which the group's window does not show.
#[test]
fn a_window_of_the_page_opened_from_a_group_takes_the_drawings_guides_and_page_breaks() {
    let mut p = Plan::opened();
    let w = &mut p.w;
    run_command(w, "view.rulers", json!({"on": false}));
    run_command(w, "window.settings.set", json!({"rulers": true, "guides": false}));
    run_command(w, "page_breaks.set", json!({"on": true}));
    run_command(w, "window.newView", json!({}));
    assert_eq!(front_boxes(w), [false, false, false, true, false], "rulers and grid of the group's window, guides and page breaks of the drawing");
    assert_eq!(boxes(w, 1), [true, false, false, true, false], "the first window shows what the program set");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Guides and Page Breaks are gray in the window of a group, which shows neither, and say why. Ruler, Grid and Connection Points are that window's.
#[test]
fn guides_and_page_breaks_are_gray_in_the_window_of_a_group() {
    let mut p = Plan::opened();
    let w = &mut p.w;
    for id in ["view.guides", "view.pageBreaks"] {
        let words = refused(w, id, json!({"on": false}));
        assert!(words.contains("This window shows a group."), "{id}: {words}");
        assert!(w.state().command_enabled(id).is_err_and(|why| why.contains("This window shows a group.")), "{id} is grayed, and says why");
    }
    for id in ["view.grid", "view.rulers", "view.connectionPoints"] {
        assert!(w.state().command_enabled(id).is_ok(), "{id}");
    }
    run_command(w, "window.tab", json!({"tab": "View"}));
    let enabled = |w: &Window, name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled;
    assert!(!enabled(w, "ribbon.View.ShowGuides") && !enabled(w, "ribbon.View.ShowPageBreaks") && enabled(w, "ribbon.View.ShowGrid"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Drops the master `master` on `page` at (x, y) and gives its `ID`.
fn drop_shape(w: &mut Window, master: &str, page: u32, x: f64, y: f64) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// The crosses of the connection points of the page shown in the tile of the window `view`.
fn crosses(w: &Window, view: u64) -> String {
    under_strip(w, view)
}

/// The connection points of the window behind are painted in its own tile according to its own box, and none of them is lit.
#[test]
fn connection_points_on_behind_are_painted_in_the_window_behind_alone() {
    let mut w = two_windows();
    let t = tokens(&w);
    turn(&mut w, 1, "view.connectionPoints", true);
    show(&mut w, 2);
    move_to(&mut w, pos2(0.0, 0.0));
    w.rest();
    let behind = crosses(&w, 1);
    let front = crosses(&w, 2);
    assert_eq!(count_of(&front, t.glue_point), 0, "the box off in the window in front paints no cross");
    assert_eq!(count_of(&behind, t.glue_point), 10, "the five points of the rectangle in the window behind are two arms each");
    assert_eq!(count_of(&behind, t.glue_on), 0, "no cross is lit in the window behind");
    assert_eq!(w.state().ui_panics(), 0);
}

/// With the box off in the window behind and on in the one in front, the crosses are in front alone.
#[test]
fn connection_points_off_behind_are_not_painted_while_the_window_in_front_shows_its_own() {
    let mut w = two_windows();
    let t = tokens(&w);
    turn(&mut w, 2, "view.connectionPoints", true);
    move_to(&mut w, pos2(0.0, 0.0));
    w.rest();
    assert_eq!(count_of(&crosses(&w, 1), t.glue_point), 0, "the box off in the window behind paints no cross");
    assert_eq!(count_of(&crosses(&w, 2), t.glue_point), 10, "the five points of the rectangle in the window in front are two arms each");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window behind shows another page: its crosses are those of the shapes of that page, none of the page in front.
#[test]
fn connection_points_of_a_window_behind_on_another_page_are_that_pages() {
    let mut w = drawing_window(SIZE);
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    let added = w.state_mut().execute("page.add", &json!({})).unwrap();
    let second = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    w.rest();
    w.state_mut().execute("shape.drop", &json!({"master": "circle", "page": second, "x": 5.0, "y": 4.0})).unwrap();
    w.rest();
    new_view(&mut w);
    show(&mut w, 1);
    run_command(&mut w, "page.select", json!({"id": second}));
    turn(&mut w, 1, "view.connectionPoints", true);
    show(&mut w, 2);
    run_command(&mut w, "window.arrangeAll", json!({}));
    move_to(&mut w, pos2(0.0, 0.0));
    w.rest();
    assert_eq!((entry(&w, 1)["page"].clone(), entry(&w, 2)["page"].clone()), (json!(second), json!(1)));
    let t = tokens(&w);
    let behind = crosses(&w, 1);
    assert_eq!(count_of(&crosses(&w, 2), t.glue_point), 0, "the box off in the window in front paints no cross");
    assert_eq!(count_of(&behind, t.glue_point), 18, "the nine points of the circle on the page behind are two arms each");
    assert_eq!(count_of(&behind, t.glue_on), 0, "no cross is lit in the window behind");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The window of a group behind shows the connection points of its members alone, not of the shapes on the page beside them.
#[test]
fn connection_points_in_the_window_of_a_group_behind_are_its_members_alone() {
    let mut w = drawing_window(SIZE);
    let rectangle = drop_shape(&mut w, "rectangle", 1, 2.5, 3.0);
    let circle = drop_shape(&mut w, "circle", 1, 4.5, 3.0);
    let _beside = drop_shape(&mut w, "circle", 1, 7.5, 4.0);
    let made = w.state_mut().execute("shape.group", &json!({"ids": [rectangle, circle], "page": 1})).unwrap();
    let group = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    w.rest();
    let opened = w.state_mut().execute("window.openGroup", &json!({"id": group, "page": 1})).unwrap();
    let group_view = opened["view"].as_u64().unwrap();
    w.rest();
    turn(&mut w, group_view, "view.connectionPoints", true);
    show(&mut w, 1);
    run_command(&mut w, "window.arrangeAll", json!({}));
    move_to(&mut w, pos2(0.0, 0.0));
    w.rest();
    let t = tokens(&w);
    let behind = crosses(&w, group_view);
    assert_eq!(count_of(&crosses(&w, 1), t.glue_point), 0, "the box off in the window in front paints no cross");
    assert_eq!(count_of(&behind, t.glue_point), 28, "the five points of the rectangle and the nine of the circle in the group, two arms each");
    assert_eq!(count_of(&behind, t.glue_on), 0, "no cross is lit in the window of the group behind");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A shape added in the window in front is drawn with its connection points in the window behind in the next frames.
#[test]
fn a_shape_added_in_the_window_in_front_gets_its_crosses_in_the_window_behind() {
    let mut w = two_windows();
    let t = tokens(&w);
    turn(&mut w, 1, "view.connectionPoints", true);
    show(&mut w, 2);
    move_to(&mut w, pos2(0.0, 0.0));
    w.rest();
    assert_eq!(count_of(&crosses(&w, 1), t.glue_point), 10, "the one shape first");
    drop_shape(&mut w, "circle", 1, 7.0, 4.0);
    assert_eq!(count_of(&crosses(&w, 1), t.glue_point), 28, "the circle added in front has its nine points drawn behind");
    assert_eq!(count_of(&crosses(&w, 2), t.glue_point), 0, "the box of the window in front is still off");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A still frame with the box on behind reads no shape again, and with the box off nothing is read.
#[test]
fn a_still_frame_with_connection_points_on_behind_reads_nothing_new() {
    let dir = TempDir::new("window-boxes-behind-cost");
    let path = fixture::write(dir.path(), "points.vsdx", &fixture::pointed_instances_vsdx(4, 400, None));
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "file.open", json!({"path": path.to_str().unwrap()}));
    new_view(&mut w);
    run_command(&mut w, "window.arrangeAll", json!({}));
    turn(&mut w, 1, "view.connectionPoints", true);
    show(&mut w, 2);
    run_command(&mut w, "window.arrangeAll", json!({}));
    move_to(&mut w, pos2(0.0, 0.0));
    w.rest();
    work::reset();
    w.step();
    let still = work::work();
    assert_eq!(still.scene_shapes_read, 0, "a still frame reads no shape again: {still:?}");
    assert!(still.points_marked > 0, "the crosses are painted from the kept scene: {still:?}");
    turn(&mut w, 1, "view.connectionPoints", false);
    show(&mut w, 2);
    run_command(&mut w, "window.arrangeAll", json!({}));
    work::reset();
    w.step();
    let off = work::work();
    assert_eq!((off.scene_shapes_read, off.points_marked), (0, 0), "with the box off nothing is read: {off:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two windows side by side, each with other boxes, with either in front and in both themes. Written to the folder `BOXES_SHOTS` names.
#[test]
#[ignore = "writes pictures of two windows with their own boxes to BOXES_SHOTS, for a person to look at"]
fn a_look_at_the_boxes_of_two_windows() {
    let dir = PathBuf::from(std::env::var_os("BOXES_SHOTS").expect("BOXES_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let app = DiacraftApp::new(landscape_session(), None).with_view_drawers(bundled_drawer, true);
    let mut w = fast_window_with(app, [1400.0, 900.0], textures.clone());
    w.rest();
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    w.rest();
    add_guide(&mut w, "vertical", 4.0);
    run_command(&mut w, "page.size", json!({"width": 20.0, "height": 7.5}));
    new_view(&mut w);
    run_command(&mut w, "window.arrangeAll", json!({}));
    for (command, on) in
        [("view.rulers", false), ("view.grid", false), ("view.guides", false), ("view.pageBreaks", true), ("view.connectionPoints", true)]
    {
        run_command(&mut w, command, json!({"on": on}));
    }
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    for theme in ["light", "dark"] {
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        for front_one in [1, 2] {
            show(&mut w, front_one);
            for _ in 0..20 {
                w.step();
            }
            w.rest();
            save_png(&dir.join(format!("boxes-window{front_one}-in-front-{theme}.png")), paint(&w, &textures));
        }
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The window in front says whether a guide holds what is dragged onto it: a guide that it hides pulls and holds nothing, though the drawing's first window shows it, and the other way round.
#[test]
fn a_guide_that_the_window_in_front_hides_pulls_and_holds_nothing() {
    for hidden_in in [0, 1] {
        let mut w = two_windows();
        run_command(&mut w, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
        let views: Vec<u64> = state(&w)["views"]["list"].as_array().unwrap().iter().map(|v| v["view"].as_u64().unwrap()).collect();
        turn(&mut w, views[hidden_in], "view.guides", false);
        for (n, view) in views.iter().enumerate() {
            show(&mut w, *view);
            let doc = w.state().session().document().unwrap();
            let shape = doc.page(1).unwrap().shapes.iter().find(|s| s.kind != diacraft_doc::ShapeType::Guide).unwrap().id;
            let (from, to) = (at(&w, 3.0, 3.0), at(&w, 4.03, 3.0));
            press_and_drag(&mut w, from, to);
            button(&mut w, to, false);
            w.rest();
            let rows = w.state().session().document().unwrap().page(1).unwrap().connects.iter().filter(|c| c.from_sheet == shape).count();
            assert_eq!(rows, usize::from(n != hidden_in), "hidden in window {hidden_in}, dragged in window {n}");
            run_command(&mut w, "edit.undo", json!({}));
        }
    }
}
