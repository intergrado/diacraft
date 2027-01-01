//! The window of a master beside the drawing's (View, Window, Arrange All and Cascade): each is painted from its own document, one follows what is done in the other, and a press brings
//! it to the front.

use std::sync::{Arc, Mutex};

use diacraft_render::Rendered;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::{Drawer, Job, MakeDrawer, bundled_drawer};
use egui::{Rect, pos2};
use serde_json::{Value, json};

use super::{SIZE, a_box, active_document, edit, entry};
use crate::drawings::side_by_side::{painted_in, strip, tile, tiles};
use crate::drawings::strip::{beside, front, show, state};
use crate::edit::text::editing::key;
use crate::files::stencil_close::draw_a_box;
use crate::support::{Rest, Window, click, run_command, window};

/// A drawer that notes what it draws.
struct Noting {
    inner: Box<dyn Drawer>,
    drawn: Drawn,
}

/// The pictures that were drawn: each by the name of its page and how many shapes stand on it.
type Drawn = Arc<Mutex<Vec<(String, usize)>>>;

impl Drawer for Noting {
    fn draw(&mut self, job: &Job) -> Rendered {
        if let Some(page) = job.doc.page(job.page) {
            self.drawn.lock().unwrap().push((page.name.to_string(), page.shapes.len()));
        }
        self.inner.draw(job)
    }
}

/// A drawing with the master Box, whose window is in front, both side by side, and the pictures that are drawn from now on. The drawing has the window 1 and the master the window 2.
fn side_by_side() -> (Window, u32, Drawn) {
    let drawn = Drawn::default();
    let noted = Arc::clone(&drawn);
    let make = move || -> MakeDrawer {
        let drawn = Arc::clone(&noted);
        Box::new(move || Box::new(Noting { inner: bundled_drawer()(), drawn }))
    };
    let mut w = window(DiacraftApp::new(landscape_session(), None).with_view_drawers(make, true), SIZE);
    w.rest();
    let master = a_box(&mut w);
    edit(&mut w, master);
    run_command(&mut w, "window.arrangeAll", json!({}));
    w.rest();
    drawn.lock().unwrap().clear();
    (w, master, drawn)
}

fn taken(drawn: &Drawn) -> Vec<(String, usize)> {
    std::mem::take(&mut *drawn.lock().unwrap())
}

fn drawing_page(w: &Window) -> String {
    w.state().session().drawing_document().unwrap().pages.get(0).unwrap().name.to_string()
}

/// What a tile shows under its strip.
fn body(w: &Window, view: u64) -> String {
    painted_in(w, Rect::from_min_max(pos2(tile(w, view).left(), strip(w, view).bottom()), tile(w, view).max))
}

/// The size of the page of a window in points for each inch, as the state's place and zoom of it say.
fn zoom(w: &Window, view: u64) -> f64 {
    entry(w, view)["zoomPercent"].as_f64().unwrap_or_else(|| panic!("window {view} has no zoom"))
}

/// Both have a tile, and each its own page at its own fit: the page of the master is much smaller than the drawing's, so it is shown larger. The master's page tab stands alone in its row.
#[test]
fn arrange_all_takes_the_masters_window_in() {
    let (w, _, _) = side_by_side();
    let views: Vec<u64> = tiles(&w).into_iter().map(|(view, _)| view).collect();
    assert_eq!((views, state(&w)["tiles"]["inTabs"].clone()), (vec![1, 2], json!([])));
    assert!(zoom(&w, 2) > zoom(&w, 1) * 2.0, "{} and {}", zoom(&w, 1), zoom(&w, 2));
    assert!(w.state().element("tile.1.page-tab.1").is_some());
    let (drawing, master) = (body(&w, 1), body(&w, 2));
    assert!(drawing.contains(&drawing_page(&w)) && !drawing.contains("\"Box\""), "the page tabs of the drawing");
    assert!(master.contains("Box") && !master.contains(&drawing_page(&w)), "the page tab of the master");
    assert_eq!(w.state().ui_panics(), 0);
}

