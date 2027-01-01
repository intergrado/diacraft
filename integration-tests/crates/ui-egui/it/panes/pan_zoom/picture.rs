//! Pan & Zoom in a window: the page's picture as the renderer draws it and when it is asked for, the ten zooms of its slider from the keyboard, and the
//! pane at the widths a dock and a floating window have.

use std::time::Duration;

use diacraft_render::Rendered;
use egui::{Color32, Key, Modifiers, Rect, Shape, TextureId, pos2, vec2};
use serde_json::json;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::{Drawer, Job, bundled_drawer};
use diacraft_ui_egui::work;

use crate::edit::text::editing::{edit_window_with, key};
use crate::panes::panes::open;
use crate::stencils::stencils::Textures;
use crate::support::{Rest, Window, click, drag, fast_window_at, fast_window_with, run_command};

/// Longer than the wait after a change before a picture is asked for.
const WAIT: Duration = Duration::from_millis(400);

/// A drawer that fails every time.
struct Fails;

impl Drawer for Fails {
    fn draw(&mut self, _: &Job) -> Rendered {
        panic!("the drawer fails")
    }
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// Lets the wait after a change pass, and the window draw.
fn wait(w: &mut Window) {
    w.advance(WAIT);
    w.rest();
}

/// A rectangle dropped about (4, 4) on the first page: its `ID`.
fn drop_box(w: &mut Window) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"page": 1, "master": "rectangle", "x": 4.0, "y": 4.0})).unwrap();
    w.rest();
    made["id"].as_u64().unwrap() as u32
}

/// A window on a new drawing with a red box about (4, 4): the window, the textures it uploads and the box's `ID`.
fn red_box_window() -> (Window, Textures, u32) {
    let textures = Textures::default();
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window_with(app, [1280.0, 900.0], textures.clone());
    w.rest();
    let id = drop_box(&mut w);
    run_command(&mut w, "shape.format", json!({"page": 1, "ids": [id], "fill": "#FF0000"}));
    (w, textures, id)
}

/// The pane's picture as it was painted last: its texture and where it lies.
fn picture_in(w: &Window) -> Option<(TextureId, Rect)> {
    let thumb = rect_of(w, "pane.pan_zoom.thumb").expand(1.0);
    w.output().shapes.iter().find_map(|s| match &s.shape {
        Shape::Mesh(m) if m.texture_id != TextureId::default() && thumb.contains_rect(s.clip_rect) => Some((m.texture_id, m.calc_bounds())),
        _ => None,
    })
}

/// The colour of the picture at the point (x, y) of the page, in inches from the paper's lower left.
fn colour_at(w: &Window, textures: &Textures, x: f32, y: f32) -> Color32 {
    let paper = rect_of(w, "pane.pan_zoom.paper");
    let (texture, drawn) = picture_in(w).expect("the pane has a picture");
    let at = pos2(paper.left() + x / 11.0 * paper.width(), paper.bottom() - y / 8.5 * paper.height());
    let images = textures.0.lock().unwrap();
    let image = &images[&texture];
    let column = ((at.x - drawn.left()) / drawn.width() * image.size[0] as f32) as usize;
    let row = ((at.y - drawn.top()) / drawn.height() * image.size[1] as f32) as usize;
    image.pixels[row * image.size[0] + column]
}

fn is_red(colour: Color32) -> bool {
    colour.r() > 200 && colour.g() < 60 && colour.b() < 60
}

/// Drags the handle at the dock's left edge, which begins a point inside the dock, until the dock is `width` points wide.
fn set_dock_width(w: &mut Window, width: f32) {
    let dock = rect_of(w, "panes");
    drag(w, pos2(dock.left() + 2.0, dock.center().y), vec2(dock.width() - width, 0.0));
    w.rest();
    let now = rect_of(w, "panes").width();
    assert!((now - width).abs() < 8.0, "the dock is {now} points wide, not {width}");
}

