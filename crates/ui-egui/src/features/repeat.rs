//! What a person did last in a drawing, kept for Repeat (F4, Ctrl+Y and the button beside Undo).
//!
//! **A record belongs to one step of the history** and counts only while that step is the last one that changed the drawing and nothing is to be redone: a step a program made, an
//! Undo, another drawing or a file opened makes it count no more, with no rule of its own for any of them. An Undo and a Redo give it back.

mod action;
mod again;
mod keep;
mod kinds;

pub(crate) use action::Action;

use std::sync::Arc;

use diacraft_engine::history::StepMark;

use crate::app::DiacraftApp;

/// What a drawing keeps for Repeat.
#[derive(Default)]
pub(crate) struct Repeat {
    /// The last thing a person did that can go again.
    record: Option<Record>,
    /// What an inner command of the outermost one that runs would record; kept only if the outermost one is that command or one that stands for it.
    pending: Option<Record>,
    /// While set nothing is recorded: the commands that run are a repeat's own, or a program's that waited for a file.
    muted: bool,
    /// While set the commands that run are what a person typed in the Size & Position pane.
    typed: bool,
}

/// One thing a person did: the step it made, its name, and how it goes again.
struct Record {
    /// The command that made the step.
    command: &'static str,
    /// The drawing it was done in (`UiState::generation`).
    generation: u64,
    /// The step ([`diacraft_engine::Session::newest_change`]).
    mark: StepMark,
    /// The name of the step.
    label: Arc<str>,
    action: Action,
}

impl DiacraftApp {
    /// The name of the step Repeat would make, while it can: there is a record, it is of the step that is the last one, nothing is to be redone and no text is open.
    pub(crate) fn repeatable_step(&self) -> Option<Arc<str>> {
        self.current_record().map(|record| Arc::clone(&record.label))
    }

    /// The record, while it counts.
    fn current_record(&self) -> Option<&Record> {
        let record = self.ui.repeat.record.as_ref()?;
        if record.generation != self.ui.generation || self.ui.edit.editing_text() {
            return None;
        }
        let (mark, _) = self.session.newest_change()?;
        (mark == record.mark).then_some(record)
    }
}
