use diacraft_engine::guard;
use diacraft_render::Rendered;
use diacraft_testkit::fixtures::blank_session;
use egui_kittest::Harness;
use serde_json::{Value, json};

use super::*;
use crate::files::save::Then;
use crate::render_worker::{Drawer, Job, MakeDrawer};
use crate::snap_reader::SnapReader;

/// Draws a white image of the size asked for, at once.
struct White;

type Window = Harness<'static, DiacraftApp>;

impl Drawer for White {
    fn draw(&mut self, job: &Job) -> Rendered {
        let (width, height) = (job.view.width, job.view.height);
        Rendered { rgba_premul: vec![255; width as usize * height as usize * 4], width, height, skipped: Vec::new() }
    }
}

fn white() -> MakeDrawer {
    Box::new(|| Box::new(White))
}

fn app() -> DiacraftApp {
    DiacraftApp::new(blank_session(), None).with_view_drawers(white, true).with_snap_reader(SnapReader::inline())
}

/// A window on a new drawing, drawn, and the drawing.
fn window() -> (Window, DrawingId) {
    let mut w = Harness::builder().with_size([1100.0, 800.0]).build_eframe(|_| app());
    frames(&mut w);
    let first = w.state().drawings.front().unwrap();
    (w, first)
}

fn frames(w: &mut Window) {
    for _ in 0..3 {
        w.step();
    }
}

fn run(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    frames(w);
    answer
}

fn add(w: &mut Window) -> DrawingId {
    let id = w.state_mut().add_drawing(blank_session()).unwrap();
    frames(w);
    id
}

fn show(w: &mut Window, id: DrawingId) {
    w.state_mut().switch_drawing(id).unwrap();
    frames(w);
}

