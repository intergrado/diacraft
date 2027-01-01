//! OK of the two dialogs: what was typed goes to the engine as one command, with the marks of the engine in its numbers.

use diacraft_engine::draw::shapedata_sets::set_is_protected;
use serde_json::{Value, json};

use super::Defines;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::window::i18n::numbers::{data_typed, refused_amount, refused_value};

impl DiacraftApp {
    /// OK: one `shapedata.define` (or `shapedata.set_define` for a set) with the draft, and the dialog closes; a refusal is said in the dialog, which stays.
    pub(super) fn apply_define_shape_data(&mut self) {
        let Some(dialog) = self.ui.shape_data.define.clone() else { return };
        let fields: Result<Vec<Value>, String> = dialog.drafts.iter().map(|f| f.json(dialog.offered.live(&f.kind))).collect();
        let fields = match fields {
            Ok(fields) => fields,
            Err(words) => return self.define_refused(words),
        };
        let sent = match &dialog.of {
            Defines::Shape(id) => self.execute("shapedata.define", &json!({"id": id, "page": dialog.page, "fields": fields})),
            Defines::Set(name) => self.execute("shapedata.set_define", &json!({"name": name, "fields": fields})),
        };
        match sent {
            Ok(_) => self.close_define_shape_data(),
            Err(e) => {
                // A shape the set was applied to whose `LockCustProp` is on refused the whole change: the message of that, as Delete shows it, in place of a line in the dialog.
                // The engine refuses a field with `BadParams` before it looks at the lock, so only a `Failed` refusal can be the lock's.
                let protected = crate::features::data::file::is_failed(&e)
                    && match &dialog.of {
                        Defines::Set(name) => self.session.document().is_some_and(|doc| set_is_protected(doc, name).unwrap_or(false)),
                        Defines::Shape(_) => false,
                    };
                if protected {
                    self.close_define_shape_data();
                    self.ui.shape_data.set_protected = true;
                } else {
                    self.define_refused(refusal_words(&e));
                }
            }
        }
    }

    /// Says `words` in the dialog, which stays.
    fn define_refused(&mut self, words: String) {
        if let Some(open) = self.ui.shape_data.define.as_mut() {
            open.error = Some(words);
        }
    }

    /// OK of the card: one `shapedata.set` of the values changed; a refusal is said in the card, which stays.
    pub(super) fn apply_ask_data(&mut self) {
        let Some(dialog) = self.ui.shape_data.ask.clone() else { return };
        let changed: Vec<_> = dialog.rows.iter().filter(|r| r.value != r.start).collect();
        let Some(first) = changed.first() else { return self.close_ask_data() };
        let sent = changed.iter().map(|r| -> Result<Value, String> {
            let value = data_typed(&r.kind, &r.value).ok_or_else(|| refused_amount(&r.row, &r.value))?;
            Ok(json!({"row": r.row, "value": value}))
        });
        let sent = sent.collect::<Result<Vec<Value>, String>>().and_then(|values| {
            let set = self.execute("shapedata.set", &json!({"id": dialog.id, "page": dialog.page, "values": values}));
            // With one value typed the words name it as it was typed.
            set.map_err(|e| if changed.len() == 1 { refused_value(&e, &first.kind, &first.value) } else { refusal_words(&e) })
        });
        match sent {
            Ok(_) => {
                let continued = dialog.as_inserted.as_ref().is_some_and(|as_inserted| {
                    self.session.join_newest_step(as_inserted)
                        || self.session.document_version().upgrade().is_some_and(|now| std::sync::Arc::ptr_eq(&now, as_inserted))
                });
                self.close_ask_data_after_fold(continued);
            }
            Err(words) => {
                if let Some(open) = self.ui.shape_data.ask.as_mut() {
                    open.error = Some(words);
                }
            }
        }
    }
}
