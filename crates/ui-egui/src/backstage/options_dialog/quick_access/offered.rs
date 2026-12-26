//! One command of a list of the page: its button, its name in the window's language and the tip that says where it stands.

use crate::help::candidates::{self, Candidate};
use crate::ribbon::spec;
use crate::window::i18n::ribbon_label;
use crate::window::title_bar::{Entry, entry_for, entry_of};

/// The first buttons of a new window, which All Commands holds also where the title bar's search lists none.
const ALWAYS: [&str; 3] = ["file.save", "edit.undo", "edit.redo"];

/// One command of a list of the page.
#[derive(Clone)]
pub(super) struct Offered {
    pub(super) entry: Entry,
    /// The name in the window's language.
    pub(super) name: &'static str,
    /// Where it stands (tab, group and menu) and what it does.
    pub(super) tip: String,
}

impl Offered {
    /// The command with the id `id`, if it can stand on the toolbar.
    pub(super) fn find(id: &str) -> Option<Offered> {
        let entry = entry_of(id)?;
        let candidate = candidates::find(entry.id).map(|(_, candidate)| candidate);
        Some(Offered::made(entry, candidate))
    }

    /// The row of the title bar's search, if it can stand on the toolbar.
    pub(super) fn of(candidate: &'static Candidate) -> Option<Offered> {
        entry_for(candidate).map(|entry| Offered::made(entry, Some(candidate)))
    }

    /// Every command that can stand on the toolbar.
    pub(super) fn every() -> Vec<Offered> {
        let mut found: Vec<Offered> = candidates::all().iter().filter_map(Offered::of).collect();
        for id in ALWAYS {
            if !found.iter().any(|row| row.entry.id == id) {
                found.extend(Offered::find(id));
            }
        }
        found
    }

    fn made(entry: Entry, candidate: Option<&'static Candidate>) -> Offered {
        Offered { entry, name: entry.ctl.caption(), tip: tip_of(&entry, candidate) }
    }
}

/// The tip of a command: its tab, group and menu, then what it does.
fn tip_of(entry: &Entry, candidate: Option<&'static Candidate>) -> String {
    let place: Vec<&str> = match candidate {
        // A control's place starts with its tab, which has a row of its own.
        Some(candidate) => candidate
            .place
            .iter()
            .enumerate()
            .map(|(at, part)| if at == 0 && entry.tab.is_some() { spec::tab_caption(part) } else { ribbon_label(part) })
            .collect(),
        None => entry.tab.map(|tab| spec::tab_caption(tab.label)).into_iter().collect(),
    };
    let place = place.join(" \u{203a} ");
    match candidate.and_then(|c| c.description) {
        Some(description) if place.is_empty() => description.to_owned(),
        Some(description) => format!("{place}\n{description}"),
        None => place,
    }
}
