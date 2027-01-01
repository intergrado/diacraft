//! What was selected before each step of the history and just after it, told to the engine, which has no selection of its own: an Undo selects the first again, a Redo the second.
//! The page on view is told to it too: a change of page that no step holds is a step of its own, Go To Page.
//!
//! **A step is looked at round the outermost command** ([`DiacraftApp::execute`]), so a window command with the engine's commands it runs, a batch and a command of the control channel are each
//! one. What was selected before it is taken as it begins, and told once it has made a step. **What is selected just after it is not known yet when it ends**: most gestures select the shape
//! they made once the command has answered. It is told as the next outermost command begins or the frame ends, whichever comes first.
//!
//! **One place decides Go To Page**, as the outermost command ends: the page on view before and after it differ, it made no step, and a person ran it. A step that was made holds the page
//! itself. A program's command, an Undo or a Redo, a change of drawing or of window, and Presentation Mode while it runs make none; the mode makes one when it ends on another page than it
//! began on.

use diacraft_engine::Result;
use diacraft_engine::history::{Selected, StepMark};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::typing::reopen::Editor;
use crate::window::drawing_views::ViewId;

/// What the window has still to tell the history of what was selected round its steps.
#[derive(Default)]
pub(crate) struct StepSelection {
    /// The outermost command that is running, as it began.
    running: Option<Began>,
    /// The step made last, for what is selected just after it.
    last: Option<Made>,
    /// The drawing and the page Presentation Mode began on, while the mode is on.
    presented_from: Option<(u64, u32)>,
    /// Whether the page is shown that a step made last left to be shown: the change of page is that step's.
    showing_page_of_step: bool,
    /// The name of the change of page the keys of the page tabs made in the command that runs; `None` for every other change of page, which is Go To Page.
    turned: Option<&'static str>,
    /// Whether this frame's command is run by KeyTips (`ribbon/keytips/input.rs`): the Alt that starts them ends a text edit, so their command keeps no editor open.
    pub(crate) by_keytips: bool,
}

/// The window as the outermost command began.
struct Began {
    /// The drawing it is of (`UiState::generation`).
    generation: u64,
    /// The window of the drawing in front.
    view: ViewId,
    /// The steps its history had made. `None` with no document open.
    mark: Option<StepMark>,
    /// The page on view and what was selected on it.
    selected: Option<Selected>,
    /// The page on view.
    page: Option<u32>,
    /// The editor that a command closed while this one ran.
    ended: Option<Editor>,
    /// Whether a command that changes the drawing has made a step since the editor was closed.
    stepped: bool,
    /// The command took a step back or put one again: the page it shows is the step's.
    undone: bool,
}

/// A step that was made.
struct Made {
    /// The drawing it is of (`UiState::generation`): another drawing's steps have the same numbers.
    generation: u64,
    step: u64,
    /// Whether what is selected just after it is still to be told.
    open: bool,
}

impl DiacraftApp {
    /// The outermost command is about to run: what was selected before the steps it makes is what is selected now. A command inside another is part of it.
    pub(super) fn step_begins(&mut self) {
        if self.ui.exec_depth > 0 {
            return;
        }
        self.settle_step_selection();
        self.ui.step_selection.turned = None;
        self.ui.step_selection.running = Some(self.begun());
    }

    /// The outermost command has ended. What was selected before it goes with each step it made; what is selected after the last of them is told when it is known. A change of the page on
    /// view that no step holds is a step of its own.
    pub(super) fn step_ends(&mut self) {
        let Some(began) = self.ui.step_selection.running.take() else { return };
        match self.tell_steps(&began) {
            Some(true) => self.keep_the_editor_it_closed(&began),
            Some(false) => self.note_change_of_page(&began),
            None => {}
        }
        self.follow_presentation(began.page);
    }

    /// The command in the outermost one made a step that an Undo takes back: one that closed an editor opens it again (`edit/typing/reopen.rs`).
    pub(super) fn step_was_made(&mut self, id: &str) {
        if crate::commands::reopens_editor_on_undo(id)
            && let Some(running) = &mut self.ui.step_selection.running
        {
            running.stepped = true;
        }
    }

    /// The command in the outermost one took a step back or put one again.
    pub(super) fn step_was_undone(&mut self) {
        if let Some(running) = &mut self.ui.step_selection.running {
            running.undone = true;
        }
    }

    /// Tells the history what is selected now as what was selected just after the step made last, once, and ends a Presentation Mode that has ended.
    pub(crate) fn settle_step_selection(&mut self) {
        self.follow_presentation(None);
        let generation = self.ui.generation;
        let Some(made) = self.ui.step_selection.last.as_mut().filter(|made| made.open && made.generation == generation) else { return };
        made.open = false;
        let step = made.step;
        let selected = self.selected_now();
        self.session.note_selection(step, None, selected);
    }

