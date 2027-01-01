use super::*;
use diacraft_testkit::fixtures::blank_session;
use egui::{pos2, vec2};
use serde_json::json;

const ROOM: Rect = Rect::from_min_max(pos2(200.0, 150.0), pos2(1200.0, 850.0));

/// A window with a drawing of two views, 1 and 2, and a second drawing with the view 3, which is in front. No frame was drawn.
fn three_windows() -> DiacraftApp {
    let mut app = DiacraftApp::new(blank_session(), None);
    app.ui.canvas_rect = Some(app.drawing_part(ROOM));
    app.execute("window.newView", &json!({})).unwrap();
    app.add_drawing(blank_session()).unwrap();
    app
}

/// The windows that have a tile, by their places.
fn row(app: &DiacraftApp) -> Vec<ViewId> {
    app.drawings.tiles.layout.places.iter().copied().flatten().collect()
}

/// The same from the back to the front.
fn from_the_back(app: &DiacraftApp) -> Vec<ViewId> {
    app.drawings.tiles.layout.seats.iter().map(|seat| seat.tab.view).collect()
}

#[test]
fn nothing_stands_together_until_it_is_asked_for() {
    let app = three_windows();
    assert!(!app.drawings.tiles.is_on());
    assert_eq!(app.tiles_state(), json!({"arrangement": "tabs", "list": [], "inTabs": []}));
}

/// The state says at once where the windows will stand, before a frame has drawn them, and each has its drawing area.
#[test]
fn the_answer_of_the_command_has_every_place() {
    let mut app = three_windows();
    let state = app.execute("window.arrangeAll", &json!({})).unwrap();
    assert_eq!(state["tiles"]["arrangement"], "side_by_side");
    assert_eq!(row(&app), [1, 2, 3], "in the order of the tabs");
    let list = state["tiles"]["list"].as_array().unwrap();
    assert_eq!(list.last().unwrap()["view"], 3, "the last is in front: {list:?}");
    let front = app.ui.canvas_rect.unwrap();
    assert!(front.left() > ROOM.left() + 600.0 && front.right() <= ROOM.right(), "the front has the third column: {front:?}");
    let first = app.all_tabs()[0];
    let area = app.in_window(first, |app| app.ui.canvas_rect.unwrap()).unwrap();
    assert!(area.right() < front.left(), "and the first another: {area:?}");
}

/// The window lent to the fields has its own page, zoom and selection there, and everything is as it was afterwards, also when the work on it panics.
#[test]
fn a_window_lent_to_the_fields_goes_back() {
    let mut app = three_windows();
    app.show_view_of_row(1);
    app.ui.edit.tool = crate::edit::Tool::Connector;
    app.ui.canvas_rect = Some(Rect::from_min_size(pos2(1.0, 1.0), vec2(100.0, 100.0)));
    let second = app.all_tabs()[1];
    let front = app.drawings.front();
    let seen = app.in_window(second, |app| {
        app.ui.canvas_rect = None;
        (app.ui.drawing_views.lent, app.ui.edit.tool)
    });
    assert_eq!(seen, Some((Some(2), crate::edit::Tool::Connector)), "the tool is the window's");
    assert_eq!((app.ui.drawing_views.lent, app.ui.drawing_views.active(), app.ui.edit.tool), (None, 1, crate::edit::Tool::Connector));
    assert_eq!(app.ui.canvas_rect.map(|rect| rect.width()), Some(100.0));
    for tab in app.all_tabs() {
        let caught = app.guarded(&egui::Context::default(), "window", |app| {
            app.in_window(tab, |app| {
                app.ui.canvas_rect = None;
                panic!("in the middle of a tile")
            })
        });
        assert!(caught.is_none_or(|made: Option<()>| made.is_none()));
        if tab.view != 1 {
            assert_eq!(app.ui.canvas_rect.map(|rect| rect.width()), Some(100.0), "the front is back in its place after {tab:?}");
        }
        assert_eq!((app.drawings.front(), app.drawings.held(), app.ui.drawing_views.lent), (front, front, None));
        app.ui.canvas_rect = Some(Rect::from_min_size(pos2(1.0, 1.0), vec2(100.0, 100.0)));
    }
}

