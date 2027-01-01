//! A long random run over the drawing's one history and the histories of two stencils open for editing: the two lists always say the same.

use diacraft_doc::{Document, splitmix64};
use diacraft_engine::Session;
use diacraft_engine::test_support::set_side_history_limits;
use serde_json::json;

use super::stencil_undo::{all, document_id, draw, labels, redo, steps, two_stencils, undo};
use crate::{check_session, run};

/// What one step of the run changed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Of {
    /// The drawing alone.
    Drawing,
    /// One of the two stencils alone.
    Stencil(usize),
    /// The drawing and one of the two stencils.
    Both(usize),
}

/// A step of the run: what it changed, its name, and the drawing and the two stencils before and after it.
#[derive(Clone)]
struct Made {
    of: Of,
    label: String,
    before: Vec<Document>,
    after: Vec<Document>,
}

/// The two lists as the rules say they are, kept beside the session's by the test.
struct Lists {
    undo: Vec<Made>,
    redo: Vec<Made>,
    /// The most steps of the drawing, and of each stencil.
    most: (usize, [usize; 2]),
}

/// The session of the run with the lists kept beside it.
struct Run {
    s: Session,
    ids: [String; 2],
    lists: Lists,
    /// How many turns of each kind there were: an edit of the drawing, of a stencil, of both, an Undo, a Redo, a close, a limit of a stencil and one of the drawing.
    seen: [usize; 8],
    turn: usize,
}

impl Lists {
    /// Lets the oldest steps go while there are more than the drawing keeps, and then the oldest marks of each stencil while there are more than it keeps.
    fn trim(&mut self) {
        let (most, each) = self.most;
        for list in [&mut self.undo, &mut self.redo] {
            list.drain(..list.len().saturating_sub(most));
            for (n, most) in each.into_iter().enumerate() {
                while marks(list, n) > most {
                    take_mark(list, n);
                }
            }
        }
    }
}

impl Run {
    /// A drawing with one shape, drawn in one step, and two empty stencils.
    fn new() -> Run {
        let (mut s, one, two) = two_stencils();
        run(&mut s, "edit.undo", json!({"steps": 2}));
        let before = all(&s, &[&one, &two]);
        draw(&mut s);
        let label = labels(&mut s).0[0].clone();
        let first = Made { of: Of::Drawing, label, before, after: all(&s, &[&one, &two]) };
        Run { s, ids: [one, two], lists: Lists { undo: vec![first], redo: Vec::new(), most: (1_000, [200, 200]) }, seen: [0; 8], turn: 0 }
    }

    fn now(&self) -> Vec<Document> {
        all(&self.s, &[&self.ids[0], &self.ids[1]])
    }

    /// Makes a step that changes `of`.
    fn edit(&mut self, of: Of) {
        let before = self.now();
        let name = format!("Turn {}", self.turn);
        match of {
            Of::Drawing => {
                draw(&mut self.s);
            }
            Of::Stencil(n) => {
                run(&mut self.s, "master.new", json!({"stencil": self.ids[n], "name": name}));
            }
            Of::Both(n) => {
                let Some(shape) = before[0].page(1).unwrap().shapes.iter().next().map(|shape| shape.id) else { return };
                let params = json!({"stencil": self.ids[n], "page": 1, "shapes": [shape], "name": name, "take": true});
                run(&mut self.s, "master.from_shapes", params);
            }
        }
        let label = labels(&mut self.s).0[0].clone();
        self.lists.redo.clear();
        self.lists.undo.push(Made { of, label, before, after: self.now() });
        self.seen[match of {
            Of::Drawing => 0,
            Of::Stencil(_) => 1,
            Of::Both(_) => 2,
        }] += 1;
    }

