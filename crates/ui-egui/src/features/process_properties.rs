//! The window's side of the Process Properties card of a page.

mod card;

pub(crate) use card::ProcessCard;

use diacraft_engine::Result;
use diacraft_i18n::reason;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::features::documentation::Preview;
use crate::insert::screen_tip::line_feeds;
use crate::ribbon::spec::{self, Ctl};

impl DiacraftApp {
    /// Opens the card for the page `page`, or for the page on view, over what `bpmn.process` says of it.
    pub(crate) fn open_process_card(&mut self, page: Option<u32>) -> Result<()> {
        let page = page.or_else(|| self.current_page()).ok_or_else(|| bad("window.processProperties", "there is no page to open"))?;
        self.commit_pending_text();
        let said = self.execute("bpmn.process", &json!({"page": page}))?;
        let held = ["name", "version", "author", "description"].map(|key| line_feeds(said[key].as_str().unwrap_or_default()));
        let drafts = held.clone();
        let preview = Preview::default();
        self.ui.process_card =
            Some(ProcessCard { generation: self.ui.generation, page, held, drafts, preview, name_error: None, error: None, focus: true });
        Ok(())
    }

    /// Takes the card away; what was typed in it is dropped.
    pub(crate) fn close_process_card(&mut self) {
        self.ui.process_card = None;
    }

    pub(crate) fn process_card_state(&self) -> Value {
        self.ui.process_card.as_ref().map_or(Value::Null, |card| {
            let [name, version, author, description] = &card.drafts;
            json!({"page": card.page, "name": name, "version": version, "author": author, "description": description,
                "nameError": card.name_error, "error": card.error})
        })
    }

    /// Writes what the card changed, the page's name too, as one step Process Properties. → whether the card may close: a name or a value that
    /// is refused keeps it open with the words.
    pub(super) fn write_process_card(&mut self, card: &mut ProcessCard) -> bool {
        let [name, version, author, description] = &card.drafts;
        let [held_name, held_version, held_author, held_description] = &card.held;
        let mut rows = Map::new();
        for (key, now, was) in [("version", version, held_version), ("author", author, held_author), ("description", description, held_description)] {
            if now != was {
                rows.insert(key.to_owned(), json!(line_feeds(now)));
            }
        }
        let mut commands = Vec::with_capacity(2);
        let trimmed = name.trim();
        if name != held_name && trimmed != held_name.as_str() {
            if let Some(why) = self.page_name_refusal(trimmed, card.page) {
                card.name_error = Some(why);
                return false;
            }
            commands.push(json!({"command": "page.rename", "params": {"id": card.page, "name": trimmed}}));
        }
        if !rows.is_empty() {
            rows.insert("page".to_owned(), json!(card.page));
            commands.push(json!({"command": "bpmn.process_set", "params": rows}));
        }
        if commands.is_empty() {
            return true;
        }
        match self.execute("command.batch", &json!({"commands": commands, "label": "Process Properties"})) {
            Ok(_) => true,
            Err(e) => {
                card.error = Some(crate::commands::refusal::refusal_words(&e));
                false
            }
        }
    }

    /// Why page `page` cannot have the name `name`, `None` where it can.
    fn page_name_refusal(&self, name: &str, page: u32) -> Option<String> {
        self.session().document()?.check_free_page_name(name, Some(page)).err().map(|e| reason(&e.to_string()).into_owned())
    }

    /// Whether `page` is a BPMN page, as `bpmn.process` says.
    pub(crate) fn is_bpmn_page(&mut self, page: u32) -> bool {
        self.session.execute("bpmn.process", &json!({"page": page})).is_ok_and(|said| said["bpmn"] == true)
    }

    /// The menu of an empty part of the page on view: a BPMN page has Process Properties... at its end.
    pub(crate) fn empty_place_menu(&mut self) -> &'static [Ctl] {
        match self.current_page() {
            Some(page) if self.is_bpmn_page(page) => spec::EMPTY_BPMN_CANVAS_MENU,
            _ => spec::EMPTY_CANVAS_MENU,
        }
    }
}