/// The picture, the slider and the paper are inside the pane, none cut, and the paper keeps the page's proportions.
fn check_pane(w: &mut Window, what: &str) {
    wait(w);
    let pane = rect_of(w, "pane.pan_zoom").expand(0.5);
    for name in ["pane.pan_zoom.thumb", "pane.pan_zoom.slider", "pane.pan_zoom.paper"] {
        let rect = rect_of(w, name);
        assert!(pane.contains_rect(rect), "{what}: {name} {rect:?} is cut by {pane:?}");
    }
    let paper = rect_of(w, "pane.pan_zoom.paper");
    let (width, height) = w.state_mut().current_page_size();
    assert!((f64::from(paper.width() / paper.height()) - width / height).abs() < 0.02, "{what}: {paper:?}");
    assert!(rect_of(w, "pane.pan_zoom.thumb").right() < rect_of(w, "pane.pan_zoom.slider").left(), "{what}: the slider is beside the picture");
    assert!(picture_in(w).is_some(), "{what}: the picture is shown");
}

#[test]
fn the_picture_shows_the_page_as_it_is_drawn_once_the_wait_is_over() {
    let (mut w, textures, _) = red_box_window();
    work::reset();
    open(&mut w, "pan_zoom");
    assert!(picture_in(&w).is_none(), "no picture before the wait is over");
    assert!(work::work().thumb_painted >= 5, "the outlines stand until then");
    wait(&mut w);
    assert!(is_red(colour_at(&w, &textures, 4.0, 4.0)), "the box is red in the picture");
    assert!(!is_red(colour_at(&w, &textures, 8.0, 6.0)), "and the paper beside it is not");
    assert_eq!(work::work().thumb_painted, 0, "nothing is selected, so no outline is over the picture");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_selected_shape_keeps_its_outline_over_the_picture() {
    let (mut w, _, id) = red_box_window();
    open(&mut w, "pan_zoom");
    wait(&mut w);
    work::reset();
    w.state_mut().select(&[id]);
    w.rest();
    assert!(picture_in(&w).is_some(), "the picture stays");
    assert!(work::work().thumb_painted >= 5, "and the outline of the selected shape is over it");
    assert_eq!(work::work().thumb_asks, 0, "a selection is no change of the page");
}

#[test]
fn ten_changes_in_a_row_ask_for_one_picture_of_the_window() {
    let (mut w, ..) = red_box_window();
    open(&mut w, "pan_zoom");
    wait(&mut w);
    work::reset();
    for _ in 0..10 {
        drop_box(&mut w);
    }
    assert_eq!(work::work().thumb_asks, 0, "none while the changes go on");
    wait(&mut w);
    assert_eq!(work::work().thumb_asks, 1);
}

#[test]
fn a_pane_that_is_closed_or_behind_another_asks_for_no_picture() {
    let (mut w, ..) = red_box_window();
    open(&mut w, "pan_zoom");
    wait(&mut w);
    run_command(&mut w, "window.pane", json!({"pane": "pan_zoom", "shown": false}));
    work::reset();
    drop_box(&mut w);
    wait(&mut w);
    assert_eq!(work::work().thumb_asks, 0, "closed");
    open(&mut w, "pan_zoom");
    open(&mut w, "size_position");
    run_command(&mut w, "window.paneDock", json!({"pane": "size_position", "with": "pan_zoom"}));
    run_command(&mut w, "window.paneTab", json!({"pane": "size_position"}));
    assert!(w.state().element("pane.pan_zoom").is_none(), "Pan & Zoom is behind");
    work::reset();
    drop_box(&mut w);
    wait(&mut w);
    assert_eq!(work::work().thumb_asks, 0, "behind Size & Position");
    run_command(&mut w, "window.paneTab", json!({"pane": "pan_zoom"}));
    wait(&mut w);
    assert_eq!(work::work().thumb_asks, 1, "in front again");
}

#[test]
fn a_drawer_that_fails_leaves_the_outlines_and_the_window_goes_on() {
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_pan_zoom_drawer(Box::new(|| Box::new(Fails)), true));
    drop_box(&mut w);
    work::reset();
    open(&mut w, "pan_zoom");
    wait(&mut w);
    assert!(picture_in(&w).is_none());
    assert!(work::work().thumb_painted >= 5, "the outlines stand");
    assert!(w.state().ui_panics() >= 1, "the failure is counted");
    drop_box(&mut w);
    w.advance(WAIT * 2);
    w.rest();
    assert_eq!(work::work().thumb_asks, 2, "one more try at the next change");
}

