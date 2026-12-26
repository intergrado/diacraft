//! Which panes opened and closed: what a screen reader is told of it, and whether the title of the pane that opened takes the keyboard.

use diacraft_i18n::tl;
use egui::{Context, Event, Id};

use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::window::widgets::live_region;

/// What the window knows of the panes that opened and closed. It is one for the window: a switch of drawings opens none and closes none.
#[derive(Debug, Default)]
pub(crate) struct PaneNews {
    /// The panes open when they were last looked at; `None` before the first frame, whose panes are no news.
    open: Option<Open>,
    /// What the live region says: the last panes that opened or closed.
    said: String,
    /// Whether a key was pressed in this frame, and nothing else that opens a pane.
    by_key: bool,
    /// What had the keyboard as this frame began.
    had_keyboard: Option<Id>,
    /// The pane whose title takes the keyboard when the next frame draws it.
    takes_keyboard: Option<Pane>,
    /// The title that had the keyboard when it was last drawn with it.
    pub(super) titled: Option<(Pane, Id)>,
}

/// Which of the panes are open, in the order of [`Pane::ALL`].
type Open = [bool; Pane::ALL.len()];

impl PaneNews {
    /// Looks at the events of a frame as the system gave them, before anything takes a key out of them. A press of the pointer, a finger and a control pressed by a screen reader are
    /// no keys.
    pub(crate) fn read_input(&mut self, events: &[Event]) {
        let key = |event: &Event| matches!(event, Event::Key { pressed: true, .. });
        let other = |event: &Event| matches!(event, Event::PointerButton { .. } | Event::Touch { .. } | Event::AccessKitActionRequest(_));
        self.by_key = events.iter().any(key) && !events.iter().any(other);
    }

    /// Whether the title of `pane` takes the keyboard now, once.
    pub(super) fn take_keyboard_for(&mut self, pane: Pane) -> bool {
        self.takes_keyboard.take_if(|asked| *asked == pane).is_some()
    }

    /// Whether the title of `pane` takes the keyboard when it is drawn.
    pub(crate) fn asks_for(&self, pane: Pane) -> bool {
        self.takes_keyboard == Some(pane)
    }

    /// Whether `focused` is the title of `pane`.
    pub(crate) fn is_title_of(&self, pane: Pane, focused: Id) -> bool {
        self.titled == Some((pane, focused))
    }

    /// Takes the panes open `now` and puts in words which opened and which closed since the last look. → one that opened, if one did.
    fn look(&mut self, now: Open) -> Option<Pane> {
        let before = self.open.replace(now)?;
        if before == now {
            return None;
        }
        let mut opened = None;
        let mut words = Vec::new();
        for (pane, (was, is)) in Pane::ALL.into_iter().zip(before.into_iter().zip(now)) {
            let form = match (was, is) {
                (false, true) => {
                    opened = Some(pane);
                    // i18n: Said by a screen reader when a pane opens. {pane}: its title.
                    tl!("{pane} pane open")
                }
                // i18n: Said by a screen reader when a pane closes. {pane}: its title.
                (true, false) => tl!("{pane} pane closed"),
                _ => continue,
            };
            words.push(form.replace("{pane}", pane.shown_title()));
        }
        self.said = words.join(", ");
        opened
    }
}

impl DiacraftApp {
    /// Before a frame acts on its input: a pane that opened or closed since the last frame did so by a program or by work that ended, and is said, and the keyboard stays where it is.
    pub(crate) fn note_panes_before_input(&mut self, ctx: &Context) {
        self.look_at_panes();
        self.ui.panes.news.had_keyboard = ctx.memory(|m| m.focused());
    }

    /// When a frame has acted on its input: a pane that a key opened takes the keyboard to its title in the next frame, unless a box has it: one that the key opened the pane for, a text being
    /// typed, or a dialog's.
    pub(crate) fn note_panes_after_input(&mut self, ctx: &Context) {
        let opened = self.look_at_panes();
        let focused = ctx.memory(|m| m.focused());
        let news = &self.ui.panes.news;
        let taken = focused.is_some() && focused != news.had_keyboard;
        let free = news.by_key && !taken && !self.ui.edit.editing_text() && !ctx.text_edit_focused() && !self.is_modal_open();
        let takes_keyboard = opened.filter(|_| free);
        if takes_keyboard.is_some() {
            ctx.request_repaint();
        }
        self.ui.panes.news.takes_keyboard = takes_keyboard;
    }

    /// The live region of the panes, in every frame, whatever the window shows. It stands at the window's top right corner, over the dock.
    pub(crate) fn say_pane_news(&self, ctx: &Context) {
        live_region(ctx, "window.panes", ctx.content_rect().right_top() - egui::vec2(1.0, 0.0), &self.ui.panes.news.said);
    }

    fn look_at_panes(&mut self) -> Option<Pane> {
        // The External Data window is open where it docks, which may be below the drawing.
        let open = Pane::ALL.map(|pane| if pane == Pane::ExternalData { self.external_data_shown() } else { self.ui.panes.is_open(pane) });
        self.ui.panes.news.look(open)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/title/news/tests.rs"]
mod tests;