/// What is drawn in the master shows there at once, and no picture of the drawing is asked for. What a program changes in the drawing meanwhile shows in the drawing's tile.
#[test]
fn each_tile_follows_its_own_document() {
    let (mut w, _, drawn) = side_by_side();
    let page = drawing_page(&w);
    let before = body(&w, 1);
    draw_a_box(&mut w);
    let pictures = taken(&drawn);
    assert!(pictures.iter().any(|(name, shapes)| name == "Box" && *shapes == 2), "{pictures:?}");
    assert!(pictures.iter().all(|(name, _)| *name != page), "the drawing did not change: {pictures:?}");
    assert_eq!(body(&w, 1), before);

    let params = json!({"tool": "rectangle", "page": 1, "points": [[6.0, 6.0], [8.0, 7.0]]});
    run_command(&mut w, "document.run", json!({"document": "drawing", "command": "shape.draw", "params": params}));
    let pictures = taken(&drawn);
    assert!(pictures.iter().any(|(name, shapes)| *name == page && *shapes == 2), "{pictures:?}");
    assert_ne!(body(&w, 1), before);
    for _ in 0..5 {
        w.step();
    }
    assert_eq!(taken(&drawn), [], "at rest nothing more is drawn");
    assert_eq!((front(&w).1, active_document(&mut w)), (2, "master:1".to_owned()));
}

/// One press on a shape in the drawing's tile makes the drawing the active document and selects the shape, and the master keeps its undo step. The other way round it is the same.
#[test]
fn a_press_on_the_other_tile_acts_in_its_document() {
    let (mut w, _, _) = side_by_side();
    draw_a_box(&mut w);
    let shape = w.state().session().drawing_document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    show(&mut w, 1);
    let at = crate::edit::text::editing::at(&w, 3.0, 3.0);
    show(&mut w, 2);
    click(&mut w, at);
    w.rest();
    assert_eq!((front(&w).1, active_document(&mut w)), (1, "drawing".to_owned()));
    assert_eq!(state(&w)["selection"], json!([shape]));
    assert_eq!(tiles(&w).len(), 2);
    let master = strip(&w, 2).center();
    click(&mut w, master);
    w.rest();
    assert_eq!((front(&w).1, active_document(&mut w)), (2, "master:1".to_owned()));
    run_command(&mut w, "edit.undo", json!({}));
    assert!(!w.state().session().is_dirty(), "the step of the master was there still");
}

/// Yes at the close of the master: the window goes, the drawing has the whole area and shows the changed shape.
#[test]
fn an_update_shows_in_the_drawing() {
    let (mut w, _, drawn) = side_by_side();
    beside(&mut w);
    show(&mut w, 2);
    draw_a_box(&mut w);
    let (page, before) = (drawing_page(&w), body(&w, 1));
    taken(&drawn);
    run_command(&mut w, "master.close", json!({"update": true}));
    assert_eq!(tiles(&w).into_iter().map(|(view, _)| view).collect::<Vec<_>>(), [1, 3], "the place of the closed one stays free");
    assert_eq!(front(&w), (1, 1));
    assert!(taken(&drawn).iter().any(|(name, _)| *name == page));
    assert_ne!(body(&w, 1), before);
}

/// Cascade and the keys take it in as they take in any window, and a master of a drawing that is not in front is painted too.
#[test]
fn a_cascade_and_another_drawing_in_front_show_it_too() {
    let (mut w, _, _) = side_by_side();
    beside(&mut w);
    run_command(&mut w, "window.cascade", json!({}));
    assert_eq!(tiles(&w).len(), 3);
    assert_eq!(front(&w), (2, 3));
    run_command(&mut w, "window.arrangeAll", json!({}));
    let shown = [1, 2].map(|view| body(&w, view));
    assert!(shown[1].contains("Box") && shown.iter().all(|body| body.len() > 200));
    key(&mut w, egui::Key::F10, crate::files::saving::ctrl());
    assert_eq!((tiles(&w).len(), state(&w)["tiles"]["arrangement"].clone()), (0, Value::from("tabs")));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The drawing's own grid and guides are in its tile while the master is in front, by its own boxes, and the master's tile has none of them.
#[test]
fn the_boxes_of_each_window_hold_beside_the_other() {
    let (mut w, _, _) = side_by_side();
    let report = |w: &Window, view: u64| [entry(w, view)["grid"].clone(), entry(w, view)["rulers"].clone()];
    assert_eq!((report(&w, 1), report(&w, 2)), ([json!(true), json!(true)], [json!(false), json!(true)]));
    let with_grid = body(&w, 1);
    show(&mut w, 1);
    run_command(&mut w, "view.grid", json!({"on": false}));
    show(&mut w, 2);
    assert!(body(&w, 1).len() < with_grid.len(), "the lines of the grid are gone from the drawing's tile");
}