    /// Takes the newest step back, or puts the next one again, where there is one: what it changed is as it was before it, or after it.
    fn step(&mut self, back: bool) {
        let from = if back { &mut self.lists.undo } else { &mut self.lists.redo };
        let Some(made) = from.pop() else { return };
        let answer = if back { undo(&mut self.s) } else { redo(&mut self.s) };
        assert_eq!(answer["label"], made.label, "turn {}", self.turn);
        let (now, then) = (self.now(), if back { &made.before } else { &made.after });
        let same = |at: usize| now[at] == then[at];
        let is_back = match made.of {
            Of::Drawing => same(0),
            Of::Stencil(n) => same(n + 1),
            Of::Both(n) => same(0) && same(n + 1),
        };
        assert!(is_back, "turn {}: a step back ({back}) of {:?}", self.turn, made.of);
        if back {
            self.lists.redo.push(made)
        } else {
            self.lists.undo.push(made)
        }
        self.seen[if back { 3 } else { 4 }] += 1;
    }

    /// Closes the stencil `n` and opens an empty one in its place.
    fn close(&mut self, n: usize) {
        run(&mut self.s, "stencil.close", json!({"id": self.ids[n], "discard": true}));
        self.ids[n] = run(&mut self.s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
        self.lists.most.1[n] = 0;
        self.lists.trim();
        self.lists.most.1[n] = 200;
        self.seen[5] += 1;
    }

    /// Gives the stencil `n` the limit `most`.
    fn limit_stencil(&mut self, n: usize, most: usize) {
        set_side_history_limits(&mut self.s, &document_id(&self.ids[n]), most, u64::MAX).unwrap();
        self.lists.most.1[n] = most;
        self.seen[6] += 1;
    }

    fn limit_drawing(&mut self, most: usize) {
        self.s.set_history_limits(most, u64::MAX);
        self.lists.most.0 = most;
        self.seen[7] += 1;
    }

    /// Holds the session's lists to the test's.
    fn check(&mut self) {
        self.lists.trim();
        let names = |list: &[Made]| list.iter().rev().map(|made| made.label.clone()).collect::<Vec<_>>();
        let wanted = (names(&self.lists.undo), names(&self.lists.redo));
        assert_eq!(labels(&mut self.s), wanted, "turn {}", self.turn);
        for (n, id) in self.ids.iter().enumerate() {
            assert_eq!(steps(&self.s, id), (marks(&self.lists.undo, n), marks(&self.lists.redo, n)), "turn {}: stencil {n}", self.turn);
        }
    }
}

/// How many of `list` stand for a step of the stencil `n`.
fn marks(list: &[Made], n: usize) -> usize {
    list.iter().filter(|made| matches!(made.of, Of::Stencil(m) | Of::Both(m) if m == n)).count()
}

/// Takes the oldest mark of the stencil `n` out of `list`: with its step when the step stood for nothing else.
fn take_mark(list: &mut Vec<Made>, n: usize) {
    let at = list.iter().position(|made| made.of == Of::Stencil(n) || made.of == Of::Both(n)).unwrap();
    if list[at].of == Of::Stencil(n) {
        list.remove(at);
    } else {
        list[at].of = Of::Drawing;
    }
}

/// A stencil's marks in the drawing's history and the steps of its own are the same in number and order, whatever is done: 500 edits, Undos, Redos, closes and changes of the limits over two
/// stencils, by a fixed seed, and after each the drawing's list, the two stencils' and what an Undo or a Redo gave back are held to a list the test keeps by the rules. Catches any one of
/// these that takes a step from one list and leaves it in the other.
#[test]
fn marks_and_steps_stay_equal() {
    let mut run = Run::new();
    let mut seed = 0x5eed_u64;
    for turn in 0..500 {
        run.turn = turn;
        seed = splitmix64(seed);
        let digit = |place: u64, of: u64| usize::try_from(seed / place % of).unwrap();
        let n = digit(100, 2);
        match digit(1, 100) {
            0..18 => run.edit(Of::Drawing),
            18..38 => run.edit(Of::Stencil(n)),
            38..48 => run.edit(Of::Both(n)),
            48..74 => run.step(true),
            74..93 => run.step(false),
            93..96 => run.close(n),
            96..98 => run.limit_stencil(n, 3 + digit(200, 6)),
            _ => run.limit_drawing(8 + digit(200, 12)),
        }
        run.check();
    }
    assert!(run.seen.iter().all(|count| *count >= 3), "every kind of turn came: {:?}", run.seen);
    check_session(&run.s).unwrap();
}
