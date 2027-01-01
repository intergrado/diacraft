//! The question before a command breaks a shape from its master: Convert to Group, Ungroup and Remove from Group (`docs/commands/shapes.md`). Group and Convert
//! to Group on a part of a shape of a stencil ask nothing.

use diacraft_engine::draw::from_master::{self, Question, TakeApart};
use diacraft_i18n::tl;
use serde_json::json;

use super::asked::Asked;
use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::window::theme::Tokens;

/// What a command that breaks a shape from its master asks the person about: the shapes selected when it was chosen, and the drawing's revision then.
#[derive(Clone, Debug)]
pub struct BreakMaster {
    asked: Asked,
    by: Breaker,
}

/// A command of the window that breaks a shape from its master.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Breaker {
    ConvertToGroup,
    Ungroup,
    RemoveFromGroup,
}

impl Breaker {
    fn command(self) -> &'static str {
        match self {
            Breaker::ConvertToGroup => "arrange.convert_to_group",
            Breaker::Ungroup => "arrange.ungroup",
            Breaker::RemoveFromGroup => "arrange.remove_from_group",
        }
    }

    /// What the question says of the command.
    fn detail(self) -> &'static str {
        match self {
            Breaker::ConvertToGroup => {
                tl!("Converting to a group breaks the link between a shape and its master. The shape looks the same afterwards.")
            }
            Breaker::Ungroup => tl!("Ungrouping breaks the link between a shape and its master. The shapes look the same afterwards."),
            Breaker::RemoveFromGroup => {
                tl!("Removing a part from its group breaks the link between the whole shape and its master. The shapes look the same afterwards.")
            }
        }
    }

    /// The notice after OK when the drawing or the selection changed while the question was open.
    fn changed(self) -> &'static str {
        match self {
            Breaker::ConvertToGroup => tl!("The drawing changed while the question was open: choose Convert to Group again."),
            Breaker::Ungroup => tl!("The drawing changed while the question was open: choose Ungroup again."),
            Breaker::RemoveFromGroup => tl!("The drawing changed while the question was open: choose Remove from Group again."),
        }
    }
}

impl DiacraftApp {
    /// Whether the command `by` on the shapes `ids` of `page` waits for the person's answer to [`Self::break_master_card`], and the `break_master` it is run with otherwise: a program says it, a person is
    /// asked where a link would break, and a command that is refused for another reason is run as if it were allowed, so that it is refused in the words of that reason.
    pub(super) fn asks_first(&mut self, by: Breaker, what: TakeApart, (page, ids): (u32, &[u32]), break_master: bool) -> Option<bool> {
        if break_master || !self.person_acts() {
            return Some(break_master);
        }
        match self.session.document().map_or(Question::None, |doc| from_master::question(doc, page, ids, what)) {
            Question::None => Some(false),
            Question::Refused => Some(true),
            Question::Ask => {
                self.ask_to_break(by);
                None
            }
        }
    }

    /// Opens the question of the command `by` on the whole selection.
    pub(super) fn ask_to_break(&mut self, by: Breaker) {
        self.ui.break_master = Some(BreakMaster { asked: self.asked_now(), by });
    }

    /// The question before a command breaks a shape from its master. **The words are DiaCraft's.** OK goes on, Cancel and Escape change nothing; a drawing or a selection a program
    /// changed while the question was open is left as it is.
    pub(crate) fn break_master_card(&mut self, ctx: &egui::Context, t: Tokens) {
        let Some(asking) = self.ui.break_master.clone() else { return };
        let card = Card {
            id: "card_break_master",
            heading: tl!("Break the link to the master?"),
            detail: asking.by.detail(),
            buttons: &[(tl!("OK"), "breakmaster.ok", true), (tl!("Cancel"), "breakmaster.cancel", true)],
            cancel: 1,
            enter: true,
        };
        let Some(answer) = self.show_card(ctx, t, &card) else { return };
        self.ui.break_master = None;
        if answer == 0 {
            if self.still_as_asked(&asking.asked) {
                // A refusal is said in the status bar by the command itself.
                let _ = self.execute(asking.by.command(), &json!({"break_master": true}));
            } else {
                self.set_notice(asking.by.changed());
            }
        }
        ctx.request_repaint();
    }
}
