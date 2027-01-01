//! What Choose commands from offers: Popular Commands, All Commands and each tab of the ribbon by its name, and the commands of each, sorted by their names.

use diacraft_i18n::tl;

use super::offered::Offered;
use crate::help::candidates;
use crate::ribbon::spec::{self, Tab};

/// Popular Commands: the commands of the arrow after the toolbar, then the ones often added.
const POPULAR: [&str; 17] = [
    "file.new",
    "window.openView",
    "file.save",
    "file.print",
    "edit.undo",
    "edit.redo",
    "Spelling",
    "FindDialog",
    "Bold",
    "Italic",
    "Underline",
    "ObjectsGroup",
    "ObjectBringToFront",
    "ObjectSendToBack",
    "ZoomFitToWindow",
    "ShapeDataWindowShowHide",
    "Help",
];

/// One choice of Choose commands from.
#[derive(Clone, Copy)]
pub(super) enum Source {
    Popular,
    All,
    Tab(&'static Tab),
}

impl Source {
    /// Every choice, in the order of the list: Popular, All, then the tabs in the ribbon's order, the contextual ones too.
    pub(super) fn choices() -> impl Iterator<Item = Source> {
        [Source::Popular, Source::All].into_iter().chain(spec::all_tabs().into_iter().map(Source::Tab))
    }

    /// The name of the choice in tests and in the elements' names.
    pub(super) fn key(self) -> &'static str {
        match self {
            Source::Popular => "popular",
            Source::All => "all",
            Source::Tab(tab) => tab.label,
        }
    }

    /// The words of the choice in the window's language.
    pub(super) fn caption(self) -> &'static str {
        match self {
            // i18n: A choice of the list "Choose commands from" of Options, Quick Access Toolbar: the commands that are often added.
            Source::Popular => tl!("Popular Commands"),
            // i18n: A choice of the list "Choose commands from" of Options, Quick Access Toolbar: every command.
            Source::All => tl!("All Commands"),
            Source::Tab(tab) => spec::tab_caption(tab.label),
        }
    }

    /// The commands of the choice, sorted by their names.
    pub(super) fn commands(self) -> Vec<Offered> {
        let mut found = match self {
            Source::Popular => POPULAR.iter().filter_map(|id| Offered::find(id)).collect(),
            Source::All => Offered::every(),
            Source::Tab(tab) => candidates::all().iter().filter(|c| c.place.first() == Some(&tab.label)).filter_map(Offered::of).collect(),
        };
        found.sort_by_cached_key(|row| row.name.to_lowercase());
        found
    }
}
