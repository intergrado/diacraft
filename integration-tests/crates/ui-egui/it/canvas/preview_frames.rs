//! The preview of a menu row on a big page is made off the window's thread: the window goes on drawing frames while the copy is made, shows
//! nothing new until it is made, and drops a copy for a row the pointer has left.
//!
//! The page is a thousand shapes joined by 999 connectors, on which Align takes seconds. A frame that waited for the copy would take as long, so the test times its frames beside the previews:
//! none may take over a tenth of a second and over an eighth of the time that the quicker preview took to come. Both times are the machine's, so a busy one makes both longer (every other test
//! of the window reads its own clock).

use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use egui::Pos2;
use serde_json::{Value, json};

use crate::stencils::stencils::Textures;
use crate::support::{Rest, TempDir, Window, button, fast_window_at_with, move_to};

/// The shapes of the page, the longest a frame of the window may take on any machine, and the part of a preview's time that it may take on a slow one.
const SHAPES: usize = 1_000;
const FRAME: Duration = Duration::from_millis(100);
const PART_OF_A_PREVIEW: u32 = 8;

/// The most frames waited for a preview, with a sleep between them: a bound that fails a preview that never comes.
const FRAMES_WAITED: u32 = 60_000;

struct Big {
    w: Window,
    /// The longest a frame took since the page was shown, and the frames counted.
    slowest: Duration,
    frames: u32,
    /// How long the quicker of the previews waited for took to come.
    quickest_preview: Duration,
    ids: Vec<u32>,
    _dir: TempDir,
}

impl Big {
    /// Runs `frame`, which draws one frame, and notes how long it took.
    fn timed(&mut self, frame: impl FnOnce(&mut Window)) {
        let start = Instant::now();
        frame(&mut self.w);
        self.slowest = self.slowest.max(start.elapsed());
        self.frames += 1;
    }

    /// A click at `at`, each of its frames timed by itself.
    fn click_at(&mut self, at: Pos2) {
        for _ in 0..3 {
            self.timed(|w| drop(move_to(w, at)));
        }
        self.timed(|w| drop(button(w, at, true)));
        self.timed(|w| drop(button(w, at, false)));
    }

    fn centre(&self, element: &str) -> Pos2 {
        self.w.state().element(element).unwrap_or_else(|| panic!("{element} is not drawn")).rect.center()
    }

    fn state(&self) -> Value {
        self.w.state().window_state()["themePreview"].clone()
    }

    /// Frames, one after another with a short sleep between them, until the window shows a preview of `command`.
    fn wait_for_preview_of(&mut self, command: &str) {
        let start = Instant::now();
        for _ in 0..FRAMES_WAITED {
            if self.w.state().canvas_report().preview && self.state()["showing"].as_str().is_some_and(|s| s.starts_with(command)) {
                self.quickest_preview = self.quickest_preview.min(start.elapsed());
                return;
            }
            self.timed(|w| w.step());
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("no preview of {command} came: {}", self.state());
    }

    /// No frame so far took so long that a copy can have been made in it.
    fn no_frame_waited(&self) {
        let limit = FRAME.max(self.quickest_preview / PART_OF_A_PREVIEW);
        assert!(
            self.slowest < limit,
            "a frame of the window took {:?} (over {limit:?}), in {} frames; the quicker preview took {:?}",
            self.slowest,
            self.frames,
            self.quickest_preview
        );
    }

    /// What a preview must not change: the revision, the undo and redo lists and the unsaved mark.
    fn drawing(&self) -> Value {
        let s = self.w.state().session();
        let history = s.history().unwrap();
        json!({"revision": s.revision(), "undo": history.undo_len(), "redo": history.redo_len(), "dirty": s.is_dirty()})
    }
}

/// A graph of `SHAPES` boxes in rows of forty, a little out of line with each other, each joined to the next.
fn graph() -> String {
    let mut text = String::from("digraph {\n  graph [bb=\"0,0,3280,1300\"];\n  node [shape=box, width=\"0.8\", height=\"0.4\", fixedsize=true];\n");
    for n in 0..SHAPES {
        text += &format!("  n{n} [pos=\"{},{}\"];\n", 40 + (n % 40) * 80 + (n * 7) % 13, 1260 - (n / 40) * 50 - (n * 11) % 9);
    }
    for n in 1..SHAPES {
        text += &format!("  n{} -> n{n};\n", n - 1);
    }
    text + "}\n"
}

fn big_page() -> Big {
    let dir = TempDir::new("preview-frames");
    let file = dir.file("chain.gv");
    std::fs::write(&file, graph()).unwrap();
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": file})).unwrap();
    assert_eq!(
        session.document().unwrap().page(1).unwrap().connects.len(),
        2 * (SHAPES - 1),
        "a thousand shapes and 999 connectors, each glued at both ends"
    );
    let app = DiacraftApp::new(session, None)
        .with_threaded_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
        .with_threaded_theme_preview(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = fast_window_at_with(app, [1600.0, 900.0], 1.0, Textures::default());
    w.rest();
    let ids: Vec<u32> = (1..=SHAPES as u32).collect();
    w.state_mut().select(&ids);
    w.rest();
    Big { w, slowest: Duration::ZERO, frames: 0, quickest_preview: Duration::MAX, ids, _dir: dir }
}

#[test]
fn a_preview_on_a_page_of_a_thousand_shapes_is_made_while_the_window_goes_on_and_a_row_the_pointer_left_shows_nothing() {
    let mut b = big_page();
    let before = b.drawing();
    let selected = b.w.state().selection().len();
    assert_eq!(selected, b.ids.len());
    // Open the Align menu and rest the pointer on Align Left.
    let gallery = b.centre("ribbon.Home.AlignGallery");
    b.click_at(gallery);
    b.w.rest();
    let left = b.centre("menu.AlignShapesLeft");
    b.timed(|w| drop(move_to(w, left)));
    b.w.advance(Duration::from_millis(110));
    b.timed(|w| w.step());
    // The copy is being made: the window shows no preview yet, and goes on drawing.
    assert!(b.state()["pending"].as_bool().unwrap(), "the copy is on its way: {}", b.state());
    assert!(!b.w.state().canvas_report().preview, "nothing shows until the copy is made");
    // Moving on to Auto Align before it comes: the copy for Align Left is dropped when it arrives, and the preview that shows is Auto Align's.
    let auto = b.centre("menu.AutoAlign");
    b.timed(|w| drop(move_to(w, auto)));
    b.w.advance(Duration::from_millis(110));
    b.wait_for_preview_of("shape.autoalign");
    assert!(b.w.state().canvas_report().preview);
    assert_eq!(b.drawing(), before, "the preview changed the drawing");
    // Neither the frame that asked for a copy nor one after it waited for the copy.
    b.no_frame_waited();
    // The pointer goes back to Align Left: its preview comes in its turn, and the page is as it was when the pointer leaves.
    let left = b.centre("menu.AlignShapesLeft");
    b.timed(|w| drop(move_to(w, left)));
    b.w.advance(Duration::from_millis(110));
    b.wait_for_preview_of("shape.align ");
    b.no_frame_waited();
    let empty = b.w.state().element("canvas").unwrap().rect.right_bottom() - egui::vec2(40.0, 40.0);
    b.timed(|w| drop(move_to(w, empty)));
    b.w.rest();
    assert!(!b.w.state().canvas_report().preview, "the pointer left the row");
    assert_eq!(b.drawing(), before);
    // For the log of a run that does not capture: how near the limit the slowest frame came.
    eprintln!("preview_frames: the slowest of {} frames took {:?}, the quicker preview {:?}", b.frames, b.slowest, b.quickest_preview);
}
