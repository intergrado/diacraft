//! A menu that goes on shows it at once: an arrow in a narrow strip at the edge that has rows past it.
//!
//! The list of Engineering > Electrical Engineering in More Shapes was cut to the room under the row it opened from, and showed no sign of the rows below until the
//! wheel turned over it: a stencil further down was taken for missing. The list is now as tall as the window lets a menu be and moves up to fit, and every long menu draws
//! a strip with an arrow at its lower edge from the first frame, and one at its upper edge once rows are above. The pointer that rests on a strip scrolls the menu that way,
//! a press on it by a page, and the keys scroll it along.

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, Rect, TouchPhase, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{edit_window, key};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, elements_named, fast_window_at_with, input, move_to, run_command};
use crate::window::widgets::submenu_sides::{click_row, rect_of, window_with_a_shape};

/// A window of 1920 by 1080 pixels at 125 %.
const SIZE: [f32; 2] = [1536.0, 864.0];

/// A window of 600 points, a little shorter than the 22 stencils of Electrical Engineering.
const LOWISH: [f32; 2] = [1280.0, 600.0];

/// A window short enough for that list to be far longer than the window.
const LOW: [f32; 2] = [1280.0, 400.0];

/// The names of the strips the menus of the last frame drew.
const UP: &str = "menuStrip.up";
const DOWN: &str = "menuStrip.down";

/// The strips of one edge that the last frame drew inside `menu`'s width.
fn strips(w: &Window, edge: &str, menu: Rect) -> Vec<Rect> {
    elements_named(w, edge).into_iter().map(|(_, r, _)| r).filter(|r| menu.x_range().contains(r.center().x)).collect()
}

/// The one strip of `edge` in `menu`.
fn strip(w: &Window, edge: &str, menu: Rect) -> Rect {
    let found = strips(w, edge, menu);
    assert_eq!(found.len(), 1, "{edge} in the menu {menu:?}: {found:?}");
    found.into_iter().next().expect("one strip")
}

/// Whether `row` is seen whole: inside the view of `menu`'s rows and inside the window. The strips stand outside that view, above and below it.
fn in_view(w: &Window, menu: Rect, row: Rect) -> bool {
    row.top() >= menu.top() - 0.5 && row.bottom() <= menu.bottom() + 0.5 && w.ctx.content_rect().contains_rect(row)
}

/// Whether `strip` stands just beyond the lower edge of the view of `menu` (`below`), or just beyond its upper edge.
fn stands_beyond(strip: Rect, menu: Rect, below: bool) -> bool {
    let gap = if below { strip.top() - menu.bottom() } else { menu.top() - strip.bottom() };
    (-0.5..=8.0).contains(&gap) && strip.height() <= 20.0
}

/// The list of the submenu of `folder`, if it is open.
fn submenu(w: &Window, folder: &str) -> Option<Rect> {
    rect_of(w, &format!("shapes.submenuOf.{folder}"))
}

/// The rows of the stencils of the list `menu`, top to bottom: `(name, rect)`.
fn stencil_rows(w: &Window, menu: Rect) -> Vec<(String, Rect)> {
    let mut rows: Vec<(String, Rect)> = elements_named(w, "shapes.more.")
        .into_iter()
        .filter(|(name, r, _)| name != "shapes.more.open" && menu.x_range().contains(r.center().x))
        .map(|(name, r, _)| (name, r))
        .collect();
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    rows
}

/// The pointer on the row `name`, for a few frames.
fn point_at(w: &mut Window, name: &str) {
    let at = rect_of(w, name).unwrap_or_else(|| panic!("{name} is not drawn")).center();
    for _ in 0..3 {
        move_to(w, at);
    }
}

/// Opens More Shapes at Engineering > Electrical Engineering and returns the list's rectangle. The frames are stepped, not rested: the list is looked at in the first frame that
/// shows it, the one after the frame that only measures it (a popup's first frame is drawn to nobody).
fn open_electrical(w: &mut Window) -> Rect {
    let more = rect_of(w, "shapes.more").expect("More Shapes").center();
    click(w, more);
    w.rest();
    point_at(w, "shapes.category.Engineering");
    for _ in 0..10 {
        if rect_of(w, "shapes.category.Electrical Engineering").is_some() {
            break;
        }
        w.step();
    }
    point_at(w, "shapes.category.Electrical Engineering");
    for _ in 0..10 {
        if submenu(w, "Electrical Engineering").is_some() {
            w.step();
            return submenu(w, "Electrical Engineering").expect("the list stays open");
        }
        w.step();
    }
    panic!("the list of Electrical Engineering did not open");
}

