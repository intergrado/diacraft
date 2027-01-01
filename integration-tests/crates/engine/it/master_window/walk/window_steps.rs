//! The steps of a walk in master windows: open one, change what it shows, and leave it with the Update, without it or not at all.

use diacraft_doc::{Document, Owner, ShapeType};
use diacraft_engine::test_support::{side_document, side_undo_steps};
use serde_json::{Value, json};

use super::Walk;
use super::reads::{is_group_master, is_loose_master, master_ids, own_flag};
use super::update_laws::check_update;
use crate::run;

impl Walk {
    /// The open master windows: document id, owner and master.
    pub(super) fn windows(&mut self) -> Vec<(String, String, u32)> {
        let listed = run(&mut self.s, "document.list", json!({}));
        let entries = listed.get("documents").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        let mut out = Vec::new();
        for entry in entries.iter().filter(|entry| entry.get("kind").and_then(Value::as_str) == Some("master")) {
            let Some(id) = entry.get("id").and_then(Value::as_str) else {
                continue;
            };
            let owner = entry.get("owner").and_then(Value::as_str).unwrap_or("").to_owned();
            let master = entry.get("master").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).unwrap_or(0);
            out.push((id.to_owned(), owner, master));
        }
        out
    }

    pub(super) fn open_master(&mut self) {
        let stencils = self.editable_stencils();
        if !stencils.is_empty()
            && self.below(3) == 0
            && let Some(id) = self.pick(stencils.len()).and_then(|i| stencils.get(i).cloned())
        {
            let masters = self.stencil_masters(&id);
            if let Some(master) = self.pick(masters.len()).and_then(|i| masters.get(i).copied()) {
                self.command(None, "master.edit", json!({"stencil": id, "master": master}));
                return;
            }
        }
        // Now and then a master of one group or of several loose shapes, whose instances have members.
        let doc = self.drawing();
        let all = master_ids(&doc);
        let kind: Vec<u32> = match self.below(3) {
            0 => all.iter().copied().filter(|id| is_group_master(&doc, *id)).collect(),
            1 => all.iter().copied().filter(|id| is_loose_master(&doc, *id)).collect(),
            _ => Vec::new(),
        };
        let choices = if kind.is_empty() { all } else { kind };
        if let Some(master) = self.pick(choices.len()).and_then(|i| choices.get(i).copied()) {
            self.command(None, "master.edit", json!({"master": master}));
        }
    }

    /// One change in one of the open windows, or a window is opened when none is.
    pub(super) fn edit_window(&mut self) {
        let windows = self.windows();
        let Some(window) = self.pick(windows.len()).and_then(|i| windows.get(i)).map(|(id, _, _)| id.clone()) else {
            self.open_master();
            return;
        };
        let Some(doc) = side_document(&self.s, &window) else {
            return;
        };
        let Some(page) = doc.pages.get(0) else {
            return;
        };
        let page_id = page.id;
        let tops: Vec<(u32, bool)> = page.shapes.iter().filter(|shape| !shape.del).map(|shape| (shape.id, shape.kind == ShapeType::Group)).collect();
        let Some((top_id, is_group)) = self.pick(tops.len()).and_then(|i| tops.get(i).copied()) else {
            let x = 1.0 + (self.below(20) as f64) * 0.1;
            let y = 1.0 + (self.below(20) as f64) * 0.1;
            let points = json!([[x, y], [x + 1.0, y + 1.0]]);
            self.command(Some(window.as_str()), "shape.draw", json!({"page": page_id, "tool": "rectangle", "points": points}));
            return;
        };
        let Some(top) = doc.find_shape(Owner::Page(page_id), top_id).and_then(|at| doc.shape(&at)) else {
            return;
        };
        let children: Vec<u32> = top.children.iter().filter(|child| !child.del).map(|child| child.id).collect();
        let takes_drops = is_group && own_flag(top, "IsDropTarget");
        let source = children.iter().copied().find(|id| {
            takes_drops
                && doc.find_shape(Owner::Page(page_id), *id).and_then(|at| doc.shape(&at)).is_some_and(|child| own_flag(child, "IsDropSource"))
        });
        match (self.below(8), source) {
            (6, Some(child)) => self.add_member(&window, page_id, top_id, child),
            (7, _) if is_group && children.len() >= 2 => self.delete_member(&window, page_id, &children),
            (0..=1, _) => self.move_window(&window, page_id, top_id),
            (2..=3, _) => self.size_window(&window, page_id, top_id),
            (4, _) => self.words_window(&window, page_id, top_id),
            _ => self.fill_window(&window, page_id, top_id),
        }
    }

    pub(super) fn close_window(&mut self) {
        let windows = self.windows();
        let Some((window, owner, master)) = self.pick(windows.len()).and_then(|i| windows.get(i).cloned()) else {
            self.open_master();
            return;
        };
        let update = self.below(3) != 0;
        let (seed, step) = (self.seed, self.step);
        let shown = side_document(&self.s, &window);
        let was = side_document(&self.s, &owner);
        let steps = side_undo_steps(&self.s, "drawing");
        if self.command(None, "master.close", json!({"document": window, "update": update})).is_none() {
            return;
        }
        let now = side_document(&self.s, &owner);
        let (Some(shown), Some(was), Some(now)) = (shown, was, now) else {
            panic!("seed {seed} step {step} law 3: the window {window} or its owner {owner} is not there");
        };
        if update {
            check_update(seed, step, master, &shown, &was, &now);
            // A window that was not changed makes no step.
            if side_undo_steps(&self.s, "drawing") > steps && self.below(4) == 0 {
                self.undo_the_update(&owner, master, (&was, &now, &shown));
            }
        } else {
            assert!(was == now, "seed {seed} step {step} law 3: closing without the update changed {owner}");
        }
    }

    /// Undo right after an Update gives the owner back as it was and opens the window again with what it showed, and Redo writes the
    /// Update again.
    fn undo_the_update(&mut self, owner: &str, master: u32, (was, now, shown): (&Document, &Document, &Document)) {
        let (seed, step) = (self.seed, self.step);
        let windows = self.windows();
        let open = windows.iter().any(|(_, held_by, held)| held_by == owner && *held == master);
        let target = self.drawing_target();
        let answer = self.command(target, "edit.undo", json!({"window": true}));
        let answer = answer.unwrap_or_else(|| panic!("seed {seed} step {step} law 2: the Undo of an Update was refused"));
        let result = answer.get("result").unwrap_or(&answer);
        let back = side_document(&self.s, owner);
        assert!(back.as_ref() == Some(was), "seed {seed} step {step} law 2: Undo of the Update of master {master} does not give {owner} back");
        let reopened = result["master_window"]["reopened"] == true;
        assert!(reopened || open || windows.len() >= 8, "seed {seed} step {step} law 2: Undo of an Update opened no window: {answer}");
        if reopened && !open {
            let id = result["master_window"]["document"].as_str().unwrap_or_default();
            let page = side_document(&self.s, id).map(|doc| doc.pages.get(0) == shown.pages.get(0));
            assert_eq!(page, Some(true), "seed {seed} step {step} law 2: the window of master {master} does not show what it showed");
        }
        if self.coin() {
            let target = self.drawing_target();
            let redone = self.command(target, "edit.redo", json!({}));
            let written = side_document(&self.s, owner);
            assert!(redone.is_some() && written.as_ref() == Some(now), "seed {seed} step {step} law 2: Redo does not write the Update again");
        }
    }

    /// A close that says neither is refused.
    pub(super) fn cancel_close(&mut self) {
        let windows = self.windows();
        let params = self.pick(windows.len()).and_then(|i| windows.get(i)).map_or_else(|| json!({}), |(id, _, _)| json!({"document": id}));
        let (seed, step) = (self.seed, self.step);
        let answer = self.command(None, "master.close", params);
        assert!(answer.is_none(), "seed {seed} step {step} law 1: master.close with neither update nor not was taken: {answer:?}");
    }

    fn move_window(&mut self, window: &str, page: u32, id: u32) {
        let dx = 0.2 + (self.below(5) as f64) * 0.1;
        let dy = 0.2 + (self.below(5) as f64) * 0.1;
        self.command(Some(window), "shape.move", json!({"page": page, "ids": [id], "dx": dx, "dy": dy}));
    }

    fn size_window(&mut self, window: &str, page: u32, id: u32) {
        let width = 0.5 + (self.below(6) as f64) * 0.5;
        let height = 0.5 + (self.below(6) as f64) * 0.5;
        self.command(Some(window), "shape.size", json!({"page": page, "ids": [id], "width": width, "height": height}));
    }

    fn words_window(&mut self, window: &str, page: u32, id: u32) {
        let text = format!("master-{}-{}", self.seed, self.step);
        self.command(Some(window), "shape.set_text", json!({"page": page, "id": id, "text": text}));
    }

    /// Odd colors in windows and even ones by hand, so that a value set by hand is never the master's by chance.
    fn fill_window(&mut self, window: &str, page: u32, id: u32) {
        let fill = 1 + 2 * self.below(5);
        self.command(Some(window), "sheet.set_cell", json!({"page": page, "id": id, "cell": "FillForegnd", "formula": fill.to_string()}));
    }

    fn add_member(&mut self, window: &str, page: u32, group: u32, child: u32) {
        let dx = 0.1 + (self.below(3) as f64) * 0.1;
        let dy = 0.1 + (self.below(3) as f64) * 0.1;
        self.command(Some(window), "shape.duplicate", json!({"page": page, "ids": [child], "dx": dx, "dy": dy, "into_group": group}));
    }

    fn delete_member(&mut self, window: &str, page: u32, children: &[u32]) {
        if let Some(id) = self.pick(children.len()).and_then(|i| children.get(i).copied()) {
            self.command(Some(window), "shape.delete", json!({"page": page, "ids": [id]}));
        }
    }
}
