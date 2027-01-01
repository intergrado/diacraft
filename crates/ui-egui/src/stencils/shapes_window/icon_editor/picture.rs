//! The picture of a master's icon as the editor holds it: 32 by 32 points, each a color or clear, with its own undo. No egui stands in it.

use std::collections::VecDeque;

use serde_json::{Value, json};

use super::line_step::line_step;

/// The side of the picture, in points.
pub(crate) const SIDE: usize = 32;

/// The most steps the editor takes back.
const UNDO_MOST: usize = 100;

/// The farthest outside the picture a stroke's end is followed: a stroke is as long as the pointer goes, and no longer.
const REACH: i32 = 4_096;

/// The picture, and the steps of the editor's undo and redo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Picture {
    /// The rows from the top, each from the left.
    points: Vec<Colour>,
    undo: VecDeque<Vec<Colour>>,
    redo: Vec<Vec<Colour>>,
    /// The points as they were when the step under way began.
    open: Option<Vec<Colour>>,
}

/// A point's color: red, green, blue and straight alpha; `None` is clear.
pub(crate) type Colour = Option<[u8; 4]>;

impl Picture {
    /// A clear picture.
    pub(crate) fn clear() -> Picture {
        Picture { points: vec![None; SIDE * SIDE], undo: VecDeque::new(), redo: Vec::new(), open: None }
    }

    /// The picture the rows `master.icon_pixels` answers: 32 of 32 colors, each `#RRGGBB`, `#RRGGBBAA` or null; `None` for anything else.
    pub(crate) fn from_rows(rows: &Value) -> Option<Picture> {
        let rows = rows.as_array().filter(|rows| rows.len() == SIDE)?;
        let mut points = Vec::with_capacity(SIDE * SIDE);
        for row in rows {
            for colour in row.as_array().filter(|row| row.len() == SIDE)? {
                points.push(match colour {
                    Value::Null => None,
                    Value::String(text) => Some(read(text)?),
                    _ => return None,
                });
            }
        }
        Some(Picture { points, ..Picture::clear() })
    }

    /// The rows as `master.icon` takes them.
    pub(crate) fn rows(&self) -> Value {
        let row = |row: &[Colour]| Value::Array(row.iter().map(|colour| colour.map_or(Value::Null, |c| json!(written(c)))).collect());
        Value::Array(self.points.chunks(SIDE).map(row).collect())
    }

    /// The points, the rows from the top.
    pub(crate) fn points(&self) -> &[Colour] {
        &self.points
    }

    /// The color at column `x` of row `y`; clear outside the picture.
    pub(crate) fn get(&self, x: i32, y: i32) -> Colour {
        place(x, y).and_then(|at| self.points.get(at).copied()).flatten()
    }

    /// Whether the point is in the picture.
    pub(crate) fn holds(x: i32, y: i32) -> bool {
        place(x, y).is_some()
    }

    /// Gives the point at column `x` of row `y` the color `colour`; a point outside the picture is left.
    pub(crate) fn set(&mut self, x: i32, y: i32, colour: Colour) {
        if let Some(point) = place(x, y).and_then(|at| self.points.get_mut(at)) {
            *point = colour;
        }
    }

    /// Gives every point of the line from `from` to `to` the color `colour`, by whole-number steps, so that a fast stroke leaves no hole. The ends may lie outside the picture.
    pub(crate) fn line(&mut self, from: (i32, i32), to: (i32, i32), colour: Colour) {
        let near = |v: i32| v.clamp(-REACH, REACH);
        let (mut at, end) = ((near(from.0), near(from.1)), (near(to.0), near(to.1)));
        let (wide, high) = ((end.0 - at.0).abs(), -(end.1 - at.1).abs());
        let way = (if at.0 < end.0 { 1 } else { -1 }, if at.1 < end.1 { 1 } else { -1 });
        let mut error = wide + high;
        loop {
            self.set(at.0, at.1, colour);
            if at == end {
                return;
            }
            (at, error) = line_step(at, error, (wide, high), way);
        }
    }

    /// Gives `colour` to every point joined by an edge to the one at (`x`, `y`) that has its very color; nothing where the color is the same already, and nothing outside the picture.
    pub(crate) fn fill(&mut self, x: i32, y: i32, colour: Colour) {
        if place(x, y).is_none() || self.get(x, y) == colour {
            return;
        }
        let from = self.get(x, y);
        let mut todo = vec![(x, y)];
        self.set(x, y, colour);
        // Each point is set as it is put on the list, so it is put there once: the list holds no more than the picture does.
        while let Some((x, y)) = todo.pop() {
            for (x, y) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if Picture::holds(x, y) && self.get(x, y) == from {
                    self.set(x, y, colour);
                    todo.push((x, y));
                }
            }
        }
    }

    /// Puts the points of `other` in the place of these, as one step.
    pub(crate) fn replace(&mut self, other: &Picture) {
        self.begin();
        self.points.clone_from(&other.points);
        self.end();
    }

    /// Starts a step: what is drawn until [`Picture::end`] is taken back at once. A step under way is ended first.
    pub(crate) fn begin(&mut self) {
        self.end();
        self.open = Some(self.points.clone());
    }

    /// Ends the step under way. A step that changed nothing is none.
    pub(crate) fn end(&mut self) {
        let Some(before) = self.open.take() else { return };
        if before == self.points {
            return;
        }
        self.redo.clear();
        self.undo.push_back(before);
        if self.undo.len() > UNDO_MOST {
            self.undo.pop_front();
        }
    }

    pub(crate) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub(crate) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Takes the last step back.
    pub(crate) fn undo(&mut self) {
        self.end();
        if let Some(before) = self.undo.pop_back() {
            self.redo.push(std::mem::replace(&mut self.points, before));
        }
    }

    /// Does the step taken back again.
    pub(crate) fn redo(&mut self) {
        self.end();
        if let Some(after) = self.redo.pop() {
            self.undo.push_back(std::mem::replace(&mut self.points, after));
        }
    }
}

/// The place of the point at column `x` of row `y`, `None` outside the picture.
fn place(x: i32, y: i32) -> Option<usize> {
    let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
    (x < SIDE && y < SIDE).then(|| y * SIDE + x)
}

/// The color `#RRGGBB` or `#RRGGBBAA` writes.
fn read(text: &str) -> Option<[u8; 4]> {
    let digits = text.strip_prefix('#')?;
    if !matches!(digits.len(), 6 | 8) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let part = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
    Some([part(0)?, part(2)?, part(4)?, if digits.len() == 8 { part(6)? } else { u8::MAX }])
}

/// A color as the commands write it.
pub(crate) fn written([red, green, blue, alpha]: [u8; 4]) -> String {
    if alpha == u8::MAX { format!("#{red:02X}{green:02X}{blue:02X}") } else { format!("#{red:02X}{green:02X}{blue:02X}{alpha:02X}") }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/stencils/shapes_window/icon_editor/picture/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/stencils/shapes_window/icon_editor/picture/kani_proofs.rs"]
mod kani_proofs;
