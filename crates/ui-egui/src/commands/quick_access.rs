//! `window.quickAccess`: the one way in to the Quick Access Toolbar, for menus, for the Options page and for programs (`window/title_bar/quick_access.rs`).

use diacraft_engine::{Result, shown};
use serde_json::{Map, Value, json};

use super::{UiCommand, bad, flag, optional_text};
use crate::app::DiacraftApp;
use crate::window::title_bar::{MOST_BUTTONS, QuickAccessPrefs, entry_of, refusal};

pub(super) const QUICK_ACCESS_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.quickAccess",
    label: "Customize Quick Access Toolbar",
    menu: &["Window"],
    shortcut: None,
    params: "add: text, the id of a control or command to put at the end; remove: text, the id of a button to take off; move: an object with `id` and `to`, the place from 0 the button moves to; set: a list of ids that replaces the whole list; below: true or false, whether the toolbar stands below the ribbon; hidden: true or false, whether it is hidden; reset: true, Save, Undo and Redo again. One of add, remove, move, set and reset in a call. It is one of the person's settings, and nothing of the drawing",
}];

/// The parameters that change the list, of which a call takes one.
const LIST_CHANGES: [&str; 5] = ["add", "remove", "move", "set", "reset"];

impl DiacraftApp {
    pub(super) fn quick_access_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.quickAccess" => self.set_quick_access(id, p)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Changes the list and the place of the toolbar as the call `id` asks for.
    fn set_quick_access(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if LIST_CHANGES.iter().filter(|key| p.get(**key).is_some_and(|v| !v.is_null())).count() > 1 {
            return Err(bad(id, "one of `add`, `remove`, `move`, `set` and `reset` in a call"));
        }
        let (below, hidden) = (flag(id, p, "below")?, flag(id, p, "hidden")?);
        let list = self.changed_list(id, p)?;
        self.change_quick_access(move |prefs| {
            if let Some(list) = list {
                prefs.buttons = list;
            }
            prefs.below = below.unwrap_or(prefs.below);
            prefs.hidden = hidden.unwrap_or(prefs.hidden);
        });
        // The list beside Undo hangs on Undo's button: with no button there is no list, and no keys of it.
        if !self.undo_button_shown() {
            self.ui.undo_list.close();
        }
        Ok(())
    }

    /// The list as the call asks for it, or `None` when it asks for no change of the list. Nothing is changed when any part is refused.
    fn changed_list(&self, id: &str, p: &Map<String, Value>) -> Result<Option<Vec<String>>> {
        let mut list = self.quick_access_prefs().buttons.clone();
        if let Some(name) = optional_text(id, p, "add")? {
            add(id, &mut list, name)?;
        } else if let Some(name) = optional_text(id, p, "remove")? {
            let at = place_of(id, &list, name)?;
            list.remove(at);
        } else if let Some(moved) = p.get("move").filter(|v| !v.is_null()) {
            let name = moved.get("id").and_then(Value::as_str);
            let to = moved.get("to").and_then(Value::as_u64);
            let (Some(name), Some(to)) = (name, to) else {
                return Err(bad(id, "`move` takes `id`, the button's id, and `to`, its new place from 0"));
            };
            let button = list.remove(place_of(id, &list, name)?);
            let to = usize::try_from(to).map_or(list.len(), |to| to.min(list.len()));
            list.insert(to, button);
        } else if let Some(set) = p.get("set").filter(|v| !v.is_null()) {
            let Some(ids) = set.as_array() else { return Err(bad(id, "`set` must be a list of ids")) };
            list.clear();
            for name in ids {
                let Some(name) = name.as_str() else { return Err(bad(id, "`set` must be a list of ids")) };
                add(id, &mut list, name)?;
            }
        } else if flag(id, p, "reset")? == Some(true) {
            list = QuickAccessPrefs::default().buttons;
        } else {
            return Ok(None);
        }
        Ok(Some(list))
    }

    /// What `window.state` says of the toolbar.
    pub(super) fn quick_access_state(&self) -> Value {
        let prefs = self.quick_access_prefs();
        let buttons: Vec<Value> = prefs
            .buttons
            .iter()
            .filter_map(|name| entry_of(name))
            .map(|entry| json!({"id": entry.id, "label": entry.ctl.caption(), "enabled": self.quick_access_enabled(&entry)}))
            .collect();
        json!({"buttons": buttons, "below": prefs.below, "hidden": prefs.hidden})
    }
}

/// Puts `name` at the end of `list`, or says why it cannot.
fn add(id: &str, list: &mut Vec<String>, name: &str) -> Result<()> {
    if entry_of(name).is_none() {
        return Err(bad(id, refusal(&shown(name, 64))));
    }
    if list.iter().any(|b| b == name) {
        return Err(bad(id, format!("{name} is already on the Quick Access Toolbar")));
    }
    if list.len() >= MOST_BUTTONS {
        return Err(bad(id, format!("the Quick Access Toolbar holds {MOST_BUTTONS} buttons and is full")));
    }
    list.push(name.to_owned());
    Ok(())
}

/// Where the button `name` stands in `list`.
fn place_of(id: &str, list: &[String], name: &str) -> Result<usize> {
    list.iter().position(|b| b == name).ok_or_else(|| bad(id, format!("{} is not on the Quick Access Toolbar", shown(name, 64))))
}
