//! The rows of the Master Explorer: the answer of `master.parts` made flat, in the order the engine lists the shapes, with the folds applied.

use std::collections::HashMap;

use serde_json::Value;

use crate::window::drawing_views::ViewDocument;

/// What a part of a master is, for its icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Shape,
    Group,
    Picture,
    Guide,
}

/// A shape of the master.
pub(super) struct Part {
    pub id: u32,
    /// Its name, or `Sheet.<ID>`.
    pub name: String,
    pub kind: Kind,
    /// How far down it stands: 1 for a shape of the master's page.
    pub depth: usize,
    /// The place of the group that holds it among the parts.
    parent: Option<usize>,
    /// Whether it holds members.
    pub members: bool,
}

/// A row: the master's, a part's (by its place among the parts) or the last one, which says that shapes were left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Line {
    Root,
    Part(usize),
    More,
}

/// The parts of one reading, and the rows of one set of folds.
pub(super) struct Tree {
    /// The drawing's generation, the document of the window in front and the revision that it was read at.
    pub key: (u64, ViewDocument, u64),
    /// The master's name.
    pub master: String,
    /// Every part, each after the group that holds it.
    pub parts: Vec<Part>,
    truncated: bool,
    pub lines: Vec<Line>,
    /// The count of folds the rows were laid out after.
    laid_out: Option<u64>,
}

impl Tree {
    /// The tree of the answer of `master.parts`, for the master called `master`.
    pub(super) fn of(answer: &Value, master: String, key: (u64, ViewDocument, u64)) -> Tree {
        let mut parts = Vec::new();
        add(answer.get("shapes"), 1, None, &mut parts);
        let truncated = answer.get("truncated").and_then(Value::as_bool) == Some(true);
        Tree { key, master, parts, truncated, lines: Vec::new(), laid_out: None }
    }

    /// Whether the master's row is open: it is unless the person folded it.
    pub(super) fn root_open(&self, folds: &HashMap<Option<u32>, bool>) -> bool {
        folds.get(&None).copied().unwrap_or(true)
    }

    /// Whether the group `part` is open: at first the groups of the page are, and those inside them are not.
    pub(super) fn part_open(&self, part: &Part, folds: &HashMap<Option<u32>, bool>) -> bool {
        folds.get(&Some(part.id)).copied().unwrap_or(part.depth <= 1)
    }

    /// Makes the rows again when the folds changed since they were made (`version` counts them).
    pub(super) fn lay_out(&mut self, version: u64, folds: &HashMap<Option<u32>, bool>) {
        if self.laid_out == Some(version) {
            return;
        }
        self.laid_out = Some(version);
        let mut lines = vec![Line::Root];
        if self.root_open(folds) {
            let mut below = None;
            for (at, part) in self.parts.iter().enumerate() {
                if below.is_some_and(|depth| part.depth > depth) {
                    continue;
                }
                below = None;
                lines.push(Line::Part(at));
                if part.members && !self.part_open(part, folds) {
                    below = Some(part.depth);
                }
            }
            if self.truncated {
                lines.push(Line::More);
            }
        }
        self.lines = lines;
    }

    /// Whether the master has the part `id`.
    pub(super) fn holds(&self, id: u32) -> bool {
        self.parts.iter().any(|part| part.id == id)
    }

    /// The rows above the part `id`, by the key their fold has: the groups that hold it and the master's own.
    pub(super) fn above(&self, id: u32) -> Vec<Option<u32>> {
        let mut found = Vec::new();
        let mut at = self.parts.iter().position(|part| part.id == id).and_then(|at| self.parts.get(at)).and_then(|part| part.parent);
        while let Some(part) = at.and_then(|at| self.parts.get(at)) {
            found.push(Some(part.id));
            at = part.parent;
        }
        found.push(None);
        found
    }

    /// The place among the rows of the row that holds the row `at`: the group's, or the master's.
    pub(super) fn line_above(&self, at: usize) -> usize {
        let Some(Line::Part(part)) = self.lines.get(at).copied() else { return 0 };
        let parent = self.parts.get(part).and_then(|part| part.parent);
        parent.and_then(|parent| self.lines.iter().position(|line| *line == Line::Part(parent))).unwrap_or(0)
    }
}

/// Adds the parts of `rows`, which stand at `depth` under the part at `parent`, and their members. The model bounds how deep shapes are nested.
fn add(rows: Option<&Value>, depth: usize, parent: Option<usize>, parts: &mut Vec<Part>) {
    for row in rows.and_then(Value::as_array).into_iter().flatten() {
        let Some(id) = row.get("id").and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok()) else { continue };
        let members = row.get("members");
        let kind = match row.get("type").and_then(Value::as_str) {
            Some("group") => Kind::Group,
            Some("foreign") => Kind::Picture,
            Some("guide") => Kind::Guide,
            _ => Kind::Shape,
        };
        let name = row.get("name").and_then(Value::as_str).unwrap_or_default().to_owned();
        let holds = members.and_then(Value::as_array).is_some_and(|members| !members.is_empty());
        let at = parts.len();
        parts.push(Part { id, name, kind, depth, parent, members: holds });
        add(members, depth.saturating_add(1), Some(at), parts);
    }
}
