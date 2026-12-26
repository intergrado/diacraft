//! The press on OK of the output options card: a card drawn for the first time stands elsewhere than in the next frame, and nothing that comes later moves it.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use diacraft_ui_egui::{ExportPicker, PreviewHold, PrintCancel, PrintJob, PrintService, PrinterInfo};
use serde_json::json;

use super::{card, scaled_window, sent, wait_for_the_card_or_the_export};
use crate::edit::text::editing::{drag_tile_to, edit_window_with};
use crate::files::open::step_until;
use crate::support::{Rest, TempDir, button, move_to, press, run_command};

/// A printer whose driver answers only when the test says so.
struct Slow(Mutex<Receiver<f64>>);

impl PrintService for Slow {
    fn printers(&self) -> Vec<PrinterInfo> {
        Vec::new()
    }

    fn submit(&self, _pdf: &[u8], _job: &PrintJob, _cancel: &PrintCancel) -> Result<String, String> {
        Ok(String::new())
    }

    fn resolution(&self) -> Option<f64> {
        self.0.lock().unwrap().recv().ok()
    }
}

/// The dialog of the file answers late, as on a busy machine, so the card is first drawn in the frame that takes its answer. A press at the place of that frame is lost.
#[test]
fn ok_is_taken_when_the_dialog_of_the_file_answers_late() {
    let dir = TempDir::new("picture-late");
    let target = dir.file("a.png");
    let (answer, waiting) = channel::<PathBuf>();
    let waiting = Mutex::new(waiting);
    let late: ExportPicker = Arc::new(move |_| waiting.lock().unwrap().recv().ok());
    let hold = PreviewHold::closed();
    let gate = Arc::clone(&hold);
    let mut w = edit_window_with([1280.0, 900.0], move |app| app.with_export_hold(gate).with_export_picker(late));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    press(&mut w, "backstage.Export");
    assert!(w.state().export_dialog_open() && !w.state().picture_card_open(), "the dialog has not answered yet");
    answer.send(target.clone()).unwrap();
    wait_for_the_card_or_the_export(&mut w);
    assert!(w.state().picture_card_open(), "the card is asked");
    sent(&mut w);
    hold.open();
    w.rest();
    assert!(target.exists(), "{:?}", w.state().open_error());
}

/// The one thing that comes after the card is the printer's density. It arrives between a press and its release: OK has not moved, and takes the press.
#[test]
fn the_printers_answer_between_press_and_release_moves_nothing_and_ok_is_taken() {
    let dir = TempDir::new("picture-press");
    let target = dir.file("a.png");
    let (say, said) = channel::<f64>();
    let printer = Arc::new(Slow(Mutex::new(said)));
    let mut w = scaled_window(target.clone(), 1.0, |app| app.with_print_service(printer));
    // The press is held while the printer is asked, however long its thread takes to wake.
    w.ctx.options_mut(|options| options.input_options.max_click_duration = 60.0);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    press(&mut w, "backstage.Export");
    wait_for_the_card_or_the_export(&mut w);
    for name in ["picture.resolution", "picture.resolution.printer"] {
        press(&mut w, name);
        w.rest_holding();
    }
    assert_eq!(card(&w)["resolution_x"], "600", "the printer has not said yet");
    let ok = w.state().element("picture.ok").expect("OK").rect;
    for _ in 0..3 {
        move_to(&mut w, ok.center());
    }
    button(&mut w, ok.center(), true);
    say.send(300.0).unwrap();
    step_until(&mut w, 30, "the printer's answer", |w| !w.state().asking_printer_density());
    w.rest_holding();
    assert_eq!(card(&w)["resolution_x"], "300", "the answer came while the button was down");
    assert_eq!(w.state().element("picture.ok").expect("OK").rect, ok, "OK has not moved");
    button(&mut w, ok.center(), false);
    w.rest();
    assert!(target.exists(), "{:?}", w.state().open_error());
}
