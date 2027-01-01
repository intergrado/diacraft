//! A session with one page of many BPMN Tasks joined by flows, and the edits a person makes of one Task.

use std::fmt::Write as _;
use std::path::Path;

use diacraft_doc::{Document, Shape};
use diacraft_engine::snap::{self, Kind, SnapSettings};
use diacraft_engine::{Session, memfs};
use serde_json::{Value, json};

use super::blocks::in_blocks;

/// The most Tasks that are opened from a file: a larger page is rows of so many.
const BLOCK: usize = 50;

/// A session with one page of many BPMN Tasks, joined by flows: a process as `file.open` reads it from a `.bpmn` file with no diagram. **A page of more than [`BLOCK`] Tasks is copies of such a
/// process, one above the other**, since opening thousands takes most of a minute; a flow joins each Task to the next of its block. A Task is a group of a dozen shapes that all take their formulas
/// from the master, so it is the page on which what one edit costs shows soonest.
pub struct BpmnPage {
    pub session: Session,
    /// The `ID`s of the Tasks, in the order of the flow.
    pub tasks: Vec<u32>,
    /// The `ID` of the page.
    pub page: u32,
}

impl BpmnPage {
    /// A page of `count` Tasks, with the flows between those of each block. The file is read from the memory of this thread, so nothing is written on the disk.
    pub fn of(count: usize) -> BpmnPage {
        let session = opened(count.min(BLOCK));
        let session = if count > BLOCK {
            let doc = in_blocks(session.document().expect("an open drawing"), BLOCK, count, is_task);
            Session::with_test_document(doc).expect("a page of blocks")
        } else {
            session
        };
        let page = session.document().and_then(|doc| doc.pages.get(0)).expect("a page");
        let (id, tasks) = (page.id, page.shapes.iter().filter(|shape| is_task(shape)).map(|shape| shape.id).collect::<Vec<_>>());
        assert_eq!((tasks.len(), page.shapes.len()), (count, 2 * count - count.div_ceil(BLOCK)), "a shape for each Task and one for each flow");
        BpmnPage { session, tasks, page: id }
    }

    /// The place in `tasks` of a Task in the middle of the page, joined to one before it and one after it.
    pub fn middle(&self) -> usize {
        (self.tasks.len() / 2 / BLOCK * BLOCK + BLOCK / 2).min(self.tasks.len() - 1)
    }

    /// The drawing.
    pub fn document(&self) -> &Document {
        self.session.document().expect("an open drawing")
    }

    /// Makes the page ready for a snapped move of the `at`-th Task, as the window does on another thread before a press of an arrow key and after it.
    pub fn make_ready(&self, at: usize) {
        let page = self.session.snap_page(self.page).expect("a page to read");
        let doc = self.document();
        snap::make_ready(doc, &page, &SnapSettings::of(doc), &[self.tasks[at]], Kind::Box { framed: false });
    }

    /// Moves the `at`-th Task as a press of the right arrow key does with nothing ahead to snap to.
    pub fn press_right(&mut self, at: usize) {
        let ids = [self.tasks[at]];
        self.run("shape.move", json!({"ids": ids, "dx": 0.125, "dy": 0.0, "page": self.page, "keys": true, "snap": {"nudge": {"tick": 0.125}}}));
    }

    /// Moves the `at`-th Task by a distance, in inches.
    pub fn move_by(&mut self, at: usize, (dx, dy): (f64, f64)) {
        let ids = [self.tasks[at]];
        self.run("shape.move", json!({"ids": ids, "dx": dx, "dy": dy, "page": self.page}));
    }

    /// Writes the text of the `at`-th Task.
    pub fn write_text(&mut self, at: usize, text: &str) {
        self.run("shape.set_text", json!({"id": self.tasks[at], "text": text, "page": self.page}));
    }

    /// Fills the `at`-th Task with a colour, `#RRGGBB`.
    pub fn fill(&mut self, at: usize, colour: &str) {
        let ids = [self.tasks[at]];
        self.run("shape.format", json!({"ids": ids, "fill": colour, "page": self.page}));
    }

    /// Makes the `at`-th Task as wide and as high as is said, in inches, where its lower left corner is.
    pub fn resize(&mut self, at: usize, (x, y): (f64, f64), (width, height): (f64, f64)) {
        self.run("shape.resize", json!({"id": self.tasks[at], "x": x, "y": y, "width": width, "height": height, "page": self.page}));
    }

    /// Takes the last edit back.
    pub fn undo(&mut self) {
        self.run("edit.undo", json!({}));
    }

    /// Makes the edit that was taken back again.
    pub fn redo(&mut self) {
        self.run("edit.redo", json!({}));
    }

    /// Runs a command that must succeed.
    pub fn run(&mut self, command: &str, params: Value) -> Value {
        self.session.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
    }
}

/// A session with a process of `count` Tasks opened in it.
fn opened(count: usize) -> Session {
    let name = "/tasks.bpmn";
    let in_memory = memfs::active();
    memfs::use_on_this_thread(true);
    memfs::put(Path::new(name), process(count).into_bytes(), memfs::Keep::Once).expect("a file in memory");
    let mut session = Session::isolated();
    session.execute("file.open", &json!({"path": name})).expect("a process that opens");
    if !in_memory {
        memfs::use_on_this_thread(false);
    }
    session
}

fn is_task(shape: &Shape) -> bool {
    !shape.children.is_empty()
}

/// The text of a `.bpmn` file: a process of `count` tasks with no diagram, each joined to the next.
fn process(count: usize) -> String {
    let mut text = String::from(r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" id="d" targetNamespace="x"><process id="p">"#);
    for at in 0..count {
        write!(text, r#"<task id="t{at}" name="Task {at}"/>"#).expect("a write to a text");
    }
    for at in 1..count {
        write!(text, r#"<sequenceFlow id="f{at}" sourceRef="t{}" targetRef="t{at}"/>"#, at - 1).expect("a write to a text");
    }
    text + "</process></definitions>"
}
