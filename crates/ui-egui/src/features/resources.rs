//! The window's side of who does what in a BPMN drawing: the card of the list of roles and entities, and the card of activities.
//!
//! One command, `window.resources`, opens either. The same tick lists open from the rows of the Shape Data window (`panes/shape_data`).

mod list_card;
pub(crate) mod names;
mod role_card;
pub(crate) mod tick_list;

use diacraft_engine::Result;
use egui::Context;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::window::theme::Tokens;
use list_card::ListCard;
pub(crate) use role_card::ROLES;
use role_card::RoleCard;

/// What the card shows while it is open.
pub(crate) enum ResourcesCard {
    List(ListCard),
    Activities(RoleCard),
}

/// What the menu of a shape knows of the selected shapes, and for which drawing, revision, page and ids.
pub(crate) type ActivityCheck = (u64, u64, u32, Vec<u32>, bool);

impl ResourcesCard {
    fn generation(&self) -> u64 {
        match self {
            ResourcesCard::List(card) => card.generation,
            ResourcesCard::Activities(card) => card.generation,
        }
    }

    fn state(&self) -> Value {
        match self {
            ResourcesCard::List(card) => card.state(),
            ResourcesCard::Activities(card) => card.state(),
        }
    }
}

impl DiacraftApp {
    /// Opens the card of the list, or with `ids` the card of those activities on `page`. A shape that is no activity is refused.
    pub(crate) fn open_resources_card(&mut self, ids: Option<Vec<u32>>, page: Option<u32>) -> Result<()> {
        self.commit_pending_text();
        let generation = self.ui.generation;
        let card = match ids {
            None => ResourcesCard::List(ListCard::new(generation)),
            Some(ids) => {
                let page = page.or_else(|| self.current_page()).ok_or_else(|| bad("window.resources", "there is no page to open"))?;
                self.execute("bpmn.raci", &json!({"ids": ids, "page": page}))?;
                ResourcesCard::Activities(RoleCard::new(generation, page, ids))
            }
        };
        self.ui.resources_card = Some(card);
        Ok(())
    }

    /// Takes the card away; what was ticked and typed in it is dropped.
    pub(crate) fn close_resources_card(&mut self) {
        self.ui.resources_card = None;
    }

    pub(crate) fn resources_card_state(&self) -> Value {
        self.ui.resources_card.as_ref().map_or(Value::Null, ResourcesCard::state)
    }

    /// Draws the card that is open.
    pub(crate) fn resources_dialogs(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut card) = self.ui.resources_card.take() else { return };
        if card.generation() != self.ui.generation {
            return;
        }
        let stays = match &mut card {
            ResourcesCard::List(list) => list.show(self, ctx, t),
            ResourcesCard::Activities(activities) => activities.show(self, ctx, t),
        };
        // A command that opens another card while this one draws (Edit list...) keeps its own.
        if stays && self.ui.resources_card.is_none() {
            self.ui.resources_card = Some(card);
        }
    }

    /// The page and the selected shapes when every one of them is an activity: the menu of a shape has Resources... then.
    pub(crate) fn selected_activities(&mut self) -> Option<(u32, Vec<u32>)> {
        let (page, ids) = self.selection_here()?;
        if ids.is_empty() {
            return None;
        }
        let key = (self.ui.generation, self.session.revision(), page, ids);
        let activity = match &self.ui.resources_check {
            Some((generation, revision, at, of, activity)) if (*generation, *revision, *at, of) == (key.0, key.1, key.2, &key.3) => *activity,
            _ => {
                let activity = self.session.execute("bpmn.raci", &json!({"ids": key.3, "page": page})).is_ok();
                self.ui.resources_check = Some((key.0, key.1, key.2, key.3.clone(), activity));
                activity
            }
        };
        activity.then_some((page, key.3))
    }
}

/// Writes the names ticked (`add`) and unticked (`remove`) of the activities `ids` on `page`, each map by role, as one step Shape Data. A call
/// gives a role in one form only, so a role with both takes two calls, the untick first for the room. With neither, nothing is written.
pub(crate) fn write_ticks(app: &mut DiacraftApp, page: u32, ids: &[u32], add: Map<String, Value>, remove: Map<String, Value>) -> Result<()> {
    if add.is_empty() && remove.is_empty() {
        return Ok(());
    }
    let call = |sides: [(&str, &Map<String, Value>); 2]| {
        let mut params = Map::from_iter([("ids".to_owned(), json!(ids)), ("page".to_owned(), json!(page))]);
        params.extend(sides.into_iter().filter(|(_, roles)| !roles.is_empty()).map(|(side, roles)| (side.to_owned(), json!(roles))));
        Value::Object(params)
    };
    let none = Map::new();
    if add.keys().any(|role| remove.contains_key(role)) {
        let commands = [
            json!({"command": "bpmn.raci_set", "params": call([("remove", &remove), ("add", &none)])}),
            json!({"command": "bpmn.raci_set", "params": call([("add", &add), ("remove", &none)])}),
        ];
        app.execute("command.batch", &json!({"commands": commands, "label": "Shape Data"}))?;
    } else {
        app.execute("bpmn.raci_set", &call([("add", &add), ("remove", &remove)]))?;
    }
    Ok(())
}
