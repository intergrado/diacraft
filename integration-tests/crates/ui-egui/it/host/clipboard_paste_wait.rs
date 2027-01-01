//! A pasted diagram that waits for a stencil's file in the browser (`docs/commands/clipboard.md`): the window keeps the text behind the card "Loading 1 stencil for the pasted
//! diagram…" and pastes it where the paste was asked once every file is here. The clipboard and the page's files are the tests' own.

use std::sync::Arc;

use diacraft_engine::stencil::store;
use diacraft_testkit::mxfile::ROOT_CELLS;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::json;

use crate::edit::clipboard::clipboard_shapes::{Host, Shared, blank};
use crate::host::stencil_fetch::{Fake, file, in_the_browser, shapes_on_page};
use crate::stencils::stencil_wait::{card_says, frames};
use crate::support::{Rest, Window, press, window};

const CARD: &str = "Loading 1 stencil for the pasted diagram…";

/// A note drawn with `annotation_1`, which pastes as the BPMN stencil's Text Annotation: what draw.io copies as text.
fn diagram() -> String {
    format!(
        "<mxGraphModel><root>{ROOT_CELLS}<mxCell id=\"n\" value=\"Check the totals\" style=\"shape=mxgraph.flowchart.annotation_1;align=left;html=1;\" vertex=\"1\" parent=\"1\">\
         <mxGeometry x=\"100\" y=\"100\" width=\"50\" height=\"100\" as=\"geometry\"/></mxCell></root></mxGraphModel>"
    )
}

fn stencil() -> &'static str {
    store::file_of("bpmn.text-annotation").expect("the Text Annotation is read from a stencil file")
}

/// A blank drawing in the browser's window, with the page's stencil host and a clipboard that holds the diagram.
fn paste_window(host: &Arc<Fake>) -> Window {
    let desk = Shared::default();
    desk.lock().unwrap().other_program_puts_text(&diagram());
    let app = DiacraftApp::new(blank(), None)
        .with_inline_pictures(bundled_drawer())
        .with_system_clipboard(Box::new(Host(1, desk)))
        .with_stencil_host(host.clone());
    let mut w = window(app, [1280.0, 900.0]);
    w.rest();
    w
}

/// Paste at the page point `(x, y)`, as a person's Paste with a place.
fn paste_at(w: &mut Window, x: f64, y: f64) {
    w.state_mut().execute("clipboard.paste", &json!({ "x": x, "y": y })).unwrap();
    frames(w, 6);
}

/// The place of the middle of the pasted shape.
fn pin(w: &Window) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.iter().next().expect("a shape");
    let cell = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
    (cell("PinX"), cell("PinY"))
}

fn master_name(w: &Window) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.iter().next().cloned()?;
    doc.master(shape.master?).and_then(|m| m.name.as_deref().map(str::to_owned))
}

#[test]
fn a_paste_that_waits_pastes_once_at_the_place_asked_for() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = paste_window(&host);
        paste_at(&mut w, 3.0, 4.0);
        assert!(w.state().is_gathering_stencils(), "it waits with the card: {:?}", w.state().notice());
        card_says(&w, CARD);
        assert_eq!((host.wanted(stencil()), shapes_on_page(&w)), (1, 0), "asked for once, nothing pasted");
        host.answer(stencil(), file(stencil()));
        frames(&mut w, 6);
        w.rest();
        assert!(!w.state().is_gathering_stencils(), "the card is gone");
        assert_eq!(shapes_on_page(&w), 1, "one paste");
        assert_eq!(master_name(&w).as_deref(), Some("Text Annotation"));
        let (x, y) = pin(&w);
        assert!((x - 3.0).abs() < 0.01 && (y - 4.0).abs() < 0.01, "where it was asked: {x}, {y}");
        assert_eq!(w.state().ui_panics(), 0);
    });
}

#[test]
fn a_second_paste_drops_the_first() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = paste_window(&host);
        paste_at(&mut w, 3.0, 4.0);
        paste_at(&mut w, 6.0, 7.0);
        card_says(&w, CARD);
        host.answer(stencil(), file(stencil()));
        frames(&mut w, 6);
        w.rest();
        assert_eq!(shapes_on_page(&w), 1, "the second alone");
        let (x, y) = pin(&w);
        assert!((x - 6.0).abs() < 0.01 && (y - 7.0).abs() < 0.01, "at the second's place: {x}, {y}");
    });
}

#[test]
fn cancel_or_another_drawing_ends_a_waiting_paste() {
    in_the_browser(|| {
        for new_drawing in [false, true] {
            let host = Arc::new(Fake::default());
            let mut w = paste_window(&host);
            paste_at(&mut w, 3.0, 4.0);
            if new_drawing {
                w.state_mut().execute("file.new", &json!({})).unwrap();
            } else {
                press(&mut w, "loading.cancel");
            }
            frames(&mut w, 3);
            assert!(!w.state().is_gathering_stencils(), "the wait is over");
            host.answer(stencil(), file(stencil()));
            frames(&mut w, 6);
            w.rest();
            assert_eq!(shapes_on_page(&w), 0, "nothing is pasted");
        }
    });
}
