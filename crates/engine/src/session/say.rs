//! What a command's answer says of its edits beside its own result: the groups and connectors left as they were, the `SETF` calls dropped, the words of the follow rules and a page
//! too large to be read whole for routing.

use serde_json::{Value, json};

use super::Session;

impl Session {
    /// Adds all of them to `value`, the answer of the command that ran.
    pub(super) fn say_all(&mut self, value: &mut Value) {
        self.say_groups_left(value);
        self.say_setf_dropped(value);
        self.say_follow_notes(value);
        self.say_page_cuts(value);
    }

    /// Adds to the answer of the command that ran the groups its edits left as they were: `groups_left`, each `{page, id, kind, why}` (`kind` is `group`, or `connector` for one that was not routed again), and
    /// `groups_left_unlisted`, how many more. An answer that is not an object, and a command that left none, say nothing.
    fn say_groups_left(&mut self, value: &mut Value) {
        let (left, unlisted) = (std::mem::take(&mut self.refit_left), std::mem::take(&mut self.refit_unlisted));
        if left.is_empty() && unlisted == 0 {
            return;
        }
        if let Value::Object(map) = value {
            let list: Vec<Value> = left.iter().map(|l| serde_json::json!({ "page": l.page, "id": l.id, "kind": l.kind, "why": l.why })).collect();
            map.insert("groups_left".to_owned(), Value::Array(list));
            if unlisted > 0 {
                map.insert("groups_left_unlisted".to_owned(), Value::from(unlisted));
            }
        }
    }

    /// Adds to the answer of the command that ran the `SETF` calls its edits dropped past the caps ("dropped with a note"): `setf_dropped`, how many, and the words
    /// ([`crate::setf_note::dropped_words`]) at the end of its `notes`. An answer that is not an object, and a command that dropped none, say nothing.
    fn say_setf_dropped(&mut self, value: &mut Value) {
        let dropped = std::mem::take(&mut self.setf_dropped);
        if dropped == 0 {
            return;
        }
        if let Value::Object(map) = value {
            map.insert("setf_dropped".to_owned(), Value::from(dropped));
            let entry = map.entry("notes").or_insert_with(|| Value::Array(Vec::new()));
            if let Value::Array(list) = entry {
                list.push(Value::String(crate::setf_note::dropped_words(dropped)));
            }
        }
    }

    /// Adds to the answer of the command that ran the words its edits' follow rules said (a breaker that moved to the nearest free space, a block that does not fit its bed):
    /// `follow_notes`, and `follow_notes_unlisted`, how many more. The words about an off-page reference that kept its text for a lock are at the end of `says` too, and those about a
    /// shape that a lock kept from going along with its timeline or chart at the end of `notes`. An answer that is not an object, and a command whose rules said nothing, say nothing.
    fn say_follow_notes(&mut self, value: &mut Value) {
        let (notes, unlisted) = (std::mem::take(&mut self.follow_notes), std::mem::take(&mut self.follow_unlisted));
        if notes.is_empty() {
            return;
        }
        if let Value::Object(map) = value {
            let mut says = map.get("says").and_then(Value::as_str).unwrap_or_default().to_owned();
            for note in notes.iter().filter(|note| crate::draw::off_page::follow::is_about_a_lock(note)) {
                if !says.is_empty() {
                    says.push_str(if says.ends_with('.') { " " } else { ". " });
                }
                says.push_str(note);
            }
            if !says.is_empty() {
                map.insert("says".to_owned(), Value::String(says));
            }
            let stays: Vec<Value> = notes.iter().filter(|note| crate::schedule::follow::is_about_a_lock(note)).cloned().map(Value::String).collect();
            if !stays.is_empty()
                && let Value::Array(list) = map.entry("notes").or_insert_with(|| Value::Array(Vec::new()))
            {
                list.extend(stays);
            }
            map.insert("follow_notes".to_owned(), Value::from(notes));
            if unlisted > 0 {
                map.insert("follow_notes_unlisted".to_owned(), Value::from(unlisted));
            }
        }
    }

    /// Adds to the answer of the command that ran the pages its edits read in part for routing, which no answer has said yet: the words at the end of `notes` where
    /// the answer has it, else in `groups_left` with the kind `page` and the page's `ID`. An answer that is not an object leaves them for the next one.
    fn say_page_cuts(&mut self, value: &mut Value) {
        let Value::Object(map) = value else { return };
        for (page, cut) in self.route_scenes.take_notices() {
            if let Some(Value::Array(notes)) = map.get_mut("notes") {
                notes.push(Value::String(cut.words()));
                continue;
            }
            if let Value::Array(left) = map.entry("groups_left").or_insert_with(|| Value::Array(Vec::new())) {
                left.push(json!({ "page": page, "id": page, "kind": "page", "why": cut.words() }));
            }
        }
    }
}
