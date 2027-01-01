//! The page tabs at the foot of each window that stands beside others, and a window made large and put back.

use egui::{Event, Key, Modifiers, PointerButton, Rect, vec2};
use serde_json::{Value, json};

use super::side_by_side::tiles;
use super::strip::{beside, front, new_view, show, state};
use crate::edit::text::editing::key;
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, drag, drawing_window, elements_named, move_to, press, run_command};

const SIZE: [f32; 2] = [1200.0, 800.0];

/// The page tab of the page `page` of a window behind.
fn tab_behind(w: &Window, view: u64, page: u32) -> Rect {
    let name = format!("tile.{view}.page-tab.{page}");
    w.state().element(&name).unwrap_or_else(|| panic!("no {name}: {:?}", elements_named(w, "tile."))).rect
}

fn tile(w: &Window, view: u64) -> Rect {
    tiles(w).into_iter().find(|(id, _)| *id == view).unwrap().1
}

/// The page that the window `view` of the drawing in front shows.
fn page_of(w: &Window, view: u64) -> Value {
    let views = state(w)["views"]["list"].as_array().unwrap().clone();
    views.iter().find(|entry| entry["view"] == view).unwrap()["page"].clone()
}

/// Two windows of a drawing of three pages side by side, the second in front, each on the first page.
fn two_windows() -> Window {
    let mut w = drawing_window(SIZE);
    for _ in 0..2 {
        run_command(&mut w, "page.add", json!({}));
    }
    run_command(&mut w, "page.select", json!({"id": 1}));
    new_view(&mut w);
    run_command(&mut w, "window.arrangeAll", json!({}));
    w
}

/// Each window has its page tabs at the foot of its tile, and none are left at the foot of the drawing area. With no windows side by side the row is where it was.
#[test]
fn each_window_has_its_page_tabs() {
    let mut w = two_windows();
    let (first, second) = (tile(&w, 1), tile(&w, 2));
    for page in [1, 2, 3] {
        assert!(first.contains_rect(tab_behind(&w, 1, page)), "page {page}");
        assert!(second.contains_rect(w.state().element(&format!("page-tab.{page}")).unwrap().rect), "page {page}");
    }
    assert_eq!(tab_behind(&w, 1, 2).size(), w.state().element("page-tab.2").unwrap().rect.size());
    let status = w.state().element("status.language").map_or(f32::INFINITY, |language| language.rect.top());
    assert!(first.bottom() > status - 12.0, "the tiles reach down to the status bar: {first:?} over {status}");
    run_command(&mut w, "window.maximizeView", json!({}));
    let canvas = w.state().element("canvas").unwrap().rect;
    assert!(w.state().element("page-tab.1").unwrap().rect.top() >= canvas.bottom(), "the row is below the drawing area again");
}

