//! A measurement, run by hand and asserting nothing about time: the frames of a page of 5,041 shapes, with no tag and with a tag on each, the option on and off.
//! `cargo nextest run -p diacraft-ui-egui --run-ignored only -E 'test(frame_cost)' --no-capture`.

use std::time::{Duration, Instant};

use diacraft_doc::RowKey;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use egui::pos2;
use serde_json::json;

use crate::edit::text::editing::edit_window_on;
use crate::support::{Rest, Window, run_command};

/// Shapes across and down the page.
const SIDE: u32 = 71;

fn window_with(tags: bool) -> Window {
    let mut page = PageBuilder::new().name("Page-1").cell_u("PageWidth", "100", "IN").cell_u("PageHeight", "100", "IN");
    for n in 0..SIDE * SIDE {
        let (x, y) = (f64::from(n % SIDE) * 1.4 + 0.7, f64::from(n / SIDE) * 1.4 + 0.7);
        let mut shape = ShapeBuilder::new(n + 1);
        for (cell, value) in [("Width", "1"), ("Height", "0.7"), ("LocPinX", "0.5"), ("LocPinY", "0.35")] {
            shape = shape.cell_u(cell, value, "IN");
        }
        shape = shape.cell_u("PinX", &x.to_string(), "IN").cell_u("PinY", &y.to_string(), "IN");
        if tags {
            for (cell, value) in [("TagName", "Tavrin"), ("X", "0"), ("Y", "0"), ("XJustify", "0"), ("YJustify", "2"), ("DisplayMode", "2")] {
                shape = shape.row_cell("ActionTag", None, RowKey::name("First"), cell, value);
            }
        }
        page = page.shape(shape);
    }
    let doc = DocBuilder::new().page(1, page).build();
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("build", |d| {
            d.pages = doc.pages.clone();
            Ok(())
        })
        .unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    run_command(&mut w, "view.zoom", json!({"percent": 8}));
    w
}

fn step_time(w: &mut Window) -> Duration {
    let start = Instant::now();
    w.step();
    start.elapsed()
}

#[test]
#[ignore = "a measurement, run by hand"]
fn frame_cost_of_a_page_of_shapes_with_tags_and_without() {
    for (tags, on) in [(false, true), (false, false), (true, false), (true, true)] {
        let mut w = window_with(tags);
        run_command(&mut w, "window.showActionTags", json!({"on": on}));
        // The frame after a change of the drawing reads again.
        w.state_mut().execute("shape.set_text", &json!({"id": 1, "text": "x"})).unwrap();
        let first = step_time(&mut w);
        w.rest();
        let mut frames = Vec::new();
        for n in 0..30_u16 {
            w.input_mut().events.push(egui::Event::PointerMoved(pos2(600.0 + f32::from(n), 400.0)));
            frames.push(step_time(&mut w));
        }
        frames.sort();
        let buttons = w.state().elements().iter().filter(|e| e.name.starts_with("action_tag.")).count();
        eprintln!("tags {tags}, option {on}: first {first:?}, middle frame {:?}, buttons {buttons}", frames.get(15).copied().unwrap_or_default());
    }
}
