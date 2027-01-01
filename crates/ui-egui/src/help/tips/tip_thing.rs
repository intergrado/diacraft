//! Which thing a tip on a widget of many things is of.

use std::sync::Arc;

use egui::{FontSelection, Id, Label, Ui, WidgetText};

/// The most lines a tip of the drawing shows (**ours**): a longer one would fill the window.
const MOST_LINES: usize = 12;

/// A thing of the drawing, or of a table, that has a tip of its own: two that say the same words are two tips.
#[derive(Clone, Copy, Debug, Hash)]
pub(crate) enum TipThing {
    /// A shape's ScreenTip.
    Shape { page: u32, id: u32 },
    /// A control handle of the shape `id`.
    Handle { page: u32, id: u32, index: usize },
    /// A vertex, control or handle mark of the Pencil: the row it stands for.
    Mark { page: u32, section: u32, row: u32 },
    /// The marker of the sub-process page of the shape `id`.
    Marker { page: u32, id: u32 },
    /// The button of an action tag of the shape `shape`, whose widget is `row`.
    ActionTag { page: u32, shape: Option<u32>, row: Id },
    /// The sign that the simulation view puts on the shape `id`.
    Simulation { page: u32, id: u32 },
    /// The counts that a run shows under the shape `id`.
    Counter { page: u32, id: u32 },
    /// A cell of a table, which its words tell apart.
    Cell,
}

impl TipThing {
    /// The tip's own key on the widget `base`.
    pub(super) fn key(self, base: Id, words: &str) -> Id {
        match self {
            Self::Cell => base.with(words),
            thing => base.with(thing),
        }
    }

    /// The most lines its tip shows: none for a table's cell, which shows its whole value.
    pub(super) fn most_lines(self) -> Option<usize> {
        match self {
            Self::Cell => None,
            Self::Shape { .. }
            | Self::Handle { .. }
            | Self::Mark { .. }
            | Self::Marker { .. }
            | Self::ActionTag { .. }
            | Self::Simulation { .. }
            | Self::Counter { .. } => Some(MOST_LINES),
        }
    }
}

/// The words of a plain tip as a label, of `most` lines at most: the last of them ends in an ellipsis, and a screen reader is told all of the words.
pub(super) fn label(ui: &Ui, text: WidgetText, most: Option<usize>) -> Label {
    let Some(most) = most else { return Label::new(text) };
    let mut job = Arc::unwrap_or_clone(text.into_layout_job(ui.style(), FontSelection::Default, ui.text_valign()));
    job.wrap.max_rows = most;
    // A label cut short shows its words in a tip of its own when pointed at, which a tip cannot.
    Label::new(job).show_tooltip_when_elided(false)
}
