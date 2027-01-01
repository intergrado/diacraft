//! The windows side by side, one above the other and overlapped (View, Window, Arrange All and Cascade): where they stand, which one takes the input, and that no other changes.

use diacraft_engine::draw::text_view;
use diacraft_testkit::fixtures::landscape_session;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, Rect, TouchPhase, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use super::strip::{beside, front, new_view, show, state, tab_rect};
use crate::canvas::touch::{Hand, later, settle};
use crate::edit::text::editing::{at, drag_tile_to, key, type_text};
use crate::files::saving::{ctrl, ctrl_shift};
use crate::support::{Rest, Window, button, click, colour_at, drag, drawing_window, elements_named, fast_window, move_to, press, run_command};

const SIZE: [f32; 2] = [1200.0, 800.0];

fn arrange(w: &mut Window) {
    run_command(w, "window.arrangeAll", json!({}));
}

/// The windows that have a tile in the last frame, each with it, from the left and from the top.
pub(crate) fn tiles(w: &Window) -> Vec<(u64, Rect)> {
    let of_a_window = |name: &str| name.strip_prefix("tile.").and_then(|id| id.parse().ok());
    let mut tiles: Vec<(u64, Rect)> =
        elements_named(w, "tile.").into_iter().filter_map(|(name, rect, _)| of_a_window(&name).map(|id| (id, rect))).collect();
    tiles.sort_by(|a, b| (a.1.left(), a.1.top()).partial_cmp(&(b.1.left(), b.1.top())).unwrap());
    tiles
}

pub(crate) fn tile(w: &Window, view: u64) -> Rect {
    tiles(w).into_iter().find(|(id, _)| *id == view).unwrap_or_else(|| panic!("window {view} has no tile: {:?}", tiles(w))).1
}

pub(crate) fn strip(w: &Window, view: u64) -> Rect {
    w.state().element(&format!("tile.{view}.strip")).unwrap_or_else(|| panic!("no strip of {view}")).rect
}

fn arrangement(w: &Window) -> Value {
    state(w)["tiles"]["arrangement"].clone()
}

/// Drops a rectangle on the first page of the drawing in front and gives its `ID`.
fn drop_one(w: &mut Window, x: f64, y: f64) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn shapes(w: &Window) -> usize {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.len()
}

/// The page and the zoom of the window `view` of the drawing in front.
fn page_and_zoom(w: &Window, view: u64) -> (Value, Value) {
    let views = state(w)["views"]["list"].as_array().unwrap().clone();
    let entry = views.iter().find(|entry| entry["view"] == view).unwrap_or_else(|| panic!("no window {view}"));
    (entry["page"].clone(), entry["zoomPercent"].clone())
}

/// What was painted in `room` in the last frame, each thing with the part of it that shows.
pub(crate) fn painted_in(w: &Window, room: Rect) -> String {
    let of = |clipped: &&egui::epaint::ClippedShape| room.contains_rect(clipped.clip_rect) && clipped.clip_rect.is_positive();
    w.output().shapes.iter().filter(of).map(|clipped| format!("{:?}\n", clipped.shape)).collect()
}

/// Two drawings stand side by side: each has half of the drawing area, its page is fitted to its half, and the one in front takes the pointer.
#[test]
fn two_drawings_stand_side_by_side() {
    let mut w = drawing_window(SIZE);
    drop_one(&mut w, 3.0, 3.0);
    beside(&mut w);
    // The drawing area with the column of its right scroll bar, which is all the windows share.
    let mut whole = w.state().element("canvas").unwrap().rect;
    whole.max.x = w.state().element("canvas.scroll.y").unwrap().rect.right();
    arrange(&mut w);
    let found = tiles(&w);
    assert_eq!(found.iter().map(|(view, _)| *view).collect::<Vec<_>>(), [1, 2]);
    let (left, right) = (found[0].1, found[1].1);
    assert!((left.width() - right.width()).abs() <= 1.0 && left.right() == right.left(), "{left:?} {right:?}");
    assert!((left.top(), left.bottom()) == (right.top(), right.bottom()) && right.right() == whole.right(), "{left:?} {right:?} in {whole:?}");
    let canvas = w.state().element("canvas").unwrap().rect;
    assert!(right.contains_rect(canvas), "the drawing in front is drawn in its tile: {canvas:?} in {right:?}");
    let list = state(&w)["tiles"]["list"].clone();
    assert_eq!(list[1], json!({"view": 2, "drawing": 2, "rect": [right.left(), right.top(), right.width(), right.height()]}));
    assert!(painted_in(&w, left).len() > 200, "the other drawing is painted");
    assert_eq!((front(&w), w.state().ui_panics()), ((2, 2), 0));
}

