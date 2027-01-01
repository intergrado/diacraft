//! Random walks through the editor for masters: drops, master windows, properties, deletes, hand-changed instances, copies, own
//! stencils, undo and redo in a mixed order. Each walk starts from a drawing with five masters and two pages; every step checks
//! the laws of the document, and each walk checks undo, redo and a round trip through `.vsdx`, `.odg` and `.diacraft`.
//!
//! The generator is a fixed splitmix64, so a failure repeats from its seed. A failure names the seed, the step and the law, and
//! lists the calls of its walk. A shorter `WALK_LENGTH` gives the first steps of the same walk.

mod laws;
mod master_steps;
mod page_steps;
mod reads;
mod stencil_steps;
mod update_laws;
mod window_steps;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use diacraft_doc::{Document, splitmix64};
use diacraft_engine::memfs::{self, Keep};
use diacraft_engine::test_support::{active_id, side_document, side_redo_steps, side_undo_steps};
use diacraft_engine::{EngineError, Session};
use diacraft_native::{State, WriteOptions};
use serde_json::{Value, json};

use self::laws::{check_deleted_masters, check_master_links, check_round_trips, check_unique_masters};
use self::reads::{master_ids, shape_states};
use crate::{blank_session, check_session, run, share_the_bundled_faces, snapshot, taken_bytes};

macro_rules! walk_tests {
    ($($name:ident => $first:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                walks($first, WALKS_PER_TEST);
            }
        )*
    };
}

const WALK_LENGTH: usize = 40;
const FIRST_SEED: u64 = 0x4D41_5354_4552_3031;
const WALKS_PER_TEST: usize = 6;
const WALK_STRIDE: u64 = 0x9E37_79B9_7F4A_7C15;

const BASE_MASTERS: [&str; 4] = ["Alpha", "Beta", "Gamma", "Delta"];
/// The master of several loose shapes.
const LOOSE_MASTER: &str = "Epsilon";

/// The files of a test in memory, for as long as it lives.
struct Memory;

/// One walk: its session, its generator and what it did.
struct Walk {
    s: Session,
    seed: u64,
    step: usize,
    state: u64,
    last_drop: Option<u32>,
    begin: Vec<u8>,
    calls: Vec<String>,
}

impl Memory {
    fn on() -> Memory {
        share_the_bundled_faces();
        memfs::use_on_this_thread(true);
        Memory
    }
}

impl Walk {
    fn new(base: &[u8], seed: u64) -> Walk {
        let s = open_base(base, seed);
        let drawing = side_document(&s, "drawing").unwrap_or_else(|| panic!("seed {seed}: the base drawing did not open"));
        Walk { s, seed, step: 0, state: seed, last_drop: None, begin: saved_form(&drawing), calls: Vec::new() }
    }

    fn go(&mut self, length: usize) {
        for step in 0..length {
            self.step = step;
            self.random_step();
            self.after_step();
        }
        self.step = length;
        self.finish();
    }

    fn random_step(&mut self) {
        match self.below(53) {
            0..=1 => self.new_master(),
            2..=3 => self.master_from_shapes(),
            4..=6 => self.open_master(),
            7..=12 => self.edit_window(),
            13..=16 => self.close_window(),
            17 => self.cancel_close(),
            18..=19 => self.rename_master(),
            20..=21 => self.master_properties(),
            22 => self.master_icon_size(),
            23 => self.master_match_by_name(),
            24..=25 => self.delete_master(),
            26..=29 => self.drop_master(),
            30..=33 => self.change_instance(),
            34 => self.copy_instance(),
            35 => self.paste_instance(),
            36 => self.new_stencil(),
            37..=38 => self.stencil_take_master(),
            39 => self.stencil_save_as(),
            40 => self.stencil_edit_toggle(),
            41 => self.stencil_close(),
            42..=45 => self.undo_or_redo(true),
            46..=48 => self.undo_or_redo(false),
            49 => self.stencil_undo_refusal(),
            _ => self.refusal(),
        }
    }