/// Drops a rectangle on the page `page` and gives its `ID`.
fn drop_on(w: &mut Window, page: u32, x: f64) -> u32 {
    let made = run(w, "shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": 3.0}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn shapes(app: &DiacraftApp) -> usize {
    app.session.document().unwrap().pages.iter().map(|page| page.shapes.len()).sum()
}

/// What a person sees that a drawing keeps: its page, zoom, selection, undo steps and shapes.
fn kept(w: &Window) -> Value {
    let app = w.state();
    let state = app.window_state();
    let steps = app.session.history().map_or(0, |h| h.undo_len());
    json!({"page": state["page"], "zoom": state["zoomPercent"], "selection": state["selection"], "undo": steps, "shapes": shapes(app)})
}

#[test]
fn each_drawing_keeps_its_page_zoom_selection_and_undo() {
    let (mut w, first) = window();
    drop_on(&mut w, 1, 2.0);
    run(&mut w, "page.add", json!({}));
    let page = w.state().session.document().unwrap().pages.get(1).unwrap().id;
    run(&mut w, "page.select", json!({"id": page}));
    let shape = drop_on(&mut w, page, 4.0);
    run(&mut w, "edit.select", json!({"ids": [shape]}));
    run(&mut w, "view.zoom", json!({"percent": 173}));
    let before = kept(&w);
    assert_eq!((&before["page"], &before["selection"], before["zoom"].as_f64()), (&json!(page), &json!([shape]), Some(173.0)), "{before}");

    let second = add(&mut w);
    let blank = kept(&w);
    assert_eq!((&blank["selection"], &blank["undo"], &blank["shapes"]), (&json!([]), &json!(0), &json!(0)), "a new drawing starts afresh: {blank}");
    assert_ne!(blank["zoom"], before["zoom"], "and is fitted");
    drop_on(&mut w, 1, 5.0);
    run(&mut w, "view.zoom", json!({"percent": 61}));
    let other = kept(&w);

    show(&mut w, first);
    assert_eq!(kept(&w), before, "the first drawing is as it was left");
    run(&mut w, "edit.undo", json!({}));
    assert_eq!(shapes(w.state()), 1, "Undo takes back a step of this drawing");
    show(&mut w, second);
    assert_eq!(kept(&w), other, "and none of the other's");
}

#[test]
fn the_tool_the_format_painter_and_the_open_panes_stay_on() {
    let (mut w, first) = window();
    let source = drop_on(&mut w, 1, 2.0);
    run(&mut w, "shape.format", json!({"ids": [source], "page": 1, "weight": 7.25}));
    run(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    run(&mut w, "window.externalData", json!({"shown": true}));
    run(&mut w, "tool.rectangle", json!({}));
    let on = |w: &Window| {
        let state = w.state().window_state();
        json!([state["tool"], state["panes"], w.state().external_data_shown()])
    };
    let before = on(&w);
    assert_eq!(before, json!(["rectangle", [["size_position"]], true]));
    let second = add(&mut w);
    assert_eq!(on(&w), before, "in a drawing that was opened");
    show(&mut w, first);
    assert_eq!(on(&w), before, "and in the one it came from");

    run(&mut w, "tool.pointer", json!({}));
    run(&mut w, "edit.select", json!({"ids": [source]}));
    run(&mut w, "format.painter", json!({"on": true, "keep": true}));
    show(&mut w, second);
    assert_eq!(w.state().window_state()["formatPainter"]["keep"], true, "the Format Painter is on in the other drawing");
    let target = drop_on(&mut w, 1, 4.0);
    run(&mut w, "format.painter", json!({"to": [target], "keep": true}));
    let look = w.state_mut().execute("shape.formatting", &json!({"ids": [target], "page": 1})).unwrap();
    let weight = look["shapes"][0]["weight"].as_f64().unwrap();
    assert!((weight - 7.25).abs() < 1e-6, "and paints there with the look it holds: {weight}");
}

#[test]
fn a_copy_in_one_drawing_is_pasted_in_the_next() {
    let (mut w, first) = window();
    let shape = drop_on(&mut w, 1, 2.0);
    run(&mut w, "edit.select", json!({"ids": [shape]}));
    run(&mut w, "clipboard.copy", json!({}));
    add(&mut w);
    run(&mut w, "clipboard.paste", json!({}));
    assert_eq!(shapes(w.state()), 1, "the copy came with the person, with no system clipboard");
    let more = drop_on(&mut w, 1, 6.0);
    let all: Vec<u32> = w.state().session.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect();
    assert!(all.contains(&more) && all.len() == 2);
    run(&mut w, "edit.select", json!({"ids": all}));
    run(&mut w, "clipboard.copy", json!({}));
    show(&mut w, first);
    run(&mut w, "clipboard.paste", json!({}));
    assert_eq!(shapes(w.state()), 3, "a newer copy takes the place of the one that was made here");
}

#[test]
fn a_panic_in_a_parked_drawing_leaves_the_front_in_front() {
    let (mut w, first) = window();
    drop_on(&mut w, 1, 2.0);
    let second = add(&mut w);
    let before = kept(&w);
    let caught = guard::catch_panic(|| {
        w.state_mut().in_drawing::<()>(first, |app| {
            app.ui.page = None;
            panic!("a test's own panic");
        })
    });
    assert!(caught.is_err());
    assert_eq!(w.state().drawings.held(), Some(first), "the panic left the other drawing in the window's fields");
    w.step();
    assert_eq!((w.state().drawings.held(), w.state().drawings.front()), (Some(second), Some(second)), "the next frame begins with the one in front");
    frames(&mut w);
    assert_eq!(kept(&w), before);
    show(&mut w, first);
    assert_eq!(shapes(w.state()), 1, "and the other is still there");
}

#[test]
fn a_drawing_behind_is_worked_on_and_the_one_in_front_stays() {
    let (mut w, first) = window();
    let second = add(&mut w);
    run(&mut w, "view.zoom", json!({"percent": 61}));
    let before = (kept(&w), w.state().drawings_state()["active"].clone(), w.state().ui.pictures.image_pixels());
    let params = json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0});
    let made = w.state_mut().in_drawing(first, |app| app.execute("shape.drop", &params).map(|_| shapes(app))).expect("the drawing is open");
    assert_eq!(made.ok(), Some(1));
    assert_eq!((kept(&w), w.state().drawings_state()["active"].clone(), w.state().ui.pictures.image_pixels()), before);
    assert_eq!(w.state().notice(), None, "nothing is said of it");
    let app = w.state_mut();
    assert_eq!(app.in_drawing(first, |app| app.in_drawing(second, |_| ())), Some(None), "a visit from a visit is refused");
    assert!(app.in_drawing(first, |app| app.switch_drawing(second)).unwrap().is_err(), "and so is a switch from one");
    assert_eq!(app.in_drawing(second, |app| shapes(app)), Some(0), "the one in front is worked on where it is");
    let gone = app.drawings.next_id().unwrap();
    assert_eq!(app.in_drawing(gone, |_| ()), None, "a drawing that is not open");
    show(&mut w, first);
    assert_eq!(shapes(w.state()), 1);
}

