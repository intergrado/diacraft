//! The steps of a walk on stencils of one's own: new, edit, take masters in, save and close, and the Undo a stencil refuses.

use diacraft_engine::test_support::side_document;
use serde_json::{Value, json};

use super::{Walk, path_text, place};
use crate::run;

impl Walk {
    pub(super) fn editable_stencils(&mut self) -> Vec<String> {
        self.stencils(|stencil| stencil.get("editable").and_then(Value::as_bool) == Some(true))
    }

    pub(super) fn stencil_masters(&self, id: &str) -> Vec<u32> {
        side_document(&self.s, &format!("stencil:{id}")).map(|doc| doc.masters.iter().map(|m| m.id).collect()).unwrap_or_default()
    }

    pub(super) fn new_stencil(&mut self) {
        let units = if self.coin() { "us" } else { "metric" };
        self.command(None, "stencil.new", json!({"units": units}));
    }

    /// A master of a shape of a page, or a copy of a master of the drawing, into a stencil open for editing.
    pub(super) fn stencil_take_master(&mut self) {
        let stencils = self.editable_stencils();
        let Some(stencil) = self.pick(stencils.len()).and_then(|i| stencils.get(i).cloned()) else {
            self.new_stencil();
            return;
        };
        let masters: Vec<u32> = self.drawing().masters.iter().map(|m| m.id).collect();
        let pages = self.page_shapes();
        if !pages.is_empty() && (masters.is_empty() || self.below(2) == 0) {
            let Some((page, ids)) = self.pick(pages.len()).and_then(|i| pages.get(i).cloned()) else {
                return;
            };
            let Some(shape) = self.pick(ids.len()).and_then(|i| ids.get(i).copied()) else {
                return;
            };
            let name = format!("Taken{}_{}", self.seed % 100_000, self.step);
            let target = self.drawing_target();
            self.command(target, "master.from_shapes", json!({"stencil": stencil, "page": page, "shapes": [shape], "name": name}));
        } else if let Some(master) = self.pick(masters.len()).and_then(|i| masters.get(i).copied()) {
            self.command(None, "master.copy_to", json!({"from": "document", "masters": [master], "stencil": stencil}));
        } else {
            self.new_master();
        }
    }

    pub(super) fn stencil_save_as(&mut self) {
        let stencils = self.editable_stencils();
        let Some(stencil) = self.pick(stencils.len()).and_then(|i| stencils.get(i).cloned()) else {
            self.new_stencil();
            return;
        };
        let path = place(&format!("own-{}-{}.diacraft-stencil", self.seed, self.step));
        self.command(None, "stencil.save_as", json!({"stencil": stencil, "path": path_text(&path)}));
    }

    /// Ends the editing of a stencil, or starts it on a stencil file that is open to read.
    pub(super) fn stencil_edit_toggle(&mut self) {
        let editable = self.editable_stencils();
        let files = self.file_stencils();
        if !files.is_empty()
            && (editable.is_empty() || self.below(2) == 0)
            && let Some(stencil) = self.pick(files.len()).and_then(|i| files.get(i).cloned())
        {
            self.command(None, "stencil.edit", json!({"stencil": stencil}));
            return;
        }
        match self.pick(editable.len()).and_then(|i| editable.get(i).cloned()) {
            Some(stencil) => {
                let discard = self.coin();
                self.command(None, "stencil.edit", json!({"stencil": stencil, "on": false, "discard": discard}));
            }
            None => self.new_stencil(),
        }
    }

    pub(super) fn stencil_close(&mut self) {
        let editable = self.editable_stencils();
        let files = self.file_stencils();
        let discard = self.coin();
        let open = if editable.is_empty() { files } else { editable };
        let id = self.pick(open.len()).and_then(|i| open.get(i).cloned()).unwrap_or_else(|| "never-opened".to_owned());
        self.command(None, "stencil.close", json!({"id": id, "discard": discard}));
    }

    /// `document.run` of an Undo in a stencil, which the program refuses.
    pub(super) fn stencil_undo_refusal(&mut self) {
        let editable = self.editable_stencils();
        let id = self.pick(editable.len()).and_then(|i| editable.get(i).cloned()).unwrap_or_else(|| "no-such".to_owned());
        let command = if self.coin() { "edit.undo" } else { "edit.redo" };
        let steps = 1 + self.below(3);
        let (seed, step) = (self.seed, self.step);
        let answer = self.command(None, "document.run", json!({"document": format!("stencil:{id}"), "command": command, "params": {"steps": steps}}));
        assert!(answer.is_none(), "seed {seed} step {step} law 2: {command} in the stencil {id} was taken: {answer:?}");
    }

    /// The stencil files that are open to read.
    fn file_stencils(&mut self) -> Vec<String> {
        self.stencils(|stencil| {
            ["builtin", "bundled", "editable"].iter().all(|key| stencil.get(key).and_then(Value::as_bool) != Some(true))
                && stencil.get("id").and_then(Value::as_str) != Some("document")
        })
    }

    fn stencils(&mut self, keep: impl Fn(&Value) -> bool) -> Vec<String> {
        let listed = run(&mut self.s, "stencil.list", json!({}));
        let stencils = listed.get("stencils").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
        stencils.iter().filter(|stencil| keep(stencil)).filter_map(|stencil| stencil.get("id").and_then(Value::as_str).map(str::to_owned)).collect()
    }
}