/// The places are filled from the window that lies lowest to the one in front, which comes last: row by row side by side, column by column one above the other, and one step farther down and right
/// for each in a cascade. So the front window stands at the lower right.
#[test]
fn the_window_in_front_stands_last_whichever_way_the_windows_stand() {
    for (command, tiling) in [("window.arrangeAll", None), ("window.arrangeAll", Some("stacked")), ("window.cascade", None)] {
        let mut w = drawing_window(SIZE);
        for _ in 0..3 {
            beside(&mut w);
        }
        show(&mut w, 2);
        run_command(&mut w, command, tiling.map_or_else(|| json!({}), |tiling| json!({ "tiling": tiling })));
        let [one, three, four, two] = [1, 3, 4, 2].map(|view| tile(&w, view));
        match (command, tiling) {
            ("window.arrangeAll", None) => {
                assert!(one.top() == three.top() && one.left() < three.left(), "{one:?} {three:?}");
                assert!(four.top() > one.top() && four.left() == one.left(), "{one:?} {four:?}");
                assert!(two.top() == four.top() && two.left() == three.left(), "{two:?} {four:?} {three:?}");
            }
            ("window.arrangeAll", Some(_)) => {
                assert!(one.left() == three.left() && one.top() < three.top(), "{one:?} {three:?}");
                assert!(four.left() > one.left() && four.top() == one.top(), "{one:?} {four:?}");
                assert!(two.left() == four.left() && two.top() == three.top(), "{two:?} {four:?} {three:?}");
            }
            _ => assert!(one.left() < three.left() && three.left() < four.left() && four.left() < two.left(), "{one:?} {three:?} {four:?} {two:?}"),
        }
    }
}

/// Ctrl+Shift+F7 puts them one above the other, Alt+F7 and Ctrl+Alt+F7 one over the other, Shift+F7 side by side again, and Ctrl+F10 makes the one in front large.
#[test]
fn the_keys_put_the_windows_together() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    let keys = [
        (Key::F7, ctrl_shift(), "stacked"),
        (Key::F7, Modifiers::ALT, "cascade"),
        (Key::F7, Modifiers::SHIFT, "side_by_side"),
        (Key::F7, ctrl() | Modifiers::ALT, "cascade"),
        (Key::F10, ctrl(), "tabs"),
    ];
    for (pressed, modifiers, word) in keys {
        key(&mut w, pressed, modifiers);
        assert_eq!(arrangement(&w), word, "{modifiers:?}");
        assert_eq!(tiles(&w).is_empty(), word == "tabs");
    }
    key(&mut w, Key::F7, ctrl_shift());
    let (upper, lower) = (tile(&w, 1), tile(&w, 2));
    assert!(upper.bottom() == lower.top() && upper.width() == lower.width(), "{upper:?} {lower:?}");
}

/// The ribbon's buttons work with several windows, and with one they change nothing.
#[test]
fn the_ribbon_has_both_commands() {
    let mut w = drawing_window([1500.0, 800.0]);
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    let canvas = w.state().element("canvas").unwrap().rect;
    for button in ["ribbon.View.WindowsArrangeAll", "ribbon.View.WindowsCascade"] {
        press(&mut w, button);
        assert_eq!((arrangement(&w), w.state().element("canvas").unwrap().rect), (json!("tabs"), canvas), "{button}");
    }
    new_view(&mut w);
    press(&mut w, "ribbon.View.WindowsArrangeAll");
    assert_eq!(arrangement(&w), "side_by_side");
    press(&mut w, "ribbon.View.WindowsCascade");
    assert_eq!(arrangement(&w), "cascade");
}