/// The drawing changed while it was hidden: what comes to the front is read as it is.
#[test]
fn what_went_while_a_drawing_was_hidden_is_not_shown_or_selected() {
    let (mut w, first) = window();
    let stays = drop_on(&mut w, 1, 2.0);
    let goes = drop_on(&mut w, 1, 5.0);
    run(&mut w, "edit.select", json!({"ids": [stays, goes]}));
    let second = add(&mut w);
    w.state_mut().in_drawing(first, |app| app.session.execute("shape.delete", &json!({"ids": [goes], "page": 1}))).unwrap().unwrap();
    w.state_mut().switch_drawing(first).unwrap();
    assert_eq!(w.state().selection(), [stays], "before a frame is drawn");
    run(&mut w, "page.add", json!({}));
    let page = w.state().session.document().unwrap().pages.get(1).unwrap().id;
    run(&mut w, "page.select", json!({"id": page}));
    show(&mut w, second);
    w.state_mut().in_drawing(first, |app| app.session.execute("page.delete", &json!({"id": page}))).unwrap().unwrap();
    w.state_mut().switch_drawing(first).unwrap();
    assert_eq!(w.state().ui.page, Some(1), "the first page takes the place of the one that is gone");
}

#[test]
fn the_persons_settings_are_the_same_in_every_drawing() {
    let (mut w, first) = window();
    run(&mut w, "theme.apply_to_new_shapes", json!({"on": false}));
    add(&mut w);
    assert!(!w.state().session.apply_theme_to_new_shapes());
    run(&mut w, "theme.apply_to_new_shapes", json!({"on": true}));
    show(&mut w, first);
    assert!(w.state().session.apply_theme_to_new_shapes(), "a change made in one is in the next");
}

#[test]
fn a_drawing_that_is_taken_out_gives_way_to_the_one_before_it() {
    let (mut w, first) = window();
    drop_on(&mut w, 1, 2.0);
    let second = add(&mut w);
    let third = add(&mut w);
    show(&mut w, first);
    show(&mut w, third);
    run(&mut w, "tool.rectangle", json!({}));
    w.state_mut().remove_drawing(third).unwrap();
    frames(&mut w);
    assert_eq!(w.state().drawings.front(), Some(first), "the one that was in front before, and not the one beside it");
    assert_eq!(shapes(w.state()), 1);
    assert_eq!(w.state().window_state()["tool"], "rectangle", "the tool is the person's");
    w.state_mut().remove_drawing(second).unwrap();
    frames(&mut w);
    assert_eq!((w.state().drawings.front(), w.state().drawings.order().ids()), (Some(first), &[first][..]), "one behind goes and the front stays");
    assert_eq!(w.state_mut().remove_drawing(second), Err("That drawing is not open.".to_owned()));
}