    /// Runs a command, in the document `target` when one is named, and checks what it did: a refusal has words, is no internal error and
    /// changes no open document, and a delete of a master leaves no link to it.
    fn command(&mut self, target: Option<&str>, cmd: &str, params: Value) -> Option<Value> {
        let (seed, step) = (self.seed, self.step);
        self.calls.push(format!("step {step}: {} {cmd} {params}", target.unwrap_or("-")));
        let before_docs = all_documents(&mut self.s);
        let before = snapshot(&self.s);
        let outcome = match target {
            Some(doc) => self.s.execute("document.run", &json!({"document": doc, "command": cmd, "params": params})),
            None => self.s.execute(cmd, &params),
        };
        match outcome {
            Ok(value) => {
                if cmd == "master.delete" {
                    self.check_delete(&before_docs);
                }
                Some(value)
            }
            Err(error) => {
                self.calls.push(format!("    refused: {error}"));
                assert!(!matches!(&error, EngineError::Internal { .. }), "seed {seed} step {step} law 1: {cmd}: internal error: {error}");
                let words = error.to_string();
                let letters = words.chars().filter(|c| c.is_alphabetic()).count();
                assert!(letters >= 2, "seed {seed} step {step} law 1: the refusal of {cmd} has no words: {words:?}");
                assert_eq!(snapshot(&self.s), before, "seed {seed} step {step} law 1: refused {cmd} changed the session");
                let after_docs = all_documents(&mut self.s);
                assert!(after_docs == before_docs, "seed {seed} step {step} law 1: refused {cmd} changed an open document");
                None
            }
        }
    }

    fn check_delete(&mut self, before_docs: &[(String, Document)]) {
        let Some((_, before)) = before_docs.iter().find(|(id, _)| id == "drawing") else {
            return;
        };
        let after = self.drawing();
        let kept = master_ids(&after);
        let removed: Vec<u32> = master_ids(before).into_iter().filter(|id| !kept.contains(id)).collect();
        if !removed.is_empty() {
            check_deleted_masters(self.seed, self.step, &removed, &shape_states(before), &after);
        }
    }

    fn after_step(&mut self) {
        let (seed, step) = (self.seed, self.step);
        let drawing = self.drawing();
        check_master_links(&drawing, seed, step, "3");
        check_unique_masters(&drawing, "the drawing", seed, step);
        for (id, stencil) in self.open_stencils() {
            check_unique_masters(&stencil, &id, seed, step);
        }
        check_session(&self.s).unwrap_or_else(|e| panic!("seed {seed} step {step} law 1: the session is not valid: {e}"));
    }

    /// Undo of every step gives the drawing of the beginning, Redo of them the drawing and the stencils of the end; then each file format
    /// gives the drawing back.
    fn finish(&mut self) {
        let (seed, step) = (self.seed, self.step);
        if active_id(&self.s) != "drawing" {
            self.must("document.activate", json!({"document": "drawing"}));
        }
        let end_drawing = self.drawing();
        let (end, end_stencils) = (saved_form(&end_drawing), self.open_stencils());
        let count = side_undo_steps(&self.s, "drawing").unwrap_or(0);
        if count > 0 {
            self.must("edit.undo", json!({"steps": count}));
        }
        let undone = saved_form(&self.drawing());
        assert!(undone == self.begin, "seed {seed} step {step} law 2: Undo of all {count} steps does not give the drawing of the beginning");
        if count > 0 {
            self.must("edit.redo", json!({"steps": count}));
        }
        let redone = saved_form(&self.drawing());
        assert!(redone == end, "seed {seed} step {step} law 2: Redo of all {count} steps does not give the drawing of the end");
        assert!(self.open_stencils() == end_stencils, "seed {seed} step {step} law 2: Redo of all {count} steps does not give the stencils back");
        check_session(&self.s).unwrap_or_else(|e| panic!("seed {seed} step {step} law 2: the session is not valid: {e}"));
        check_round_trips(&mut self.s, &end_drawing, seed, step);
    }

    fn must(&mut self, cmd: &str, params: Value) -> Value {
        let (seed, step) = (self.seed, self.step);
        self.calls.push(format!("step {step}: - {cmd} {params}"));
        self.s.execute(cmd, &params).unwrap_or_else(|e| panic!("seed {seed} step {step} law 2: {cmd} failed: {e}"))
    }

    /// Undo or Redo, of one step or several. A master window has steps of its own; with none the step goes to the drawing, where Undo
    /// may open the window of an Update again.
    fn undo_or_redo(&mut self, undo: bool) {
        let active = active_id(&self.s);
        let own = side_undo_steps(&self.s, &active).unwrap_or(0) + side_redo_steps(&self.s, &active).unwrap_or(0) > 0;
        let (target, document) = if own { (None, active) } else { (self.drawing_target(), "drawing".to_owned()) };
        if !undo && side_redo_steps(&self.s, &document).unwrap_or(0) == 0 {
            self.command(target, "edit.undo", json!({}));
        }
        let held = if undo { side_undo_steps(&self.s, &document) } else { side_redo_steps(&self.s, &document) };
        let length = held.unwrap_or(0);
        let steps = if length >= 2 && self.below(2) == 0 { 2 + self.below((length.min(4) - 1) as u64) } else { 1 };
        let mut params = json!({"steps": steps});
        if undo && document == "drawing" {
            params = with_key(params, "window", json!(self.coin()));
        }
        self.command(target, if undo { "edit.undo" } else { "edit.redo" }, params);
    }