/// Two drawings side by side, each with a shape, the first scrolled and at another zoom, and the second in front. → the first drawing's shape, and where its middle is on the screen.
fn a_shape_behind(w: &mut Window) -> (u32, Pos2) {
    let shape = drop_one(w, 5.0, 4.0);
    beside(w);
    let own = drop_one(w, 2.0, 2.0);
    run_command(w, "edit.select", json!({"ids": [own]}));
    arrange(w);
    show(w, 1);
    run_command(w, "view.zoom", json!({"percent": 90}));
    run_command(w, "edit.select", json!({"ids": []}));
    let middle = at(w, 5.0, 4.0);
    show(w, 2);
    assert_eq!(front(w), (2, 2));
    (shape, middle)
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// A click on a shape in another tile brings its window to the front and selects the shape, with one press. A click on its paper brings it to the front and takes the selection there away.
#[test]
fn a_press_on_another_tile_acts_in_its_window() {
    let mut w = drawing_window(SIZE);
    let (shape, middle) = a_shape_behind(&mut w);
    let before = tiles(&w);
    click(&mut w, middle);
    w.rest();
    assert_eq!((front(&w), w.state().selection()), ((1, 1), &[shape][..]));
    assert_eq!(tiles(&w), before, "no tile moved");
    show(&mut w, 2);
    assert!(w.state().selection().len() == 1, "the shape selected there before stays selected");
    show(&mut w, 1);
    show(&mut w, 2);
    let paper = middle + vec2(0.0, 150.0);
    click(&mut w, paper);
    w.rest();
    assert_eq!(front(&w), (1, 1));
    assert!(w.state().selection().is_empty(), "nothing is selected on the paper: {:?}", w.state().selection());
    assert_eq!(steps(&w), 1, "and nothing was changed");
}

/// A press on a shape in another tile that goes on as a drag moves the shape there, by the way of the pointer in that window's zoom, in one step.
#[test]
fn a_drag_that_begins_in_another_tile_moves_its_shape() {
    let mut w = drawing_window(SIZE);
    let (shape, middle) = a_shape_behind(&mut w);
    let place = |w: &Window| {
        let frame = diacraft_engine::draw::shape_frame(w.state().session().document().unwrap(), 1, shape).unwrap();
        at(w, frame.x + frame.width / 2.0, frame.y + frame.height / 2.0)
    };
    drag(&mut w, middle, vec2(60.0, 40.0));
    w.rest();
    assert_eq!((front(&w), steps(&w)), ((1, 1), 2));
    let now = place(&w);
    assert!(now.distance(middle + vec2(60.0, 40.0)) < 14.0, "it went with the pointer, but for the snap: {now:?} from {middle:?}");
    show(&mut w, 2);
    assert_eq!(steps(&w), 1, "the other drawing has no step");
}

/// The first click of a double click on a shape in another tile brings the window to the front, and the second opens its text there, as in the window in front.
#[test]
fn a_double_click_on_a_shape_in_another_tile_opens_its_text() {
    let mut w = fast_two();
    show(&mut w, 1);
    drop_one(&mut w, 5.0, 4.0);
    arrange(&mut w);
    let middle = at(&w, 5.0, 4.0);
    show(&mut w, 2);
    click(&mut w, middle);
    button(&mut w, middle, true);
    button(&mut w, middle, false);
    w.rest();
    assert_eq!((front(&w).0, state(&w)["editingText"].clone()), (1, json!(true)));
}

/// Each window keeps its page, its zoom and its selection, and the wheel turns the window under the pointer, behind as in front.
#[test]
fn zoom_and_scroll_turn_the_window_under_the_pointer() {
    let mut w = drawing_window(SIZE);
    new_view(&mut w);
    arrange(&mut w);
    let first = page_and_zoom(&w, 1);
    run_command(&mut w, "view.zoom", json!({"percent": 150}));
    assert_eq!(page_and_zoom(&w, 1), first, "the zoom of the other window stays");
    assert_eq!(page_and_zoom(&w, 2).1, 150.0);
    let turn = |w: &mut Window, over: Pos2| {
        move_to(w, over);
        let page = w.state().screen_point_at((0.0, 0.0)).unwrap();
        w.input_mut().events.push(Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, -60.0),
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: MouseWheelSource::Unknown,
        });
        w.rest();
        w.state().screen_point_at((0.0, 0.0)).unwrap() - page
    };
    show(&mut w, 1);
    let behind = w.state().screen_point_at((0.0, 0.0)).unwrap();
    show(&mut w, 2);
    let (other, own) = (tile(&w, 1).center(), tile(&w, 2).center());
    assert_eq!(turn(&mut w, other), vec2(0.0, 0.0), "over the other tile the window in front does not turn");
    show(&mut w, 1);
    assert!(w.state().screen_point_at((0.0, 0.0)).unwrap().y < behind.y - 20.0, "over the other tile the window behind turns");
    assert_eq!(page_and_zoom(&w, 1), first, "and keeps its zoom");
    show(&mut w, 2);
    assert!(turn(&mut w, own).y < -20.0, "over its own tile the window in front does");
}

