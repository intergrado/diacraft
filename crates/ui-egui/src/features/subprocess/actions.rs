//! What Create New, Create from Selection and a page of Link to Existing do, and what is said of it afterwards.

use serde_json::{Value, json};

use super::{CREATE, LINK, Led, MOVE, words};
use crate::answer::{id_of, ids_of};
use crate::app::DiacraftApp;
use crate::edit::scene::{Kind, Scene};

impl DiacraftApp {
    /// Create New on the shape selected. The overview stays on view with the shape selected.
    pub(super) fn create_subprocess_page(&mut self) {
        let Some((page, ids)) = self.subprocess_selection() else { return };
        let Some(&id) = ids.first() else { return };
        let before = self.led_shapes(page);
        match self.execute(CREATE, &json!({"id": id, "page": page})) {
            Ok(answer) => self.set_notice(&words::created(&answer, &before)),
            Err(e) => self.say_failure(&e),
        }
    }

    /// Create from Selection: the shape left in the place of those that moved is selected, and the overview stays on view.
    pub(super) fn move_to_subprocess_page(&mut self) {
        let Some((page, ids)) = self.subprocess_selection() else { return };
        match self.execute(MOVE, &json!({"ids": ids, "page": page})) {
            Ok(answer) => {
                let count = self.moved_shapes(&answer);
                if let Some(left) = id_of(&answer, "id") {
                    self.select(&[left]);
                }
                self.set_notice(&words::moved(&answer, count));
            }
            Err(e) => self.say_failure(&e),
        }
    }

    /// Links the shapes selected to page `to`.
    pub(crate) fn link_to_subprocess(&mut self, to: u32) {
        let Some((page, ids)) = self.subprocess_selection() else { return };
        let before: std::sync::Arc<[Led]> = self.led_shapes(page);
        match self.execute(LINK, &json!({"ids": ids, "to": to, "page": page})) {
            Ok(answer) => {
                let skipped = answer["skipped"].as_array().map_or(0, Vec::len);
                let shapes = ids.len().saturating_sub(skipped).max(1);
                self.set_notice(&words::linked(&answer, &before, shapes));
            }
            Err(e) => self.say_failure(&e),
        }
    }

    /// The page on view and the shapes selected, in the order they were selected.
    pub(super) fn subprocess_selection(&mut self) -> Option<(u32, Vec<u32>)> {
        let page = self.current_page()?;
        let ids = self.ui.edit.selection().to_vec();
        (!ids.is_empty()).then_some((page, ids))
    }

    /// How many of the shapes an answer of Create from Selection moved are no connectors.
    fn moved_shapes(&self, answer: &Value) -> usize {
        let moved = ids_of_key(answer, "moved", "to");
        let scene = id_of(answer, "target").and_then(|target| Scene::begin(None, self.session.document()?, target, self.session.revision()));
        moved.iter().filter(|id| scene.as_ref().and_then(|s| s.get(**id)).is_none_or(|item| item.kind != Kind::Connector)).count()
    }
}

/// The `key` of each entry of the list `list` of an answer.
fn ids_of_key(answer: &Value, list: &str, key: &str) -> Vec<u32> {
    let entries = answer[list].as_array().into_iter().flatten();
    let ids: Vec<Value> = entries.map(|entry| entry[key].clone()).collect();
    ids_of(&json!({ "ids": ids }), "ids")
}