/// A press on a page tab of a window behind brings the window to the front and shows its page, with one press. The other window keeps its page.
#[test]
fn a_press_on_a_page_tab_behind_shows_the_page_there() {
    let mut w = two_windows();
    let at = tab_behind(&w, 1, 3).center();
    click(&mut w, at);
    w.rest();
    assert_eq!((front(&w).1, page_of(&w, 1), page_of(&w, 2)), (1, json!(3), json!(1)));
    // And the other way, by the tab of a page that the window shows already.
    let at = tab_behind(&w, 2, 1).center();
    click(&mut w, at);
    w.rest();
    assert_eq!((front(&w).1, page_of(&w, 1), page_of(&w, 2)), (2, json!(3), json!(1)));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The other parts of the row work in one press too: a drag of a tab moves its page, a right click opens the tab's menu, All opens the list, and the last button adds a page.
#[test]
fn every_part_of_the_row_behind_acts_in_one_press() {
    let order = |w: &Window| w.state().session().document().unwrap().pages.iter().map(|page| page.id).collect::<Vec<_>>();
    let mut w = two_windows();
    let (from, to) = (tab_behind(&w, 1, 1), tab_behind(&w, 1, 3));
    drag(&mut w, from.center(), vec2(to.right() - from.center().x, 0.0));
    w.rest();
    assert_eq!((front(&w).1, order(&w)), (1, vec![2, 3, 1]));

    let at = tab_behind(&w, 2, 2).center();
    move_to(&mut w, at);
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
    assert_eq!(front(&w).1, 2);
    assert!(!elements_named(&w, "page-menu.").is_empty(), "the menu of the tab is open");
    key(&mut w, Key::Escape, Modifiers::NONE);

    // All and the button after it stand as far from the tabs in every row.
    let of = |w: &Window, part: &str| w.state().element(part).unwrap().rect.center() - w.state().element("page-tab.2").unwrap().rect.center();
    let (all, add) = (of(&w, "page-tabs.all"), of(&w, "page-tabs.add"));
    let at = tab_behind(&w, 1, 2).center() + all;
    click(&mut w, at);
    w.rest();
    assert_eq!(front(&w).1, 1);
    assert_eq!(elements_named(&w, "all-pages.").len(), 3, "the list of the pages is open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let at = tab_behind(&w, 2, 2).center() + add;
    click(&mut w, at);
    w.rest();
    assert_eq!((front(&w).1, order(&w).len()), (2, 4));
}

/// A window whose tile would leave its page less than 150 points has no page tabs while it is behind. The one in front always has them.
#[test]
fn a_low_tile_behind_has_no_page_tabs() {
    let mut w = drawing_window([900.0, 640.0]);
    for _ in 0..3 {
        new_view(&mut w);
    }
    run_command(&mut w, "window.arrangeAll", json!({"tiling": "side_by_side"}));
    let low = tiles(&w);
    let behind = |w: &Window, view: u64| w.state().element(&format!("tile.{view}.page-tab.1")).is_some();
    assert!(low.iter().all(|(_, tile)| tile.height() < 227.0), "the tiles are low: {low:?}");
    assert!(low.iter().filter(|(view, _)| *view != 4).all(|(view, _)| !behind(&w, *view)));
    assert!(tile(&w, 4).contains_rect(w.state().element("page-tab.1").unwrap().rect));
    show(&mut w, 1);
    assert!(tile(&w, 1).contains_rect(w.state().element("page-tab.1").unwrap().rect) && !behind(&w, 4));
}

/// Ctrl+F10 makes the window in front large and Ctrl+F5 gives it back the place it had, with the others at theirs. Ctrl+F5 does nothing where no window was made large.
#[test]
fn a_large_window_goes_back_to_its_place() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    beside(&mut w);
    let arrangement = |w: &Window| state(w)["tiles"]["arrangement"].clone();
    key(&mut w, Key::F5, ctrl());
    assert_eq!(arrangement(&w), "tabs");
    run_command(&mut w, "window.arrangeAll", json!({"tiling": "stacked"}));
    // The second window closes: its place stays free, and stays so.
    run_command(&mut w, "window.closeDrawing", json!({"drawing": 2}));
    let stood = tiles(&w);
    assert_eq!(stood.len(), 2);
    key(&mut w, Key::F10, ctrl());
    assert_eq!((tiles(&w).len(), arrangement(&w)), (0, json!("tabs")));
    show(&mut w, 1);
    key(&mut w, Key::F5, ctrl());
    assert_eq!((tiles(&w), arrangement(&w), front(&w).1), (stood.clone(), json!("stacked"), 1));
    key(&mut w, Key::F5, ctrl());
    assert_eq!(tiles(&w), stood, "a window that is not large stays as it is");
    // A double click on the strip is the same as Ctrl+F10, and so is the button.
    press(&mut w, "tile.3.maximize");
    assert_eq!(front(&w).1, 3);
    run_command(&mut w, "window.restoreView", json!({}));
    assert_eq!(tiles(&w), stood);
    let again = w.state_mut().execute("window.restoreView", &json!({})).unwrap_err().to_string();
    assert!(again.contains("no window was made large"), "{again}");
}

/// F1 opens the help of what is under the pointer in a tile, in front or not: its page tabs, its drawing or its strip.
#[test]
fn f1_tells_of_the_part_of_the_tile_under_the_pointer() {
    let mut w = two_windows();
    for view in [1, 2] {
        for part in ["window:page_tabs", "window:canvas", "window:tiles"] {
            // The Help pane takes room from the tiles while it is open.
            run_command(&mut w, "window.help", json!({"close": true}));
            let (tile, strip) = (tile(&w, view), w.state().element(&format!("tile.{view}.strip")).unwrap().rect);
            let at = match part {
                "window:page_tabs" => tile.center_bottom() - vec2(0.0, 12.0),
                "window:canvas" => tile.center(),
                _ => strip.center(),
            };
            for _ in 0..3 {
                move_to(&mut w, at);
            }
            key(&mut w, Key::F1, Modifiers::NONE);
            assert_eq!(state(&w)["help"]["context"], part, "window {view}");
        }
    }
}