/// A shape moved in one window of a drawing is where it was moved to in the other in the next frames, and the window behind keeps its own page and selection.
#[test]
fn a_change_shows_in_the_other_window_of_the_drawing() {
    let mut w = drawing_window(SIZE);
    drop_one(&mut w, 3.0, 3.0);
    new_view(&mut w);
    arrange(&mut w);
    let other = tile(&w, 1);
    let before = painted_in(&w, other);
    let requested = |w: &mut Window| {
        show(w, 1);
        let state = w.state().picture_state();
        show(w, 2);
        (state["requested"].as_u64().unwrap(), state["shown"]["litPixels"].as_u64().unwrap())
    };
    let (_, lit) = requested(&mut w);
    drop_one(&mut w, 6.0, 5.0);
    let after = painted_in(&w, other);
    assert_ne!(before, after, "the tile is painted with another picture");
    let (asked, lit_now) = requested(&mut w);
    assert!(lit_now > lit, "which has the new shape: {lit} then {lit_now} pixels");
    for _ in 0..5 {
        w.step();
    }
    assert_eq!(requested(&mut w).0, asked, "and a window at rest asks for no more pictures");
}

/// What is typed goes to the drawing in front, and is sent when another tile is pressed. Undo takes back the step of the drawing in front alone.
#[test]
fn typing_and_undo_stay_with_their_drawing() {
    let mut w = drawing_window(SIZE);
    let first = drop_one(&mut w, 5.0, 4.0);
    beside(&mut w);
    let second = drop_one(&mut w, 5.0, 4.0);
    arrange(&mut w);
    let text = |w: &Window, id: u32| text_view(w.state().session().document().unwrap(), 1, id).unwrap().chars;
    run_command(&mut w, "window.editText", json!({"id": second}));
    type_text(&mut w, "right");
    let left = strip(&w, 1).left_center() + vec2(20.0, 0.0);
    click(&mut w, left);
    w.rest();
    assert_eq!((front(&w), text(&w, first)), ((1, 1), String::new()));
    run_command(&mut w, "window.editText", json!({"id": first}));
    type_text(&mut w, "left");
    show(&mut w, 2);
    assert_eq!(text(&w, second), "right");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(text(&w, second), "");
    show(&mut w, 1);
    assert_eq!(text(&w, first), "left", "the other drawing keeps its text");
}

/// A double click on a strip, in front or not, gives its window the whole drawing area, and so does the button at its end.
#[test]
fn a_double_click_on_a_strip_makes_the_window_large() {
    for (view, by_button) in [(1, false), (2, false), (1, true), (2, true)] {
        let mut w = fast_two();
        let whole = w.state().element("canvas").unwrap().rect;
        arrange(&mut w);
        if by_button {
            press(&mut w, &format!("tile.{view}.maximize"));
        } else {
            let on = strip(&w, view).left_center() + vec2(20.0, 0.0);
            click(&mut w, on);
            button(&mut w, on, true);
            button(&mut w, on, false);
        }
        w.rest();
        assert_eq!((arrangement(&w), front(&w).1), (json!("tabs"), view), "window {view}, by its button: {by_button}");
        assert_eq!(w.state().element("canvas").unwrap().rect, whole);
        assert!(tiles(&w).is_empty());
    }
}

