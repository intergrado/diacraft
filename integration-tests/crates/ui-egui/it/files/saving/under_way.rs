//! A save made on a thread of its own: the window goes on drawing, the drawing that is saved takes no changes, and what would cut the save short waits for its end. The test holds the thread at a gate
//! before it makes the file.

mod ends;
mod several_drawings;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{ControlRequest, DiacraftApp, PreviewHold};
use egui::{Key, Modifiers, ViewportCommand};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use super::{ctrl, window_with_save};
use crate::edit::text::editing::{at, key_without_waiting, shape_ids};
use crate::support::{Rest, TempDir, Window, button, call, commands, fast_window, move_to, press, run_command, send};

/// How long a held save may take to end once it is let go: the save of a test that hangs is a failure and not a run that never ends.
const SAVE_BOUND: Duration = Duration::from_secs(30);

/// What the card says.
const CARD: &str = "Saving plan.diacraft...";

/// What a program is told that wants to change the drawing.
const REFUSED: &str = "A save is under way. Try again when it has ended.";

/// A window whose saves wait at a gate, on a drawing with two shapes and a file that holds one.
struct Held {
    w: Window,
    tx: Sender<ControlRequest>,
    hold: Arc<PreviewHold>,
    dir: TempDir,
    file: PathBuf,
}

impl Held {
    fn new(what: &str) -> Held {
        Held::with(what, |app| app)
    }

    /// [`Held::new`], with `build` giving the app its options.
    fn with(what: &str, build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Held {
        let (dir, hold) = (TempDir::new(what), PreviewHold::closed());
        let (tx, rx) = channel();
        let app = DiacraftApp::new(landscape_session(), Some(rx)).with_inline_pictures(bundled_drawer()).with_save_hold(Arc::clone(&hold));
        let mut w = fast_window(build(app), [1100.0, 700.0]);
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        std::fs::create_dir(dir.file("in")).unwrap();
        let file = dir.file("in").join("plan.diacraft");
        drop_at(&mut w, 3.0);
        run_command(&mut w, "file.save_as", json!({"path": file}));
        drop_at(&mut w, 6.0);
        assert!(w.state().is_dirty());
        Held { w, tx, hold, dir, file }
    }

    /// Ctrl+S: the save has begun, and waits at the gate.
    fn save(&mut self) {
        key_without_waiting(&mut self.w, Key::S, ctrl());
        assert!(self.w.state().saving_now(), "the save is under way: {:?}", self.w.state().notice());
    }

    /// Lets the saves go, and gives every viewport command sent until they have ended and the window has answered.
    fn let_go(&mut self) -> Vec<ViewportCommand> {
        self.hold.open();
        let (start, mut sent) = (Instant::now(), Vec::new());
        while self.w.state().saving_now() {
            assert!(start.elapsed() < SAVE_BOUND, "the save did not end");
            self.w.step();
            sent.extend(commands(&self.w));
            std::thread::sleep(Duration::from_millis(2));
        }
        for _ in 0..4 {
            self.w.step();
            sent.extend(commands(&self.w));
        }
        sent
    }

    fn ask(&mut self, command: &str, params: Value) -> Result<Value, String> {
        call(&mut self.w, &self.tx, "engine.execute", json!({"command": command, "params": params}))
    }

    /// `ui.inspect`'s answer.
    fn inspect(&mut self) -> Value {
        call(&mut self.w, &self.tx, "ui.inspect", json!({})).unwrap()
    }
}

/// Drops a rectangle 2 inches up the first page of the drawing in front.
fn drop_at(w: &mut Window, x: f64) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 2.0}));
}

fn steps(w: &mut Window, frames: usize) {
    for _ in 0..frames {
        w.step();
    }
}

/// The shapes on the first page of the drawing saved at `path`.
fn shapes_in(path: &Path) -> usize {
    let mut other = Session::new();
    other.execute("file.open", &json!({"path": path})).unwrap();
    other.document().unwrap().pages.get(0).unwrap().shapes.len()
}