    /// Ends the text edit that is open, if one is, and sends what was typed ([`DiacraftApp::send_pending_text`]). **It is a step of its own**, also when a command that is running sent it: what is
    /// selected once it is sent is what was selected after it and before the step of that command. The editor that a running command closes is kept for the Undo of its step.
    pub(crate) fn commit_pending_text(&mut self) {
        let editor = self.editor_now();
        let mark = self.session.step_mark();
        self.send_pending_text();
        if self.session.step_mark() != mark {
            let began = self.ui.step_selection.running.take();
            if let Some(began) = &began {
                self.tell_steps(began);
            }
            self.settle_step_selection();
            // The page on view is the one the command began on: what it does with the page is still to be told of.
            self.ui.step_selection.running = began.map(|began| Began { page: began.page, ended: began.ended, undone: began.undone, ..self.begun() });
        }
        if let Some(editor) = editor
            && let Some(running) = &mut self.ui.step_selection.running
        {
            (running.ended, running.stepped) = (Some(editor), false);
        }
    }

    /// Shows the page `page` that the step just made left to be shown: the page it added, or the one its shapes went to. The page, and what is selected on it next, are what was on view just after
    /// that step, though showing the page is a command of its own, and it is no step of its own.
    pub(crate) fn show_page_of_step(&mut self, page: &Value) -> Result<()> {
        self.ui.step_selection.showing_page_of_step = true;
        let shown = self.execute("page.select", &json!({ "id": page }));
        self.ui.step_selection.showing_page_of_step = false;
        shown?;
        let (following, generation) = (&mut self.ui.step_selection, self.ui.generation);
        // Inside another command the step is not told of yet: what is selected after it is told once that command has ended.
        if following.running.is_none()
            && let Some(made) = following.last.as_mut().filter(|made| made.generation == generation)
        {
            made.open = true;
        }
        Ok(())
    }

    /// Whether the command that runs only shows the page that the step just made left to be shown ([`DiacraftApp::show_page_of_step`]).
    pub(crate) fn shows_page_of_step(&self) -> bool {
        self.ui.step_selection.showing_page_of_step
    }

    /// Tells the history what was selected before each step made since `began`. → whether one was made; `None` for a command that put another drawing or document in the window's place.
    fn tell_steps(&mut self, began: &Began) -> Option<bool> {
        let earlier = began.mark.as_ref().filter(|_| began.generation == self.ui.generation)?;
        let now = self.session.step_mark().filter(|now| now.same_document(earlier))?;
        let steps = now.since(earlier);
        for step in steps.clone() {
            // Of several steps, each but the last left selected what was: nothing says otherwise.
            let after = if step == *steps.end() { None } else { began.selected.clone() };
            self.session.note_selection(step, began.selected.clone(), after);
            self.ui.step_selection.last = Some(Made { generation: began.generation, step, open: true });
        }
        Some(!steps.is_empty())
    }

    /// Records Go To Page when the command that began as `began` says left another page on view and a person ran it.
    fn note_change_of_page(&mut self, began: &Began) {
        let part_of_a_step = began.undone || self.shows_page_of_step();
        let not_a_persons = self.in_control_request || self.ui.presentation.is_some() || began.view != self.ui.drawing_views.active();
        if part_of_a_step || not_a_persons {
            return;
        }
        if let (Some(from), Some(to)) = (began.page, self.page_on_view()) {
            match self.ui.step_selection.turned {
                Some(name) => self.session.note_page_shown_as(from, to, name),
                None => self.session.note_page_shown(from, to),
            }
        }
    }

    /// The keys that turn to the tab after or before the one on view changed the page: the step is called `name` (Next Page, Previous Page).
    pub(crate) fn turned_page_by_keys(&mut self, name: &'static str) {
        self.ui.step_selection.turned = Some(name);
    }

    /// Keeps the editor that the command closed with the step it made, for the Undo of the step to open it again; a command that left an editor open keeps none.
    fn keep_the_editor_it_closed(&mut self, began: &Began) {
        if let Some(editor) = began.ended.as_ref().filter(|_| began.stepped && !self.ui.edit.editing_text()) {
            self.keep_closed_editor(editor.clone());
        }
    }

    /// Notes the page Presentation Mode begins on (`before`, the page on view before the command that started it), and records Go To Page once the mode has ended on another page: the mode
    /// makes no step while it runs, and none that a program ends.
    fn follow_presentation(&mut self, before: Option<u32>) {
        let generation = self.ui.generation;
        if self.ui.presentation.is_some() {
            if self.ui.step_selection.presented_from.is_none_or(|(of, _)| of != generation)
                && let Some(page) = before.or_else(|| self.page_on_view())
            {
                self.ui.step_selection.presented_from = Some((generation, page));
            }
            return;
        }
        let Some((of, from)) = self.ui.step_selection.presented_from.take() else { return };
        if of == generation
            && !self.in_control_request
            && let Some(to) = self.page_on_view()
        {
            self.session.note_page_shown(from, to);
        }
    }

    fn begun(&self) -> Began {
        Began {
            generation: self.ui.generation,
            view: self.ui.drawing_views.active(),
            mark: self.session.step_mark(),
            selected: self.selected_now(),
            page: self.page_on_view(),
            ended: None,
            stepped: false,
            undone: false,
        }
    }

    /// The page on view and what is selected on it: the shapes in the order they were chosen, and then the guides. `None` with no page on view.
    fn selected_now(&self) -> Option<Selected> {
        let page = self.page_on_view()?;
        let edit = &self.ui.edit;
        let ids = if edit.selection_page() == Some(page) { [edit.selection(), edit.guides()].concat() } else { Vec::new() };
        Some(Selected::of(page, &ids))
    }
}