/// Clicks `on` twice, the second release `frames` frames after the first release.
fn two_clicks_after(w: &mut Window, on: Pos2, frames: usize) {
    click(w, on);
    for _ in 0..frames.saturating_sub(2) {
        w.step();
    }
    button(w, on, true);
    button(w, on, false);
}

#[test]
fn a_double_click_on_a_cascade_strip_counts_after_almost_half_a_second() {
    let mut w = fast_cascade();
    let on = strip(&w, 2).left_center() + vec2(20.0, 0.0);
    two_clicks_after(&mut w, on, 27);
    w.rest();
    assert_eq!((arrangement(&w), front(&w).1), (json!("tabs"), 2), "two clicks 0.45 s apart are a double click");
    assert!(tiles(&w).is_empty());
}

#[test]
fn a_double_click_on_a_cascade_strip_does_not_count_after_more_than_a_second() {
    let mut w = fast_cascade();
    let on = strip(&w, 2).left_center() + vec2(20.0, 0.0);
    two_clicks_after(&mut w, on, 66);
    w.rest();
    assert_eq!((arrangement(&w), front(&w).1), (json!("cascade"), 2), "clicks 1.1 s apart are two clicks");
    assert_eq!(tiles(&w).len(), 2);
}

#[test]
fn three_quick_clicks_on_a_cascade_strip_make_it_large_once() {
    let mut w = fast_cascade();
    let elsewhere = w.state().element("canvas").unwrap().rect.center();
    let on = strip(&w, 2).left_center() + vec2(20.0, 0.0);
    click(&mut w, elsewhere);
    click(&mut w, on);
    button(&mut w, on, true);
    button(&mut w, on, false);
    w.rest();
    assert_eq!((arrangement(&w), front(&w).1), (json!("tabs"), 2), "the third quick click counts as the double");
    assert!(tiles(&w).is_empty());
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two drawings in a cascade, in a window whose frames are short.
fn fast_cascade() -> Window {
    let mut w = fast_two();
    run_command(&mut w, "window.cascade", json!({}));
    assert_eq!(arrangement(&w), json!("cascade"));
    w
}

/// Two drawings in a window whose frames are short, so that two clicks are a double click.
fn fast_two() -> Window {
    let app = diacraft_ui_egui::DiacraftApp::new(landscape_session(), None);
    let mut w = fast_window(app.with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer()), SIZE);
    w.rest();
    beside(&mut w);
    w
}

/// The strips are named by their windows as the tabs are, with the star of a drawing that is not saved, and the one in front is marked. It is painted unlike the others.
#[test]
fn the_strips_name_the_windows_and_mark_the_one_in_front() {
    let mut w = drawing_window(SIZE);
    drop_one(&mut w, 3.0, 3.0);
    beside(&mut w);
    arrange(&mut w);
    let toggled = |w: &Window, name: &str| w.get_by_role_and_label(Role::Button, name).accesskit_node().toggled();
    assert_eq!((toggled(&w, "*Drawing1"), toggled(&w, "Drawing2")), (Some(Toggled::False), Some(Toggled::True)));
    let (behind, in_front) = (strip(&w, 1), strip(&w, 2));
    let fill = |w: &Window, strip: Rect| colour_at(w, pos2(strip.center().x, strip.top() + 2.0)).map(|part| (part * 255.0).round() as u8);
    let (dim, bright) = (fill(&w, behind), fill(&w, in_front));
    assert_ne!(dim, bright);
    show(&mut w, 1);
    assert_eq!((fill(&w, behind), fill(&w, in_front)), (bright, dim), "the look goes with the window in front");
}

