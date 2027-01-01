//! The row of tabs over the drawing area: one tab for each window of each open drawing, the names that tell them apart, the keys that step and close, the lists of Switch
//! Windows and what a screen reader is told.

use std::path::Path;

use diacraft_engine::draw::shape_frame;
use diacraft_testkit::fixtures::landscape_session;
use egui::accesskit::{Role, Toggled};
use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Rect, TouchPhase, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, key, type_text};
use crate::files::saving::{ctrl, ctrl_shift};
use crate::ribbon::keytips::{WIDE, alt_tap, linux_window, typed};
use crate::support::{Rest, TempDir, Window, click, drag, drawing_window, elements_named, move_to, press, run_command};

pub(crate) const SIZE: [f32; 2] = [1100.0, 700.0];

/// Command on a Mac: what egui reports for it.
const COMMAND: Modifiers = Modifiers { mac_cmd: true, command: true, ..Modifiers::NONE };
const COMMAND_SHIFT: Modifiers = Modifiers { shift: true, ..COMMAND };

pub(crate) fn state(w: &Window) -> Value {
    w.state().window_state()
}

/// The drawing in front and the window of it in front.
pub(crate) fn front(w: &Window) -> (u64, u64) {
    let state = state(w);
    (state["drawings"]["active"].as_u64().unwrap(), state["views"]["active"].as_u64().unwrap())
}

/// The windows of the open drawings, in the order of the row.
pub(crate) fn windows_of(w: &Window) -> Vec<Vec<u64>> {
    let list = state(w)["drawings"]["list"].as_array().unwrap().clone();
    list.iter().map(|d| d["views"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect()).collect()
}

pub(crate) fn beside(w: &mut Window) {
    w.state_mut().open_beside(landscape_session()).unwrap();
    w.rest();
}

pub(crate) fn show(w: &mut Window, view: u64) {
    run_command(w, "window.showView", json!({"view": view}));
}

pub(crate) fn new_view(w: &mut Window) {
    run_command(w, "window.newView", json!({}));
}

/// The windows the row drew a tab for, from the left.
pub(crate) fn tab_ids(w: &Window) -> Vec<u64> {
    let mut tabs: Vec<(u64, f32)> = elements_named(w, "view-tab.")
        .into_iter()
        .filter_map(|(name, rect, _)| name.strip_prefix("view-tab.").and_then(|id| id.parse().ok()).map(|id| (id, rect.left())))
        .collect();
    tabs.sort_by(|a, b| a.1.total_cmp(&b.1));
    tabs.into_iter().map(|(id, _)| id).collect()
}

pub(crate) fn tab_rect(w: &Window, view: u64) -> Rect {
    w.state().element(&format!("view-tab.{view}")).unwrap_or_else(|| panic!("no tab {view}: {:?}", tab_ids(w))).rect
}

pub(crate) fn cross_rect(w: &Window, view: u64) -> Rect {
    w.state().element(&format!("view-tab.{view}.close")).unwrap_or_else(|| panic!("no cross of tab {view}")).rect
}

/// Whether the tab that is named `label` is the one in front.
fn selected(w: &Window, label: &str) -> bool {
    w.get_by_role_and_label(Role::Tab, label).accesskit_node().toggled() == Some(Toggled::True)
}

fn has_tab(w: &Window, label: &str) -> bool {
    w.query_by_role_and_label(Role::Tab, label).is_some()
}

/// Every text the last frame painted: a tip's too.
fn painted_texts(w: &Window) -> Vec<String> {
    w.output()
        .shapes
        .iter()
        .filter_map(|c| match &c.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

/// Keeps the pointer on the element `name` for longer than a tip waits, and gives the texts painted then.
pub(crate) fn hover(w: &mut Window, name: &str) -> Vec<String> {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    move_to(w, pos2(2.0, 2.0));
    for _ in 0..3 {
        move_to(w, at);
    }
    for _ in 0..90 {
        w.step();
    }
    painted_texts(w)
}

/// The boxes of the windows of the row, and whether each is on the screen of `width` points.
fn assert_in_view(w: &Window, view: u64, width: f32) {
    let rect = tab_rect(w, view);
    assert!(rect.left() >= -0.5 && cross_rect(w, view).right() <= width + 0.5, "the tab of window {view} is out of view: {rect:?}");
}

pub(crate) fn drop_rectangle(w: &mut Window) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0})).unwrap();
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn centre_of(w: &Window, id: u32) -> (f64, f64) {
    let frame = shape_frame(w.state().session().document().unwrap(), 1, id).unwrap();
    (frame.x, frame.y)
}

