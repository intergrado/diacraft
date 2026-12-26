//! The figures of the masters that one command has follow the theme, each measured once ([`Figure`]) however many shapes stand for it.

use std::collections::HashMap;

use diacraft_doc::Document;

use super::figure::Figure;
use super::work_left::WorkLeft;

/// The figures of the masters that one command has follow the theme.
pub(in crate::theme) struct Figures {
    /// The `Theme` style that the shapes follow.
    theme: u32,
    held: HashMap<u32, Figure>,
    left: WorkLeft,
}

impl Figures {
    /// None measured yet, for a command that has shapes follow the style `theme`.
    pub(in crate::theme) fn new(theme: u32) -> Figures {
        Figures { theme, held: HashMap::new(), left: WorkLeft::new() }
    }

    /// The `Theme` style that the shapes follow.
    pub(in crate::theme) fn theme(&self) -> u32 {
        self.theme
    }

    /// The figure of master `master` of `doc`, measured at the first asking.
    pub(super) fn of(&mut self, doc: &Document, master: u32) -> &Figure {
        self.held.entry(master).or_insert_with(|| Figure::of(doc, master, self.theme, &mut self.left))
    }
}