/// A new drawing comes in front in a tile. A closed window leaves the others where they are, and the next that is opened takes the free place. With one left the drawing area is whole again.
#[test]
fn a_closed_window_leaves_its_place_to_the_next() {
    let mut w = drawing_window(SIZE);
    let whole = w.state().element("canvas").unwrap().rect;
    beside(&mut w);
    arrange(&mut w);
    beside(&mut w);
    assert_eq!(tiles(&w).iter().map(|(view, _)| *view).collect::<Vec<_>>(), [1, 2, 3], "the new drawing stands beside the others");
    assert_eq!(front(&w), (3, 3));
    let three = tiles(&w);
    let cross = w.state().element("view-tab.1.close").unwrap().rect.center();
    click(&mut w, cross);
    w.rest();
    assert_eq!(tiles(&w), three[1..], "the two stay where they were");
    beside(&mut w);
    assert_eq!(tiles(&w), [(4, three[0].1), three[1], three[2]], "the next takes the free place");
    run_command(&mut w, "window.closeDrawing", json!({}));
    arrange(&mut w);
    assert!(tile(&w, 3).width() > three[2].1.width() * 1.4, "Arrange All gives the room to all again");
    run_command(&mut w, "window.closeDrawing", json!({}));
    assert_eq!((tiles(&w), arrangement(&w)), (Vec::new(), json!("tabs")));
    assert_eq!(w.state().element("canvas").unwrap().rect, whole, "the last window is the only one, as it was at the start");
}

/// In a small window the windows that have no room stay in their tabs, and the status bar says so. A window brought to the front by its tab takes the place of the one longest behind.
#[test]
fn a_small_window_has_fewer_tiles() {
    let mut w = drawing_window([640.0, 480.0]);
    for _ in 0..5 {
        new_view(&mut w);
    }
    arrange(&mut w);
    let shown = tiles(&w);
    assert!((2..6).contains(&shown.len()), "{shown:?} in {:?}", w.state().element("canvas"));
    assert!(shown.iter().all(|(_, tile)| tile.width() >= 169.0 && tile.height() >= 199.0), "{shown:?}");
    let words = w.state().notice().unwrap_or_default().to_owned();
    assert!(words.contains("no room beside the others"), "{words}");
    let without = state(&w)["tiles"]["inTabs"].as_array().unwrap().iter().map(|view| view.as_u64().unwrap()).collect::<Vec<_>>();
    assert_eq!(without.len() + shown.len(), 6);
    show(&mut w, without[0]);
    assert!(tiles(&w).iter().any(|(view, _)| *view == without[0]), "the window in front always has a tile");
    assert_eq!(tiles(&w).len(), shown.len());
    assert!(tab_rect(&w, without[0]).is_positive());
    assert_eq!(w.state().ui_panics(), 0);
}

/// A master let go over another tile lands in the drawing of that tile, where the pointer is, and that drawing comes to the front. The drawing that was in front is as it was.
#[test]
fn a_master_lands_in_the_tile_it_is_let_go_on() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    arrange(&mut w);
    drag_tile_to(&mut w, "Rectangle", 5.0, 4.0);
    assert_eq!((front(&w).0, shapes(&w)), (2, 1), "over its own tile it lands as ever");
    let master = w.state().element("shapes.tile.Rectangle").unwrap().rect.center();
    let other = tile(&w, 1).center();
    drag(&mut w, master, other - master);
    w.rest();
    assert_eq!((front(&w), shapes(&w)), ((1, 1), 1));
    let shape = w.state().selection()[0];
    let made = diacraft_engine::draw::shape_frame(w.state().session().document().unwrap(), 1, shape).unwrap();
    let middle = at(&w, made.x + made.width / 2.0, made.y + made.height / 2.0);
    assert!(middle.distance(other) < 12.0, "it stands where it was let go, but for the snap: {middle:?} for {other:?}");
    show(&mut w, 2);
    assert_eq!(shapes(&w), 1);
}

