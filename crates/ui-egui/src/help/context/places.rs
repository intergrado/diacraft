//! The places of a row of a menu, a control of the Quick Access Toolbar and a ribbon control, as F1 tries them.

use diacraft_help::tables::{MapTarget, Place};

use super::super::links;
use crate::ribbon::spec;

/// A place as the help map writes it.
pub(crate) fn place_text(place: &Place) -> String {
    match place {
        Place::Ribbon(name) => format!("ribbon:{name}"),
        Place::Group(name) => format!("group:{name}"),
        Place::Tab(name) => format!("tab:{name}"),
        Place::Dialog { id, tab: Some(tab) } => format!("dialog:{id}/{tab}"),
        Place::Dialog { id, tab: None } => format!("dialog:{id}"),
        Place::Pane(name) => format!("pane:{name}"),
        Place::Backstage(name) => format!("backstage:{name}"),
        Place::Window(name) => format!("window:{name}"),
        Place::Command(name) => format!("cmd:{name}"),
    }
}

/// The topic and anchor the help map gives `place`.
pub(super) fn topic_of(place: &Place) -> Option<(String, Option<String>)> {
    match diacraft_help::embedded().map().get(place) {
        Some(MapTarget::Topic { id, anchor }) => Some((id.clone(), anchor.clone())),
        _ => None,
    }
}

/// The places a place given to `window.contextHelp` is tried as: itself, then what covers it (a tab's dialog, a control's group).
pub(super) fn with_what_covers(place: Place) -> Vec<Place> {
    let cover = match &place {
        Place::Dialog { id, tab: Some(_) } => Some(Place::Dialog { id: id.clone(), tab: None }),
        Place::Ribbon(id) => match links::control(id) {
            Some(links::Found::Tab(found)) => Some(Place::Group(found.group.id.to_owned())),
            Some(links::Found::Menu { .. }) => return menu_row_places(id),
            None => None,
        },
        _ => None,
    };
    std::iter::once(place).chain(cover).collect()
}

/// The places of the ribbon control `ctl` of the group `group`, or none for a control that does nothing yet (it needs no row).
fn control_places(group: &spec::Group, ctl: &spec::Ctl) -> Vec<Place> {
    if ctl.command.is_none() && ctl.items.is_empty() {
        return Vec::new();
    }
    vec![Place::Ribbon(ctl.id.to_owned()), Place::Group(group.id.to_owned())]
}

/// The control named `id` of the tab labelled `tab`.
pub(super) fn control_of(tab: &str, id: &str) -> Vec<Place> {
    for found_tab in spec::all_tabs().into_iter().filter(|found| found.label == tab) {
        for group in found_tab.groups {
            if let Some((_, ctl)) = links::controls_of(group).into_iter().find(|(_, c)| c.id == id) {
                return control_places(group, ctl);
            }
        }
    }
    Vec::new()
}

/// The places of the row `id` of an open menu: the control of the ribbon it is, else its own row of the help map, then its command's, then its menu's. A row of a
/// menu that no table holds has no place of its own, and F1 goes on to what the menu lies over.
pub(super) fn menu_row_places(id: &str) -> Vec<Place> {
    let own = Place::Ribbon(id.to_owned());
    match links::control(id) {
        Some(links::Found::Tab(found)) => {
            let places = control_places(found.group, found.ctl);
            if places.is_empty() && topic_of(&own).is_some() { vec![own] } else { places }
        }
        Some(links::Found::Menu { menu, ctl }) => {
            let command = ctl.command.map(|command| Place::Command(command.to_owned()));
            std::iter::once(own).chain(command).chain([Place::Group(menu.id.to_owned())]).collect()
        }
        None => {
            if topic_of(&own).is_some() {
                vec![own]
            } else {
                Vec::new()
            }
        }
    }
}

/// The places of the Quick Access Toolbar's button drawn as `qat.<element>`: the list of Undo's arrow, else the button's control, else its command.
pub(super) fn quick_access_places(element: &str) -> Vec<Place> {
    let command_places = |command: &str| {
        let mut places = control_running(command);
        places.push(Place::Command(command.to_owned()));
        places
    };
    // The arrow beside Undo and the list it opens.
    if element == "Undo.list" || element.starts_with("undo.") {
        return command_places("window.undoList");
    }
    // The arrow after the toolbar, which opens the menu of what can stand on it.
    if element == "customize" {
        return vec![Place::Group("MenuQuickAccessArrow".to_owned())];
    }
    let id = match element {
        "Save" => "file.save",
        "Undo" => "edit.undo",
        "Redo" => "edit.redo",
        other => other,
    };
    let Some(entry) = crate::window::title_bar::entry_of(id) else { return Vec::new() };
    match entry.tab {
        Some(tab) => crate::ribbon::controls::places_of(tab.label, &entry.ctl),
        None => entry.ctl.command.map_or_else(Vec::new, command_places),
    }
}

/// The first ribbon control that runs `command`, as places.
fn control_running(command: &str) -> Vec<Place> {
    for tab in spec::all_tabs() {
        for group in tab.groups {
            if let Some((_, ctl)) = links::controls_of(group).into_iter().find(|(_, c)| c.command == Some(command)) {
                return control_places(group, ctl);
            }
        }
    }
    Vec::new()
}