    fn drawing(&self) -> Document {
        side_document(&self.s, "drawing").unwrap_or_else(|| panic!("seed {} step {}: the drawing is gone", self.seed, self.step))
    }

    /// `None` when the drawing is in front, so that a command for it runs as it is.
    fn drawing_target(&self) -> Option<&'static str> {
        if active_id(&self.s) == "drawing" { None } else { Some("drawing") }
    }

    fn first_page(&self) -> u32 {
        self.drawing().pages.get(0).map_or(0, |page| page.id)
    }

    /// The pages of the drawing that hold shapes, each with their `ID`s.
    fn page_shapes(&self) -> Vec<(u32, Vec<u32>)> {
        let drawing = self.drawing();
        let pages = drawing.pages.iter();
        let held = pages.map(|page| (page.id, page.shapes.iter().filter(|shape| !shape.del).map(|shape| shape.id).collect::<Vec<u32>>()));
        held.filter(|(_, ids)| !ids.is_empty()).collect()
    }

    fn open_stencils(&mut self) -> Vec<(String, Document)> {
        all_documents(&mut self.s).into_iter().filter(|(id, _)| id.starts_with("stencil:")).collect()
    }

    fn next(&mut self) -> u64 {
        self.state = splitmix64(self.state);
        self.state
    }

    fn below(&mut self, n: u64) -> u64 {
        if n <= 1 { 0 } else { self.next() % n }
    }

    fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }

    fn pick(&mut self, len: usize) -> Option<usize> {
        let n = u64::try_from(len).ok().filter(|n| *n > 0)?;
        usize::try_from(self.next() % n).ok()
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
    }
}

/// Runs `count` walks from the walk `first` on. A walk that breaks a law ends there, the others still run.
fn walks(first: usize, count: usize) {
    let _memory = Memory::on();
    memfs::clear();
    let base = base_drawing();
    let failed: Vec<u64> = (first..first + count).map(seed_of).filter(|seed| !walk_once(&base, *seed, WALK_LENGTH)).collect();
    assert!(failed.is_empty(), "walks with a broken law, by seed: {failed:?}");
}

fn walk_once(base: &[u8], seed: u64, length: usize) -> bool {
    memfs::clear();
    let mut walk = Walk::new(base, seed);
    let passed = catch_unwind(AssertUnwindSafe(|| walk.go(length))).is_ok();
    if !passed {
        eprintln!("seed {seed}: the calls of the walk:\n{}", walk.calls.join("\n"));
    }
    passed
}

/// Walks of which each found a window writing over the master that an Undo had put at the number of the window's master, as far as
/// the step that showed it.
#[test]
fn master_walks_that_met_a_number_given_again() {
    let _memory = Memory::on();
    memfs::clear();
    let base = base_drawing();
    let cases: [(u64, usize); 3] = [(9_449_675_181_222_649_041, 19), (10_234_998_686_096_654_687, 20), (5_973_007_986_899_135_618, 42)];
    let failed: Vec<u64> = cases.into_iter().filter(|(seed, steps)| !walk_once(&base, *seed, *steps)).map(|(seed, _)| seed).collect();
    assert!(failed.is_empty(), "walks with a broken law, by seed: {failed:?}");
}

fn seed_of(index: usize) -> u64 {
    let step = u64::try_from(index).unwrap_or(u64::MAX);
    FIRST_SEED.wrapping_add(step.wrapping_mul(WALK_STRIDE))
}

fn open_base(base: &[u8], seed: u64) -> Session {
    let path = place("start.diacraft");
    memfs::put(&path, base.to_vec(), Keep::Once).unwrap_or_else(|e| panic!("seed {seed}: the base drawing could not be put in memory: {e:?}"));
    let mut s = Session::isolated();
    let opened = s
        .execute("file.open", &json!({"path": path_text(&path)}))
        .unwrap_or_else(|e| panic!("seed {seed}: the base drawing could not be opened: {e}"));
    let warnings = opened.get("file").and_then(|f| f.get("warning_count")).and_then(Value::as_u64).unwrap_or(0);
    assert_eq!(warnings, 0, "seed {seed}: the base drawing opened with warnings: {opened}");
    s
}