/// Shapes dragged over another tile are not carried there: the pointer says so, and let go there they stay where they were.
#[test]
fn shapes_are_not_dragged_into_another_tile() {
    let mut w = drawing_window(SIZE);
    drop_one(&mut w, 3.0, 3.0);
    beside(&mut w);
    drop_one(&mut w, 5.0, 4.0);
    arrange(&mut w);
    let before = steps(&w);
    let (from, to) = (at(&w, 5.0, 4.0), tile(&w, 1).center());
    move_to(&mut w, from);
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    assert_eq!(w.output().platform_output.cursor_icon, egui::CursorIcon::NoDrop);
    button(&mut w, to, false);
    w.rest();
    assert_eq!((front(&w), steps(&w)), ((2, 2), before));
    show(&mut w, 1);
    assert_eq!(shapes(&w), 1, "and nothing landed in the other drawing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Presentation Mode, the File view and the Print view show no tiles, and the windows stand together again afterwards.
#[test]
fn what_is_not_the_drawing_area_shows_no_tiles() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    arrange(&mut w);
    let before = tiles(&w);
    run_command(&mut w, "window.presentation", json!({"on": true}));
    assert!(tiles(&w).is_empty());
    run_command(&mut w, "window.presentation", json!({"on": false}));
    assert_eq!(tiles(&w), before);
    for page in ["Home", "Print"] {
        run_command(&mut w, "window.backstage", json!({"page": page}));
        assert!(tiles(&w).is_empty(), "{page}");
        run_command(&mut w, "window.backstage", json!({"page": "close"}));
        assert_eq!(tiles(&w), before, "{page}");
    }
}

/// A right click on a shape in another tile brings its window to the front, selects the shape and opens its menu there.
#[test]
fn a_right_click_on_another_tile_opens_the_menu_of_its_window() {
    let mut w = drawing_window(SIZE);
    let (shape, middle) = a_shape_behind(&mut w);
    move_to(&mut w, middle);
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos: middle, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
    assert_eq!((front(&w), w.state().selection()), ((1, 1), &[shape][..]));
    assert!(w.state().element("mini_toolbar").is_some(), "the menu is open, with the toolbar of the shapes beside it");
}

/// A finger that taps a shape in another tile selects it there, and one that moves over the paper there moves that window's page.
#[test]
fn a_finger_works_in_the_tile_it_touches() {
    let mut w = drawing_window(SIZE);
    let (shape, middle) = a_shape_behind(&mut w);
    let mut hand = Hand::new();
    hand.down(&mut w, 1, middle);
    hand.up(&mut w, 1, middle);
    settle(&mut w);
    assert_eq!((front(&w), w.state().selection()), ((1, 1), &[shape][..]));
    show(&mut w, 2);
    later(&mut w, std::time::Duration::from_secs(2));
    let paper = middle + vec2(0.0, 150.0);
    hand.down(&mut w, 1, paper);
    for step in 1..=5 {
        hand.to(&mut w, 1, paper + vec2(0.0, -12.0 * step as f32));
        w.step();
    }
    hand.up(&mut w, 1, paper + vec2(0.0, -60.0));
    settle(&mut w);
    assert_eq!(front(&w), (1, 1));
    let moved = at(&w, 5.0, 4.0) - middle;
    assert!(moved.y < -40.0 && moved.x.abs() < 1.0, "the page went with the finger: {moved:?}");
    assert_eq!(steps(&w), 1);
}

/// Painting a window that is not in front leaves no trace in it or in the one in front: after fifty frames in which nothing is pressed the state of both, their documents and the words in
/// the status bar are what they were, and nobody is asked for another picture.
#[test]
fn painting_the_windows_behind_leaves_no_trace() {
    let mut w = drawing_window(SIZE);
    let shape = drop_one(&mut w, 3.0, 3.0);
    new_view(&mut w);
    run_command(&mut w, "view.zoom", json!({"percent": 75}));
    beside(&mut w);
    drop_one(&mut w, 5.0, 4.0);
    show(&mut w, 1);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    arrange(&mut w);
    let every = |w: &mut Window| -> Vec<(Value, Vec<u32>, Value, usize, String)> {
        let seen = [1, 2, 3].map(|view| {
            show(w, view);
            let app = w.state();
            let steps = app.session().history().unwrap().undo_len();
            (app.window_state(), app.selection().to_vec(), app.picture_state(), steps, format!("{:?}", app.session().document().unwrap()))
        });
        seen.to_vec()
    };
    // Which window was in front before which is as it is after a round.
    every(&mut w);
    let before = every(&mut w);
    let (words, front_now) = (w.state().notice().map(str::to_owned), front(&w));
    for _ in 0..50 {
        w.step();
    }
    assert_eq!((w.state().notice().map(str::to_owned), front(&w)), (words, front_now));
    let after = every(&mut w);
    for (at, (before, after)) in before.iter().zip(&after).enumerate() {
        assert_eq!(before.0, after.0, "the state of window {}", at + 1);
        assert!(before == after, "window {} changed", at + 1);
    }
    assert_eq!(w.state().ui_panics(), 0);
}