/// A window of `size` with that list open, and the list's rectangle.
fn electrical(size: [f32; 2]) -> (Window, Rect) {
    let mut w = edit_window(size);
    let list = open_electrical(&mut w);
    (w, list)
}

/// The wheel over `at`, down the list by `by` points (up, for a number below 0), and the frames that pay it out.
fn wheel(w: &mut Window, at: Pos2, by: f32) {
    move_to(w, at);
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -by),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    for _ in 0..30 {
        w.step();
    }
}

/// The stencil on view in the Shapes window: a choice in More Shapes would change it.
fn on_view(w: &Window) -> serde_json::Value {
    w.state().window_state()["stencil"].clone()
}

/// The frames a pointer at rest on a strip takes to scroll to the end of the list.
fn rest_on(w: &mut Window, edge: &str, menu: Rect) {
    for _ in 0..600 {
        let Some(at) = strips(w, edge, menu).first().map(|r| r.center()) else { return };
        move_to(w, at);
    }
    panic!("{edge} did not go after 600 frames under the pointer");
}

#[test]
fn every_stencil_of_electrical_engineering_is_in_view_in_a_window_of_864_points() {
    let (w, list) = electrical(SIZE);
    let rows = stencil_rows(&w, list);
    assert!(rows.len() >= 20, "the whole family is listed: {rows:?}");
    let hidden: Vec<&(String, Rect)> = rows.iter().filter(|(_, r)| !in_view(&w, list, *r)).collect();
    assert!(hidden.is_empty(), "past the edge of {list:?}: {hidden:?}");
    assert!(elements_named(&w, "menuStrip.").is_empty(), "every menu fits, so none has a strip");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_long_list_shows_an_arrow_at_its_lower_edge_in_the_first_frame_it_shows() {
    for size in [LOWISH, LOW] {
        let (w, list) = electrical(size);
        let rows = stencil_rows(&w, list);
        assert!(rows.last().is_some_and(|(_, r)| !in_view(&w, list, *r)), "{size:?}: the last stencil is past the edge: {rows:?} in {list:?}");
        let down = strip(&w, DOWN, list);
        assert!(stands_beyond(down, list, true), "{size:?}: a narrow strip at the lower edge: {down:?} of {list:?}");
        assert!(strips(&w, UP, list).is_empty(), "{size:?}: no rows are above");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn the_wheel_reaches_the_last_stencil_and_the_arrow_moves_to_the_upper_edge() {
    let (mut w, list) = electrical(LOW);
    wheel(&mut w, list.center(), 4000.0);
    let list = submenu(&w, "Electrical Engineering").expect("the list stays open");
    let last = stencil_rows(&w, list).pop().expect("rows");
    assert!(in_view(&w, list, last.1), "{} is in view: {:?} in {list:?}", last.0, last.1);
    let up = strip(&w, UP, list);
    assert!(stands_beyond(up, list, false), "at the upper edge: {up:?} of {list:?}");
    assert!(strips(&w, DOWN, list).is_empty(), "nothing is below the end");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_pointer_at_rest_on_a_strip_scrolls_the_list_to_its_end_and_back() {
    let (mut w, list) = electrical(LOW);
    let first = stencil_rows(&w, list).first().cloned().expect("rows");
    rest_on(&mut w, DOWN, list);
    let last = stencil_rows(&w, list).pop().expect("rows");
    assert!(in_view(&w, list, last.1), "{} is in view: {:?} in {list:?}", last.0, last.1);
    assert!(strips(&w, DOWN, list).is_empty(), "the strip is gone at the end");
    rest_on(&mut w, UP, list);
    let back = stencil_rows(&w, list).into_iter().find(|(n, _)| *n == first.0).expect("the first row");
    assert!(in_view(&w, list, back.1) && (back.1.top() - first.1.top()).abs() < 0.5, "{back:?} is back where it was: {first:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_press_on_a_strip_scrolls_by_a_page_and_the_menu_stays_open() {
    let (mut w, list) = electrical(LOW);
    let first = stencil_rows(&w, list).first().cloned().expect("rows");
    let at = strip(&w, DOWN, list).center();
    let before = first.1.top();
    let shown = on_view(&w);
    click(&mut w, at);
    for _ in 0..3 {
        w.step();
    }
    let list = submenu(&w, "Electrical Engineering").expect("the menu stays open after a press on a strip");
    let row = stencil_rows(&w, list).into_iter().find(|(n, _)| *n == first.0).expect("the first row");
    let moved = before - row.1.top();
    assert!(moved >= list.height() * 0.5, "a page: {moved} points of a list {} high", list.height());
    assert!(!strips(&w, UP, list).is_empty(), "rows are above now");
    assert_eq!(on_view(&w), shown, "the press chose no stencil");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The name and the place of the widget with the keyboard's focus.
fn focus(w: &Window) -> Option<(String, Rect)> {
    use egui_kittest::kittest::By;
    w.query_all(By::new().predicate(|node| node.is_focused()))
        .next()
        .map(|node| (node.accesskit_node().label().unwrap_or_default().to_owned(), node.rect()))
}

/// The focused row is in the view of the list, under no strip.
#[track_caller]
fn assert_focus_in_view(w: &Window, folder: &str) -> String {
    let list = submenu(w, folder).expect("the list is open");
    let (label, rect) = focus(w).expect("a widget has the focus");
    assert!(in_view(w, list, rect), "{label} has the focus at {rect:?}, out of the view of {list:?}");
    label
}

fn press(w: &mut Window, k: Key) {
    key(w, k, Modifiers::NONE);
}

#[test]
fn end_home_and_the_page_keys_take_the_focus_with_the_list() {
    let (mut w, list) = electrical(LOW);
    let rows = stencil_rows(&w, list);
    let names: Vec<String> = rows.iter().map(|(n, _)| n.trim_start_matches("shapes.more.").to_owned()).collect();
    let (first, last) = (names.first().cloned().expect("rows"), names.last().cloned().expect("rows"));

    press(&mut w, Key::End);
    assert_eq!(assert_focus_in_view(&w, "Electrical Engineering"), last, "End goes to the last stencil");
    let list = submenu(&w, "Electrical Engineering").expect("open");
    assert!(strips(&w, DOWN, list).is_empty() && !strips(&w, UP, list).is_empty(), "at the end: only the upper strip");

    press(&mut w, Key::Home);
    assert_eq!(assert_focus_in_view(&w, "Electrical Engineering"), first, "Home goes to the first stencil");
    assert!(strips(&w, UP, submenu(&w, "Electrical Engineering").expect("open")).is_empty(), "at the start: no upper strip");

    press(&mut w, Key::PageDown);
    let paged = assert_focus_in_view(&w, "Electrical Engineering");
    let at = names.iter().position(|n| *n == paged).expect("a stencil's row");
    assert!(at >= 4, "a page down is more than a row or two: {paged}");
    press(&mut w, Key::PageUp);
    assert_eq!(assert_focus_in_view(&w, "Electrical Engineering"), first, "and a page up comes back");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_arrow_keys_reach_every_stencil_and_each_is_in_view_when_it_has_the_focus() {
    let (mut w, list) = electrical(LOW);
    let names: Vec<String> = stencil_rows(&w, list).iter().map(|(n, _)| n.trim_start_matches("shapes.more.").to_owned()).collect();
    let mut reached = Vec::new();
    for _ in 0..(names.len() + 5) {
        press(&mut w, Key::ArrowDown);
        let Some((label, _)) = focus(&w) else { continue };
        if names.contains(&label) {
            assert_focus_in_view(&w, "Electrical Engineering");
            if !reached.contains(&label) {
                reached.push(label);
            }
        }
    }
    assert_eq!(reached, names, "the keys reach every stencil, in order");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The room of both strips is there from the first frame: a row stays where it is when an arrow comes, no row is under one, and a press on an arrow is the arrow's alone.
#[test]
fn a_press_on_a_strip_chooses_no_row_and_the_rows_move_by_the_wheel_alone_when_a_strip_comes() {
    let (mut w, list) = electrical(LOW);
    let rows = stencil_rows(&w, list);
    let second = rows.get(1).cloned().expect("rows");
    wheel(&mut w, list.center(), 60.0);
    let list = submenu(&w, "Electrical Engineering").expect("open");
    assert!(!strips(&w, UP, list).is_empty(), "the upper strip has come");
    let row = stencil_rows(&w, list).into_iter().find(|(n, _)| *n == second.0).expect("the second row");
    assert!((second.1.top() - row.1.top() - 60.0).abs() < 1.0, "the rows move by the wheel and by no strip: {second:?} then {row:?}");
    let up = strip(&w, UP, list);
    assert!(stencil_rows(&w, list).iter().all(|(_, r)| !in_view(&w, list, *r) || !up.intersects(*r)), "no row in view is under it: {up:?}");
    let at = up.center();
    let shown = on_view(&w);
    click(&mut w, at);
    w.step();
    assert_eq!(on_view(&w), shown, "a press on a strip chooses no stencil");
    assert!(submenu(&w, "Electrical Engineering").is_some(), "and the menu stays open");
}

#[test]
fn a_list_that_fits_has_no_strip_while_the_long_one_beside_it_has() {
    let (w, list) = electrical(LOW);
    let parent = submenu(&w, "Engineering").expect("the list it opened from");
    assert!(strips(&w, UP, parent).is_empty() && strips(&w, DOWN, parent).is_empty(), "three folders fit: {parent:?}");
    assert_eq!(strips(&w, DOWN, list).len(), 1);
}

#[test]
fn a_submenu_of_a_scrolled_menu_opens_beside_its_row() {
    let mut w = edit_window(LOW);
    let more = rect_of(&w, "shapes.more").expect("More Shapes").center();
    click(&mut w, more);
    w.rest();
    let first = rect_of(&w, "shapes.moreMenu.myShapes").expect("More Shapes is open");
    // The wheel turns over the middle of the menu: at its first row the upper strip comes under the pointer and scrolls the menu back.
    wheel(&mut w, pos2(first.center().x, 200.0), 4000.0);
    assert!(!elements_named(&w, "menuStrip.up").is_empty(), "More Shapes scrolled to its end");
    let row = rect_of(&w, "shapes.category.Software and Database").expect("the last category but the drawing aids");
    point_at(&mut w, "shapes.category.Software and Database");
    w.rest();
    let open = rect_of(&w, "shapes.submenuOf.Software and Database").expect("its submenu opened");
    assert!(open.left() >= row.right() - 2.0 || open.right() <= row.left() + 2.0, "beside its row: {open:?} and {row:?}");
    assert!(open.y_range().intersects(row.y_range()), "level with its row: {open:?} and {row:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_list_of_dashes_and_the_size_gallery_show_their_strips_and_end_reaches_the_last_row() {
    let mut w = window_with_a_shape([1280.0, 400.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    click_row(&mut w, "ribbon.Design.PageSize");
    // The gallery's own strip is just under its rows, not the strip of the menu around it.
    let size = elements_named(&w, "size.item.").first().expect("the sizes are drawn").1;
    let own = strips(&w, DOWN, size).into_iter().any(|strip| strip.bottom() <= size.top() + 200.0);
    assert!(own, "the sizes go on: {:?}", elements_named(&w, "menuStrip."));
    for _ in 0..3 {
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    click_row(&mut w, "ribbon.Home.LineColorGallery");
    w.get_by_label("Dashes").focus();
    w.step();
    key(&mut w, Key::Enter, Modifiers::NONE);
    let dash = rect_of(&w, "menu.LinePattern1").expect("the list opened");
    assert!(!strips(&w, DOWN, dash).is_empty(), "the dashes go on");
    key(&mut w, Key::End, Modifiers::NONE);
    let (label, rect) = focus(&w).expect("a widget has the focus");
    let last = rect_of(&w, "menu.LinePattern23").expect("the last dash");
    assert!(rect.intersects(last) && w.ctx.content_rect().contains_rect(rect), "{label} at {rect:?}, the last dash at {last:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn home_and_end_in_the_box_of_a_list_stay_in_the_box() {
    let mut w = window_with_a_shape([1280.0, 600.0]);
    click_row(&mut w, "ribbon.Home.Font");
    for c in ["a", "r"] {
        w.input_mut().events.push(Event::Text(c.to_owned()));
        w.step();
    }
    key(&mut w, Key::Home, Modifiers::NONE);
    w.input_mut().events.push(Event::Text("z".to_owned()));
    w.step();
    let text = w.get_by_role_and_label(Role::TextInput, "Find a font").accesskit_node().value().expect("the box's text");
    assert_eq!(text, "zar", "Home moved the box's caret, not the focus");
}

/// The context menus that have no scroll of their own are short: in a window 600 points high the longest of them, a master's and a page tab's, stand whole in it.
#[test]
fn the_longest_menus_that_do_not_scroll_stand_whole_in_a_low_window() {
    for (on, last) in [("shapes.tile.Rectangle", "shapes.tileMenu.help"), ("page-tab.1", "page-menu.Reorder Pages...")] {
        let mut w = edit_window([1280.0, 600.0]);
        let at = rect_of(&w, on).unwrap_or_else(|| panic!("{on} is not drawn")).center();
        for _ in 0..3 {
            move_to(&mut w, at);
        }
        for pressed in [true, false] {
            input(&mut w, Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        }
        w.rest();
        let row = rect_of(&w, last).unwrap_or_else(|| panic!("{last} is not drawn"));
        assert!(w.ctx.content_rect().contains_rect(row), "{last} in a window 600 points high: {row:?}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A list under a box that narrows it stands under that box, between its bands: no row lies over the box, so a press on the box is the box's.
#[test]
fn a_list_under_a_find_box_stands_under_the_box() {
    let mut w = window_with_a_shape([1280.0, 900.0]);
    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    click_row(&mut w, "textdialog.language");
    let filter = rect_of(&w, "textdialog.language.filter").expect("the box");
    let rows = elements_named(&w, "textdialog.language.item.");
    assert!(!rows.is_empty(), "the languages are listed");
    let over: Vec<&(String, Rect, bool)> = rows.iter().filter(|(_, r, _)| r.intersects(filter)).collect();
    assert!(over.is_empty(), "rows lie over the box {filter:?}: {over:?}");
    assert!(!strips(&w, DOWN, filter).is_empty(), "the languages go on: {:?}", elements_named(&w, "menuStrip."));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the long menus in both themes: a window of 864 points at 100 % and at 125 %, and one of 600. More Shapes at Electrical Engineering, its end, a list of the Line
/// menu that opens beside it, the Theme gallery and the font list, written to the folder `LONGMENU_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the long menus to LONGMENU_SHOTS, for a person to look at"]
fn a_look_at_the_long_menus() {
    let dir = std::path::PathBuf::from(std::env::var_os("LONGMENU_SHOTS").expect("LONGMENU_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        for (tag, size, ppp) in [("864", SIZE, 1.0), ("864-125", SIZE, 1.25), ("600", LOWISH, 1.0)] {
            shoot(&dir, &format!("{theme}-{tag}"), theme, size, ppp);
        }
    }
}

/// The pictures of one window: `name` begins each file's name.
fn shoot(dir: &std::path::Path, name: &str, theme: &str, size: [f32; 2], ppp: f32) {
    let textures = Textures::default();
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window_at_with(app, size, ppp, textures.clone());
    w.rest();
    run_command(&mut w, "window.theme", json!({"theme": theme}));
    let picture = |w: &Window, what: &str| save_png(&dir.join(format!("{name}-{what}.png")), paint(w, &textures));
    let close = |w: &mut Window| (0..4).for_each(|_| key(w, Key::Escape, Modifiers::NONE));

    let list = open_electrical(&mut w);
    w.rest();
    picture(&w, "1-electrical");
    wheel(&mut w, list.center(), 40.0);
    picture(&w, "1b-electrical-in-its-middle");
    press(&mut w, Key::End);
    picture(&w, "2-electrical-at-its-end");
    close(&mut w);

    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    click_row(&mut w, "ribbon.Home.LineColorGallery");
    w.get_by_label("Dashes").focus();
    w.step();
    key(&mut w, Key::Enter, Modifiers::NONE);
    picture(&w, "3-dashes-beside-the-line-menu");
    close(&mut w);

    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    click_row(&mut w, "ribbon.Design.ThemesGallery.more");
    picture(&w, "4-themes");
    close(&mut w);

    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    click_row(&mut w, "ribbon.Home.Font");
    picture(&w, "5-fonts");
    assert_eq!(w.state().ui_panics(), 0);
}