/// Two pages; the masters Alpha, Beta, Gamma (a group that takes drops), Delta and Epsilon (two loose shapes), one instance of each on
/// both pages.
fn base_drawing() -> Vec<u8> {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({"name": "Second"}));
    let pages: Vec<u32> = s.document().map(|doc| doc.pages.iter().map(|page| page.id).collect()).unwrap_or_default();
    let [first, second] = pages[..] else {
        panic!("the base drawing has not two pages: {pages:?}");
    };
    let alpha = draw_rect(&mut s, first, [1.0, 1.0, 3.0, 2.0], "2", "Alpha");
    let beta = draw_rect(&mut s, first, [4.0, 1.0, 6.0, 2.0], "4", "Beta");
    let left = draw_rect(&mut s, first, [1.0, 4.0, 2.0, 5.0], "2", "left");
    let right = draw_rect(&mut s, first, [3.0, 4.0, 4.0, 5.0], "4", "right");
    let delta = draw_rect(&mut s, first, [6.0, 4.0, 7.5, 5.2], "8", "Delta");
    run(&mut s, "shape.set_behavior", json!({"page": first, "ids": [left, right], "joins_groups": true}));
    let gamma = id_from(&run(&mut s, "shape.group", json!({"page": first, "ids": [left, right]})));
    plain_shape(&mut s, first, gamma, "6", "Gamma");
    run(&mut s, "shape.set_behavior", json!({"page": first, "ids": [gamma], "takes_drops": true}));
    for (shape, name) in [alpha, beta, gamma, delta].into_iter().zip(BASE_MASTERS) {
        run(&mut s, "master.from_shapes", json!({"page": first, "shapes": [shape], "name": name, "take": true}));
    }
    let body = draw_rect(&mut s, first, [1.0, 1.0, 3.0, 2.0], "2", "body");
    let lamp = draw_rect(&mut s, first, [3.5, 1.5, 4.0, 2.5], "4", "lamp");
    run(&mut s, "master.from_shapes", json!({"page": first, "shapes": [body, lamp], "name": LOOSE_MASTER, "take": true}));
    for (name, x) in BASE_MASTERS.into_iter().chain([LOOSE_MASTER]).zip([1.0, 3.0, 5.0, 7.0, 9.0]) {
        run(&mut s, "shape.drop", json!({"stencil": "document", "master": name, "page": first, "x": x, "y": 6.5}));
        run(&mut s, "shape.drop", json!({"stencil": "document", "master": name, "page": second, "x": x, "y": 3.0}));
    }
    let path = place("base.diacraft");
    let saved = run(&mut s, "file.save_as", json!({"path": path_text(&path)}));
    assert_eq!(saved.get("warning_count").and_then(Value::as_u64), Some(0), "the base drawing saved with warnings: {saved}");
    taken_bytes(path_text(&path))
}

fn draw_rect(s: &mut Session, page: u32, [x0, y0, x1, y1]: [f64; 4], fill: &str, words: &str) -> u32 {
    let id = id_from(&run(s, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[x0, y0], [x1, y1]]})));
    plain_shape(s, page, id, fill, words);
    id
}

fn plain_shape(s: &mut Session, page: u32, id: u32, fill: &str, words: &str) {
    run(s, "sheet.set_cell", json!({"page": page, "id": id, "cell": "FillForegnd", "formula": fill}));
    run(s, "shape.set_text", json!({"page": page, "id": id, "text": words}));
}

fn id_from(answer: &Value) -> u32 {
    let id = answer.get("id").and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok());
    id.unwrap_or_else(|| panic!("the answer carries no shape id: {answer}"))
}

fn saved_form(doc: &Document) -> Vec<u8> {
    diacraft_native::write(doc, &State::default(), None, &WriteOptions::default())
        .unwrap_or_else(|e| panic!("writing a drawing as `.diacraft` in memory failed: {e}"))
        .bytes
}

fn all_documents(s: &mut Session) -> Vec<(String, Document)> {
    let listed = run(s, "document.list", json!({}));
    let entries = listed.get("documents").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let ids = entries.iter().filter_map(|entry| entry.get("id").and_then(Value::as_str));
    ids.filter_map(|id| side_document(s, id).map(|doc| (id.to_owned(), doc))).collect()
}

fn place(name: &str) -> PathBuf {
    PathBuf::from(format!("/web/1/{name}"))
}

fn path_text(path: &Path) -> &str {
    path.to_str().unwrap_or_else(|| panic!("a path of the memory store is not UTF-8: {path:?}"))
}

fn with_key(mut value: Value, key: &str, item: Value) -> Value {
    if let Some(map) = value.as_object_mut() {
        map.insert(key.to_owned(), item);
    }
    value
}

walk_tests! {
    master_walks_1 => 0,
    master_walks_2 => 6,
    master_walks_3 => 12,
    master_walks_4 => 18,
    master_walks_5 => 24,
    master_walks_6 => 30,
    master_walks_7 => 36,
    master_walks_8 => 42,
    master_walks_9 => 48,
    master_walks_10 => 54,
}