/// A cascade has the windows from the one longest behind to the one in front, which takes the last place. One that comes to the front keeps its place and lies over the others there, and one
/// that is opened has them all laid out anew.
#[test]
fn a_cascade_has_the_window_in_front_last() {
    let mut app = three_windows();
    app.show_view_of_row(1);
    app.execute("window.cascade", &json!({})).unwrap();
    assert_eq!((row(&app), from_the_back(&app)), (vec![3, 2, 1], vec![3, 2, 1]));
    app.show_view_of_row(2);
    assert_eq!((row(&app), from_the_back(&app)), (vec![3, 2, 1], vec![3, 1, 2]));
    app.execute("window.newView", &json!({})).unwrap();
    assert_eq!((row(&app), from_the_back(&app)), (vec![3, 1, 2, 4], vec![3, 1, 2, 4]));
}

/// The windows that have no room are those longest behind, over all drawings, and one of them that comes to the front takes the tile of the one longest behind.
#[test]
fn the_windows_longest_behind_have_no_tile() {
    let mut app = three_windows();
    for view in [2, 1, 3] {
        app.show_view_of_row(view);
    }
    app.execute("window.arrangeAll", &json!({})).unwrap();
    app.seat_windows(Rect::from_min_size(ROOM.min, vec2(400.0, 200.0)));
    assert_eq!((row(&app), app.tiles_state()["inTabs"].clone()), (vec![1, 3], json!([2])));
    app.show_view_of_row(2);
    assert_eq!((row(&app), app.tiles_state()["inTabs"].clone()), (vec![2, 3], json!([1])));
}

#[test]
fn a_large_window_ends_the_tiling_for_all() {
    let mut app = three_windows();
    assert!(app.execute("window.maximizeView", &json!({})).unwrap_err().to_string().contains("the window in front fills the drawing area"));
    app.execute("window.arrangeAll", &json!({"tiling": "stacked"})).unwrap();
    let state = app.execute("window.maximizeView", &json!({"view": 2})).unwrap();
    assert_eq!((&state["tiles"]["arrangement"], &state["views"]["active"]), (&json!("tabs"), &json!(2)));
    for tab in app.all_tabs() {
        let area = app.in_window(tab, |app| app.ui.canvas_rect).unwrap();
        assert_eq!(area, Some(app.drawing_part(ROOM)), "{tab:?} has the whole area again");
    }
}

#[test]
fn one_window_left_ends_the_tiling() {
    let mut app = three_windows();
    app.execute("window.arrangeAll", &json!({})).unwrap();
    app.execute("window.closeDrawing", &json!({"discard": true})).unwrap();
    app.seat_windows(ROOM);
    assert_eq!(app.drawings.tiles.layout.places, [Some(1), Some(2), None], "the others stay where they are, and its place is free");
    app.execute("window.arrangeAll", &json!({})).unwrap();
    assert_eq!(app.drawings.tiles.layout.places, [Some(1), Some(2)], "until they are put together again");
    app.execute("window.closeView", &json!({})).unwrap();
    app.seat_windows(ROOM);
    assert!(!app.drawings.tiles.is_on());
    for command in ["window.arrangeAll", "window.cascade"] {
        app.execute(command, &json!({})).unwrap();
        assert!(!app.drawings.tiles.is_on(), "{command} of one window changes nothing");
    }
}

#[test]
fn a_tiling_that_is_none_is_refused_in_words() {
    let mut app = three_windows();
    for wrong in [json!("diagonal"), json!(3), json!("cascade")] {
        let words = app.execute("window.arrangeAll", &json!({"tiling": wrong})).unwrap_err().to_string();
        assert!(words.contains("`tiling` must be side_by_side or stacked"), "{words}");
    }
    assert!(!app.drawings.tiles.is_on());
}

/// The person is told once how many windows stay in their tabs, and again only when it is another number.
#[test]
fn windows_with_no_room_are_said_once() {
    let mut app = three_windows();
    app.execute("window.arrangeAll", &json!({})).unwrap();
    assert!(!app.tell_of_those_with_no_room());
    let small = Rect::from_min_size(ROOM.min, vec2(400.0, 200.0));
    app.seat_windows(small);
    assert!(app.tell_of_those_with_no_room() && app.notice.take().is_some());
    assert_eq!(app.tiles_state()["inTabs"], json!([1]), "the one longest behind");
    app.seat_windows(small);
    assert!(!app.tell_of_those_with_no_room(), "it is not said in every frame");
}
