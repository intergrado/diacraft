//! Which controls and commands can stand on the Quick Access Toolbar, and the button each id of the list means.

use diacraft_engine::command_specs;
use diacraft_i18n::nc_;

use crate::commands::label::COMMAND;
use crate::commands::{known, ui_commands};
use crate::help::candidates::{self, Candidate, What};
use crate::ribbon::spec::{self, Body, Ctl, Kind, Mark, Press, Sample, Tab};
use crate::window::icons::{Badge, Base, Icon};

/// One button of the toolbar.
#[derive(Clone, Copy)]
pub(crate) struct Entry {
    /// What the list keeps: the control's id, or the command's.
    pub id: &'static str,
    /// The tab of the control; `None` for a command that no control reaches.
    pub tab: Option<&'static Tab>,
    /// What a press does: the control, or for a command a button made of it.
    pub ctl: Ctl,
}

impl Entry {
    /// Its picture, or `None` for a command that has none: the toolbar draws the first letter of its name instead.
    pub(crate) fn picture(&self) -> Option<Icon> {
        if self.tab.is_some() {
            return Some(self.ctl.icon);
        }
        // The commands the File view shows with a picture have the same one here.
        match self.id {
            "file.new" => Some(Icon::of(Base::Page).with(Badge::Plus)),
            "window.openView" => Some(Icon::of(Base::FolderOpen)),
            "file.print" => Some(Icon::of(Base::Printer)),
            "file.save" => Some(Icon::of(Base::Save)),
            "edit.undo" => Some(Icon::of(Base::Undo)),
            "edit.redo" | "edit.repeat" => Some(Icon::of(Base::Redo)),
            _ => None,
        }
    }
}

/// Whether the control `ctl` can stand on the toolbar: it runs a command itself with one press. → the reason it cannot.
pub(crate) fn can_stand(ctl: &Ctl) -> Result<(), String> {
    let what = match ctl.kind {
        Kind::Menu => "a menu",
        Kind::Gallery => "a gallery",
        Kind::Combo => "a box with a list",
        Kind::Heading | Kind::Separator => "a heading of a menu",
        Kind::Button | Kind::Split | Kind::Check => match ctl.command {
            Some(command) if known(command) => return Ok(()),
            _ => "a control that runs no command",
        },
    };
    // i18n: what = a menu | a gallery | a box with a list | a heading of a menu | a control that runs no command
    Err(format!("{} cannot stand on the Quick Access Toolbar: it is {what}, and the toolbar takes a control that runs a command itself", ctl.id))
}

/// The button that the id `id` of the list means, if the window has one.
pub(crate) fn entry_of(id: &str) -> Option<Entry> {
    if let Some(entry) = first_entry(id) {
        return Some(entry);
    }
    match candidates::find(id) {
        Some((_, candidate)) => entry_for(candidate),
        // A control that search lists under another row (the same words and command on a second tab), or does not list.
        None => {
            let (tab, ctl) = control(id)?;
            can_stand(ctl).is_ok().then_some(Entry { id: ctl.id, tab: Some(tab), ctl: *ctl })
        }
    }
}

/// The button that a row of the title bar's search means, if it can stand on the toolbar.
pub(crate) fn entry_for(candidate: &'static Candidate) -> Option<Entry> {
    if let Some(entry) = first_entry(candidate.id) {
        return Some(entry);
    }
    match candidate.what {
        What::Control { tab, ctl, .. } => can_stand(ctl).is_ok().then_some(Entry { id: candidate.id, tab: Some(tab), ctl: *ctl }),
        What::Command(command) => Some(command_entry(candidate.id, command, candidate.label)),
    }
}

/// Why the id `id` is no button: the control's reason, or that the window does not know it.
pub(crate) fn refusal(id: &str) -> String {
    match control(id).map(|(_, ctl)| can_stand(ctl)) {
        Some(Err(reason)) => reason,
        _ => format!("{id} is no control or command of this window that the Quick Access Toolbar takes"),
    }
}

/// Save, Undo and Redo, the first buttons of a new window.
fn first_entry(id: &str) -> Option<Entry> {
    let (command, label) = match id {
        "file.save" => ("file.save", nc_!("command", "Save")),
        "edit.undo" => ("edit.undo", nc_!("command", "Undo")),
        "edit.redo" => ("edit.redo", nc_!("command", "Redo")),
        _ => return None,
    };
    let registered = command_specs().iter().any(|spec| spec.id == command) || ui_commands().any(|spec| spec.id == command);
    registered.then(|| command_entry(command, command, label))
}

/// The button of a command that no control reaches.
fn command_entry(id: &'static str, command: &'static str, label: &'static str) -> Entry {
    let ctl = Ctl {
        id,
        label,
        // A button of a command reads the command's name, not a ribbon row.
        context: COMMAND,
        confirmed: false,
        icon: Icon::of(Base::Square),
        kind: Kind::Button,
        command: Some(command),
        args: "",
        press: Press::None,
        palette: None,
        sample: Sample::Icon,
        mark: Mark::None,
        body: Body::None,
        items: &[],
        key: "",
    };
    Entry { id, tab: None, ctl }
}

/// The first control of the ribbon with the id `id`, the rows of menus and the dialog launchers too.
pub(super) fn control(id: &str) -> Option<(&'static Tab, &'static Ctl)> {
    spec::all_tabs().into_iter().find_map(|tab| {
        tab.groups.iter().find_map(|group| {
            let mut found = None;
            let launcher = group.launcher.as_ref();
            group.slots.iter().flat_map(slot_controls).chain(launcher).for_each(|ctl| {
                if found.is_none() {
                    found = within(ctl, id);
                }
            });
            found.map(|ctl| (tab, ctl))
        })
    })
}

fn slot_controls(slot: &'static spec::Slot) -> Box<dyn Iterator<Item = &'static Ctl>> {
    match slot {
        spec::Slot::Big(ctl) | spec::Slot::Gallery(ctl) => Box::new(std::iter::once(ctl)),
        spec::Slot::Stack(ctls) => Box::new(ctls.iter()),
        spec::Slot::Rows(rows) => Box::new(rows.iter().flat_map(|row| row.iter())),
    }
}

fn within(ctl: &'static Ctl, id: &str) -> Option<&'static Ctl> {
    if ctl.id == id {
        return Some(ctl);
    }
    ctl.items.iter().find_map(|item| within(item, id))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/window/title_bar/quick_access/entry/tests.rs"]
mod tests;