fn save_as(w: &mut Window, path: &Path) {
    run_command(w, "file.save_as", json!({"path": path}));
}

/// One drawing with one window has no row. A second drawing makes a row of two tabs, each with its cross and the one in front marked, and the windows of one drawing
/// stand together.
#[test]
fn each_open_drawing_has_a_tab_and_one_drawing_has_none() {
    let mut w = drawing_window(SIZE);
    assert!(tab_ids(&w).is_empty(), "one drawing with one window shows no row: {:?}", tab_ids(&w));
    beside(&mut w);
    assert_eq!(tab_ids(&w), [1, 2]);
    assert!(selected(&w, "Drawing2") && !selected(&w, "Drawing1"));
    assert!(w.state().element("view-tab.1.close").is_some() && w.state().element("view-tab.2.close").is_some(), "each tab has its cross");
    show(&mut w, 1);
    new_view(&mut w);
    assert_eq!(tab_ids(&w), [1, 3, 2], "the windows of one drawing stand together");
    assert!(selected(&w, "Drawing1:2") && has_tab(&w, "Drawing1:1") && has_tab(&w, "Drawing2"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A press on the tab of another drawing brings it to the front.
#[test]
fn a_press_on_a_tab_of_another_drawing_shows_it() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    assert_eq!(front(&w), (2, 2));
    press(&mut w, "view-tab.1");
    w.rest();
    assert_eq!(front(&w), (1, 1));
    assert!(selected(&w, "Drawing1") && !selected(&w, "Drawing2"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The star of a tab is its own drawing's: a change made to a drawing that is not on view, as a program makes one, marks its tab and no other.
#[test]
fn the_star_is_the_drawing_s_own() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    w.state_mut().execute_behind(1, "shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    w.rest();
    assert!(has_tab(&w, "*Drawing1"), "the hidden drawing has changes");
    assert!(has_tab(&w, "Drawing2") && !has_tab(&w, "*Drawing2"), "and the one in front has none");
    show(&mut w, 1);
    assert!(has_tab(&w, "*Drawing1") && has_tab(&w, "Drawing2"), "the same in front");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two drawings whose files have one name show the folders that tell them apart, in the tab, in the list of Switch Windows and in the window's title, and the tip of a tab
/// is the full path of its file.
#[test]
fn two_files_of_one_name_show_their_folders() {
    let dir = TempDir::new("strip-names");
    let (north, south) = (dir.path().join("north"), dir.path().join("south"));
    std::fs::create_dir_all(&north).unwrap();
    std::fs::create_dir_all(&south).unwrap();
    let mut w = drawing_window(SIZE);
    save_as(&mut w, &north.join("plan.vsdx"));
    let first_path = w.state().session().drawing_path().unwrap().to_string_lossy().into_owned();
    let mut other = landscape_session();
    other.execute("file.save_as", &json!({"path": south.join("plan.vsdx")})).unwrap();
    w.state_mut().open_beside(other).unwrap();
    w.rest();
    assert!(has_tab(&w, "plan.vsdx (north)") && has_tab(&w, "plan.vsdx (south)"), "tabs: {:?}", tab_ids(&w));
    assert_eq!(w.state().window_title(), "plan.vsdx (south) - DiaCraft");
    let texts = hover(&mut w, "view-tab.1");
    assert!(texts.iter().any(|t| t == &first_path), "the tip is the full path {first_path}: {texts:?}");
    move_to(&mut w, pos2(2.0, 2.0));
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    press(&mut w, "ribbon.View.WindowSwitchWindowsMenuWord");
    w.get_by_role_and_label(Role::CheckBox, "plan.vsdx (north)");
    w.get_by_role_and_label(Role::CheckBox, "plan.vsdx (south)");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The keys go round the tabs of every drawing, in the order of the row, forward and with Shift back, on each system, and the tab of the window on view is marked.
#[test]
fn the_keys_go_round_all_windows_of_all_drawings() {
    let labels = [(1, "Drawing1:1"), (2, "Drawing1:2"), (3, "Drawing2"), (4, "Drawing3")];
    for os in [OperatingSystem::Windows, OperatingSystem::Nix, OperatingSystem::Mac] {
        let mut w = drawing_window(SIZE);
        w.ctx.set_os(os);
        w.rest();
        new_view(&mut w);
        beside(&mut w);
        beside(&mut w);
        assert_eq!(tab_ids(&w), [1, 2, 3, 4], "{os:?}");
        let (forward, back) = if os == OperatingSystem::Mac {
            (vec![(Key::F6, COMMAND)], vec![(Key::F6, COMMAND_SHIFT)])
        } else {
            (vec![(Key::F6, ctrl()), (Key::Tab, ctrl())], vec![(Key::F6, ctrl_shift()), (Key::Tab, ctrl_shift())])
        };
        for (round, expected) in [(&forward, [1, 2, 3, 4]), (&back, [3, 2, 1, 4])] {
            for (k, modifiers) in round {
                let mut seen = Vec::new();
                for _ in 0..4 {
                    key(&mut w, *k, *modifiers);
                    let view = front(&w).1;
                    let label = labels.iter().find(|(id, _)| *id == view).map(|(_, name)| *name).unwrap();
                    assert!(selected(&w, label), "{os:?}: the tab of the window on view is marked: {label}");
                    seen.push(view);
                }
                assert_eq!(seen, expected, "{os:?}: {k:?} {modifiers:?}");
            }
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Two drawings with two windows each, the second in front.
fn two_of_two(w: &mut Window) {
    new_view(w);
    beside(w);
    new_view(w);
    assert_eq!((windows_of(w), front(w)), (vec![vec![1, 2], vec![3, 4]], (2, 4)));
}

/// Ctrl+F4 and Ctrl+W close the window in front, on Windows and on Linux, and nothing else.
#[test]
fn ctrl_f4_and_ctrl_w_close_the_window_in_front() {
    for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
        let mut w = drawing_window(SIZE);
        w.ctx.set_os(os);
        two_of_two(&mut w);
        key(&mut w, Key::F4, ctrl());
        assert_eq!((windows_of(&w), front(&w)), (vec![vec![1, 2], vec![3]], (2, 3)), "{os:?}: Ctrl+F4");
        show(&mut w, 2);
        key(&mut w, Key::W, ctrl());
        assert_eq!((windows_of(&w), front(&w)), (vec![vec![1], vec![3]], (1, 1)), "{os:?}: Ctrl+W");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Command+W closes the window in front on a Mac; Control+W and Control+F4 are not the Mac's keys.
#[test]
fn command_w_on_a_mac() {
    let mut w = drawing_window(SIZE);
    w.ctx.set_os(OperatingSystem::Mac);
    two_of_two(&mut w);
    key(&mut w, Key::W, Modifiers::CTRL);
    key(&mut w, Key::F4, Modifiers::CTRL);
    assert_eq!(windows_of(&w), [vec![1, 2], vec![3, 4]]);
    key(&mut w, Key::W, COMMAND);
    assert_eq!((windows_of(&w), front(&w)), (vec![vec![1, 2], vec![3]], (2, 3)));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Under a dialog the keys of closing do nothing.
#[test]
fn not_under_a_dialog() {
    let mut w = drawing_window(SIZE);
    new_view(&mut w);
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    key(&mut w, Key::W, ctrl());
    key(&mut w, Key::F4, ctrl());
    assert_eq!(windows_of(&w), [vec![1, 2]], "a dialog has the keys");
    key(&mut w, Key::Escape, Modifiers::NONE);
    key(&mut w, Key::W, ctrl());
    assert_eq!(windows_of(&w), [vec![1]], "without it they close");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The keys of closing work while a shape's text is being typed, and the text is kept.
#[test]
fn the_text_being_typed_is_kept() {
    let mut w = drawing_window(SIZE);
    let shape = drop_rectangle(&mut w);
    new_view(&mut w);
    run_command(&mut w, "window.editText", json!({"id": shape}));
    type_text(&mut w, "abc");
    key(&mut w, Key::W, ctrl());
    assert_eq!(windows_of(&w), [vec![1]]);
    assert_eq!(state(&w)["editingText"], false);
    let text = diacraft_engine::draw::text_view(w.state().session().document().unwrap(), 1, shape).unwrap().chars;
    assert_eq!(text, "abc");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The cross of a window of a drawing that is not in front closes that window and leaves the drawing in front.
#[test]
fn the_cross_of_a_hidden_drawing_s_window_closes_it_and_nothing_comes_to_the_front() {
    let mut w = drawing_window(SIZE);
    two_of_two(&mut w);
    press(&mut w, "view-tab.1.close");
    w.rest();
    assert_eq!((windows_of(&w), front(&w)), (vec![vec![2], vec![3, 4]], (2, 4)));
    assert_eq!(w.state().ui_panics(), 0);
}

/// On the last window of a drawing the cross and the keys close the drawing: with no question when there is nothing to save, and after it when there is.
#[test]
fn the_last_window_of_a_drawing_closes_it_after_its_question() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    beside(&mut w);
    press(&mut w, "view-tab.2.close");
    w.rest();
    assert_eq!((windows_of(&w), front(&w)), (vec![vec![1], vec![3]], (3, 3)), "a hidden drawing closes by its cross and nothing comes to the front");
    key(&mut w, Key::W, ctrl());
    assert_eq!((windows_of(&w), front(&w)), (vec![vec![1]], (1, 1)), "the drawing in front closes by the keys");
    drop_rectangle(&mut w);
    beside(&mut w);
    show(&mut w, 1);
    key(&mut w, Key::F4, ctrl());
    assert!(w.state().prompt_open(), "a drawing with changes is asked about first");
    assert_eq!(windows_of(&w).len(), 2, "and nothing is closed before the answer");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A press on the row never reaches the drawing, and neither a shape nor a master dragged onto the row is dropped on it.
#[test]
fn a_press_on_the_row_never_reaches_the_drawing_and_nothing_is_dropped_on_it() {
    let mut w = drawing_window(SIZE);
    let shape = drop_rectangle(&mut w);
    new_view(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    let row_middle = tab_rect(&w, 2).center().y;
    let free = pos2(cross_rect(&w, 2).right() + 200.0, row_middle);
    click(&mut w, free);
    w.rest();
    assert_eq!(w.state().selection(), [shape], "a press on the free part of the row leaves the selection");
    let (before, from) = (centre_of(&w, shape), at(&w, 3.0, 4.0));
    drag(&mut w, from, free - from);
    w.rest();
    assert_eq!(centre_of(&w, shape), before, "a shape let go on the row stays where it was");
    let tile = w.state().element("shapes.tile.Rectangle").expect("the tile").rect.center();
    drag(&mut w, tile, free - tile);
    w.rest();
    assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 1, "a master let go on the row drops nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Switch Windows lists every window of every drawing in the order of the row, the one in front ticked: the ribbon's list, its KeyTips and the status bar's menu.
#[test]
fn switch_windows_lists_every_window_in_the_ribbon_the_key_tips_and_the_status_bar() {
    let mut w = linux_window(WIDE);
    beside(&mut w);
    show(&mut w, 1);
    new_view(&mut w);
    assert_eq!(front(&w), (1, 3));
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    press(&mut w, "ribbon.View.WindowSwitchWindowsMenuWord");
    let rows = elements_named(&w, "menu.WindowSwitchWindowsMenuWord.");
    let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(
        names,
        ["menu.WindowSwitchWindowsMenuWord.1", "menu.WindowSwitchWindowsMenuWord.3", "menu.WindowSwitchWindowsMenuWord.2"],
        "the rows are in the order of the row of tabs"
    );
    assert!(rows.windows(2).all(|pair| pair[0].1.top() < pair[1].1.top()));
    let ticked = |w: &Window, name: &str| w.get_by_role_and_label(Role::CheckBox, name).accesskit_node().toggled() == Some(Toggled::True);
    assert!(ticked(&w, "Drawing1:2") && !ticked(&w, "Drawing1:1") && !ticked(&w, "Drawing2"));
    let other = rows[2].1.center();
    click(&mut w, other);
    w.rest();
    assert_eq!(front(&w), (2, 2), "a row of the other drawing brings it to the front");
    // Alt, W (the View tab), W (Switch Windows), 2: the second row.
    alt_tap(&mut w);
    typed(&mut w, Key::W, "w");
    typed(&mut w, Key::W, "w");
    for tip in ["keytip.1", "keytip.2", "keytip.3"] {
        assert!(w.state().element(tip).is_some(), "{tip}");
    }
    assert!(w.state().element("keytip.4").is_none());
    typed(&mut w, Key::Num2, "2");
    assert_eq!(front(&w), (1, 3), "Alt, W, W, 2 shows the second row");
    press(&mut w, "status.switch_windows");
    let rows = elements_named(&w, "status.switch_windows.window.");
    let names: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(names, ["status.switch_windows.window.1", "status.switch_windows.window.3", "status.switch_windows.window.2"]);
    let first = rows[0].1.center();
    click(&mut w, first);
    w.rest();
    assert_eq!(front(&w), (1, 1));
    assert_eq!(w.state().ui_panics(), 0);
}

/// With more rows than the window is high the status bar's menu scrolls, to its last row.
#[test]
fn a_list_of_more_windows_than_the_window_is_high_scrolls() {
    let size = [1280.0, 360.0];
    let mut w = drawing_window(size);
    for _ in 1..20 {
        beside(&mut w);
    }
    press(&mut w, "status.switch_windows");
    let rows = elements_named(&w, "status.switch_windows.window.");
    assert_eq!(rows.len(), 20);
    let inside = rows.iter().find(|r| r.1.top() >= 0.0 && r.1.bottom() <= size[1]).expect("a row is on the screen").1.center();
    move_to(&mut w, inside);
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -10_000.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    for _ in 0..30 {
        w.step();
    }
    let last = w.state().element("status.close_window").expect("the last row").rect;
    assert!(last.top() >= 0.0 && last.bottom() <= size[1], "the last row scrolls into view: {last:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Twenty tabs in a window 480 points wide: each at least 96 points wide, none over another, and the one in front in view.
#[test]
fn twenty_tabs_at_480_points() {
    let width = 480.0;
    let mut w = drawing_window([width, 600.0]);
    for _ in 1..20 {
        beside(&mut w);
    }
    let rects: Vec<Rect> = elements_named(&w, "view-tab.").into_iter().map(|r| r.1).collect();
    assert_eq!(rects.len(), 40, "a tab and its cross for each of the twenty drawings");
    for (i, a) in rects.iter().enumerate() {
        for b in rects.iter().skip(i + 1) {
            assert!(!a.shrink(0.5).intersects(b.shrink(0.5)), "{a:?} overlaps {b:?}");
        }
    }
    for view in 1..=20 {
        let tab = tab_rect(&w, view).union(cross_rect(&w, view));
        assert!(tab.width() >= 95.5, "a tab is at least 96 points wide: {tab:?}");
    }
    assert_in_view(&w, 20, width);
    show(&mut w, 1);
    assert_in_view(&w, 1, width);
    show(&mut w, 11);
    assert_in_view(&w, 11, width);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A screen reader meets a tab for each window, named by the whole name with the one in front selected, and a cross named after the drawing.
#[test]
fn the_row_is_named_for_assistive_technology() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    assert!(selected(&w, "Drawing2") && !selected(&w, "Drawing1"));
    w.get_by_role_and_label(Role::Button, "Close Drawing1");
    w.get_by_role_and_label(Role::Button, "Close Drawing2");
    new_view(&mut w);
    w.state_mut().execute_behind(1, "shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    w.rest();
    assert!(selected(&w, "Drawing2:2") && has_tab(&w, "Drawing2:1") && has_tab(&w, "*Drawing1"));
    w.get_by_role_and_label(Role::Button, "Close Drawing1");
    w.get_by_role_and_label(Role::Button, "Close Drawing2:1");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the row with three drawings, written to the folder `VIEWS_SHOTS` names, for a person to look at: the light and the dark theme, in a window 480 points wide and
/// in one 1280 points wide. Not a test of anything.
#[test]
#[ignore = "writes pictures of the row of tabs to VIEWS_SHOTS, for a person to look at"]
fn a_look_at_the_row_with_three_drawings() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("VIEWS_SHOTS").expect("VIEWS_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let files = TempDir::new("strip-look");
    for folder in ["north", "south"] {
        std::fs::create_dir_all(files.path().join(folder)).unwrap();
    }
    for width in [480.0_f32, 1280.0] {
        for theme in ["light", "dark"] {
            let textures = Textures::default();
            let app = diacraft_ui_egui::DiacraftApp::new(landscape_session(), None)
                .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
                .with_clock(diacraft_ui_egui::clock::Clock::manual())
                .with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline());
            let mut w: Window = egui_kittest::Harness::builder().with_size([width, 600.0]).renderer(textures.clone()).build_eframe(|_| app);
            w.rest();
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            save_as(&mut w, &files.path().join("north").join("plan.vsdx"));
            let mut second = landscape_session();
            second.execute("file.save_as", &json!({"path": files.path().join("south").join("plan.vsdx")})).unwrap();
            w.state_mut().open_beside(second).unwrap();
            w.rest();
            beside(&mut w);
            new_view(&mut w);
            drop_rectangle(&mut w);
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{name}-{theme}-{width}.png")), paint(w, &textures));
            shot(&w, "third-front");
            show(&mut w, 1);
            shot(&w, "first-front");
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}
