//! A session with one page of many BPMN Tasks joined by flows, and the edits a person makes of one Task.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, Connects, Document, FormulaSlot, Shape, Value as Held};
use diacraft_engine::snap::{self, Kind, SnapSettings};
use diacraft_engine::{Session, memfs};
use serde_json::{Value, json};

/// The most Tasks that are opened from a file: a larger page is rows of so many.
const BLOCK: usize = 50;

/// The room between two blocks, in inches.
const ROOM: f64 = 2.0;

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
            let doc = in_blocks(session.document().expect("an open drawing"), count);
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

/// `block`, a drawing of one page of [`BLOCK`] Tasks with their flows, with so many copies of them above each other that the page holds `count` Tasks: the last copy holds the first of them that are
/// wanted, and the flows between those.
fn in_blocks(block: &Document, count: usize) -> Document {
    let mut doc = block.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
    let (shapes, connects) = (page.shapes.clone(), page.connects.clone());
    let edge = |shape: &Shape, side: f64| read(shape, "PinY") + side * read(shape, "Height");
    let tasks = || shapes.iter().filter(|shape| is_task(shape));
    let (low, high) = tasks().fold((f64::MAX, f64::MIN), |(low, high), task| (low.min(edge(task, -0.5)), high.max(edge(task, 0.5))));
    let (rise, ids) = (high - low + ROOM, shapes.iter().map(|shape| highest_id(shape)).max().unwrap_or(0));
    let mut rows: Vec<Connect> = connects.iter().cloned().collect();
    for n in 1..count.div_ceil(BLOCK) {
        let wanted: HashSet<u32> = tasks().take(count - n * BLOCK).map(|task| task.id).collect();
        let lost: HashSet<u32> = connects.iter().filter(|row| !wanted.contains(&row.to_sheet)).map(|row| row.from_sheet).collect();
        let by = u32::try_from(n).expect("a block") * ids;
        for shape in shapes.iter().filter(|shape| if is_task(shape) { wanted.contains(&shape.id) } else { !lost.contains(&shape.id) }) {
            let mut copy = Shape::clone(shape);
            renumber(&mut copy, by);
            for name in ["PinY", "BeginY", "EndY"] {
                raise(&mut copy, name, n as f64 * rise);
            }
            page.shapes.push(Arc::new(copy));
        }
        let kept = connects.iter().filter(|row| !lost.contains(&row.from_sheet));
        rows.extend(kept.map(|row| Connect { from_sheet: row.from_sheet + by, to_sheet: row.to_sheet + by, ..row.clone() }));
    }
    page.connects = Connects::from_vec(rows);
    doc
}

fn highest_id(shape: &Shape) -> u32 {
    shape.children.iter().map(|member| highest_id(member)).fold(shape.id, u32::max)
}

/// The number in a cell directly under the shape; 0 when it holds none.
fn read(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Held::number).unwrap_or(0.0)
}

/// Adds `by` to the number in a cell directly under the shape, if the shape holds one.
fn raise(shape: &mut Shape, name: &str, by: f64) {
    let number = read(shape, name) + by;
    if shape.sheet.cell(name).is_some_and(|cell| cell.value.is_some())
        && let Some(cell) = Arc::make_mut(&mut shape.sheet).cells.get_mut(&CellName::new(name))
    {
        cell.value = Held::from_number(number);
    }
}

/// Adds `by` to the `ID` of the shape and of every shape in it, and to those that the formulas in the cells directly under it name.
fn renumber(shape: &mut Shape, by: u32) {
    shape.id += by;
    let naming: Vec<(CellName, Cell)> = shape
        .sheet
        .cells
        .iter()
        .filter_map(|(name, cell)| match &cell.formula {
            FormulaSlot::Local(formula) if formula.source.contains("Sheet.") => {
                let mut renamed = Cell::with_formula(&renumbered(&formula.source, by), cell.value.clone());
                renamed.unit = cell.unit.clone();
                Some((name.clone(), renamed))
            }
            _ => None,
        })
        .collect();
    if !naming.is_empty() {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, cell) in naming {
            sheet.cells.insert(name, cell);
        }
    }
    for at in 0..shape.children.len() {
        renumber(Arc::make_mut(shape.children.get_mut(at).expect("a member")), by);
    }
}

/// The text of a formula with `by` added to the number of each `Sheet.<number>`.
fn renumbered(source: &str, by: u32) -> String {
    let mut parts = source.split("Sheet.");
    let mut text = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let digits = part.len() - part.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let id: u32 = part[..digits].parse().expect("the ID of a shape");
        write!(text, "Sheet.{}{}", id + by, &part[digits..]).expect("a write to a text");
    }
    text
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