/// The nine stops above `whole`, from the nearest to it to the top, by the slider's rule.
fn stops_above(whole: f64) -> Vec<f64> {
    let first = [0.10, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 4.0];
    first.into_iter().chain((3..).map(|twos| 2.0 * f64::from(twos))).filter(|step| *step > whole * 1.01).take(9).collect()
}

/// In a window: the keys walk the page's stops, Home goes to the top from the whole page too, End goes to the whole page, and no shape is moved.
#[test]
fn the_keys_walk_the_ten_zooms_once_the_slider_has_the_keyboard() {
    let (mut w, _, id) = red_box_window();
    open(&mut w, "pan_zoom");
    run_command(&mut w, "view.fitPage", json!({}));
    w.state_mut().select(&[id]);
    w.rest();
    let whole = w.state().zoom();
    let above = stops_above(whole);
    let top = *above.last().unwrap();
    let second = above[above.len() - 2];
    let slider = rect_of(&w, "pane.pan_zoom.slider");
    click(&mut w, pos2(slider.center().x, slider.bottom() - 9.0));
    w.rest();
    assert!((w.state().zoom() - whole).abs() < 1e-9, "a press on the thumb changes nothing: {}", w.state().zoom());
    let revision = w.state().session().revision();
    let press = |w: &mut Window, pressed: Key, zoom: f64| {
        key(w, pressed, Modifiers::NONE);
        assert!((w.state().zoom() - zoom).abs() < 1e-9, "{pressed:?}: {} is not {zoom}", w.state().zoom());
    };
    press(&mut w, Key::Home, top);
    press(&mut w, Key::End, whole);
    for zoom in above.iter().copied().chain(std::iter::once(top)) {
        press(&mut w, Key::ArrowUp, zoom);
    }
    press(&mut w, Key::ArrowDown, second);
    press(&mut w, Key::ArrowRight, top);
    press(&mut w, Key::ArrowLeft, second);
    assert_eq!(w.state().session().revision(), revision, "the arrows did not move the shape selected");
}

/// On a page of 17 by 8.5 inches on a screen of two pixels to a point: its whole shows at 75 to 98 percent in this window, so its nine steps go to 1,400 percent, and the window's highest zoom is
/// about 1,002. The slider has its ten places all the same: the two above 1,000 percent both show the highest zoom, and the thumb goes from one to the other.
#[test]
fn a_place_whose_step_is_above_the_windows_highest_zoom_shows_the_highest() {
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None);
    let mut w = fast_window_at(app, [2200.0, 1300.0], 2.0);
    w.rest();
    run_command(&mut w, "page.size", json!({"width": 17, "height": 8.5, "page": 1}));
    open(&mut w, "pan_zoom");
    run_command(&mut w, "view.fitPage", json!({}));
    w.rest();
    let above = stops_above(w.state().zoom());
    let highest = 32_717.0 / (17.0 * 96.0 * 2.0);
    assert_eq!(above.iter().filter(|step| **step > highest).count(), 2, "{above:?} on a whole page of {}", w.state().zoom());
    let slider = rect_of(&w, "pane.pan_zoom.slider");
    click(&mut w, pos2(slider.center().x, slider.bottom() - 9.0));
    w.rest();
    for (presses, step) in above.iter().enumerate() {
        key(&mut w, Key::ArrowUp, Modifiers::NONE);
        let zoom = w.state().zoom();
        assert!((zoom - step.min(highest)).abs() < 1e-9, "after {} presses: {zoom}, not {step} or {highest}", presses + 1);
    }
    for zoom in [highest, above[6]] {
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
        assert!((w.state().zoom() - zoom).abs() < 1e-9, "down again: {} is not {zoom}", w.state().zoom());
    }
}

#[test]
fn the_pane_is_whole_at_every_width_and_in_both_looks() {
    let (mut w, ..) = red_box_window();
    open(&mut w, "pan_zoom");
    for theme in ["light", "dark"] {
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        for width in [200.0, 400.0] {
            set_dock_width(&mut w, width);
            check_pane(&mut w, &format!("{theme}, docked {width}"));
        }
        run_command(&mut w, "window.paneFloat", json!({"pane": "pan_zoom", "floating": true, "x": 100, "y": 150, "width": 200, "height": 420}));
        check_pane(&mut w, &format!("{theme}, floating"));
        run_command(&mut w, "window.paneFloat", json!({"pane": "pan_zoom", "floating": false}));
    }
}