#[test]
fn in_the_place_of_the_only_drawing_stands_no_document() {
    let (mut w, first) = window();
    drop_on(&mut w, 1, 2.0);
    w.state_mut().remove_drawing(first).unwrap();
    frames(&mut w);
    assert!(w.state().session.document().is_none());
    assert_ne!(w.state().drawings.front(), Some(first), "its number is not given again");
    assert_eq!(w.state().drawings.order().len(), 1);
    run(&mut w, "file.new", json!({}));
    assert_eq!((w.state().drawing_name(), shapes(w.state())), ("Drawing2".to_owned(), 0));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drawing_past_the_most_is_refused_in_words() {
    let mut app = app();
    for _ in 1..MOST_DRAWINGS {
        app.add_drawing(blank_session()).unwrap();
    }
    let before = app.drawings_state();
    assert_eq!(app.add_drawing(blank_session()), Err("20 drawings are open. Close one to open another.".to_owned()));
    assert_eq!(app.drawings_state(), before);
}

/// What is no dialog and holds a drawing all the same: a save that something waits for, and Presentation Mode. Every dialog is tried in the window's own tests.
#[test]
fn a_save_that_is_waited_for_and_presentation_mode_hold_the_drawing() {
    let (mut w, first) = window();
    let second = add(&mut w);
    let words = Err("Finish or close what is open first.".to_owned());
    w.state_mut().saving.after = Some(Then::Close);
    assert_eq!(w.state_mut().switch_drawing(first), words);
    assert_eq!(w.state_mut().add_drawing(blank_session()).map(|_| ()), words);
    assert_eq!(w.state_mut().remove_drawing(second), words);
    w.state_mut().saving.after = None;
    run(&mut w, "window.presentation", json!({"on": true}));
    assert_eq!(w.state_mut().switch_drawing(first), words);
    assert_eq!(w.state().drawings.front(), Some(second));
    assert_eq!(w.state_mut().switch_drawing(second), Ok(()), "the one in front is there already");
    run(&mut w, "window.presentation", json!({"on": false}));
    assert_eq!(w.state_mut().switch_drawing(first), Ok(()));
}

#[test]
fn a_hidden_drawing_has_no_worker() {
    let mut w = Harness::builder()
        .with_size([1100.0, 800.0])
        .build_eframe(|_| DiacraftApp::new(blank_session(), None).with_view_drawers(white, false).with_snap_reader(SnapReader::inline()));
    let first = w.state().drawings.front().unwrap();
    drop_on(&mut w, 1, 2.0);
    assert!(w.state().ui.pictures.has_worker(), "the drawing in front has a worker for its pictures");
    w.state_mut().ui.stencils.scratch.insert("basic".to_owned(), None);
    add(&mut w);
    let hidden = w.state().drawings.parked(first).unwrap();
    assert!(!hidden.ui.pictures.has_worker(), "a hidden one has none");
    assert!(!hidden.ui.theme_preview.pictures.has_worker());
    assert!(hidden.ui.stencils.scratch.is_empty(), "and no sessions for its tiles");
    show(&mut w, first);
    run(&mut w, "view.zoom", json!({"percent": 40}));
    assert!(w.state().ui.pictures.has_worker(), "one starts again when it is shown and has a picture to draw");
}

/// 24 million pixels are the limit of the images of all windows that are not shown, whichever drawing they are of. The drawing hidden longest loses its image first.
#[test]
fn hidden_drawings_share_one_limit_of_pixels() {
    const LIMIT: u64 = 24_000_000;
    let mut w = Harness::builder().with_size([1400.0, 1100.0]).with_pixels_per_point(2.0).build_eframe(|_| app());
    let mut drawings = vec![w.state().drawings.front().unwrap()];
    let mut drawn = Vec::new();
    for n in 0..5 {
        if n > 0 {
            drawings.push(w.state_mut().add_drawing(blank_session()).unwrap());
        }
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
        for _ in 0..3 {
            // A graphics card takes larger images than egui assumes without one.
            w.input_mut().max_texture_side = Some(8192);
            w.step();
        }
        drawn.push(w.state().ui.pictures.image_pixels());
    }
    let hidden: Vec<u64> = drawings[..4].iter().map(|id| w.state().drawings.parked(*id).unwrap().ui.pictures.image_pixels()).collect();
    let (all, held) = (drawn[..4].iter().sum::<u64>(), hidden.iter().sum::<u64>());
    assert!(all > LIMIT && drawn.iter().all(|pixels| *pixels < LIMIT), "the test needs images that do not all fit: {drawn:?}");
    assert!(held <= LIMIT, "{hidden:?} of {drawn:?}");
    assert_eq!((hidden[0], hidden[3]), (0, drawn[3]), "the one hidden longest lost its image and the one hidden last has it: {hidden:?}");
}
