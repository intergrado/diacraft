//! A print from the window of a drawing with more SVG pictures than its open draws sends every picture: nothing is left out.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_testkit::mxfile::svg_pictures;
use serde_json::json;

use super::print::{office, open_print, window_on};
use crate::support::{Rest, TempDir, press};

#[test]
fn a_print_sent_to_a_printer_draws_the_pictures_the_open_left() {
    let service = Arc::new(office());
    let dir = TempDir::new("print-pictures");
    std::fs::write(dir.file("many.drawio"), svg_pictures(130, 129)).unwrap();
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": dir.file("many.drawio").to_str().unwrap()})).unwrap();
    let mut w = window_on(session, [1280.0, 800.0], Some(Arc::clone(&service)), None);
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.start");
    w.rest();
    assert!(!service.jobs().is_empty(), "the print went to the printer");
    let said = w.state().notice().unwrap_or_default().to_owned();
    // A draw.io file opens as a drawing with its name, without the ending.
    assert!(said.starts_with("Sent many to Office laser"), "{said}");
    assert!(!said.contains("left out or drawn approximately"), "{said}");
}
