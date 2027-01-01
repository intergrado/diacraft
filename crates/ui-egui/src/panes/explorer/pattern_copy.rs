//! Cut, Copy and Paste in the menu of a pattern of Drawing Explorer: the pattern goes on the clipboard as a master of the Shapes window does, and a paste adds the patterns of the
//! newest copy of the window, whichever of its drawings it was made in.

use diacraft_engine::Result;
use diacraft_engine::draw::Clipboard;
use serde_json::{Value, json};

use super::Branch;
use super::tree::Node;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the pattern `id` can be cut or copied: one with nothing drawn in it puts no shape on the clipboard.
    pub(super) fn pattern_copy_verdict(&self, id: u32) -> std::result::Result<(), String> {
        self.command_enabled("stencil.copy")?;
        let drawn = self.session.document().and_then(|doc| doc.master(id)).is_some_and(|master| master.shapes.iter().any(|shape| !shape.del));
        if drawn { Ok(()) } else { Err("nothing is drawn in the pattern".to_owned()) }
    }

    /// Whether Paste has a pattern to add.
    pub(super) fn pattern_paste_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("window.patternProperties")?;
        if self.newest_copy().is_some_and(Clipboard::holds_patterns) { Ok(()) } else { Err("the clipboard holds no pattern".to_owned()) }
    }

    /// Puts the pattern `id` on the clipboard, the system's too.
    pub(super) fn copy_pattern(&mut self, id: u32) -> Result<Value> {
        let copied = self.execute("stencil.copy", &json!({"masters": [{"master": id, "stencil": "document"}]}))?;
        self.queue_system_copy(String::new());
        Ok(copied)
    }

    /// Puts the pattern `id` on the clipboard and takes it out of the drawing. The shapes that name it are not changed.
    pub(super) fn cut_pattern(&mut self, id: u32) -> Result<Value> {
        let cut = self.execute("master.cut", &json!({ "masters": [id] }))?;
        self.queue_system_copy(String::new());
        Ok(cut)
    }

    /// Adds the patterns of the newest copy to the drawing and opens their folders.
    pub(super) fn paste_patterns(&mut self) -> Result<Value> {
        self.take_newest_copy()?;
        let pasted = self.execute("master.paste", &json!({}))?;
        let ids = pasted.get("added").and_then(Value::as_array).into_iter().flatten().filter_map(|added| added.get("id")?.as_u64());
        for id in ids.filter_map(|id| u32::try_from(id).ok()) {
            let flags = self.session.document().and_then(|doc| doc.master(id)).and_then(|master| master.pattern_flags);
            self.ui.panes.explorer.set_open(Node::Branch(Branch::of_master(flags)), true);
        }
        Ok(pasted)
    }
}