#[test]
fn the_window_draws_frames_while_a_save_is_made() {
    let mut held = Held::new("save-held");
    let ids = shape_ids(&held.w);
    held.w.state_mut().select(&[ids[1]]);
    held.save();
    let (before, revision) = (held.w.state().frames(), held.w.state().session().revision());
    steps(&mut held.w, 20);
    assert!(held.w.state().frames() >= before + 20, "the window draws");
    assert!(held.w.query_by_label(CARD).is_none(), "no card before half a second has passed");
    held.w.advance(Duration::from_millis(499));
    steps(&mut held.w, 3);
    assert!(held.w.query_by_label(CARD).is_none());
    held.w.advance(Duration::from_millis(1));
    steps(&mut held.w, 3);
    assert!(held.w.query_by_label(CARD).is_some(), "the card is there after it");

    // By a key, by hand and by a program: nothing changes the drawing.
    key_without_waiting(&mut held.w, Key::Delete, Modifiers::NONE);
    let (from, to) = (at(&held.w, 6.0, 2.0), at(&held.w, 7.0, 4.0));
    steps(&mut held.w, 1);
    for pos in [from, from] {
        move_to(&mut held.w, pos);
    }
    button(&mut held.w, from, true);
    for step in 1..=5 {
        move_to(&mut held.w, from + (to - from) * (step as f32 / 5.0));
    }
    button(&mut held.w, to, false);
    let refused = held.ask("shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0, "y": 1.0})).unwrap_err();
    assert!(refused.contains(REFUSED), "{refused}");
    assert_eq!((shape_ids(&held.w), held.w.state().session().revision()), (ids, revision), "the drawing is as it was");
    assert_eq!(held.ask("document.inspect", json!({})).unwrap()["title"], held.w.state().session().document().unwrap().title[..]);
    // Ctrl+S once more does nothing.
    key_without_waiting(&mut held.w, Key::S, ctrl());
    assert_eq!(held.inspect()["saving"].as_array().unwrap().len(), 1);
    assert_eq!(shapes_in(&held.file), 1, "and the file is as it was");

    held.let_go();
    assert_eq!(held.w.state().notice(), Some("Saved plan.diacraft."));
    assert!(!held.w.state().is_dirty() && held.w.query_by_label(CARD).is_none());
    assert_eq!(held.w.state().window_title(), "plan.diacraft - DiaCraft", "the mark of unsaved changes is gone");
    assert_eq!(shapes_in(&held.file), 2);
    key_without_waiting(&mut held.w, Key::Delete, Modifiers::NONE);
    assert_eq!(shape_ids(&held.w).len(), 1, "the drawing takes changes again");
    assert_eq!(held.w.state().ui_panics(), 0);
}

/// A save that has ended by the end of the frame that starts it changes nothing on the screen but the words in the status bar.
#[test]
fn a_small_save_shows_no_card() {
    let dir = TempDir::new("save-small");
    let file = dir.file("plan.diacraft");
    let mut w = window_with_save(&file, &Arc::default());
    drop_at(&mut w, 3.0);
    run_command(&mut w, "file.save_as", json!({"path": file}));
    drop_at(&mut w, 6.0);
    w.input_mut().events.push(egui::Event::Key { key: Key::S, physical_key: None, pressed: true, repeat: false, modifiers: ctrl() });
    w.step();
    assert!(!w.state().saving_now() && !w.state().is_dirty(), "the frame that saw the key has saved");
    assert_eq!(w.state().notice(), Some("Saved plan.diacraft."));
    w.advance(Duration::from_secs(1));
    steps(&mut w, 3);
    assert!(w.query_by_label(CARD).is_none());
    assert_eq!(shapes_in(&file), 2);
}

/// The card says how long the save has taken from the second second on, and its help button opens the help of saving.
#[test]
fn the_card_counts_the_seconds() {
    let mut held = Held::new("save-seconds");
    held.save();
    held.w.advance(Duration::from_millis(2_100));
    steps(&mut held.w, 3);
    assert!(held.w.query_by_label("Saving plan.diacraft... 2 s").is_some());
    assert_eq!(held.inspect()["saving"], json!([{"drawing": 1, "seconds": 2}]));
    assert_eq!(held.w.query_all_by_label("Cancel").count(), 0, "nothing cuts a save short");
    press(&mut held.w, "dialog.help.card_saving");
    let help = held.w.state().window_state()["help"].clone();
    assert_eq!((&help["open"], &help["context"]), (&json!(true), &json!("dialog:card_saving")));
    assert!(held.w.state().saving_card_shows(), "the card stays");
    held.let_go();
    assert_eq!(held.inspect()["saving"], json!([]));
}

/// A program that saves is answered when the save has ended, with what the command answers.
#[test]
fn a_program_is_answered_when_its_save_has_ended() {
    let mut held = Held::new("save-program");
    let answer = send(&held.tx, "engine.execute", json!({"command": "file.save", "params": {}}));
    steps(&mut held.w, 10);
    assert!(held.w.state().saving_now() && answer.try_recv().is_err(), "the answer waits");
    for replacing in [("file.new", json!({})), ("file.open", json!({"path": held.file}))] {
        let refused = held.ask(replacing.0, replacing.1).unwrap_err();
        assert!(refused.contains(REFUSED), "{refused}");
    }
    // A second save of the drawing waits for the first.
    let again = send(&held.tx, "engine.execute", json!({"command": "file.save", "params": {}}));
    steps(&mut held.w, 3);
    assert!(again.try_recv().is_err());
    held.let_go();
    for reply in [answer.try_recv().unwrap(), again.try_recv().unwrap()] {
        assert_eq!(reply.unwrap()["dirty"], false, "with the answer of the command");
    }
    assert_eq!(shapes_in(&held.file), 2);
}

/// What a save of a program is refused for is the command's own error, and no question is raised.
#[test]
fn a_program_is_told_that_the_file_changed_and_nobody_is_asked() {
    let mut held = Held::new("save-program-changed");
    let answer = send(&held.tx, "engine.execute", json!({"command": "file.save", "params": {}}));
    steps(&mut held.w, 2);
    std::fs::write(&held.file, b"something else").unwrap();
    held.let_go();
    let refused = answer.try_recv().unwrap().unwrap_err();
    assert!(refused.contains("force"), "{refused}");
    assert!(!held.w.state().changed_prompt_open() && held.w.state().is_dirty());
}
