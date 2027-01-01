//! What the window does for the card of a documentation of a BPMN shape, a flow, a lane or a page.

mod card;
mod preview;

pub(crate) use card::DocumentationCard;
pub(crate) use preview::Preview;

use diacraft_engine::{Result, documentation_row};
use diacraft_i18n::{nc_, tl};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::insert::screen_tip::line_feeds;

impl DiacraftApp {
    /// Opens the card for shape `id` of the page `page`, or of the page on view; without a shape for the page's own description.
    pub(crate) fn open_documentation_card(&mut self, id: Option<u32>, page: Option<u32>) -> Result<()> {
        const ID: &str = "window.documentation";
        let page = page.or_else(|| self.current_page()).ok_or_else(|| bad(ID, "there is no page to open"))?;
        self.commit_pending_text();
        if self.documentation_row_of(page, id).is_none() {
            let why = match id {
                Some(_) => "this shape has no documentation: it is no BPMN element, flow or lane of that page",
                None => "there is no such page",
            };
            return Err(bad(ID, why));
        }
        let said = self.execute("bpmn.documentation", &json!({"page": page, "id": id}))?;
        let held = line_feeds(said["text"].as_str().unwrap_or_default());
        self.ui.documentation_card = Some(DocumentationCard {
            generation: self.ui.generation,
            page,
            id,
            also: Vec::new(),
            draft: held.clone(),
            held,
            preview: Preview::default(),
            error: None,
            focus: true,
        });
        Ok(())
    }

    /// Has the open card write its text to all of `ids`, shapes of its page, the one it shows among them.
    pub(crate) fn documentation_card_writes_to(&mut self, ids: &[u32]) {
        if let Some(card) = &mut self.ui.documentation_card {
            card.also = ids.to_vec();
        }
    }

    /// Takes the card away; what was typed in it is dropped.
    pub(crate) fn close_documentation_card(&mut self) {
        self.ui.documentation_card = None;
    }

    pub(crate) fn documentation_card_state(&self) -> Value {
        self.ui.documentation_card.as_ref().map_or(
            Value::Null,
            |card| json!({"page": card.page, "id": card.id, "text": card.draft, "plain": card.preview.is_plain(), "error": card.error}),
        )
    }

    /// The row that holds the documentation of shape `id` of page `page`, or without `id` of the page itself.
    pub(crate) fn documentation_row_of(&self, page: u32, id: Option<u32>) -> Option<&'static str> {
        documentation_row(self.session().document()?, page, id)
    }

    /// Writes what the card changed as one step Shape Data: a shape's row, or the page's description. → whether the card may close.
    pub(super) fn write_documentation_card(&mut self, card: &mut DocumentationCard) -> bool {
        let text = line_feeds(&card.draft);
        if text == card.held {
            return true;
        }
        let Some(row) = self.documentation_row_of(card.page, card.id) else {
            card.error = Some(gone_words().to_owned());
            return false;
        };
        if text.chars().count() > card::MOST_CHARS {
            // The engine would cut the text at this length and say nothing.
            card.error =
                Some(tl!("A documentation that is written here has at most 32,768 characters. Make it shorter, or press Cancel.").to_owned());
            return false;
        }
        let written = match card.id {
            Some(id) => {
                let ids = if card.also.is_empty() { vec![id] } else { card.also.clone() };
                self.set_data_row(card.page, &ids, row, &text)
            }
            // The page's rows are made when first set, which `bpmn.process_set` does; the step is Shape Data as for a shape's.
            None => {
                let set = json!({"command": "bpmn.process_set", "params": {"page": card.page, "description": text}});
                self.execute("command.batch", &json!({"commands": [set], "label": nc_!("command", "Shape Data")}))
            }
        };
        match written {
            Ok(_) => true,
            Err(e) => {
                card.error = Some(crate::commands::refusal::refusal_words(&e));
                false
            }
        }
    }
}

/// What OK says when there is nothing left to write the text to.
fn gone_words() -> &'static str {
    tl!("The shape or the page is no longer in the drawing, so nothing was written. The text stays here, so that you can copy it.")
}
